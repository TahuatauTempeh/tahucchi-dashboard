// chat service module exports

// split chat types, prompt builder, and http client submodules
pub mod chat_client;
pub mod chat_types;
pub mod prompt_builder;

// re-export chat symbols cleanly at crate::services::chat::*
pub use chat_client::sendChatRequest;
pub use chat_types::{ChatMessage, ChatReplyResult, ChatRequestConfig};
