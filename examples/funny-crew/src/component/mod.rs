mod hotkey;
mod result;
mod status;
mod task;
mod title;

use hotkey::HotkeyBar;
use result::ResultBlock;
use status::StatusBlock;
use task::TaskBlock;
use title::TitleBar;

pub use task::Task;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};

pub struct App {
    exe_path: String,
    pub block_task: TaskBlock,
    pub block_result: ResultBlock,
    pub block_status: StatusBlock,
}

impl App {
    pub fn draw(&mut self, f: &mut Frame, mission: String) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Title bar
                Constraint::Length(3), // Hotkey bar
                Constraint::Length(3), // Hotkey bar
                Constraint::Min(10),   // Main content
                Constraint::Length(3), // Status bar
            ])
            .split(f.area());

        TitleBar::draw(f, &self.exe_path, chunks[0]);
        HotkeyBar::draw(f, chunks[1], chunks[2]);

        let main = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(35), Constraint::Fill(1)])
            .split(chunks[3]);

        self.block_task.draw(f, main[0]);
        self.block_result.draw(f, main[1]);
        self.block_status.draw(f, chunks[4], mission);
    }
}

impl Default for App {
    fn default() -> Self {
        let exe_path = std::env::current_exe()
            .unwrap_or_else(|_| std::path::PathBuf::from("unknown"))
            .to_string_lossy()
            .to_string();

        Self {
            exe_path,
            block_task: Default::default(),
            block_result: Default::default(),
            block_status: Default::default(),
        }
    }
}
