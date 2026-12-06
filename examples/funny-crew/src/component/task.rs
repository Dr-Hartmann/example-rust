use ratatui::Frame;
use ratatui::prelude::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use std::time::Instant;

const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub struct TaskBlock {
    last_spinner_update: Instant,
    spinner_offset: usize,
    scroll_offset: usize,
    tasks: Vec<Task>,
}

impl TaskBlock {
    pub fn draw(&mut self, f: &mut Frame, chunk: Rect) {
        let now = Instant::now();
        if now.duration_since(self.last_spinner_update).as_millis() > 100 {
            self.last_spinner_update = now;
            self.spinner_offset = (self.spinner_offset + 1) % SPINNER_FRAMES.len();
        }

        let pipeline = Block::default()
            .title(" Конвейер задач ")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Black).fg(Color::White));

        let active_tasks: Vec<_> = self
            .tasks
            .iter()
            .filter(|t| t.status != TaskStatus::Completed)
            .collect();

        let mut lines = vec![];

        if active_tasks.is_empty() {
            lines.push(Line::from(Span::styled(
                "Очередь пуста. Загрузите задачи (Ctrl+P) или создайте (Ctrl+O).",
                Style::default().fg(Color::DarkGray),
            )));
        } else {
            let visible_height = chunk.height.saturating_sub(2) as usize;
            let total_tasks = active_tasks.len();
            if self.scroll_offset >= total_tasks {
                self.scroll_offset = total_tasks.saturating_sub(1);
            }
            let start = self.scroll_offset;
            let end = (start + visible_height).min(total_tasks);

            for (idx, task) in active_tasks[start..end].iter().enumerate() {
                let spinner = match task.status {
                    TaskStatus::Running => {
                        SPINNER_FRAMES[self.spinner_offset % SPINNER_FRAMES.len()]
                    }
                    _ => " ",
                };
                let text_color = match task.status {
                    TaskStatus::Running => Color::Yellow,
                    TaskStatus::Failed => Color::Red,
                    _ => Color::White,
                };
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{}. {}", start + idx + 1, task.mission.as_str()),
                        Style::default().fg(text_color),
                    ),
                    Span::styled(format!(" {}", spinner), Style::default().fg(Color::Yellow)),
                ]));
            }
        }

        f.render_widget(
            Paragraph::new(lines)
                .block(pipeline)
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

    pub fn set_tasks(&mut self, tasks: Vec<Task>) {
        self.tasks = tasks
    }
}

impl Default for TaskBlock {
    fn default() -> Self {
        Self {
            last_spinner_update: Instant::now(),
            spinner_offset: 0,
            scroll_offset: 0,
            tasks: Default::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: usize,
    status: TaskStatus,
    pub result: Option<String>,
    pub mission: String,
}

impl Task {
    pub fn new(id: usize, mission: &str) -> Self {
        Self {
            id,
            status: Default::default(),
            result: None,
            mission: String::from(mission),
        }
    }

    pub fn is_completed(&self) -> bool {
        self.status == TaskStatus::Completed
    }

    pub fn set_completed(&mut self) {
        self.status = TaskStatus::Completed;
    }

    pub fn set_running(&mut self) {
        self.status = TaskStatus::Running;
    }

    pub fn set_failed(&mut self) {
        self.status = TaskStatus::Failed;
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum TaskStatus {
    #[default]
    Pending,
    Running,
    Completed,
    Failed,
}
