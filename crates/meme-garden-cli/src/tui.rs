use std::io;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton,
        MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use meme_garden_ui::{draw, App, Key};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::export::RunWriter;

pub fn run(app: &mut App, writer: &mut RunWriter) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    let result = main_loop(app, &mut terminal, writer);

    disable_raw_mode().ok();
    execute!(
        terminal.backend_mut(),
        DisableMouseCapture,
        LeaveAlternateScreen
    )
    .ok();
    terminal.show_cursor().ok();
    result
}

fn main_loop(
    app: &mut App,
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    writer: &mut RunWriter,
) -> Result<()> {
    let mut last = Instant::now();
    while !app.should_quit {
        let now = Instant::now();
        app.advance_with((now - last).as_secs_f32(), |metrics, events| {
            writer.write_step(metrics, events)
        })?;
        last = now;
        let screen = terminal.draw(|frame| draw(frame, app))?.area;

        if event::poll(Duration::from_millis(33))? {
            let input = event::read()?;
            if let Event::Mouse(mouse) = input {
                if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                    app.handle_click(screen, mouse.column, mouse.row);
                }
            } else if let Event::Key(key) = input {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                let key = match key.code {
                    KeyCode::Char(c) => Key::Char(c),
                    KeyCode::Tab => Key::Tab,
                    KeyCode::BackTab => Key::BackTab,
                    KeyCode::Esc => Key::Esc,
                    KeyCode::Up => Key::Up,
                    KeyCode::Down => Key::Down,
                    KeyCode::Left => Key::Left,
                    KeyCode::Right => Key::Right,
                    _ => continue,
                };
                app.handle_key_with(key, |metrics, events| writer.write_step(metrics, events))?;
            }
        }
    }
    Ok(())
}
