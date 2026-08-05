//! # EZ Telegram Bot
//!
//! A modular Telegram bot framework built for Cloudflare Workers.
//! This bot demonstrates various interaction patterns including:
//! - Menu-driven navigation
//! - Q&A with predefined questions
//! - Multi-step forms with state management
//! - Inline keyboards with callback queries

use crate::state_machine::StateMachine;
use crate::telegram::Update;
use serde::Deserialize;
use worker::*;

#[derive(Deserialize)]
struct NotificationPayload {
    source: String,
    contact: String,
    message: String,
}

mod bots;
mod state_machine;
mod telegram;

/// Main entry point for the Cloudflare Worker.
/// This function is called for every incoming HTTP request from Telegram.
#[event(fetch)]
pub async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let router = Router::new();

    router
        // Handle POST requests to "/" - this is where Telegram sends webhook updates
        .post_async("/", |mut req, ctx| async move {
            // Retrieve the Telegram bot token from Cloudflare secrets.
            // The secret must be named "TELEGRAM_BOT_TOKEN".
            let token = match ctx.env.secret("TELEGRAM_BOT_TOKEN") {
                Ok(t) => t.to_string(),
                Err(_) => return Response::error("Missing secret: TELEGRAM_BOT_TOKEN", 500),
            };

            // Get the KV store for persisting user state across conversations
            let kv = match ctx.env.kv("BOT_STATE") {
                Ok(kv) => kv,
                Err(_) => return Response::error("Missing KV binding: BOT_STATE", 500),
            };

            // Initialize the state machine with the KV store
            let state_machine = StateMachine::new(kv);

            // Parse the incoming webhook update from Telegram
            let body = req.text().await?;
            let update: Update = match serde_json::from_str(&body) {
                Ok(u) => u,
                Err(e) => {
                    console_log!("Error parsing update: {:?}", e);
                    return Response::ok("Bad Request");
                }
            };

            // Route the update to the appropriate handler based on its type
            if let Some(message) = update.message {
                // Handle regular text messages
                if let Some(text) = message.text {
                    let chat_id = message.chat.id;
                    handle_message(&state_machine, chat_id, text, &token).await?;
                }
            } else if let Some(callback_query) = update.callback_query {
                // Handle inline keyboard button presses
                bots::inline_demo::handle_callback(&state_machine, callback_query, &token).await?;
            }

            // Always return 200 OK to Telegram to acknowledge receipt
            Response::ok("OK")
        })
        .options_async("/api/notify", |req, ctx| async move {
            let allowed_domain = match ctx.env.var("ALLOWED_ORIGIN") {
                Ok(v) => v.to_string(),
                Err(_) => "*".to_string(),
            };
            
            let origin = req.headers().get("Origin").ok().flatten().unwrap_or_default();
            
            let allowed_origin = if allowed_domain == "*" {
                if origin.is_empty() { "*".to_string() } else { origin }
            } else if origin.ends_with(&format!(".{}", allowed_domain)) || origin == format!("https://{}", allowed_domain) {
                origin
            } else {
                format!("https://{}", allowed_domain)
            };

            let headers = Headers::new();
            headers.set("Access-Control-Allow-Origin", &allowed_origin)?;
            headers.set("Access-Control-Allow-Methods", "POST, OPTIONS")?;
            headers.set("Access-Control-Allow-Headers", "Content-Type, Authorization")?;
            headers.set("Access-Control-Max-Age", "86400")?;
            
            let mut res = Response::empty()?;
            *res.headers_mut() = headers;
            Ok(res)
        })
        .post_async("/api/notify", |mut req, ctx| async move {
            // Check API Token
            let api_token = match ctx.env.secret("API_SECRET_TOKEN") {
                Ok(t) => t.to_string(),
                Err(_) => return Response::error("Missing secret: API_SECRET_TOKEN", 500),
            };

            let auth_header = req.headers().get("Authorization")?.unwrap_or_default();
            if auth_header != format!("Bearer {}", api_token) {
                return Response::error("Unauthorized", 401);
            }

            // Parse Payload
            let payload: NotificationPayload = match req.json().await {
                Ok(p) => p,
                Err(e) => {
                    console_log!("Error parsing payload: {:?}", e);
                    return Response::error("Bad Request", 400);
                }
            };

            // Get Telegram Token and Chat ID
            let bot_token = match ctx.env.secret("TELEGRAM_BOT_TOKEN") {
                Ok(t) => t.to_string(),
                Err(_) => return Response::error("Missing secret: TELEGRAM_BOT_TOKEN", 500),
            };
            
            let owner_chat_id_str = match ctx.env.secret("OWNER_CHAT_ID") {
                Ok(t) => t.to_string(),
                Err(_) => return Response::error("Missing secret: OWNER_CHAT_ID", 500),
            };
            
            let owner_chat_id: i64 = match owner_chat_id_str.parse() {
                Ok(id) => id,
                Err(_) => return Response::error("Invalid OWNER_CHAT_ID", 500),
            };

            // Send Message
            let text = format!(
                "🚨 *New Message from {}*\n\n*Contact:* {}\n\n{}",
                payload.source, payload.contact, payload.message
            );
            
            if let Err(e) = crate::telegram::send_message(owner_chat_id, &text, None, &bot_token).await {
                console_log!("Error sending telegram message: {:?}", e);
                return Response::error("Failed to send message", 500);
            }

            // Return CORS headers
            let allowed_domain = match ctx.env.var("ALLOWED_ORIGIN") {
                Ok(v) => v.to_string(),
                Err(_) => "*".to_string(),
            };
            
            let origin = req.headers().get("Origin").ok().flatten().unwrap_or_default();
            
            let allowed_origin = if allowed_domain == "*" {
                if origin.is_empty() { "*".to_string() } else { origin }
            } else if origin.ends_with(&format!(".{}", allowed_domain)) || origin == format!("https://{}", allowed_domain) {
                origin
            } else {
                format!("https://{}", allowed_domain)
            };

            let headers = Headers::new();
            headers.set("Access-Control-Allow-Origin", &allowed_origin)?;
            
            let mut res = Response::ok("Message sent successfully")?;
            *res.headers_mut() = headers;
            Ok(res)
        })
        .run(req, env)
        .await
}

