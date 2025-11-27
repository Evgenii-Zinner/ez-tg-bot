//! # State Machine
//!
//! This module manages user state across conversations using Cloudflare KV storage.
//! Each user has a state (e.g., "main_menu", "qna", "form_step_1") and associated data
//! that persists between messages, enabling multi-step conversational flows.

use serde::{Deserialize, Serialize};
use worker::*;

/// Represents the state of a user's conversation with the bot.
/// This is stored in Cloudflare KV and retrieved for each incoming message.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserState {
    /// The current state identifier (e.g., "main_menu", "qna", "form_step_1")
    /// This determines which handler processes the user's next message
    pub state: String,

    /// Arbitrary JSON data associated with this state
    /// Used to store context like form inputs, current question index, etc.
    pub data: serde_json::Value,
}

impl Default for UserState {
    /// Creates a new user state with default values.
    /// New users start in the "main_menu" state with empty data.
    fn default() -> Self {
        Self {
            state: "main_menu".to_string(),
            data: serde_json::json!({}),
        }
    }
}

/// State machine that manages user states using Cloudflare KV storage.
/// Each user's state is keyed by their chat_id.
pub struct StateMachine {
    kv: kv::KvStore,
}

impl StateMachine {
    /// Creates a new state machine with the given KV store.
    pub fn new(kv: kv::KvStore) -> Self {
        Self { kv }
    }

    /// Retrieves the current state for a user.
    /// If no state exists (new user), returns the default state.
    ///
    /// # Arguments
    /// * `user_id` - The chat_id of the user (used as the KV key)
    pub async fn get_state(&self, user_id: i64) -> Result<UserState> {
        match self
            .kv
            .get(&user_id.to_string())
            .json::<UserState>()
            .await?
        {
            Some(state) => Ok(state),
            None => Ok(UserState::default()),
        }
    }

    /// Saves a new state for a user to KV storage.
    ///
    /// # Arguments
    /// * `user_id` - The chat_id of the user (used as the KV key)
    /// * `state` - The new state to save
    pub async fn set_state(&self, user_id: i64, state: UserState) -> Result<()> {
        let json_state = serde_json::to_string(&state)?;
        self.kv
            .put(&user_id.to_string(), json_state)?
            .execute()
            .await?;
        Ok(())
    }
}
