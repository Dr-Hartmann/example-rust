use ratatui::Frame;
use ratatui::prelude::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

pub struct TitleBar;

impl TitleBar {
    pub fn draw(f: &mut Frame, exe_path: &str, chunk: Rect) {
        let title = Block::default()
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Black).fg(Color::White));

        let title_text = Line::from(vec![
            Span::styled("Файл: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(exe_path),
        ]);

        f.render_widget(Paragraph::new(title_text).block(title), chunk);
    }
}
