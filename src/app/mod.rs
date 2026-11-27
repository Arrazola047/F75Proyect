use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::{Block, Paragraph};

pub fn run(mock:bool) -> Result<()> {
    let mut terminal  = ratatui::init();
    let result = run_loop(&mut terminal, mock);
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, mock: bool) -> Result<()> {
    let mode = if mock { "MOCK" } else { "REAL" };

    loop {
        terminal.draw(|frame| {
            let text = format!("Mode: {mode} \n\nPress 'q' to quit");
            let widget = Paragraph::new(text)
                .block(Block::bordered().title(" AULA F75 MAX "));

            frame.render_widget(widget, frame.area());
        })?;

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && key.code == KeyCode::Char('q')
        {
            break;
        }
    }
    Ok(())
}