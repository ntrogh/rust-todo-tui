mod app;
mod task;
mod ui;

use std::{io, time::Duration};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::{App, InputMode};

fn main() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {err:?}");
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, app))?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match app.input_mode {
                        InputMode::Splash => {
                            app.input_mode = InputMode::Normal;
                        }
                        InputMode::Normal => match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => {
                                app.save_tasks();
                                return Ok(());
                            }
                            KeyCode::Char('a') => {
                                app.input_mode = InputMode::Adding;
                                app.input.clear();
                            }
                            KeyCode::Char('j') | KeyCode::Down => {
                                app.next();
                            }
                            KeyCode::Char('k') | KeyCode::Up => {
                                app.previous();
                            }
                            KeyCode::Enter | KeyCode::Char(' ') => {
                                app.toggle_selected();
                            }
                            KeyCode::Char('d') | KeyCode::Delete => {
                                app.delete_selected();
                            }
                            KeyCode::Char('u') => {
                                app.undo();
                            }
                            _ => {}
                        },
                        InputMode::Adding => match key.code {
                            KeyCode::Enter => {
                                app.add_task();
                                app.input_mode = InputMode::Normal;
                            }
                            KeyCode::Esc => {
                                app.input.clear();
                                app.input_mode = InputMode::Normal;
                            }
                            KeyCode::Char(c) => {
                                app.input.push(c);
                            }
                            KeyCode::Backspace => {
                                app.input.pop();
                            }
                            _ => {}
                        },
                    }
                }
            }
        } else {
            app.tick();
        }
    }
}
