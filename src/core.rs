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

pub const COUNCIL_TIMEOUT_SECS: u64 = 120;

pub const HF_MODELS: &[&str] = &[
    "google/gemma-3-4b-it"
];
pub const CHAIRMAN_MODEL: &str = "google/gemma-3-4b-it";

pub const COUNCIL_MAX_TOKENS: u32 = 150;
pub const CHAIRMAN_MAX_TOKENS: u32 = 200;

pub const KANTO_MAIN_DIR: &str  = ".local/share/kanto";
pub const KANTO_MEM_DIR: &str   = ".local/share/kanto/mem";
pub const KANTO_HISTORY_FILE: &str   = ".local/share/kanto/mem/history.json"; // debug

pub static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

pub fn env(key: &str) -> Result<String, String> {
    std::env::var(key).map_err(|_| format!("{key} is not set"))
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String
}

// ! ollama

#[derive(serde::Serialize)]
pub struct OllamaRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub keep_alive: i32
}

#[derive(serde::Deserialize)]
pub struct OllamaResponse {
    pub message: ChatMessage
}

// ! cloud hf

#[derive(Debug, serde::Serialize)]
pub struct HFRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub max_tokens: u32,
}


#[derive(Debug, serde::Deserialize)]
pub struct HFResponse {
    pub choices: Vec<HFChoice>  
}

#[derive(Debug, serde::Deserialize)]
pub struct HFChoice {
    pub message: HFMessage,
    pub finish_reason: Option<String>
}

#[derive(Debug, serde::Deserialize)]
pub struct HFMessage {
    pub role: String,
    pub content: Option<String>,
    pub reasoning: Option<String>
}

pub fn mangle_error(err: String) -> String {
    if err.starts_with("! [Error] ") {
        err
    } else {
        format!("! [Error] {err}")
    }
}