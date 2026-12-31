# Kanto - AI-assistant with token optimisation system built on Rust.

This project implements an AI assistant utilizing a local Ollama model to optimize tokens which the go to Hugging Face Council-Chairman system for a proper answer.

The project is built fully for TUI (Terminal User Inteface) with 'ratatui' crate and is not planned to be remade in HTML / CSS / JS in the nearest future.

# Dependcies:
- tokio = { version = "1.52.3", features = ["full"] }
- reqwest = { version = "0.12", features = ["json"] }
- serde   = { version = "1", features = ["derive"] }
- serde_json = "1"

- dotenvy = "0.15"
- futures = "0.3"

- crossterm = { version = "0.29.0", features = ["event-stream"] }
- ratatui = "0.30.2"
- color-eyre = "0.6.5"