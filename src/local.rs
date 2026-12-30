use crate::core::*;

pub async fn request_local(text: &str) -> Result<String, String> {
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
        .send().await.map_err(|err| mangle_error(err.to_string()))?
        .error_for_status().map_err(|err| mangle_error(err.to_string()))?
        .json().await.map_err(|err| mangle_error(err.to_string()))?;

    let out = parsed.message.content.trim().to_string();
    
    if out.is_empty() {
        let msg = "Local model returned an empty output".to_string();
        let err = mangle_error(msg);
        return Err(err);
    }

    Ok(out)
}

pub async fn optimize(text: &str) -> Result<String, String> {
    if text.chars().count() < 150 { return Ok(text.to_string()); } // text is already small
    match request_local(text).await {
        Ok(c) => if c.len() < text.len() { Ok(c) } else { Ok(text.to_string()) }
        Err(e) => Err(e),
    }

}