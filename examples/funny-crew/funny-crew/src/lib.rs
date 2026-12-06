mod agent;
mod config;

use action::{Assistant, Validator};
use agent::AnyProviderAgent;
use anyhow::Context;
use config::CrewConfig;
use config::CrewRole;

pub mod action;
pub use agent::{StatusArgs, ValidationStatus};

// enum IndexAction {
//     Skip,
//     Reindex,
//     ErrorIfExists,
// }

pub struct FunnyCrew(Vec<(CrewRole, AnyProviderAgent)>);

impl FunnyCrew {
    pub async fn new(config_path: &str) -> anyhow::Result<Self> {
        let config = CrewConfig::from_yaml(config_path)?;

        let mut agents = Vec::with_capacity(config.crew.len());

        for c in config.crew {
            let agent = AnyProviderAgent::from_config(&c.completion, &c.embedding).await?;
            agents.push((c.role, agent));
        }

        Ok(Self(agents))
    }

    fn get_agent(&self, role: CrewRole) -> anyhow::Result<&AnyProviderAgent> {
        self.0
            .iter()
            .find(|(r, _)| *r == role)
            .map(|(_, agent)| agent)
            .context(format!("Agent not found in crew with role: {:?}", role))
    }
}

impl std::fmt::Debug for FunnyCrew {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = &self
            .0
            .iter()
            .map(|f| format!("{:?}", f.0))
            .collect::<Vec<String>>();
        f.debug_tuple("FunnyCrew").field(out).finish()
    }
}

impl Assistant for FunnyCrew {
    async fn prompt(&self, prompt: &str) -> anyhow::Result<String> {
        let agent = self.get_agent(CrewRole::Assistant)?;
        let content = agent.prompt(prompt).await?;
        let formatted_content = match serde_json::from_str::<serde_json::Value>(&content) {
            Ok(json_value) => {
                serde_json::to_string_pretty(&json_value).unwrap_or(content.to_string())
            }
            // TODO
            Err(_) => content.to_string(),
        };

        Ok(formatted_content)
    }

    // async fn prompt_typed(&self, prompt: &str) -> anyhow::Result<Root> {
    //     let agent = self.get_agent(CrewRole::Assistant)?;
    //     agent.prompt_typed(prompt).await
    // }
}

impl Validator for FunnyCrew {
    async fn validate(&self, input: &str, rules: &str) -> anyhow::Result<StatusArgs> {
        let agent = self.get_agent(CrewRole::Validator)?;
        let prompt = format!(
            r#"
                Check input for any rule violations.
                If valid, start with 'VALID'. If not, explain why.
                Rules: {rules}.
                Input: {input}
            "#
        );
        let raw = agent.prompt(&prompt).await.context("Failed to validate")?;
        let formatted_content = match serde_json::from_str::<StatusArgs>(&raw) {
            Ok(v) => v,
            Err(e) => StatusArgs {
                status: ValidationStatus::NotOk,
                reason: format!("{:#?}", e),
            },
        };
        Ok(formatted_content)
    }
}

// impl Comparer for FunnyCrew {
//     async fn compare(&self, old: &str, new: &str, rules: &str) -> anyhow::Result<StatusArgs> {
//         let agent = self.get_agent(CrewRole::Comparer)?;
//         let prompt = format!(
//             "
//                 Compare the 'Old' and 'New' versions for any rule violations.
//                 Rules: {rules}.
//                 If valid, start with 'VALID'. If not, explain why.
//                 Old:\n{old}
//                 New:\n{new}
//             "
//         );
//         let raw = agent.prompt(&prompt).await.context("Failed to compare")?;
//         Ok(serde_json::from_str(&raw)?)
//     }
// }
