//! WebSocket client engine built on `tokio-tungstenite`.
//!
//! A connection is a long-lived background task pair (reader + writer) that
//! streams [`WsEvent`]s to the app service through a bounded channel.
//! See `docs/specs/004-protocols-graphql-websocket-grpc/plan.md`.

mod client;
mod types;

pub use client::WebSocketClient;
pub use types::{WebSocketStatus, WsEvent, WsOutgoing};
