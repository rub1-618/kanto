use crossterm::event::{
    Event, EventStream,
    KeyCode, KeyEvent,
    KeyEventKind, KeyModifiers,
};
use futures::{FutureExt, StreamExt};
use ratatui::{
    DefaultTerminal, 
    Frame, 
    layout::{Constraint, Layout, Position, Rect, Margin},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Text},
    widgets::{
        Block, Wrap,
        Paragraph, 
        // Scrollbar,
        // ScrollbarOrientation, ScrollbarState
    }
};
use crate::core::*;

mod core;
mod local;
mod cloud;
mod setup;
mod memory;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal).await;
    ratatui::restore();
    result
}

pub struct App {
    // app ctl
    running: bool,
    event_stream: EventStream,

    // inp ctl
    input: String,
    character_index: usize,
    input_mode: InputMode,
    
    // chat ctl
    messages: Vec<String>,

    // scrollbar
    // vertical: ScrollbarState
}

enum InputMode {
    Normal,
    Editing
}

impl App {

    pub fn new() -> Self {
        Self {
            running: false,
            event_stream: EventStream::new(),
            input: String::new(),
            input_mode: InputMode::Normal,
            messages: Vec::new(),
            character_index: 0,
            // vertical: ScrollbarState::new(256)
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events().await?;
        }
        Ok(())
    }

    // cursor ctl
    fn move_cursor_left(&mut self) {
        let cursor_moved_left = self.character_index.saturating_sub(1);
        self.character_index = self.clamp_cursor(cursor_moved_left);
    }

    fn move_cursor_right(&mut self) {
        let cursor_moved_right = self.character_index.saturating_add(1);
        self.character_index = self.clamp_cursor(cursor_moved_right);
    }

    fn enter_char(&mut self, new_char: char) {
        let index = self.byte_index();
        self.input.insert(index, new_char);
        self.move_cursor_right()
    }

    fn delete_char(&mut self) {
        let is_not_cursor_leftmost = self.character_index != 0;
        if is_not_cursor_leftmost {
            
            let current_index = self.character_index;
            let from_left_to_current_index = current_index - 1;

            let before_char_to_delete = self.input.chars().take(from_left_to_current_index);
            let after_char_to_delete = self.input.chars().skip(current_index);
            
            self.input = before_char_to_delete.chain(after_char_to_delete).collect();
            self.move_cursor_left();
        }
    }

