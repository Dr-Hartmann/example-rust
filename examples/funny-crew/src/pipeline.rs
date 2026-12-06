use crate::worker::PipelineWorker;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

pub struct Pipeline {
    pub ctx: Arc<PipelineWorker>,
    worker: Option<JoinHandle<()>>,
    shutdown: Option<CancellationToken>,
    pause_tx: watch::Sender<bool>,
    pause_rx: watch::Receiver<bool>,
    paused: Arc<AtomicBool>,
}

impl Pipeline {
    pub fn new(ctx: Arc<PipelineWorker>) -> Self {
        let (pause_tx, pause_rx) = watch::channel(false);

        Self {
            ctx,
            worker: None,
            shutdown: None,
            pause_tx,
            pause_rx,
            paused: Arc::new(AtomicBool::new(false)),
        }
    }

    pub async fn start(&mut self) -> String {
        if let Some(handle) = &self.worker {
            if !handle.is_finished() {
                return "Конвейер уже запущен".into();
            }
        }

        let shutdown = CancellationToken::new();
        self.shutdown = Some(shutdown.clone());

        let ctx = Arc::clone(&self.ctx);
        let pause_rx = self.pause_rx.clone();

        self.worker = Some(tokio::spawn(async move {
            ctx.worker_loop(pause_rx, shutdown).await;
        }));

        "Конвейер запущен".into()
    }

    pub async fn stop(&mut self) -> String {
        let Some(handle) = self.worker.take() else {
            return "Конвейер не запущен".into();
        };

        if let Some(shutdown) = self.shutdown.take() {
            shutdown.cancel();
        }

        match timeout(Duration::from_secs(3), handle).await {
            Ok(_) => "Конвейер остановлен".into(),
            Err(_) => "Таймаут остановки".into(),
        }
    }

    pub fn pause(&self) -> String {
        self.paused.store(true, Ordering::Relaxed);
        let _ = self.pause_tx.send(true);
        "Конвейер на паузе".into()
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn resume(&self) -> String {
        self.paused.store(false, Ordering::Relaxed);
        let _ = self.pause_tx.send(false);
        self.ctx.notify.notify_waiters();
        "Конвейер продолжен".into()
    }

    pub fn is_running(&self) -> bool {
        self.worker
            .as_ref()
            .map(|h| !h.is_finished())
            .unwrap_or(false)
    }
}
