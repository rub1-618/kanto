
use crate::core::*;

mod core;
mod local;
mod cloud;
mod setup;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok(); // HF_TOKEN from .env
    let mut history: Vec<(String, String)> = Vec::new();
    // (optimized prompt, compressed answer)

    if let Err(e) = setup::ensure_directories() {
        eprintln!("{e}");
        return;
    }

    loop {
        println!("Enter prompt (empty to exit): ");
        let input = get_input();
        if input.is_empty() { break; }

        let optimized_prompt = local::optimize(&input).await;
        println!("Optimized prompt: {optimized_prompt}");

        let full_optimized_prompt = add_context(&history, &optimized_prompt);
        match cloud::run_council(&full_optimized_prompt).await {
            Ok(answer) => {
                println!("Answer: {answer}");
                let compressed_answer = local::optimize(&answer).await;
                history.push((optimized_prompt, compressed_answer));
            }
            Err(e) => eprintln!("Council failed: {e}")
        }
    }
    
}

fn add_context(history: &[(String, String)], prompt: &str) -> String {
    let start = history.len().saturating_sub(CONTEXT_TURNS);
    let mut s = String::new();
    for (q, a) in &history[start..] {
        s.push_str(&format!("User {q}\nAssistant: {a}\n"));
    }
    s.push_str(&format!("User: {prompt}"));
    s
}

fn get_input() -> String {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}