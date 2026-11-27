use crate::app::action::Action;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Status,
    Rgb,
    Screen,
    Keymap,
    Macros,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Status,
        Tab::Rgb,
        Tab::Screen,
        Tab::Keymap,
        Tab::Macros,
    ];
    pub fn index(self) -> usize {
        match self {
            Tab::Status => 0,
            Tab::Rgb => 1,
            Tab::Screen => 2,
            Tab::Keymap => 3,
            Tab::Macros => 4,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Tab::Status => "Status",
            Tab::Rgb => "Rgb",
            Tab::Screen => "Screen",
            Tab::Keymap => "Keymap",
            Tab::Macros => "Macros",
        }
    }
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }
    pub fn prev(self) -> Self {
        let len = Self::ALL.len();
        Self::ALL[(self.index() + len - 1) % len]
    }
    pub fn from_index(idx: usize) -> Option<Self> {
        Self::ALL.get(idx).copied()
    }
}

pub struct App {
    pub mock: bool,
    pub active_tab: Tab,
    pub show_help: bool,
    pub should_quit: bool,
}

impl App {
    pub fn new(mock: bool) -> Self {
        Self {
            mock,
            active_tab: Tab::Status,
            show_help: false,
            should_quit: false,
        }
    }

    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::NextTab => self.active_tab = self.active_tab.next(),
            Action::PrevTab => self.active_tab = self.active_tab.prev(),
            Action::SelectTab(idx) => {
                if let Some(tab) = Tab::from_index(idx) {
                    self.active_tab = tab;
                }
            }
            Action::ToggleHelp => self.show_help = !self.show_help,
        }
    }
}