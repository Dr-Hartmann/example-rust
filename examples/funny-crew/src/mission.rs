use std::path::{Path, PathBuf};
use std::pin::Pin;
use tokio::sync::broadcast::Sender;

use funny_crew::action::{Assistant, Validator};
use funny_crew::{FunnyCrew, ValidationStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissionStatus {
    Idle(String),
    Progress(String),
    Completed(usize, String),
    Failed(usize, String),
}

pub trait AnyMission: Send + Sync + 'static {
    fn run<'a>(
        &'a self,
        crew: &'a FunnyCrew,
        mission: &'a str,
        tx: &'a Sender<MissionStatus>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<String>> + Send + 'a>>;
}

impl dyn AnyMission {
    pub fn write_to(content: &str, path: &str, name: &str) -> anyhow::Result<PathBuf> {
        let path = Path::new(path).join(name);
        std::fs::write(&path, content)?;
        tracing::info!("Сценарий сохранён в {:?}", path);
        Ok(path)
    }

    pub fn files_from<P: AsRef<Path>>(dir_path: P) -> anyhow::Result<Vec<PathBuf>> {
        let mut files = vec![];

        for entry in std::fs::read_dir(dir_path)? {
            let path = entry?.path();
            if path.is_file() {
                files.push(path);
            }
        }

        Ok(files)
    }

    pub fn read_file<P: AsRef<Path>>(file_path: P) -> anyhow::Result<String> {
        let content = std::fs::read_to_string(file_path)?;
        Ok(content)
    }
}

#[derive(Debug)]
pub struct MissionWrite;

impl AnyMission for MissionWrite {
    fn run<'a>(
        &'a self,
        crew: &'a FunnyCrew,
        mission: &'a str,
        tx: &'a Sender<MissionStatus>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<String>> + Send + 'a>> {
        Box::pin(async move {
            tx.send(MissionStatus::Progress("Создание...".into())).ok();
            let candidate = crew.prompt(mission).await?;
            let now = chrono::Local::now();
            let path = format!("scenario/{}/completed", now.format("%Y-%m-%d"));
            std::fs::create_dir_all(&path)?;
            let timestamp = now.format("%H-%M-%S_%3f").to_string();
            let name = format!("{}.json", timestamp);
            <dyn AnyMission>::write_to(&candidate, &path, &name)?;
            Ok(candidate)
        })
    }
}

#[derive(Debug)]
pub struct MissionReWrite;

const MAX_RETRIES: usize = 2;

impl AnyMission for MissionReWrite {
    fn run<'a>(
        &'a self,
        crew: &'a FunnyCrew,
        dir: &'a str,
        tx: &'a Sender<MissionStatus>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<String>> + Send + 'a>> {
        Box::pin(async move {
            let files = <dyn AnyMission>::files_from(dir)?;
            tx.send(MissionStatus::Progress(format!(
                "Найдено файлов: {}",
                files.len()
            )))
            .ok();

            const VALIDATION_RULES: &str = r#"
                Ты должен сравнивать старый и новый Сценарии, используя поле "tag":
                0 means ok; 
                1 means wording needs adjustment; 
                2 means remove step; 
                3 means step is misplaced; 
                4 means split step.
            "#;

            for f in files {
                tx.send(MissionStatus::Progress(format!("Проверка: {:?}...", &f)))
                    .ok();

                let mut candidate = <dyn AnyMission>::read_file(&f)?;

                let mut success = false;
                for attempt in 1..=MAX_RETRIES {
                    tx.send(MissionStatus::Progress(format!(
                        "Попытка {attempt}/{MAX_RETRIES}"
                    )))
                    .ok();

                    let validation = crew.validate(&candidate, VALIDATION_RULES).await?;
                    if matches!(validation.status, ValidationStatus::Ok) {
                        let now = chrono::Local::now();
                        let path = format!("scenario/{}/validated", now.format("%Y-%m-%d"));
                        std::fs::create_dir_all(&path)?;
                        let name = Self::next_versioned_name(&f)?;
                        <dyn AnyMission>::write_to(&candidate, &path, &name)?;
                        success = true;
                        break;
                    }

                    tx.send(MissionStatus::Progress(format!(
                        "Пересоздание: {:?}...",
                        &f
                    )))
                    .ok();
                    let repair_prompt = format!(
                        "Пересобери сценарий.\nСтарый сценарий:\n{}\nРекомендации:\n{}",
                        candidate, validation.reason
                    );
                    candidate = crew.prompt(&repair_prompt).await?;
                }

                if !success {
                    let now = chrono::Local::now();
                    let dir = format!("scenario/{}/failed", now.format("%Y-%m-%d"));
                    std::fs::create_dir_all(&dir)?;
                    let filename = Self::next_versioned_name(&f)?;
                    <dyn AnyMission>::write_to(&candidate, &dir, &filename)?;
                }
            }

            Ok(format!("Пересоздание '{dir}' закончено"))
        })
    }
}

