//! Application layer: document model, application state, and UI.

pub(crate) mod config;
pub(crate) mod document;
pub(crate) mod lua_config;
pub(crate) mod effects;
pub(crate) mod new_year;
pub(crate) mod snow;
pub(crate) mod state;
pub(crate) mod ui;

pub(crate) use document::Document;
pub(crate) use state::PixeshApp;
