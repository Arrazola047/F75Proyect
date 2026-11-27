use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph, Tabs},
};

use crate::app::state::{App, Tab};

pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  //Header + Tabs
            Constraint::Min(0),     //Main body
            Constraint::Length(3),  //Footer
        ])
        .split(frame.area());

    render_tabs(frame, app, chunks[0]);
    render_body(frame, app, chunks[1]);
    render_footer(frame, chunks[2]);

    if app.show_help {
        render_help_popup(frame);
    }
}

fn render_tabs(frame: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = Tab::ALL
        .iter()
        .enumerate()
        .map(|(i, tab)| Line::from(format!(" [{}] {}", i + 1, tab.title())))
        .collect();

    let mode = if app.mock { "MOCK" } else { "REAL" };
    let header_title = format!(" AULA F75 MAX - [{mode}] ");

    let tabs = Tabs::new(titles)
        .block(Block::bordered().title(header_title))
        .select(app.active_tab.index())
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(tabs, area);
}

fn render_body(frame: &mut Frame, app: &App, area: Rect) {
    let  content = match app.active_tab {
        Tab::Status => "Connection & battery status (1.4)",
        Tab::Rgb => "RGB effects & Brightness (2)",
        Tab::Screen => "TFT 128x128 Screen & Clock Sync (3)",
        Tab::Keymap => "Key remapping & Layers (4)",
        Tab::Macros => "Macro editor (4)",
    };

    let body = Paragraph::new(content)
        .block(Block::bordered().title(format!(" {} ",
        app.active_tab.title())));
    frame.render_widget(body, area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new(" Tab / Shift+Tab  1-5: Switch tabs | ?: Help | q: Quit ")
        .block(Block::bordered());

    frame.render_widget(footer, area);
}

fn render_help_popup(frame: &mut Frame) {
    let area = centered_rect(50, 40, frame.area());
    let help_text = "Keybindings:\n\n\
    1 - 5                 Jump to Tab\n\
    Tab                   Next Tab\n\
    Shift+Tab             Previous Tab\n\
    ? / Esc               Toggle this help\n\
    q                     Quit";

    let popup = Paragraph::new(help_text).block(Block::bordered().title(" Help "));

    frame.render_widget(Clear, area);
    frame.render_widget(popup, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}