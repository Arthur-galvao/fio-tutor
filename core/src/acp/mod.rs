//! Client for the Agent Client Protocol v1, used to drive `agy acp`.
//!
//! Start with [`AcpConfig`] and [`AcpClient::launch`], then [`AcpClient::initialize`].
//! Sign-in is only ever done through ACP [`AcpClient::authenticate`]; this crate
//! never reads or stores Google credentials.

mod client;
pub mod error;
pub mod types;

pub use client::{AcpClient, AcpConfig, Interrupt, MAX_AGENT_LINE_BYTES, PromptStream};
pub use error::AcpError;
pub use types::{
    AgentCapabilities, AgentInfo, AuthMethod, CONFIG_MODE, CONFIG_MODEL, CONFIG_THOUGHT_LEVEL,
    ConfigOptionValues, ConfigValue, InitializeResult, PROTOCOL_VERSION, PromptCapabilities,
    PromptEvent, PromptOutcome, SelectGroup, SelectOption, SessionCapabilities,
    SessionConfigOption, SessionSetup, SessionUpdate, StopReason,
};
