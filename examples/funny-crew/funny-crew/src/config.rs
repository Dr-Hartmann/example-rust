use super::agent::{CompletionParams, EmbeddingParams};
use std::fs;

#[derive(Debug, serde::Deserialize, Clone)]
pub struct CrewConfig {
    pub crew: Vec<AgentConfig>,
}

impl CrewConfig {
    pub fn from_yaml(path: &str) -> anyhow::Result<Self> {
        let yaml_content = fs::read_to_string(path)?;
        let crew = serde_yaml::from_str::<Self>(&yaml_content)?;
        tracing::debug!("{:#?}", crew);
        Ok(crew)
    }
}

#[derive(Debug, serde::Deserialize, Clone)]
pub struct AgentConfig {
    #[serde(default)]
    pub role: CrewRole,
    pub completion: CompletionParams,
    pub embedding: Option<EmbeddingParams>,
}

#[derive(Debug, serde::Deserialize, Clone, Default, PartialEq, Eq)]
pub enum CrewRole {
    #[default]
    Assistant,
    Validator,
    // Comparer,
    // Analyst,
    // ReWriter,
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_config() {
//         let result = CrewConfig::from_yaml("../config.yaml");
//         if let Err(e) = result {
//             panic!("Failed to parse config.yaml: {:?}", e);
//         }
//     }
// }
