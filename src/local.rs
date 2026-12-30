use crate::core::*;

pub async fn request_local(text: &str) -> anyhow::Result<String> {
    let request = OllamaRequest {
        model: OLLAMA_MODEL.to_string(),
        messages: vec![
            ChatMessage { role: "system".into(), content: LOCAL_PROMPT.into() },
            ChatMessage { role: "user".into(),   content: text.into() },
        ],
        stream: ALLOW_STREAM,
        keep_alive: -1,
    };

    let parsed: OllamaResponse = CLIENT
        .post(OLLAMA_URL)
        .json(&request)
        .send().await?
        .error_for_status()?
        .json().await?;

    let out = parsed.message.content.trim().to_string();
    anyhow::ensure!(!out.is_empty(), "local model returned an empty output");
    Ok(out)
}

pub async fn optimize(text: &str) -> String {
    if text.chars().count() < 150 { return text.to_string(); } // text is already small
    match request_local(text).await {
        Ok(c) => if c.len() < text.len() { c } else { text.to_string() }
        Err(e) => {
            eprintln!("prompt optimization failed: {e}, using original prompt");
            text.to_string()
        }
    }

}