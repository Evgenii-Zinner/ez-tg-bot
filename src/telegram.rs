//! # Telegram API Wrapper
//!
//! This module provides type-safe wrappers around the Telegram Bot API.
//! It includes:
//! - Deserializable types for incoming webhook updates
//! - Serializable types for outgoing API requests
//! - Helper functions for common API calls (sendMessage, editMessageText, etc.)

use serde::{Deserialize, Serialize};
use worker::*;

// ============================================================================
// Incoming Update Types (from Telegram to our bot)
// ============================================================================

/// Represents an incoming update from Telegram.
/// Updates can contain different types of events (messages, callback queries, etc.)
#[derive(Deserialize, Debug)]
pub struct Update {
    /// Regular text message from a user
    pub message: Option<Message>,
    /// Callback from an inline keyboard button press
    pub callback_query: Option<CallbackQuery>,
}

/// Represents a message sent by a user in a chat.
#[derive(Deserialize, Debug)]
pub struct Message {
    /// The chat where this message was sent
    pub chat: Chat,
    /// The text content of the message (if it's a text message)
    pub text: Option<String>,
    /// Unique identifier for this message
    pub message_id: i64,
}

/// Represents a chat (can be a private chat, group, or channel).
#[derive(Deserialize, Debug)]
pub struct Chat {
    /// Unique identifier for this chat
    pub id: i64,
}

/// Represents a callback query from an inline keyboard button.
/// When a user presses an inline button, Telegram sends this instead of a regular message.
#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct CallbackQuery {
    /// Unique identifier for this callback query
    pub id: String,
    /// The user who pressed the button
    pub from: User,
    /// The message containing the inline keyboard (if available)
    pub message: Option<Message>,
    /// The callback data associated with the button that was pressed
    pub data: Option<String>,
}

/// Represents a Telegram user.
#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct User {
    /// Unique identifier for this user
    pub id: i64,
    /// User's first name
    pub first_name: String,
}

// ============================================================================
// Outgoing Request Types (from our bot to Telegram)
// ============================================================================

/// Request payload for the sendMessage API method.
/// Used to send a new message to a chat.
#[derive(Serialize, Debug)]
pub struct SendMessage {
    /// Unique identifier for the target chat
    pub chat_id: i64,
    /// Text of the message to be sent
    pub text: String,
    /// Optional keyboard markup (reply keyboard or inline keyboard)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

/// Request payload for the editMessageText API method.
/// Used to edit the text of an existing message.
#[derive(Serialize, Debug)]
pub struct EditMessageText {
    /// Unique identifier for the target chat
    pub chat_id: i64,
    /// Identifier of the message to edit
    pub message_id: i64,
    /// New text of the message
    pub text: String,
    /// Optional new keyboard markup
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<ReplyMarkup>,
}

/// Request payload for the answerCallbackQuery API method.
/// Used to respond to callback queries from inline keyboards.
#[derive(Serialize, Debug)]
pub struct AnswerCallbackQuery {
    /// Unique identifier for the callback query to answer
    pub callback_query_id: String,
    /// Optional text to show to the user (as a notification or alert)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// If true, shows an alert instead of a notification at the top of the chat
    pub show_alert: bool,
}

// ============================================================================
// Keyboard Markup Types
// ============================================================================

/// Enum representing different types of keyboard markup.
/// Telegram supports several keyboard types that can be attached to messages.
#[derive(Serialize, Debug, Clone)]
#[serde(untagged)]
pub enum ReplyMarkup {
    /// Custom keyboard with buttons that send text when pressed
    Keyboard(ReplyKeyboardMarkup),
    /// Inline keyboard with buttons that send callback queries
    Inline(InlineKeyboardMarkup),
    /// Special markup to remove the current custom keyboard
    Remove(ReplyKeyboardRemove),
}

/// Custom keyboard that appears below the message input field.
/// When a user presses a button, it sends the button's text as a message.
#[derive(Serialize, Debug, Clone)]
pub struct ReplyKeyboardMarkup {
    /// Array of button rows, each row is an array of buttons
    pub keyboard: Vec<Vec<KeyboardButton>>,
    /// If true, the keyboard will be resized to fit the buttons
    pub resize_keyboard: bool,
    /// If true, the keyboard will be hidden after a button is pressed
    pub one_time_keyboard: bool,
}

/// Special markup to remove the current custom keyboard.
#[derive(Serialize, Debug, Clone)]
pub struct ReplyKeyboardRemove {
    /// Must be true to remove the keyboard
    pub remove_keyboard: bool,
}

/// A button in a custom keyboard.
#[derive(Serialize, Debug, Clone)]
pub struct KeyboardButton {
    /// Text displayed on the button and sent as a message when pressed
    pub text: String,
}

/// Inline keyboard that appears directly below a message.
/// Buttons send callback queries instead of text messages.
#[derive(Serialize, Debug, Clone)]
pub struct InlineKeyboardMarkup {
    /// Array of button rows, each row is an array of inline buttons
    pub inline_keyboard: Vec<Vec<InlineKeyboardButton>>,
}

/// A button in an inline keyboard.
#[derive(Serialize, Debug, Clone)]
pub struct InlineKeyboardButton {
    /// Text displayed on the button
    pub text: String,
    /// Data to be sent in a callback query when the button is pressed
    pub callback_data: String,
}

// ============================================================================
// API Helper Functions
// ============================================================================

/// Sends a message to a chat using the Telegram Bot API.
///
/// # Arguments
/// * `chat_id` - Unique identifier for the target chat
/// * `text` - Text of the message to send
/// * `reply_markup` - Optional keyboard markup to attach to the message
/// * `token` - Bot authentication token
pub async fn send_message(
    chat_id: i64,
    text: &str,
    reply_markup: Option<ReplyMarkup>,
    token: &str,
) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", token);

