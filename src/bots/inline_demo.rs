//! # Inline Keyboard Demo
//!
//! This module demonstrates inline keyboards and callback queries.
//! Unlike custom keyboards (which send text messages), inline keyboards send
//! callback queries that can be handled without sending visible messages.
//!
//! The demo loads a hierarchical menu structure from JSON and allows users
//! to navigate between menus using inline buttons.

use crate::state_machine::{StateMachine, UserState};
use crate::telegram::{
    answer_callback_query, edit_message_text, send_message, CallbackQuery, InlineKeyboardButton,
    InlineKeyboardMarkup, ReplyKeyboardRemove, ReplyMarkup,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use worker::*;

/// Represents the configuration for a single menu screen.
#[derive(Debug, Deserialize, Serialize, Clone)]
struct MenuConfig {
    /// The text to display when this menu is shown
    text: String,
    /// The inline keyboard buttons arranged in rows
    buttons: Vec<Vec<MenuButton>>,
}

/// Represents a single button in an inline keyboard.
#[derive(Debug, Deserialize, Serialize, Clone)]
struct MenuButton {
    /// The text displayed on the button
    text: String,
    /// The action type: "goto" (navigate to another menu), "alert" (show popup), or "main_menu" (return to main menu)
    action: String,
    /// The target for the action (menu ID for "goto", alert text for "alert")
    target: String,
}

/// Type alias for the menu map (menu_id -> MenuConfig)
type MenuMap = HashMap<String, MenuConfig>;

/// Loads the menu structure from the embedded JSON file.
fn get_menus() -> MenuMap {
    let json = include_str!("../../data/inline_menu.json");
    serde_json::from_str(json).unwrap_or_default()
}

/// Starts the inline keyboard demo.
/// This function:
/// 1. Removes the custom keyboard
/// 2. Sets the user's state to "inline:root"
/// 3. Displays the root menu with inline buttons
pub async fn start(state_machine: &StateMachine, chat_id: i64, token: &str) -> Result<()> {
    let menus = get_menus();
    let root_menu = menus.get("root").expect("Root menu missing");

    // Set state to track that we're in inline mode at the root menu
    state_machine
        .set_state(
            chat_id,
            UserState {
                state: "inline:root".to_string(),
                data: serde_json::json!({}),
            },
        )
        .await?;

    // Remove reply keyboard first (inline keyboards don't need it)
    send_message(
        chat_id,
        "Entering inline mode...",
        Some(ReplyMarkup::Remove(ReplyKeyboardRemove {
            remove_keyboard: true,
        })),
        token,
    )
    .await?;

    // Build and send the inline keyboard
    let keyboard = build_keyboard(&root_menu.buttons);
    let reply_markup = ReplyMarkup::Inline(InlineKeyboardMarkup {
        inline_keyboard: keyboard,
    });

    send_message(chat_id, &root_menu.text, Some(reply_markup), token).await
}

/// Handles callback queries from inline keyboard button presses.
/// This function:
/// 1. Parses the callback data (format: "action:target")
/// 2. Executes the appropriate action:
///    - "goto": Navigate to another menu (edit the message)
///    - "alert": Show a popup alert
///    - "main_menu": Return to the main menu
/// 3. Always answers the callback query to stop the loading animation
pub async fn handle_callback(
    state_machine: &StateMachine,
    callback_query: CallbackQuery,
    token: &str,
) -> Result<()> {
    let data = callback_query.data.unwrap_or_default();
    let chat_id = callback_query
        .message
        .as_ref()
        .map(|m| m.chat.id)
        .unwrap_or(0);
    let message_id = callback_query
        .message
        .as_ref()
        .map(|m| m.message_id)
        .unwrap_or(0);

    // Parse the callback data format: "action:target"
    let parts: Vec<&str> = data.splitn(2, ':').collect();
    if parts.len() != 2 {
        // Invalid format - just acknowledge the callback
        return answer_callback_query(&callback_query.id, None, false, token).await;
    }

    let action = parts[0];
    let target = parts[1];

    // Execute the action based on the button type
    match action {
        "goto" => {
            // Navigate to another menu
            let menus = get_menus();
            if let Some(menu) = menus.get(target) {
                // Update the user's state to track the current menu
                state_machine
                    .set_state(
                        chat_id,
                        UserState {
                            state: format!("inline:{}", target),
                            data: serde_json::json!({}),
                        },
                    )
                    .await?;

                // Edit the existing message to show the new menu
                let keyboard = build_keyboard(&menu.buttons);
                let reply_markup = ReplyMarkup::Inline(InlineKeyboardMarkup {
                    inline_keyboard: keyboard,
                });

                edit_message_text(chat_id, message_id, &menu.text, Some(reply_markup), token)
                    .await?;
                answer_callback_query(&callback_query.id, None, false, token).await?;
            } else {
                // Menu not found - show error alert
                answer_callback_query(&callback_query.id, Some("Menu not found"), true, token)
                    .await?;
            }
        }
        "alert" => {
            // Show a popup alert with the target text
            answer_callback_query(&callback_query.id, Some(target), true, token).await?;
        }
        "main_menu" => {
            // Return to the main menu
            // Answer callback first to stop loading animation
            answer_callback_query(&callback_query.id, None, false, token).await?;
            // Go to main menu
            crate::bots::main_menu::handle(state_machine, chat_id, token).await?;
        }
        _ => {
            // Unknown action - just acknowledge
            answer_callback_query(&callback_query.id, None, false, token).await?;
        }
    }

    Ok(())
}

/// Builds an inline keyboard from the menu button configuration.
/// Converts the button data into the format expected by the Telegram API.
fn build_keyboard(buttons: &[Vec<MenuButton>]) -> Vec<Vec<InlineKeyboardButton>> {
    buttons
        .iter()
        .map(|row| {
            row.iter()
                .map(|btn| {
                    InlineKeyboardButton {
                        text: btn.text.clone(),
                        // Encode the action and target as "action:target"
                        callback_data: format!("{}:{}", btn.action, btn.target),
                    }
                })
                .collect()
        })
        .collect()
}
