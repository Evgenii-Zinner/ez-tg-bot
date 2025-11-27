//! # Bot Modules
//!
//! This module contains different bot interaction handlers.
//! Each submodule implements a specific feature or interaction pattern.

/// Main menu handler - displays the root menu and handles navigation
pub mod main_menu;

/// Q&A bot - loads questions from JSON and provides answers
pub mod qna;

/// Inline demo - demonstrates inline keyboards with callback queries
pub mod inline_demo;

/// Form handler - demonstrates multi-step forms with state management
pub mod form;
