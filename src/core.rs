use std::sync::LazyLock;

pub const LOCAL_PROMPT: &str =
 "Rewrite the text as short as possible without losing meaning. Do not answer it. \
 Keep code, numbers, names and URLs unchanged. Output only the rewritten text.";
pub const CLOUD_PROMPT: &str =
 "Answer shortly with no emojis and in the language prompt is written.";

pub const OLLAMA_MODEL: &str    = "qwen2.5:0.5b"; // gemma4:e2b
pub const OLLAMA_URL: &str      = "http://localhost:11434/api/chat";
pub const HF_URL: &str          = "https://router.huggingface.co/v1/chat/completions";
pub const ALLOW_STREAM:  bool   = false;
pub const CONTEXT_TURNS: usize  = 2;

pub const COUNCIL_TIMEOUT_SECS: u64 = 60;

pub const HF_MODELS: &[&str] = &[
    "meta-llama/Llama-3.1-8B-Instruct",
    "Qwen/Qwen3.8-27B",
    "deepseek-ai/DeepSeek-V4.1-Flash-1017"
];
pub const CHAIRMAN_MODEL: &str = "deepseek-ai/DeepSeek-V4-Pro";

pub const COUNCIL_MAX_TOKENS: u32 = 400;
pub const CHAIRMAN_MAX_TOKENS: u32 = 700;

pub const KANTO_MAIN_DIR: &str  = ".local/share/kanto";
pub const KANTO_MEM_DIR: &str   = ".local/share/kanto/mem";
pub const KANTO_HISTORY_FILE: &str   = ".local/share/kanto/mem/history.json"; // debug

pub static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

pub fn env(key: &str) -> anyhow::Result<String> {
    std::env::var(key).map_err(|_| anyhow::anyhow!("{key} is not set"))
}

#[derive(serde::Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub keep_alive: i32
}

#[derive(serde::Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String
}

#[derive(serde::Deserialize)]
pub struct ChatResponse {
    pub message: ResponseMessage
}

#[derive(serde::Deserialize)]
pub struct ResponseMessage {
    pub content: String
}