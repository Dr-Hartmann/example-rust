use super::storage::{CollectionParams, ModelParams};
use super::tools::ToolKind;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct CompletionParams {
    #[serde(default)]
    pub provider: ProviderKind,
    #[serde(flatten)]
    pub params: ModelParams,
    #[serde(default = "default_temp")]
    pub temperature: f64,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u64,
    /// Функции или API, которые агент может использовать для взаимодействия с внешним миром.
    #[serde(default)]
    pub tools: Vec<ToolKind>,
    #[serde(default = "default_system_prompt")]
    pub system_prompt: String,
}

fn default_temp() -> f64 {
    0.8
}

fn default_max_tokens() -> u64 {
    4000
}

fn default_system_prompt() -> String {
    "
        You are a helpful assistant. Use the provided context to answer the user's question. 
        Guidelines:
        1. Base your answer strictly on the retrieved context. 
        2. If the answer is not in the context, state that you do not know. 
        3. Be concise and professional.
        4. Cite sources or document names if available.
    "
    .to_string()
}

#[derive(Debug, Deserialize, Clone)]
pub struct EmbeddingParams {
    #[serde(default)]
    pub provider: ProviderKind,
    #[serde(flatten)]
    pub params: ModelParams,
    #[serde(default = "default_embed_dim")]
    pub dim: usize,
    #[serde(default)]
    pub collections: Vec<CollectionParams>,
}

fn default_embed_dim() -> usize {
    1024
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    #[default]
    #[serde(rename = "openai")]
    OpenAI,
    #[serde(rename = "openrouter")]
    OpenRouter,
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "huggingface")]
    HuggingFace,
}
