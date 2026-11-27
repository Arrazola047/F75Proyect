pub mod state;
pub mod action;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::app::action::Action;
use crate::app::state::App;
use crate::ui;

pub fn run(mock:bool) -> Result<()> {
    let mut terminal  = ratatui::init();
    let result = run_loop(&mut terminal, mock);
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, mock: bool) -> Result<()> {
    let mut app = App::new(mock);

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && let Some(action) = map_key(key.code, app.show_help)
        {
            app.update(action);
        }
        if app.should_quit {
            break;
        }
    }
    Ok(())
}

fn map_key(code: KeyCode, show_help: bool) -> Option<Action> {
    match code {
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Tab => Some(Action::NextTab),
        KeyCode::BackTab => Some(Action::PrevTab),
        KeyCode::Char('1') => Some(Action::SelectTab(0)),
        KeyCode::Char('2') => Some(Action::SelectTab(1)),
        KeyCode::Char('3') => Some(Action::SelectTab(2)),
        KeyCode::Char('4') => Some(Action::SelectTab(3)),
        KeyCode::Char('5') => Some(Action::SelectTab(4)),
        KeyCode::Char('?') => Some(Action::ToggleHelp),
        KeyCode::Esc if show_help => Some(Action::ToggleHelp),
        _ => None,
    }
}