use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub archived: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SamplingSettings {
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
    pub repeat_penalty: f32,
    pub context_tokens: u32,
    pub reserved_output_tokens: u32,
    pub max_output_tokens: u32,
    pub thinking: ThinkingMode,
}

impl Default for SamplingSettings {
    fn default() -> Self {
        Self {
            temperature: 0.4,
            top_p: 0.9,
            top_k: 40,
            repeat_penalty: 1.05,
            context_tokens: 8192,
            reserved_output_tokens: 1200,
            max_output_tokens: 1200,
            thinking: ThinkingMode::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThinkingMode {
    Off,
    Balanced,
    Deep,
}

impl Default for ThinkingMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationRequest {
    pub model_ref: String,
    pub runner_ref: String,
    pub messages: Vec<ChatMessage>,
    pub system_instructions: String,
    pub project_instructions: String,
    pub skill_ref: Option<String>,
    pub settings: SamplingSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub id: String,
    pub display_name: String,
    pub local_path: Option<String>,
    pub source_url: Option<String>,
    pub source_repository: Option<String>,
    pub format: String,
    pub quantization: Option<String>,
    pub parameter_count: Option<String>,
    pub context_window: Option<u32>,
    pub license: Option<String>,
    pub license_accepted: bool,
    pub checksum: Option<String>,
    pub file_size: Option<u64>,
    pub required_memory_estimate: Option<String>,
    pub compatible_runners: Vec<String>,
    pub tags: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunnerState {
    Stopped,
    Starting,
    Running,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerHealth {
    pub runner: String,
    pub state: RunnerState,
    pub endpoint: String,
    pub last_error: Option<String>,
}