    let payload = SendMessage {
        chat_id,
        text: text.to_string(),
        reply_markup,
    };

    let request = Request::new_with_init(
        &url,
        &RequestInit {
            method: Method::Post,
            body: Some(serde_json::to_string(&payload)?.into()),
            headers: {
                let headers = Headers::new();
                headers.set("Content-Type", "application/json")?;
                headers
            },
            ..Default::default()
        },
    )?;

    Fetch::Request(request).send().await?;
    Ok(())
}

/// Edits the text of an existing message using the Telegram Bot API.
///
/// # Arguments
/// * `chat_id` - Unique identifier for the target chat
/// * `message_id` - Identifier of the message to edit
/// * `text` - New text of the message
/// * `reply_markup` - Optional new keyboard markup
/// * `token` - Bot authentication token
pub async fn edit_message_text(
    chat_id: i64,
    message_id: i64,
    text: &str,
    reply_markup: Option<ReplyMarkup>,
    token: &str,
) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{}/editMessageText", token);

    let payload = EditMessageText {
        chat_id,
        message_id,
        text: text.to_string(),
        reply_markup,
    };

    let request = Request::new_with_init(
        &url,
        &RequestInit {
            method: Method::Post,
            body: Some(serde_json::to_string(&payload)?.into()),
            headers: {
                let headers = Headers::new();
                headers.set("Content-Type", "application/json")?;
                headers
            },
            ..Default::default()
        },
    )?;

    Fetch::Request(request).send().await?;
    Ok(())
}

/// Answers a callback query from an inline keyboard button.
/// This stops the loading animation on the button and optionally shows a notification.
///
/// # Arguments
/// * `callback_query_id` - Unique identifier for the callback query
/// * `text` - Optional text to show to the user
/// * `show_alert` - If true, shows an alert popup; if false, shows a notification at the top
/// * `token` - Bot authentication token
pub async fn answer_callback_query(
    callback_query_id: &str,
    text: Option<&str>,
    show_alert: bool,
    token: &str,
) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{}/answerCallbackQuery", token);

    let payload = AnswerCallbackQuery {
        callback_query_id: callback_query_id.to_string(),
        text: text.map(|s| s.to_string()),
        show_alert,
    };

    let request = Request::new_with_init(
        &url,
        &RequestInit {
            method: Method::Post,
            body: Some(serde_json::to_string(&payload)?.into()),
            headers: {
                let headers = Headers::new();
                headers.set("Content-Type", "application/json")?;
                headers
            },
            ..Default::default()
        },
    )?;

    Fetch::Request(request).send().await?;
    Ok(())
}
