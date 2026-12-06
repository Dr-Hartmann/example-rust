use crate::component::Task;
use crate::mission::{AnyMission, MissionStatus};

use funny_crew::FunnyCrew;
use std::collections::{HashMap, VecDeque};
use std::env::var;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tokio::sync::broadcast::error::TryRecvError;
use tokio::sync::{Mutex, Notify, broadcast, watch};
use tokio_util::sync::CancellationToken;
use tracing;

pub struct PipelineWorker {
    job: Box<dyn AnyMission>,
    tasks: Mutex<HashMap<usize, Task>>,
    next_task_id: AtomicUsize,
    is_busy: AtomicBool,
    update_tx: broadcast::Sender<MissionStatus>,
    update_rx: Mutex<broadcast::Receiver<MissionStatus>>,
    queue: Arc<Mutex<VecDeque<usize>>>,
    pub notify: Arc<Notify>,
}

impl PipelineWorker {
    pub fn new(job: Box<dyn AnyMission>) -> Self {
        let (update_tx, update_rx) = broadcast::channel(100);

        Self {
            job,
            tasks: Mutex::new(HashMap::new()),
            next_task_id: AtomicUsize::new(0),
            is_busy: AtomicBool::new(false),
            update_tx,
            update_rx: Mutex::new(update_rx),
            queue: Arc::new(Mutex::new(VecDeque::new())),
            notify: Arc::new(Notify::new()),
        }
    }

    pub async fn worker_loop(
        &self,
        mut pause_rx: watch::Receiver<bool>,
        shutdown: CancellationToken,
    ) {
        self.update_tx
            .send(MissionStatus::Idle("Создание экипажа...".into()))
            .ok();

        let config_path = var("CONFIG_PATH").unwrap_or_else(|_| "config.yaml".to_string());
        let crew = match FunnyCrew::new(&config_path).await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("Ошибка создания экипажа: {:#?}", e);
                self.update_tx
                    .send(MissionStatus::Failed(0, format!("{:#?}", e)))
                    .ok();
                return;
            }
        };

        self.update_tx
            .send(MissionStatus::Idle(format!("Экипаж: {:?}", crew)))
            .ok();

        loop {
            tokio::select! {
                _ = shutdown.cancelled() => {
                    break;
                }

                _ = self.notify.notified() => {}
            }

            while *pause_rx.borrow() {
                if shutdown.is_cancelled() {
                    return;
                }

                if pause_rx.changed().await.is_err() {
                    return;
                }
            }

            loop {
                if *pause_rx.borrow() {
                    break;
                }

                let Some(task_id) = ({
                    let mut q = self.queue.lock().await;
                    q.pop_front()
                }) else {
                    break;
                };

                let task = {
                    let tasks = self.tasks.lock().await;
                    tasks.get(&task_id).cloned()
                };

                let Some(mut task) = task else {
                    continue;
                };

                self.is_busy.store(true, Ordering::Relaxed);

                task.set_running();
                self.update_tx
                    .send(MissionStatus::Progress(format!("{}: запущено", task.id)))
                    .ok();
                let result = self.job.run(&crew, &task.mission, &self.update_tx).await;
                match result {
                    Ok(content) => {
                        task.set_completed();
                        task.result = Some(format!("{:#?}", content));
                        self.update_tx
                            .send(MissionStatus::Completed(task.id, content))
                            .ok();
                    }
                    Err(err) => {
                        tracing::error!("Задача {} завершилась с ошибкой: {:#?}", task.id, err);
                        task.set_failed();
                        task.result = Some(format!("{:#?}", err));
                        self.update_tx
                            .send(MissionStatus::Failed(task.id, format!("{:#?}", err)))
                            .ok();
                    }
                }

                self.is_busy.store(false, Ordering::Relaxed);
            }
        }

        self.update_tx
            .send(MissionStatus::Idle("Конвейер остановлен".into()))
            .ok();
    }

    pub async fn add_task(&self, mission: &str) -> String {
        let id = self.next_task_id.fetch_add(1, Ordering::Relaxed);
        let task = Task::new(id, mission);

        let total = {
            let mut tasks = self.tasks.lock().await;
            tasks.insert(id, task.clone());
            tasks.len()
        };

        {
            let mut queue = self.queue.lock().await;
            queue.push_back(id);
        }

        self.notify.notify_one();

        format!("Задача добавлена (всего: {})", total)
    }

    pub async fn tasks(&self) -> Vec<Task> {
        let tasks = self.tasks.lock().await;
        let mut vec = tasks.values().cloned().collect::<Vec<_>>();
        vec.sort_by(|a, b| a.mission.cmp(&b.mission));
        vec
    }

    pub async fn results(&self) -> Vec<Task> {
        let tasks = self.tasks.lock().await;
        tasks
            .values()
            .filter(|t| t.is_completed())
            .cloned()
            .collect()
    }

    pub async fn status_updates(&self) -> Vec<String> {
        let mut updates = vec![];

        loop {
            match self.update_rx.lock().await.try_recv() {
                Ok(update) => match update {
                    MissionStatus::Idle(msg) | MissionStatus::Progress(msg) => {
                        updates.push(msg);
                    }
                    MissionStatus::Completed(id, content) => {
                        updates.push(format!("Завершена {}: {}", id, content));
                    }
                    MissionStatus::Failed(id, error) => {
                        updates.push(format!("Провал {}: {}", id, error))
                    }
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Lagged(skipped)) => {
                    updates.push(format!(
                        "Внимание: пропущено {} сообщений обновлений",
                        skipped
                    ));
                }
                Err(TryRecvError::Closed) => {
                    updates.push("Канал обновлений закрыт".into());
                    break;
                }
            }
        }

        updates
    }
}
