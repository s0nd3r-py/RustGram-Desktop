//! Core MTProto networking, session management, local storage, and business logic
//! for `RustGram-Desktop`.
//!
//! This crate runs exclusively on a background Tokio multi-threaded runtime and
//! communicates with the GPUI rendering thread via lock-free / async channels so
//! network I/O and local database queries never block UI frames.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::mpsc;

/// Errors returned by `rustgram-core` subsystems.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Required Telegram API credentials were missing or invalid.
    #[error("missing or invalid Telegram API configuration: {0}")]
    InvalidConfig(String),

    /// The command channel to the core runtime has been closed.
    #[error("core runtime channel closed")]
    ChannelClosed,
}

/// Telegram API and local storage configuration loaded from the environment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreConfig {
    /// Telegram application API ID (`TG_API_ID`).
    pub api_id: i32,
    /// Telegram application API hash (`TG_API_HASH`).
    pub api_hash: String,
    /// Path to the local session/cache database file.
    pub session_path: String,
}

impl CoreConfig {
    /// Loads [`CoreConfig`] from `TG_API_ID` and `TG_API_HASH` environment variables.
    ///
    /// Falls back to `"rustgram.session"` if `TG_SESSION_PATH` is not set.
    pub fn from_env() -> Result<Self, CoreError> {
        let api_id_raw = std::env::var("TG_API_ID")
            .map_err(|_| CoreError::InvalidConfig("TG_API_ID is not set".to_owned()))?;
        let api_id = api_id_raw
            .parse::<i32>()
            .map_err(|_| CoreError::InvalidConfig("TG_API_ID must be a valid i32".to_owned()))?;
        let api_hash = std::env::var("TG_API_HASH")
            .map_err(|_| CoreError::InvalidConfig("TG_API_HASH is not set".to_owned()))?;

        if api_hash.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "TG_API_HASH must not be empty".to_owned(),
            ));
        }

        let session_path =
            std::env::var("TG_SESSION_PATH").unwrap_or_else(|_| "rustgram.session".to_owned());

        Ok(Self {
            api_id,
            api_hash,
            session_path,
        })
    }
}

/// Commands dispatched from the GPUI thread to the background Tokio core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    /// Initiate or verify the MTProto connection.
    Connect,
    /// Gracefully disconnect and flush session state.
    Shutdown,
}

/// Events emitted by the background Tokio core for UI consumption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    /// Core runtime has initialized and is ready to process commands.
    Ready,
    /// Connection state changed.
    ConnectionStateChanged { connected: bool },
}

/// Placeholder client handle linking `grammers_client` with the UI event bridge.
#[derive(Debug, Clone)]
pub struct CoreHandle {
    command_tx: mpsc::Sender<CoreCommand>,
}

impl CoreHandle {
    /// Sends a command to the background core worker without blocking the caller.
    pub fn send(&self, cmd: CoreCommand) -> Result<(), CoreError> {
        self.command_tx
            .try_send(cmd)
            .map_err(|_| CoreError::ChannelClosed)
    }
}

/// Spawns the core actor loop on the active Tokio runtime and returns a [`CoreHandle`]
/// paired with an event receiver for the UI layer.
pub fn spawn_core_actor(
    config: Option<CoreConfig>,
) -> (CoreHandle, mpsc::UnboundedReceiver<CoreEvent>) {
    let (command_tx, mut command_rx) = mpsc::channel::<CoreCommand>(128);
    let (event_tx, event_rx) = mpsc::unbounded_channel::<CoreEvent>();

    // Ensure `grammers_client` crate linkage is verified at compile time.
    let _client_type_check: Option<std::marker::PhantomData<grammers_client::Client>> = None;

    tokio::spawn(async move {
        tracing::info!(
            configured = config.is_some(),
            "rustgram-core actor initialized"
        );
        let _ = event_tx.send(CoreEvent::Ready);

        while let Some(cmd) = command_rx.recv().await {
            match cmd {
                CoreCommand::Connect => {
                    tracing::debug!("Connect command received (MTProto transport stub)");
                    let _ = event_tx.send(CoreEvent::ConnectionStateChanged { connected: false });
                }
                CoreCommand::Shutdown => {
                    tracing::info!("Shutting down rustgram-core actor");
                    break;
                }
            }
        }
    });

    (CoreHandle { command_tx }, event_rx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn core_actor_emits_ready_and_shuts_down() {
        let (handle, mut events) = spawn_core_actor(None);
        let first = events.recv().await;
        assert_eq!(first, Some(CoreEvent::Ready));

        handle.send(CoreCommand::Shutdown).unwrap();
    }
}
