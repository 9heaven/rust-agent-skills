use std::time::Duration;

use color_eyre::eyre::Result;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    layout::{Constraint, Layout},
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph},
};

#[derive(Default)]
struct App {
    counter: i32,
    quit: bool,
}

#[derive(Debug, PartialEq)]
enum Message {
    Increment,
    Decrement,
    Quit,
}

fn to_message(key: KeyEvent) -> Option<Message> {
    // Windows sends Press AND Release. Without this check every key fires twice.
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match key.code {
        KeyCode::Up => Some(Message::Increment),
        KeyCode::Down => Some(Message::Decrement),
        KeyCode::Char('q') | KeyCode::Esc => Some(Message::Quit),
        _ => None,
    }
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.counter = self.counter.saturating_add(1),
            Message::Decrement => self.counter = self.counter.saturating_sub(1),
            Message::Quit => self.quit = true,
        }
    }

    fn view(&self, frame: &mut Frame) {
        let [main, footer] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());
        let body = Paragraph::new(format!("Counter: {}", self.counter))
            .block(Block::bordered().title("demo"));
        frame.render_widget(body, main);
        frame.render_widget(
            Line::from(vec![
                " ↑↓ ".bold(),
                "change ".dim(),
                " q ".bold(),
                "quit".dim(),
            ]),
            footer,
        );
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.quit {
            terminal.draw(|frame| self.view(frame))?;
            if event::poll(Duration::from_millis(250))?
                && let Event::Key(key) = event::read()?
                && let Some(message) = to_message(key)
            {
                self.update(message);
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    color_eyre::install()?; // before terminal init, so reports print after restore
    ratatui::run(|terminal| App::default().run(terminal))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend, crossterm::event::KeyModifiers};

    #[test]
    fn release_events_are_ignored() {
        let key = |kind| KeyEvent::new_with_kind(KeyCode::Up, KeyModifiers::NONE, kind);
        assert_eq!(
            to_message(key(KeyEventKind::Press)),
            Some(Message::Increment)
        );
        assert_eq!(to_message(key(KeyEventKind::Release)), None);
    }

    #[test]
    fn view_shows_the_counter() {
        let mut app = App::default();
        app.update(Message::Increment);
        let mut terminal = Terminal::new(TestBackend::new(30, 5)).unwrap();
        terminal.draw(|frame| app.view(frame)).unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Counter: 1"));
    }
}
