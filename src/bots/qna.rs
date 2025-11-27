//! # Q&A Bot Handler
//!
//! This module implements a simple question-and-answer bot.
//! Questions and answers are loaded from a JSON file and presented to users
//! via a custom keyboard. When a user selects a question, the bot responds with the answer.

use crate::bots::main_menu;
use crate::state_machine::{StateMachine, UserState};
use crate::telegram::{send_message, KeyboardButton, ReplyKeyboardMarkup, ReplyMarkup};
use serde::{Deserialize, Serialize};
use worker::*;

/// Represents a question-answer pair loaded from the JSON file.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Question {
    /// The question text (displayed as a keyboard button)
    question: String,
    /// The answer text (sent when the question is selected)
    answer: String,
}

/// Starts the Q&A bot session for a user.
/// This function:
/// 1. Sets the user's state to "qna"
/// 2. Loads questions from the JSON file
/// 3. Creates a keyboard with all available questions
/// 4. Adds a "Back" button to return to the main menu
pub async fn start(state_machine: &StateMachine, chat_id: i64, token: &str) -> Result<()> {
    // Transition user to the Q&A state
    state_machine
        .set_state(
            chat_id,
            UserState {
                state: "qna".to_string(),
                data: serde_json::json!({}),
            },
        )
        .await?;

    // Load questions from the embedded JSON file
    let questions_json = include_str!("../../data/questions.json");
    let questions: Vec<Question> = serde_json::from_str(questions_json).unwrap_or_default();

    // Build a keyboard with one button per question
    let mut keyboard: Vec<Vec<KeyboardButton>> = questions
        .iter()
        .map(|q| {
            vec![KeyboardButton {
                text: q.question.clone(),
            }]
        })
        .collect();

    // Add a "Back" button to return to the main menu
    keyboard.push(vec![KeyboardButton {
        text: "Back".to_string(),
    }]);

    let reply_markup = ReplyMarkup::Keyboard(ReplyKeyboardMarkup {
        keyboard,
        resize_keyboard: true,
        one_time_keyboard: false,
    });

    send_message(chat_id, "Ask me anything!", Some(reply_markup), token).await
}

/// Handles incoming messages while in the Q&A state.
/// This function:
/// 1. Checks if the user pressed "Back" (returns to main menu)
/// 2. Searches for a matching question in the JSON data
/// 3. Sends the corresponding answer if found
/// 4. Sends an error message if the question is not recognized
pub async fn handle_message(
    state_machine: &StateMachine,
    chat_id: i64,
    text: String,
    token: &str,
) -> Result<()> {
    // Handle the "Back" button - return to main menu
    if text == "Back" {
        return main_menu::handle(state_machine, chat_id, token).await;
    }

    // Load questions again to find the matching answer
    let questions_json = include_str!("../../data/questions.json");
    let questions: Vec<Question> = serde_json::from_str(questions_json).unwrap_or_default();

    // Search for a question that matches the user's input
    if let Some(q) = questions.iter().find(|q| q.question == text) {
        // Found a match - send the answer
        send_message(chat_id, &q.answer, None, token).await?;
    } else {
        // No match - prompt user to select from the menu
        send_message(
            chat_id,
            "Please select a question from the menu.",
            None,
            token,
        )
        .await?;
    }

    Ok(())
}