/// Handles incoming text messages and routes them based on current user state.
///
/// The bot uses a state machine pattern where each user has a current state
/// (e.g., "main_menu", "qna", "form_step_1") that determines how their messages
/// are interpreted and handled.
async fn handle_message(
    state_machine: &StateMachine,
    chat_id: i64,
    text: String,
    token: &str,
) -> Result<()> {
    // Global commands that work regardless of current state
    if text == "/start" {
        return bots::main_menu::handle(state_machine, chat_id, token).await;
    }

    // Retrieve the user's current state from KV storage
    let state = state_machine.get_state(chat_id).await?;

    // Route the message to the appropriate handler based on current state
    match state.state.as_str() {
        "main_menu" => {
            // In the main menu, interpret button presses to navigate to different features
            match text.as_str() {
                "Q&A" => bots::qna::start(state_machine, chat_id, token).await,
                "Inline Demo" => bots::inline_demo::start(state_machine, chat_id, token).await,
                "Fill Form" => bots::form::start(state_machine, chat_id, token).await,
                _ => bots::main_menu::handle(state_machine, chat_id, token).await,
            }
        }
        "qna" => bots::qna::handle_message(state_machine, chat_id, text, token).await,
        "form_step_1" | "form_step_2" => {
            bots::form::handle_message(state_machine, chat_id, text, state, token).await
        }
        // Default: return to main menu for unknown states
        _ => bots::main_menu::handle(state_machine, chat_id, token).await,
    }
}