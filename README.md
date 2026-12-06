# Rust examples

Репозиторий объединяет основной Rust-проект и три самостоятельных примера.

## Структура

- `src/`, `backend/`, `my_trash/`, `myutils/` — исходный проект репозитория.
- `examples/leetcode-rust/` — решения задач LeetCode.
- `examples/funny-crew/` — приложение `rag-scenarAIst` и библиотека `funny_crew`.
- `examples/ci-cd/` — пример Rust-сервиса с Docker, Docker Compose и CI/CD-конфигурациями.

## Запуск

Команды выполняются из корня репозитория:

```bash
# Основной проект
cargo run

# LeetCode
cargo run --manifest-path examples/leetcode-rust/Cargo.toml

# Funny Crew
cargo run --manifest-path examples/funny-crew/Cargo.toml

# CI/CD example
cargo run --manifest-path examples/ci-cd/Cargo.toml
```

Импортированные проекты сохранены как самостоятельные Cargo-проекты со своими `Cargo.toml` и `Cargo.lock`. Они исключены из корневого workspace, поскольку имеют независимые зависимости и, в случае `funny-crew`, собственный вложенный workspace.

У проекта `examples/ci-cd` в `.cargo/config.toml` настроен локальный Cargo registry (`local-crates-io/crates.io`). Для сборки этого примера потребуется подготовить указанный локальный registry либо изменить конфигурацию на доступный источник crates.io.

Docker- и CI/CD-конфигурации находятся внутри `examples/ci-cd/`; Docker Compose запускайте из этого каталога.

Содержимое перенесено из исходных репозиториев как снимок текущего состояния. Истории коммитов исходных репозиториев не объединялись.
