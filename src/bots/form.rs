//! # Form Handler
//!
//! This module demonstrates a multi-step form using state management.
//! The form collects user information across multiple messages:
//! - Step 1: Ask for name
//! - Step 2: Ask for age
//! - Final: Display summary and return to main menu

use crate::bots::main_menu;
use crate::state_machine::{StateMachine, UserState};
use crate::telegram::{send_message, ReplyKeyboardRemove, ReplyMarkup};
use worker::*;

/// Starts the form flow by transitioning to step 1.
/// This function:
/// 1. Sets the user's state to "form_step_1"
/// 2. Removes the custom keyboard (to allow free text input)
/// 3. Asks for the user's name
pub async fn start(state_machine: &StateMachine, chat_id: i64, token: &str) -> Result<()> {
    // Initialize form state (step 1 with empty data)
    state_machine
        .set_state(
            chat_id,
            UserState {
                state: "form_step_1".to_string(),
                data: serde_json::json!({}),
            },
        )
        .await?;

    // Remove the keyboard so the user can type freely
    send_message(
        chat_id,
        "Let's fill out a form. First, what is your name?",
        Some(ReplyMarkup::Remove(ReplyKeyboardRemove {
            remove_keyboard: true,
        })),
        token,
    )
    .await
}

/// Handles incoming messages during the form flow.
/// The behavior depends on the current step:
/// - form_step_1: Save name, move to step 2, ask for age
/// - form_step_2: Save age, display summary, return to main menu
pub async fn handle_message(
    state_machine: &StateMachine,
    chat_id: i64,
    text: String,
    mut current_state: UserState,
    token: &str,
) -> Result<()> {
    match current_state.state.as_str() {
        "form_step_1" => {
            // Step 1: Save the name and transition to step 2
            current_state.data["name"] = serde_json::Value::String(text);
            current_state.state = "form_step_2".to_string();
            state_machine.set_state(chat_id, current_state).await?;
            send_message(
                chat_id,
                "Nice to meet you! Now, how old are you?",
                None,
                token,
            )
            .await?;
        }
        "form_step_2" => {
            // Step 2: Save the age, display summary, and return to main menu
            let name = current_state.data["name"].as_str().unwrap_or("Unknown");
            let age = text;

            // Build and send the summary message
            let summary = format!("Form complete!\nName: {}\nAge: {}", name, age);
            send_message(chat_id, &summary, None, token).await?;

            // Return to main menu (this also resets the state)
            main_menu::handle(state_machine, chat_id, token).await?;
        }
        _ => {
            // Unknown state - return to main menu
            main_menu::handle(state_machine, chat_id, token).await?;
        }
    }

    Ok(())
}
