use std::time::Duration;

use futures::future::join_all;
use tokio::time::timeout;

use crate::core::*;

pub async fn request_cloud(
    model: &str,
    prompt: &str, 
    max_tokens: u32
) -> anyhow::Result<String> {
    let body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "stream": ALLOW_STREAM,
        "messages": [
            { "role": "system", "content": CLOUD_PROMPT },
            { "role": "user",   "content": prompt },
        ]
    });

    let resp = CLIENT
        .post(HF_URL)
        .bearer_auth(env("HF_TOKEN")?)
        .json(&body)
        .send().await?;

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("HF {model}: {status}: {text}");
    }

    let json: HFResponse = resp.json().await?;
    // let raw = resp.text().await?;
    // eprintln!("RESP: {raw}");
    // let json: serde_json::Value = serde_json::from_str(&raw)?;
    // json["choices"][0]["message"]["content"]
    //     .as_str()
    //     .map(|s| s.trim().to_string())
    //     .filter(|s| !s.is_empty())
    //     .ok_or_else(|| anyhow::anyhow!("HF {model}: empty answer: {json}"))
    

    // debug
    // if let Some(t) = json["usage"]["tokens"].as_u64() {
    //     eprintln!("{model}: {t} tokens");
    // }

    let answer = json.choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .unwrap_or_default();

    anyhow::ensure!(!answer.is_empty(), "HF {model}: empty answer");

    Ok(answer.to_string())
}

pub async fn run_council(prompt: &str) -> anyhow::Result<String> {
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
            Ok(Err(e)) => eprintln!("{model} failed: {e}"),
            Err(_) => eprintln!("{model} timed out"),
        }
    }

    anyhow::ensure!(!answers.is_empty(), "all council members failed");

    if answers.len() == 1 { return Ok(answers.remove(0)); }

    let mut chairman_prompt = format!("Question:\n{prompt}\n\nCandidate answers:\n");
    for (i, a) in answers.iter().enumerate() {
        chairman_prompt.push_str(&format!("\n--- Answer {} ---\n{a}\n", i+1));
    }
    chairman_prompt.push_str("\nSynthesize the best single answer. Fix errors, drop redundancy.");

    request_cloud(CHAIRMAN_MODEL, &chairman_prompt, CHAIRMAN_MAX_TOKENS).await
}