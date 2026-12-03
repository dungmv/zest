//! Small UI helpers shared by the protocol-specific composer tabs:
//! the common message-toolbar shell and the JSON formatter action.

pub(crate) mod editor;
pub mod format_json;
pub(crate) mod inline_rename;
pub mod secret;
pub mod toolbar;
pub use format_json::*;
pub use secret::*;
pub use toolbar::*;
pub(crate) mod request_label;
