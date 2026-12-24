//! ACP v1 payloads, kept to the fields the tutor uses.
//!
//! Field names follow <https://agentclientprotocol.com/protocol/v1/schema>
//! exactly; unknown fields from the agent are ignored.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::AcpError;

/// The only ACP major version this client speaks.
pub const PROTOCOL_VERSION: u32 = 1;

/// Antigravity's session option ids (see the ACP extension docs).
pub const CONFIG_MODEL: &str = "model";
pub const CONFIG_THOUGHT_LEVEL: &str = "thought_level";
pub const CONFIG_MODE: &str = "mode";

/// The `initialize` result.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub protocol_version: u32,
    #[serde(default)]
    pub agent_capabilities: AgentCapabilities,
    #[serde(default)]
    pub agent_info: Option<AgentInfo>,
    #[serde(default)]
    pub auth_methods: Vec<AuthMethod>,
}

impl InitializeResult {
    /// Find an advertised auth method by id, e.g. `oauth-personal`.
    pub fn auth_method(&self, id: &str) -> Option<&AuthMethod> {
        self.auth_methods.iter().find(|method| method.id == id)
    }

    /// Whether the agent advertised `session/resume`.
    pub fn supports_resume(&self) -> bool {
        self.agent_capabilities
            .session_capabilities
            .resume
            .is_some()
    }
}

/// Capabilities the agent reports.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCapabilities {
    #[serde(default)]
    pub load_session: bool,
    #[serde(default)]
    pub prompt_capabilities: PromptCapabilities,
    #[serde(default)]
    pub session_capabilities: SessionCapabilities,
}

/// Content kinds the agent accepts in a prompt.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptCapabilities {
    #[serde(default)]
    pub image: bool,
    #[serde(default)]
    pub audio: bool,
    #[serde(default)]
    pub embedded_context: bool,
}

/// Optional session methods; presence (`Some`) means supported.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCapabilities {
    #[serde(default)]
    pub resume: Option<Value>,
    #[serde(default)]
    pub close: Option<Value>,
    #[serde(default)]
    pub options: Option<Value>,
}

/// Name and version of the agent.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInfo {
    pub name: String,
    #[serde(default)]
    pub title: Option<String>,
    pub version: String,
}

/// One sign-in method advertised by the agent.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthMethod {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// `"agent"` (default) or `"terminal"`.
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
}

/// The `session/new`, `session/load` or `session/resume` result.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSetup {
    pub session_id: String,
    #[serde(default)]
    pub config_options: Vec<SessionConfigOption>,
}

impl SessionSetup {
    pub fn config_option(&self, id: &str) -> Option<&SessionConfigOption> {
        self.config_options.iter().find(|option| option.id == id)
    }

    /// Current model id, if the agent exposes a `model` option.
    pub fn current_model(&self) -> Option<&str> {
        self.config_option(CONFIG_MODEL)
            .and_then(|option| option.current_value.as_str())
    }

    /// Current thinking level, if exposed.
    pub fn current_thought_level(&self) -> Option<&str> {
        self.config_option(CONFIG_THOUGHT_LEVEL)
            .and_then(|option| option.current_value.as_str())
    }
}

/// One selectable session option (model, thought level, mode, ...).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionConfigOption {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub current_value: Value,
    #[serde(default)]
    pub options: ConfigOptionValues,
}

impl SessionConfigOption {
    /// Every selectable value, flattening groups.
    pub fn values(&self) -> Vec<&SelectOption> {
        match &self.options {
            ConfigOptionValues::Flat(options) => options.iter().collect(),
            ConfigOptionValues::Grouped(groups) => groups
                .iter()
                .flat_map(|group| group.options.iter())
                .collect(),
            ConfigOptionValues::Unknown(_) => Vec::new(),
        }
    }
}

/// The `options` field: either a flat list or groups.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum ConfigOptionValues {
    Flat(Vec<SelectOption>),
    Grouped(Vec<SelectGroup>),
    /// A shape from a newer agent version; kept but not interpreted.
    Unknown(Value),
}

impl Default for ConfigOptionValues {
    fn default() -> Self {
        ConfigOptionValues::Flat(Vec::new())
    }
}

/// One selectable value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectOption {
    pub value: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// A named group of selectable values.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectGroup {
    pub group: String,
    pub name: String,
    #[serde(default)]
    pub options: Vec<SelectOption>,
}

/// A value to set on a config option.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Text(String),
    Boolean(bool),
}

impl From<&str> for ConfigValue {
    fn from(value: &str) -> Self {
        ConfigValue::Text(value.to_string())
    }
}

