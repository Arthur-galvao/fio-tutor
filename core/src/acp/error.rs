//! Typed ACP errors.

use thiserror::Error;

/// Everything that can go wrong while talking to `agy acp`.
#[derive(Debug, Error)]
pub enum AcpError {
    /// The `agy` executable was not found.
    #[error("the Antigravity CLI (`agy`) is not installed")]
    NotInstalled,

    /// The agent requires a sign-in before the request can be served
    /// (ACP error code -32000, "Authentication required").
    #[error("authentication required: sign in through ACP `authenticate`")]
    AuthRequired,

    /// The account has no quota left.
    ///
    /// ACP documents no quota error code, so the ACP layer never invents one:
    /// agent errors surface as [`AcpError::Agent`]. An app that has a
    /// documented signal may construct this variant itself.
    #[error("quota exceeded: {message}")]
    QuotaExceeded { message: String },

    /// Any other JSON-RPC error from the agent.
    #[error("agent error {code}: {message}")]
    Agent { code: i64, message: String },

    /// No reply arrived in time.
    #[error("timed out waiting for {what}")]
    Timeout { what: &'static str },

    /// The agent process exited or closed its output mid-request.
    #[error("agent process ended unexpectedly: {0}")]
    Crashed(String),

    /// A prompt turn is already active on this client.
    #[error("agent is busy: {0}")]
    Busy(String),

    /// The agent sent a stdout line longer than the client accepts.
    #[error("agent sent a line longer than the {limit}-byte limit")]
    LineTooLong { limit: usize },

    /// The event consumer fell behind and the bounded queue overflowed.
    #[error("agent event queue overflowed (capacity {capacity})")]
    Overflow { capacity: usize },

    /// The agent spoke something that is not valid ACP.
    #[error("protocol error: {0}")]
    Protocol(String),

    /// Spawning or writing to the child failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// A message could not be encoded or decoded.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

impl AcpError {
    /// Map a JSON-RPC error object to a typed error.
    ///
    /// Only documented ACP codes get a specific variant; everything else is
    /// [`AcpError::Agent`] with the original code and message.
    pub fn from_rpc(code: i64, message: impl Into<String>) -> Self {
        let message = message.into();
        match code {
            // ACP: -32000 Authentication required.
            -32000 => AcpError::AuthRequired,
            _ => AcpError::Agent { code, message },
        }
    }
}
