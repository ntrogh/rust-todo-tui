use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};

use crate::app::{App, InputMode};

pub fn render(f: &mut Frame, app: &App) {
    if app.input_mode == InputMode::Splash {
        render_splash(f, app);
        return;
    }
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(f.area());

    // Title
    let title = Paragraph::new("📋 Todo List")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Task list
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let checkbox = if task.completed { "[✓]" } else { "[ ]" };
            let style = if task.completed {
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::CROSSED_OUT)
            } else {
                Style::default().fg(Color::White)
            };

            let highlight = if i == app.selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                style
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{} ", checkbox), highlight),
                Span::styled(&task.title, highlight.patch(style)),
            ]))
        })
        .collect();

    let tasks_block = Block::default()
        .title(format!(" Tasks ({}) ", app.tasks.len()))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let list = List::new(items).block(tasks_block);
    f.render_widget(list, chunks[1]);

    // Help bar
    let help_text = match app.input_mode {
        InputMode::Normal | InputMode::Splash => {
            "a: Add | ↑/k ↓/j: Navigate | Enter/Space: Toggle | d: Delete | u: Undo | q: Quit"
        }
        InputMode::Adding => "Enter: Save | Esc: Cancel",
    };
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, chunks[2]);

    // Input popup when adding
    if app.input_mode == InputMode::Adding {
        let popup_area = centered_rect(60, 20, f.area());
        f.render_widget(Clear, popup_area);
        
        let input = Paragraph::new(app.input.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(
                Block::default()
                    .title(" New Task ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow)),
            );
        f.render_widget(input, popup_area);

        // Show cursor
        f.set_cursor_position((
            popup_area.x + app.input.len() as u16 + 1,
            popup_area.y + 1,
        ));
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn centered_rect_fixed(width: u16, height: u16, r: Rect) -> Rect {
    let x = r.x + r.width.saturating_sub(width) / 2;
    let y = r.y + r.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width: width.min(r.width),
        height: height.min(r.height),
    }
}

fn render_splash(f: &mut Frame, app: &App) {
    const LOGO: &[&str] = &[
        r" _____   ___   ____    ___ ",
        r"|_   _| / _ \ |  _ \  / _ \",
        r"  | |  | | | || | | || | | |",
        r"  | |  | |_| || |_| || |_| |",
        r"  |_|   \___/ |____/  \___/ ",
    ];
    const LOGO_COLORS: &[Color] = &[
        Color::Cyan,
        Color::LightCyan,
        Color::Green,
        Color::LightGreen,
        Color::Cyan,
    ];

    // One new line revealed every 2 ticks (~100 ms each).
    let lines_shown = ((app.splash_frame / 2) as usize).min(LOGO.len());
    let all_shown = lines_shown >= LOGO.len();

    let mut text: Vec<Line> = vec![Line::from("")];

    for (i, &line) in LOGO.iter().enumerate() {
        if i < lines_shown {
            text.push(Line::from(Span::styled(
                line,
                Style::default()
                    .fg(LOGO_COLORS[i])
                    .add_modifier(Modifier::BOLD),
            )));
        } else {
            // Reserve space so the box doesn't resize during animation.
            text.push(Line::from(""));
        }
    }

    text.push(Line::from(""));

    if all_shown {
        text.push(Line::from(Span::styled(
            "Terminal Todo Manager",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::ITALIC),
        )));
        text.push(Line::from(""));

        // Blink "press any key" every 8 ticks (~400 ms period).
        if (app.splash_frame / 8) % 2 == 0 {
            text.push(Line::from(Span::styled(
                "── Press any key to start ──",
                Style::default().fg(Color::Yellow),
            )));
        } else {
            text.push(Line::from(""));
        }
    } else {
        // Placeholder lines so the box height stays constant.
        text.push(Line::from(""));
        text.push(Line::from(""));
        text.push(Line::from(""));
    }

    text.push(Line::from(""));

    // Box: 2 border chars + 2 side padding + logo width (29) = 33 wide; height = text + 2 borders.
    let box_width: u16 = 38;
    let box_height: u16 = text.len() as u16 + 2;

    let splash_area = centered_rect_fixed(box_width, box_height, f.area());
    f.render_widget(Clear, splash_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(Span::styled(
            " 📋 Todo ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));

    let para = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    f.render_widget(para, splash_area);
}
