use ratatui::Frame;
use ratatui::prelude::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

pub struct HotkeyBar;

impl HotkeyBar {
    pub fn draw(f: &mut Frame, chunk_top: Rect, chunk_down: Rect) {
        let system_hotkeys = vec![
            Span::styled("Ctrl+O: Добавить задачу", Style::default().fg(Color::Green)),
            Span::raw(" | "),
            Span::styled("Ctrl+P: Загрузить", Style::default().fg(Color::Cyan)),
            Span::raw(" | "),
            Span::styled("Ctrl+Space: Старт/Стоп", Style::default().fg(Color::Green)),
            Span::raw(" | "),
            // Span::styled("Ctrl+Z: Отмена", Style::default().fg(Color::Yellow)),
            // Span::raw(" | "),
            // Span::styled("Ctrl+Y: Повтор", Style::default().fg(Color::Yellow)),
            // Span::raw(" | "),
            Span::styled("Ctrl+Q: Выйти", Style::default().fg(Color::Red)),
        ];

        let footer = Paragraph::new(Line::from(system_hotkeys)).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Операции ")
                .border_style(Style::default().fg(Color::DarkGray))
                .style(Style::default().bg(Color::Black).fg(Color::White)),
        );

        let mode_hotkeys = vec![
            Span::styled("1: Создание", Style::default().fg(Color::Blue)),
            Span::raw("  "),
            Span::styled("2: Пересоздание", Style::default().fg(Color::Cyan)),
            // Span::raw("  "),
            // Span::styled("3: Сравнение", Style::default().fg(Color::Magenta)),
            // Span::raw("  "),
            // Span::styled("4: Полный цикл", Style::default().fg(Color::Magenta)),
        ];

        let modes = Paragraph::new(Line::from(mode_hotkeys)).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Режимы работы ")
                .border_style(Style::default().fg(Color::DarkGray))
                .style(Style::default().bg(Color::Black).fg(Color::White)),
        );

        f.render_widget(footer, chunk_top);
        f.render_widget(modes, chunk_down);
    }
}
