use std::time::Duration;

use futures::future::join_all;
use tokio::time::timeout;

use crate::core::*;

pub async fn request_cloud(
    model: &str,
    prompt: &str, 
    max_tokens: u32
) -> Result<String, String> {
    let body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "stream": ALLOW_STREAM,
        "messages": [
            { "role": "system", "content": CLOUD_PROMPT },
            { "role": "user",   "content": prompt },
        ]
    });

    let reqw = CLIENT
        .post(HF_URL)
        .bearer_auth(env("HF_TOKEN")?)
        .json(&body)
        .send().await.map_err(|e| e.to_string())?;

    // debug
    // eprintln!("{:?}", reqw);

    let status = reqw.status();
    if !status.is_success() {
        let text = reqw.text().await.unwrap_or_default();
        let msg = format!("HF {model}: {status}: {text}");
        return Err(msg);
    }

    let json: HFResponse = reqw.json().await.map_err(|e| format!("Unable to get json response: {e}"))?;

    // debug
    // if let Some(t) = json["usage"]["tokens"].as_u64() {
    //     eprintln!("{model}: {t} tokens");
    // }

    let resp = json.choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .unwrap_or_default();

    // debug
    // eprintln!("{:?}", resp);

    if resp.is_empty()  {
        let msg = format!("HF {model}: empty response");
        return Err(msg);
    }

    let response = if resp.starts_with(": ") {
        match resp.strip_prefix(": ") {
            Some(r) => r,
            None => &resp
        }
    } else if resp.starts_with(":") {
        match resp.strip_prefix(":") {
            Some(r) => r,
            None => &resp
        }
    } else if resp.starts_with(" :") {
        match resp.strip_prefix(" :") {
            Some(r) => r,
            None => &resp
        }
    } else { &resp };

    Ok(response.to_string())
}

pub async fn run_council(prompt: &str) -> Result<String, String> {
    let duration = Duration::from_secs(COUNCIL_TIMEOUT_SECS);

    let outputs = join_all(HF_MODELS.iter()
        .map(|m| async move {
            (m, timeout(
                duration, 
                request_cloud(m, prompt, COUNCIL_MAX_TOKENS)).await
            )
        }
    )).await;
    
    let mut answers = vec![];
    for (model, result) in outputs {
        match result {
            Ok(Ok(out)) => answers.push(out),
            Ok(Err(e)) => return Err(mangle_error(format!("{model} failed: {e}"))),
            Err(_) => return Err(mangle_error(format!("{model} timed out"))),
        }
    }

    if answers.is_empty() {
        let msg = "all council members failed".to_string();
        return Err(msg);
    }

    if answers.len() == 1 { return Ok(answers.remove(0)); }

    let mut chairman_prompt = format!("Question:\n{prompt}\n\nCandidate answers:\n");
    for (i, a) in answers.iter().enumerate() {
        chairman_prompt.push_str(&format!("\n--- Answer {} ---\n{a}\n", i+1));
    }
    chairman_prompt.push_str("\nSynthesize the best single response. Fix errors, drop redundancy.");

    request_cloud(CHAIRMAN_MODEL, &chairman_prompt, CHAIRMAN_MAX_TOKENS).await
}