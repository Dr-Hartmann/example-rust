use super::mission::{MissionReWrite, MissionWrite};
use super::pipeline::Pipeline;
use crate::component::App;
use crate::worker::PipelineWorker;

use ratatui::crossterm::event::{
    EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, MouseEventKind,
};
use ratatui::crossterm::{execute, terminal::EnterAlternateScreen};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::sleep;

#[derive(Default)]
pub struct Manager {
    app: App,
    pipeline: Option<Pipeline>,
    exit: bool,
    mission: String,
}

impl Manager {
    pub async fn key(&mut self, key: KeyEvent) {
        let new_status = if self.app.block_status.is_normal() {
            match key.code {
                KeyCode::Char('1') => {
                    if let Some(p) = self.pipeline.as_mut() {
                        p.stop().await;
                    }

                    let ctx = Arc::new(PipelineWorker::new(Box::new(MissionWrite)));
                    self.pipeline = Some(Pipeline::new(ctx));

                    String::from("Выбрана MissionWrite (нажмите 'Space' для старта)")
                }
                KeyCode::Char('2') => {
                    if let Some(p) = self.pipeline.as_mut() {
                        p.stop().await;
                    }

                    let ctx = Arc::new(PipelineWorker::new(Box::new(MissionReWrite)));
                    self.pipeline = Some(Pipeline::new(ctx));

                    String::from("Выбрана MissionReWrite (нажмите Ctrl+Space для старта)")
                }
                KeyCode::Char('o') => {
                    self.app.block_status.set_input();
                    String::from("Введите тему Сценария")
                }
                KeyCode::Char('q') => {
                    // ! TODO спросить о выходе
                    self.exit = true;
                    if let Some(p) = self.pipeline.as_mut() {
                        p.stop().await;
                    }
                    String::from("Выход...")
                }
                KeyCode::Char(' ') => {
                    if let Some(p) = self.pipeline.as_mut() {
                        if p.is_running() {
                            if p.is_paused() { p.resume() } else { p.pause() }
                        } else {
                            p.start().await
                        }
                    } else {
                        String::from("Конвейер не существует")
                    }
                }
                KeyCode::Char('p') => {
                    if let Some(p) = self.pipeline.as_ref() {
                        // ! TODO: ввод имени файла
                        let filename = "./tasks/test.txt";
                        let mut msg = String::new();

                        match self.lines_from(filename) {
                            Err(e) => {
                                tracing::error!("Ошибка чтения файла '{}': {}", filename, e);
                                format!("Ошибка чтения файла '{}': {}", filename, e)
                            }
                            Ok(missions) if missions.is_empty() => {
                                tracing::warn!("Файл '{}' пуст", filename);
                                format!("Файл '{}' пуст", filename)
                            }
                            Ok(missions) => {
                                for mission in missions.iter() {
                                    let mission = mission.trim();
                                    if mission.is_empty() {
                                        continue;
                                    }
                                    msg.clone_from(&p.ctx.add_task(mission).await);
                                }
                                msg
                            }
                        }
                    } else {
                        String::from("Конвейер не существует")
                    }
                }
                // KeyCode::Char('z') => {
                //     format!("Отмена: {}", "TODO")
                // }
                // KeyCode::Char('y')`` => {
                //     format!("Повтор: {}", "TODO")
                // }
                _ => String::new(),
            }
        } else {
            match key.code {
                KeyCode::Enter => {
                    if !self.mission.is_empty() {
                        if let Some(p) = self.pipeline.as_ref() {
                            let msg = p.ctx.add_task(&self.mission).await;
                            self.mission.clear();
                            self.app.block_status.set_normal();
                            msg
                        } else {
                            self.mission.clear();
                            self.app.block_status.set_normal();
                            String::from("Конвейер не существует")
                        }
                    } else {
                        self.app.block_status.set_normal();
                        String::from("Миссия не введена")
                    }
                }
                KeyCode::Esc => {
                    self.mission.clear();
                    self.app.block_status.set_normal();
                    String::from("Ввод отменён")
                }
                KeyCode::Char(c) => {
                    self.mission.push(c);
                    String::new()
                }
                KeyCode::Backspace => {
                    self.mission.pop();
                    String::new()
                }
                _ => String::new(),
            }
        };

        if !new_status.is_empty() {
            self.app.block_status.status_cache = new_status;
        }
    }

    fn lines_from(&self, filename: &str) -> anyhow::Result<Vec<String>> {
        let content = std::fs::read_to_string(filename)?;
        let lines = content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        Ok(lines)
    }

    // TODO: Цехи для заглушки:
    //    1.1 Цех 1, 2, 3
    //    1.1.1 "Оборудование" 1, 2, 3 ...

    pub async fn run(&mut self) -> anyhow::Result<()> {
        ratatui::crossterm::terminal::enable_raw_mode()?;
        let mut stdout = std::io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let tick_rate = Duration::from_millis(100);
        let mut last_tick = Instant::now();

        while !self.exit {
            terminal.draw(|f| self.app.draw(f, self.mission.clone()))?;

            if ratatui::crossterm::event::poll(Duration::ZERO)? {
                match ratatui::crossterm::event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                        KeyCode::Left => self.app.block_task.scroll(-1),
                        KeyCode::Right => self.app.block_task.scroll(1),
                        KeyCode::Up => self.app.block_result.scroll(-1),
                        KeyCode::Down => self.app.block_result.scroll(1),
                        _ => self.key(key).await,
                    },
                    Event::Mouse(mouse_event) => match mouse_event.kind {
                        MouseEventKind::ScrollUp => self.app.block_result.scroll(-1),
                        MouseEventKind::ScrollDown => self.app.block_result.scroll(1),
                        _ => {}
                    },
                    _ => {}
                }
            }

            if self.exit {
                break;
            }

            if last_tick.elapsed() >= tick_rate {
                self.tick().await;
                last_tick = Instant::now();
            }

            sleep(Duration::from_millis(5)).await;
        }

        ratatui::crossterm::terminal::disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            ratatui::crossterm::terminal::LeaveAlternateScreen,
            ratatui::crossterm::event::DisableMouseCapture
        )?;
        terminal.show_cursor()?;
        Ok(())
    }

    async fn tick(&mut self) {
        if let Some(p) = self.pipeline.as_mut() {
            self.app.block_task.set_tasks(p.ctx.tasks().await);

            let results = p
                .ctx
                .results()
                .await
                .iter()
                .filter_map(|f| f.result.clone())
                .collect::<Vec<_>>();

            self.app.block_result.set_results(&results);
            let status_updates = p.ctx.status_updates().await;
            if let Some(latest_status) = status_updates.last() {
                self.app.block_status.status_cache = latest_status.clone();
            }
        }
    }
}