impl From<String> for ConfigValue {
    fn from(value: String) -> Self {
        ConfigValue::Text(value)
    }
}

impl From<bool> for ConfigValue {
    fn from(value: bool) -> Self {
        ConfigValue::Boolean(value)
    }
}

/// One `session/update` notification's payload.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionUpdate {
    /// The `sessionUpdate` discriminator, e.g. `agent_message_chunk`.
    pub kind: String,
    /// The full update object, for fields this crate does not model.
    pub payload: Value,
}

impl SessionUpdate {
    /// The streamed text of an `agent_message_chunk`, if this is one.
    pub fn text(&self) -> Option<&str> {
        match self.kind.as_str() {
            "agent_message_chunk" => content_text(&self.payload),
            _ => None,
        }
    }

    /// The streamed text of an `agent_thought_chunk`, if this is one.
    pub fn thought(&self) -> Option<&str> {
        match self.kind.as_str() {
            "agent_thought_chunk" => content_text(&self.payload),
            _ => None,
        }
    }

    /// Tool call id for `tool_call` / `tool_call_update` updates.
    pub fn tool_call_id(&self) -> Option<&str> {
        self.payload.get("toolCallId").and_then(Value::as_str)
    }

    /// Status for `tool_call` / `tool_call_update` updates.
    pub fn tool_status(&self) -> Option<&str> {
        self.payload.get("status").and_then(Value::as_str)
    }

    /// Title for `tool_call` / `tool_call_update` updates.
    pub fn tool_title(&self) -> Option<&str> {
        self.payload.get("title").and_then(Value::as_str)
    }

    /// The complete option list from a `config_option_update`.
    pub fn config_options(&self) -> Option<Vec<SessionConfigOption>> {
        if self.kind != "config_option_update" {
            return None;
        }
        serde_json::from_value(self.payload.get("configOptions")?.clone()).ok()
    }
}

fn content_text(payload: &Value) -> Option<&str> {
    let content = payload.get("content")?;
    if content.get("type").and_then(Value::as_str) == Some("text") {
        content.get("text").and_then(Value::as_str)
    } else {
        None
    }
}

/// Why a prompt turn stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    MaxTurnRequests,
    Refusal,
    Cancelled,
    /// A stop reason from a newer protocol version.
    Unknown(String),
}

impl From<&str> for StopReason {
    fn from(value: &str) -> Self {
        match value {
            "end_turn" => StopReason::EndTurn,
            "max_tokens" => StopReason::MaxTokens,
            "max_turn_requests" => StopReason::MaxTurnRequests,
            "refusal" => StopReason::Refusal,
            "cancelled" => StopReason::Cancelled,
            other => StopReason::Unknown(other.to_string()),
        }
    }
}

/// The final result of a prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptOutcome {
    pub stop_reason: StopReason,
}

impl PromptOutcome {
    pub fn is_cancelled(&self) -> bool {
        self.stop_reason == StopReason::Cancelled
    }
}

/// An event of one prompt turn.
#[derive(Debug, Clone, PartialEq)]
pub enum PromptEvent {
    /// A piece of the agent's answer.
    Text(String),
    /// A piece of the agent's reasoning.
    Thought(String),
    /// Tool call progress (the tutor denies permissions, but calls are reported).
    ToolCall {
        tool_call_id: String,
        status: Option<String>,
        title: Option<String>,
    },
    /// The agent changed its session options.
    ConfigOptions(Vec<SessionConfigOption>),
    /// A non-fatal protocol problem, e.g. a malformed line that was skipped.
    Warning(String),
    /// The turn is over.
    Done(PromptOutcome),
}

/// `session/prompt` params.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PromptRequest<'a> {
    pub session_id: &'a str,
    pub prompt: Vec<TextContent<'a>>,
}

/// A text content block.
#[derive(Debug, Serialize)]
pub(crate) struct TextContent<'a> {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub text: &'a str,
}

impl<'a> From<&'a str> for TextContent<'a> {
    fn from(text: &'a str) -> Self {
        TextContent { kind: "text", text }
    }
}

/// Parse a `session/update` notification into (session id, update).
pub(crate) fn parse_session_update(params: &Value) -> Result<(String, SessionUpdate), AcpError> {
    let session_id = params
        .get("sessionId")
        .and_then(Value::as_str)
        .ok_or_else(|| AcpError::Protocol("session/update without sessionId".into()))?
        .to_string();
    let payload = params
        .get("update")
        .cloned()
        .ok_or_else(|| AcpError::Protocol("session/update without update".into()))?;
    let kind = payload
        .get("sessionUpdate")
        .and_then(Value::as_str)
        .ok_or_else(|| AcpError::Protocol("session/update without sessionUpdate".into()))?
        .to_string();
    Ok((session_id, SessionUpdate { kind, payload }))
}

