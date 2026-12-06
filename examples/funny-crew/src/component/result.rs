use ratatui::Frame;
use ratatui::prelude::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

#[derive(Default)]
pub struct ResultBlock {
    scroll_offset: usize,
    results: Vec<String>,
}

impl ResultBlock {
    pub fn draw(&mut self, f: &mut Frame, chunk: Rect) {
        let results = self.results
            .iter()
            .flat_map(|r| {
                let clean_text = r
                    .trim()
                    .trim_matches('"')
                    .replace("\\\"", "\"")
                    .replace("\\\\", "\\")
                    .replace("\\n", "\n");

                clean_text
                    .lines()
                    .map(|s| s.to_string())
                    .collect::<Vec<String>>()
            })
            .collect::<Vec<String>>();

        let final_block = Block::default()
            .title(" Финальный результат ")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Black).fg(Color::White));

        let visible_height = chunk.height.saturating_sub(2) as usize;
        let total_lines = results.len();
        if self.scroll_offset >= total_lines && total_lines > 0 {
            self.scroll_offset = total_lines.saturating_sub(1);
        }

        let start = self.scroll_offset;
        let end = (start + visible_height).min(total_lines);

        let mut lines = vec![];

        if results.is_empty() {
            lines.push(Line::from(Span::styled(
                "Результатов пока нет.",
                Style::default().fg(Color::DarkGray),
            )));
        } else {
            for (idx, line) in results[start..end].iter().enumerate() {
                let line_number = start + idx + 1;
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{:3}. ", line_number),
                        Style::default().fg(Color::DarkGray),
                    ),
                    Span::raw(line),
                ]));
            }
        }

        f.render_widget(
            Paragraph::new(lines)
                .block(final_block)
                .wrap(Wrap { trim: true })
                .scroll((0, self.scroll_offset as u16)),
            chunk,
        );
    }

    pub fn scroll(&mut self, delta: i16) {
        if delta > 0 {
            self.scroll_offset = self.scroll_offset.saturating_add(delta as usize);
        } else {
            self.scroll_offset = self.scroll_offset.saturating_sub((-delta) as usize);
        }
    }

    pub fn set_results(&mut self, results: &[String]) {
        self.results.clone_from_slice(results)
    }
}
