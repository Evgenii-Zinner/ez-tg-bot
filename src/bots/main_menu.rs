//! # Main Menu Handler
//!
//! This module handles the main menu of the bot, which serves as the entry point
//! for users to navigate to different features (Q&A, Inline Demo, Fill Form).

use crate::state_machine::{StateMachine, UserState};
use crate::telegram::{send_message, KeyboardButton, ReplyKeyboardMarkup, ReplyMarkup};
use worker::*;

/// Displays the main menu to the user with a custom keyboard.
/// This function resets the user's state to "main_menu" and shows navigation buttons.
///
/// The keyboard provides three options:
/// - "Q&A" - Navigate to the Q&A bot
/// - "Inline Demo" - Navigate to the inline keyboard demo
/// - "Fill Form" - Navigate to the multi-step form
pub async fn handle(state_machine: &StateMachine, chat_id: i64, token: &str) -> Result<()> {
    // Reset state to main_menu (clears any previous state/data)
    state_machine
        .set_state(chat_id, UserState::default())
        .await?;

    let text = format!("Welcome! Please choose an option:\n\n(P.S. Your Chat ID is: `{}`)", chat_id);
    // Create a custom keyboard with two rows of buttons
    let keyboard = vec![
        // First row: Q&A and Inline Demo buttons
        vec![
            KeyboardButton {
                text: "Q&A".to_string(),
            },
            KeyboardButton {
                text: "Inline Demo".to_string(),
            },
        ],
        // Second row: Fill Form button
        vec![KeyboardButton {
            text: "Fill Form".to_string(),
        }],
    ];

    // Configure the keyboard to resize and stay visible
    let reply_markup = ReplyMarkup::Keyboard(ReplyKeyboardMarkup {
        keyboard,
        resize_keyboard: true,    // Fit the keyboard to button sizes
        one_time_keyboard: false, // Keep keyboard visible after button press
    });

    send_message(chat_id, &text, Some(reply_markup), token).await
}
