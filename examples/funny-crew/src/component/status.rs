use ratatui::Frame;
use ratatui::prelude::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

#[derive(Default)]
pub struct StatusBlock {
    pub status_cache: String,
    input_mode: InputMode,
}

impl StatusBlock {
    pub fn draw(&self, f: &mut Frame, chunk: Rect, mission: String) {
        let status_block = Block::default()
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Black).fg(Color::White));

        let status_text = match self.input_mode {
            InputMode::Normal => Line::from(vec![
                Span::styled("Статус: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(&self.status_cache),
            ]),
            InputMode::MissionInput => Line::from(vec![
                Span::styled(
                    "Введите миссию: ",
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::raw(mission),
                Span::styled(
                    " (Нажмите 'Ctrl + Enter' для подтверждения, 'Esc' для отмены)",
                    Style::default().fg(Color::Yellow),
                ),
            ]),
        };

        f.render_widget(Paragraph::new(status_text).block(status_block), chunk);
    }

    pub fn is_normal(&self) -> bool {
        self.input_mode == InputMode::Normal
    }

    // pub fn is_input(&self) -> bool {
    //     self.input_mode == InputMode::MissionInput
    // }

    pub fn set_normal(&mut self) {
        self.input_mode = InputMode::Normal
    }

    pub fn set_input(&mut self) {
        self.input_mode = InputMode::MissionInput
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum InputMode {
    #[default]
    Normal,
    MissionInput,
}
