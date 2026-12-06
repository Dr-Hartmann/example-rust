use poem::{Route, Server, listener::TcpListener};
use poem_openapi::{OpenApi, OpenApiService, payload::PlainText};
use std::env;

struct Api;

#[OpenApi]
impl Api {
    #[oai(path = "/", method = "get")]
    async fn index(&self) -> PlainText<String> {
        let host = env::var("HOST").unwrap_or_else(|_| "чёрт пойми что".to_string());
        PlainText(host)
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let host = env::var("HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let url = format!("http://{}:{}", host, port);

    let api_service = OpenApiService::new(Api, "Простой пример API", "1.0").server(&url);
    let ui = api_service.swagger_ui();
    
    let app = Route::new()
        .nest("/", api_service)
        .nest("/docs", ui);

    println!("🚀 Сервер запущен на {}", url);
    println!("📖 Документация доступна на {}/docs", url);

    Server::new(TcpListener::bind(format!("0.0.0.0:{}", port)))
        .run(app)
        .await
}