    fn byte_index(&self) -> usize {
        self.input
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.character_index)
            .unwrap_or(self.input.len())
    }

    fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.input.chars().count())
    }

    const fn reset_cursor(&mut self) {
        self.character_index = 0;
    }

    async fn submit_message(&mut self) {
        let full_input = format!("> {}", self.input.clone());
        self.messages.push(full_input);
        self.run_llm(self.input.clone()).await;
        self.input.clear();
        self.reset_cursor();
    }

    // hotkeys ctl
    async fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        let event = self.event_stream.next().fuse().await;
        match event {
            Some(Ok(evt)) => match evt {
                Event::Key(key) if key.kind == KeyEventKind::Press => {self.on_key_event(key).await;},
                Event::Mouse(_) => {},
                Event::Resize(_, _) => {}
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    async fn on_key_event(&mut self, key: KeyEvent) {
        match self.input_mode {

            InputMode::Normal => match (key.modifiers, key.code) {
                (_, KeyCode::Char('e') | KeyCode::Char('/')) => 
                    self.input_mode = InputMode::Editing,

                (KeyModifiers::ALT, KeyCode::Char('q') | KeyCode::Char('Q'))
                | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
                
                _ => {}

            }

            InputMode::Editing => match (key.modifiers, key.code) {
                (_, KeyCode::Enter)     => {self.submit_message().await;} // todo: Shift-Enter -- \n
                (_, KeyCode::Char(to_insert)) => {self.enter_char(to_insert);},
                (_, KeyCode::Backspace) => {self.delete_char();},
                (_, KeyCode::Right)     => {self.move_cursor_right();},
                (_, KeyCode::Left)      => {self.move_cursor_left();},
                (_, KeyCode::Esc)       => {self.input_mode = InputMode::Normal;},
                // (_, KeyCode::Up)        => self.vertical.next(),
                // (_, KeyCode::Down)           => self.vertical.prev(),
                _ => {}
            }
        }
    }

    fn render(&mut self, frame: &mut Frame) {

        let layout = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(1),
        ]);
        let [help_area, input_area, messages_area] = frame.area().layout(&layout);
        let (msg, style) = match self.input_mode {
            InputMode::Normal => (
                vec![
                    "Press ".into(),
                    "Ctrl-C or Alt-q".bold(),
                    "to exit, ".into(),
                    "e or /".bold(),
                    " to start editing".into()
                ],
                Style::default().add_modifier(Modifier::RAPID_BLINK)
            ),
            InputMode::Editing => (
                vec![
                    "Press ".into(),
                    "Esc".bold(),
                    " to stop editing, ".into(),
                    "Enter".bold(),
                    " to submit the message".into()
                ],
                Style::default(),
            )
        };

        let text = Text::from(Line::from(msg)).patch_style(style);
        let help_message = Paragraph::new(text);
        frame.render_widget(help_message, help_area);

        let input = Paragraph::new(self.input.as_str())
            .style(match self.input_mode {
                InputMode::Normal => Style::default(),
                InputMode::Editing => Style::default().fg(Color::Rgb(255, 99, 71))
            })
            .block(Block::bordered().title("Input"));
        frame.render_widget(input, input_area);
        match self.input_mode {
            InputMode::Normal => {}
            #[expect(clippy::cast_possible_truncation)]
            InputMode::Editing => frame.set_cursor_position(Position::new(
                input_area.x + self.character_index as u16 + 1,
                input_area.y + 1,
            )),
        }

        let lines = self.messages
            .iter()
            .map(|m| Line::from(m.as_str()))
            .collect::<Vec<_>>();

            let content = Text::from(lines);

        let messages = Paragraph::new(content)
            .block(Block::bordered()
            .title("Chat"))
            .wrap(Wrap { trim: true });

        frame.render_widget(messages, messages_area);
        // self.render_vertical_scrollbar(frame, messages_area);
    }

    // fn render_vertical_scrollbar(&mut self, frame: &mut Frame, area: Rect) {
    //     let scrollabar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
    //     frame.render_stateful_widget(
    //         scrollabar,
    //         area.inner(Margin {vertical: 1, horizontal: 0,}),
    //         &mut self.vertical
    //     );
    // }

    async fn run_llm(&mut self, input: String) {
        dotenvy::dotenv().ok(); // HF_TOKEN from .env

        if let Err(err) = setup::ensure_directories() {
            let msg = mangle_error(err.to_string());
            self.messages.push(msg);
            return;
        }

        // debug
        // self.messages.push("! [DEBUG] run started".to_string());

        let mut history = match memory::load() {
            Ok(h) => h,
            Err(e) => {
                let text = format!("! [Error] {e}");
                self.messages.push(text);
                return;
            }
        };

        let optimized_prompt = match local::optimize(&input).await {
            Ok(op) => op,
            Err(err) => { self.messages.push(err); input },
        };

        // debug
        // let text = format!("Optimized prompt: {optimized_prompt}");
        // self.messages.push(text);

        let full_optimized_prompt = add_context(&history, &optimized_prompt);
        match cloud::run_council(&full_optimized_prompt).await {
            Ok(resp_raw) => {

                // debug
                // self.messages.push("! [DEBUG] council returned answer".to_string());

                let response = format!("- {resp_raw}");
                self.messages.push(response.clone());
                let compressed_answer = match local::optimize(&resp_raw).await {
                    Ok(ca) => ca,
                    Err(err) => { self.messages.push(err); resp_raw }
                };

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
                    Err(err) => {
                        let msg = mangle_error(err.to_string());
                        self.messages.push(msg);
                    }
                }
            }
            Err(e) => {
                let msg = mangle_error(format!("Council failed: {e}"));
                self.messages.push(msg);
            }
        }
    }

    fn quit(&mut self) {
        self.running = false;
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