/// Parse a `session/prompt` result into an outcome.
pub(crate) fn parse_prompt_outcome(result: &Value) -> Result<PromptOutcome, AcpError> {
    let reason = result
        .get("stopReason")
        .and_then(Value::as_str)
        .ok_or_else(|| AcpError::Protocol("session/prompt result without stopReason".into()))?;
    Ok(PromptOutcome {
        stop_reason: StopReason::from(reason),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_antigravity_session_options() {
        let setup: SessionSetup = serde_json::from_value(json!({
            "sessionId": "sess_1",
            "configOptions": [
                {"id": "model", "name": "Model", "type": "select", "currentValue": "gemini-4-neon",
                 "category": "model",
                 "options": [{"value": "gemini-4-neon", "name": "Neon"}, {"value": "gemini-4-carbon", "name": "Carbon"}]},
                {"id": "thought_level", "name": "Thinking level", "type": "select", "currentValue": "Medium",
                 "options": [{"group": "levels", "name": "Levels", "options": [{"value": "High", "name": "High"}]}]},
                {"id": "mode", "name": "Mode", "type": "select", "currentValue": "default",
                 "options": [{"value": "default", "name": "Default"}]}
            ]
        }))
        .unwrap();
        assert_eq!(setup.session_id, "sess_1");
        assert_eq!(setup.current_model(), Some("gemini-4-neon"));
        assert_eq!(setup.current_thought_level(), Some("Medium"));
        let model = setup.config_option("model").unwrap();
        assert_eq!(model.values().len(), 2);
        let thought = setup.config_option("thought_level").unwrap();
        assert_eq!(thought.values()[0].value, "High");
    }

    #[test]
    fn parses_initialize_with_antigravity_auth_methods() {
        let init: InitializeResult = serde_json::from_value(json!({
            "protocolVersion": 1,
            "agentCapabilities": {
                "promptCapabilities": {"image": true, "audio": true, "embeddedContext": true},
                "sessionCapabilities": {"resume": {}, "close": {}}
            },
            "agentInfo": {"name": "antigravity", "title": "Antigravity", "version": "1.6.3"},
            "authMethods": [
                {"id": "oauth-personal", "name": "Continue with Google"},
                {"id": "gemini-api-key", "name": "Gemini API key"},
                {"id": "agent-platform", "name": "Gemini Enterprise Agent Platform"}
            ]
        }))
        .unwrap();
        assert_eq!(init.protocol_version, 1);
        assert!(init.supports_resume());
        assert!(init.agent_capabilities.prompt_capabilities.image);
        assert_eq!(
            init.auth_method("oauth-personal").unwrap().name,
            "Continue with Google"
        );
        assert!(init.auth_method("terminal-login").is_none());
    }

    #[test]
    fn update_helpers_read_documented_fields() {
        let (session, update) = parse_session_update(&json!({
            "sessionId": "s",
            "update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "Hi"}}
        }))
        .unwrap();
        assert_eq!(session, "s");
        assert_eq!(update.text(), Some("Hi"));
        assert_eq!(update.thought(), None);

        let (_, tool) = parse_session_update(&json!({
            "sessionId": "s",
            "update": {"sessionUpdate": "tool_call", "toolCallId": "c1", "title": "Read file", "status": "pending"}
        }))
        .unwrap();
        assert_eq!(tool.tool_call_id(), Some("c1"));
        assert_eq!(tool.tool_status(), Some("pending"));
        assert_eq!(tool.tool_title(), Some("Read file"));
    }

    #[test]
    fn malformed_update_is_a_protocol_error() {
        assert!(parse_session_update(&json!({"update": {}})).is_err());
        assert!(parse_session_update(&json!({"sessionId": "s", "update": {}})).is_err());
    }

    #[test]
    fn stop_reasons_are_typed() {
        assert_eq!(StopReason::from("end_turn"), StopReason::EndTurn);
        assert_eq!(StopReason::from("cancelled"), StopReason::Cancelled);
        assert_eq!(
            StopReason::from("something_new"),
            StopReason::Unknown("something_new".into())
        );
        let outcome = parse_prompt_outcome(&json!({"stopReason": "cancelled"})).unwrap();
        assert!(outcome.is_cancelled());
        assert!(parse_prompt_outcome(&json!({})).is_err());
    }

    #[test]
    fn config_values_serialize_by_type() {
        assert_eq!(ConfigValue::from("x"), ConfigValue::Text("x".into()));
        assert_eq!(ConfigValue::from(true), ConfigValue::Boolean(true));
    }
}
