use tracing_appender::non_blocking;
use tracing_appender::rolling::daily;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

mod component;
mod manager;
mod mission;
mod pipeline;
mod worker;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let file_appender = daily("logs", "app.log");
    let (non_blocking, guard) = non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(
            fmt::layer()
                .with_ansi(false)
                .with_writer(non_blocking)
                .with_target(true)
                .with_thread_ids(true)
                .with_line_number(true),
        )
        .try_init()?;

    let mut app = manager::Manager::default();
    tracing::info!("Инициализация...");
    if let Err(err) = app.run().await {
        tracing::error!("{:#?}", err);
    }

    drop(guard);
    Ok(())
}