impl MissionReWrite {
    fn next_versioned_name(path: &PathBuf) -> anyhow::Result<String> {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow::anyhow!("Некорректное имя файла"))?;

        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let mut version = 1;

        loop {
            let file_name = if ext.is_empty() {
                format!("{stem}_v{version}")
            } else {
                format!("{stem}_v{version}.{ext}")
            };

            let candidate = PathBuf::from(file_name);
            if !candidate.exists() {
                return Ok(candidate.to_string_lossy().to_string());
            }

            version += 1;
        }
    }
}

// TODO
// #[derive(Debug)]
// pub struct MissionFull;

// impl AnyMission for MissionFull {
//     fn run<'a>(
//         &'a self,
//         crew: &'a FunnyCrew,
//         mission: &'a str,
//         tx: &'a Sender<TaskUpdate>,
//     ) -> Pin<Box<dyn Future<Output = anyhow::Result<String>> + Send + 'a>> {
//         Box::pin(async move {
//             tx.send(TaskUpdate::Progress("Создание...".into())).ok();
//             let baseline = crew.prompt_typed(mission).await?;

//             tx.send(TaskUpdate::Progress("Проверка...".into())).ok();
//             let validation = crew
//                 .valid(mission, "Написанное соответствует документам")
//                 .await?;

//             // TODO - в конфиг
//             let now = chrono::Local::now();
//             let path = format!("scenario/completed/{}", now.format("%Y-%m-%d"));

//             Helper::write_to_file(&baseline, &path);
//             if matches!(validation.status, ValidationStatus::Ok) {
//                 return Ok(baseline);
//             }

//             let mut current = baseline.clone();
//             const MAX_RETRIES: usize = 3;

//             for attempt in 1..=MAX_RETRIES {
//                 tx.send(TaskUpdate::Progress(format!(
//                     "Попытка {attempt}/{MAX_RETRIES}"
//                 )))
//                 .ok();

//                 let repair_prompt = format!(
//                     "Пересобери сценарий.\n\nТема:\n{}\nСтарый сценарий:\n{}",
//                     mission, current,
//                 );

//                 tx.send(TaskUpdate::Progress("Создание...".into())).ok();
//                 let candidate = crew.prompt_typed(&repair_prompt).await?;

//                 tx.send(TaskUpdate::Progress("Сравнение...".into())).ok();
//                 let compare = Scenario::compare(crew, &baseline, &candidate).await?;

//                 if matches!(compare.status, ValidationStatus::NotOk) {
//                     continue;
//                 }

//                 tx.send(TaskUpdate::Progress("Проверка...".into())).ok();
//                 let validation = crew
//                     .valid(&candidate, "Написанное соответствует документам")
//                     .await?;

//                 // TODO - в конфиг
//                 let now = chrono::Local::now();
//                 let path = format!("scenario/{}/valided/", now.format("%Y-%m-%d"));

//                 Helper::write_to_file(&candidate, &path);
//                 if matches!(validation.status, ValidationStatus::Ok) {
//                     return Ok(format!("Миссия '{mission}' выполнена"));
//                 }

//                 current = candidate;
//             }

//             Ok(format!(
//                 "Превышены попытки валидации. Результат:\n{:?}",
//                 current
//             ))
//         })
//     }
// }

// #[derive(Debug, Clone)]
// pub struct Scenario;

// impl Scenario {
//     pub async fn compare(
//         crew: &FunnyCrew,
//         baseline: &str,
//         candidate: &str,
//     ) -> anyhow::Result<StatusArgs> {
//         let rules = r#"
//             Ты должен сравнивать старый и новый Сценарии, используя поле "tag":
//                 1 - В новом Сценарии должен быть тот же Шаг из старого
//                 2 - skip
//                 3 - Нужно перефразировать/дополнить
//                 4 - Нужно поменять расположение Шага
//                 5 - Нужно перефразировать и поменять место
//                 6 - Нужно удалить Шаг
//         "#;

//         crew.compare(&baseline, &candidate, rules).await
//     }
// }
