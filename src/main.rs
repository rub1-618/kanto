
use crate::core::*;

mod core;
mod local;
mod cloud;
mod setup;
mod memory;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok(); // HF_TOKEN from .env

    if let Err(e) = setup::ensure_directories() {
        eprintln!("{e}");
        return;
    }

    let mut history = match memory::load() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{}", e);
            return;
        }
    };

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

                history.push(memory::Turn {
                    role: "user".to_string(),
                    content: optimized_prompt
                });

                history.push(memory::Turn {
                    role: "assistant".to_string(),
                    content: compressed_answer
                });

                match memory::save(&history) {
                    Ok(_) => {},
                    Err(e) => eprintln!("{}", e)
                }
            }
            Err(e) => eprintln!("Council failed: {e}")
        }
    }
    
}

fn add_context(history: &[memory::Turn], prompt: &str) -> String {
    let start = history.len().saturating_sub(CONTEXT_TURNS);
    let mut s = String::new();
    for t in &history[start..] {
        s.push_str(&format!("{}: {}\n", t.role, t.content));
    }
    s.push_str(&format!("user: {prompt}"));
    s
}

fn get_input() -> String {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}