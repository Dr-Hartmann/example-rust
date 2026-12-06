mod params;
mod provider;
mod storage;
mod tools;

use params::ProviderKind;
use provider::*;
use rig_core::client::{EmbeddingsClient, Nothing};
use rig_core::completion::CompletionModel;
use storage::AnyEmbedding;
use storage::ModelParams;

pub use params::{CompletionParams, EmbeddingParams};
pub use tools::{StatusArgs, ValidationStatus};

pub enum AnyProviderAgent {
    OpenRouter(ProviderAgent<rig_core::providers::openrouter::CompletionModel>),
    Ollama(ProviderAgent<rig_core::providers::ollama::CompletionModel>),
    OpenAI(ProviderAgent<rig_core::providers::openai::responses_api::ResponsesCompletionModel>),
    HuggingFace(ProviderAgent<rig_core::providers::huggingface::completion::CompletionModel>),
}

impl AnyProviderAgent {
    pub async fn prompt(&self, prompt: &str) -> anyhow::Result<String> {
        match self {
            Self::OpenRouter(a) => a.prompt(prompt).await,
            Self::Ollama(a) => a.prompt(prompt).await,
            Self::OpenAI(a) => a.prompt(prompt).await,
            Self::HuggingFace(a) => a.prompt(prompt).await,
        }
        .map_err(Into::into)
    }

    // pub async fn prompt_tool_args(&self, prompt: &str, tool_name: &str) -> Result<String> {
    //     match self {
    //         Self::OpenRouter(a) => a.prompt_tool_args(prompt, tool_name).await,
    //         Self::Ollama(a) => a.prompt_tool_args(prompt, tool_name).await,
    //         Self::OpenAI(a) => a.prompt_tool_args(prompt, tool_name).await,
    //         Self::HuggingFace(a) => a.prompt_tool_args(prompt, tool_name).await,
    //     }
    // }

    // pub async fn prompt_typed<T: JsonSchema + DeserializeOwned + Send + 'static>(
    //     &self,
    //     prompt: &str,
    // ) -> anyhow::Result<T> {
    //     match self {
    //         Self::OpenRouter(a) => a.prompt_typed(prompt).await,
    //         Self::Ollama(a) => a.prompt_typed(prompt).await,
    //         Self::OpenAI(a) => a.prompt_typed(prompt).await,
    //         Self::HuggingFace(a) => a.prompt_typed(prompt).await,
    //     }
    //     .map_err(Into::into)
    // }

    pub async fn from_config(
        completion: &CompletionParams,
        embedding: &Option<EmbeddingParams>,
    ) -> anyhow::Result<Self> {
        let agent = match completion.provider {
            ProviderKind::OpenRouter => {
                if let Some(e) = embedding {
                    Self::OpenRouter(Self::new_rag_agent(completion, e, OpenRouter).await?)
                } else {
                    Self::OpenRouter(ProviderAgent::new(completion, OpenRouter)?)
                }
            }
            ProviderKind::Ollama => {
                if let Some(e) = embedding {
                    Self::Ollama(Self::new_rag_agent(completion, e, Ollama).await?)
                } else {
                    Self::Ollama(ProviderAgent::new(completion, Ollama)?)
                }
            }
            ProviderKind::OpenAI => {
                if let Some(e) = embedding {
                    Self::OpenAI(Self::new_rag_agent(completion, e, OpenAI).await?)
                } else {
                    Self::OpenAI(ProviderAgent::new(completion, OpenAI)?)
                }
            }
            ProviderKind::HuggingFace => {
                if let Some(e) = embedding {
                    Self::HuggingFace(Self::new_rag_agent(completion, e, HuggingFace).await?)
                } else {
                    Self::HuggingFace(ProviderAgent::new(completion, HuggingFace)?)
                }
            }
        };

        Ok(agent)
    }

    async fn new_rag_agent<P>(
        completion: &CompletionParams,
        embedding: &EmbeddingParams,
        provider: P,
    ) -> anyhow::Result<ProviderAgent<<P as AnyCompletion>::Model>>
    where
        P: AnyCompletion + AnyEmbedding + Clone,
        <P as AnyCompletion>::Model: CompletionModel + 'static,
    {
        if !embedding.collections.is_empty() {
            match embedding.provider {
                ProviderKind::OpenAI => {
                    ProviderAgent::new_with_index(completion, embedding, provider, OpenAI).await
                }
                ProviderKind::OpenRouter => {
                    ProviderAgent::new_with_index(completion, embedding, provider, OpenRouter).await
                }
                ProviderKind::Ollama => {
                    ProviderAgent::new_with_index(completion, embedding, provider, Ollama).await
                }
                ProviderKind::HuggingFace => {
                    ProviderAgent::new_with_index(completion, embedding, provider, HuggingFace)
                        .await
                }
            }
        } else {
            ProviderAgent::new(completion, provider)
        }
    }
}

#[derive(Clone)]
pub struct OpenAI;

impl AnyEmbedding for OpenAI {
    type Model = rig_core::providers::openai::EmbeddingModel;

    fn embedding_model(&self, params: &ModelParams, dim: usize) -> anyhow::Result<Self::Model> {
        let client = Self::client_completion(&params.api_key, &params.base_url)?;
        Ok(client.embedding_model_with_ndims(&params.model, dim))
    }
}

impl AnyCompletion for OpenAI {
    type Client = rig_core::providers::openai::Client;
    type Model = rig_core::providers::openai::responses_api::ResponsesCompletionModel;

    fn client_completion(api_key: &str, base_url: &str) -> anyhow::Result<Self::Client> {
        Ok(Self::Client::builder()
            .api_key(api_key)
            .base_url(base_url)
            .build()?)
    }
}

#[derive(Clone)]
pub struct Ollama;

impl AnyEmbedding for Ollama {
    type Model = rig_core::providers::ollama::EmbeddingModel;

    fn embedding_model(&self, params: &ModelParams, dim: usize) -> anyhow::Result<Self::Model> {
        let client = Self::client_completion(&params.api_key, &params.base_url)?;
        Ok(client.embedding_model_with_ndims(&params.model, dim))
    }
}

impl AnyCompletion for Ollama {
    type Client = rig_core::providers::ollama::Client;
    type Model = rig_core::providers::ollama::CompletionModel;

    fn client_completion(_: &str, base_url: &str) -> anyhow::Result<Self::Client> {
        Ok(Self::Client::builder()
            .api_key(Nothing)
            .base_url(base_url)
            .build()?)
    }
}

#[derive(Clone)]
pub struct OpenRouter;

impl AnyEmbedding for OpenRouter {
    type Model = rig_core::providers::openrouter::EmbeddingModel;

    fn embedding_model(&self, params: &ModelParams, dim: usize) -> anyhow::Result<Self::Model> {
        let client = Self::client_completion(&params.api_key, &params.base_url)?;
        Ok(client.embedding_model_with_ndims(&params.model, dim))
    }
}

impl AnyCompletion for OpenRouter {
    type Client = rig_core::providers::openrouter::Client;
    type Model = rig_core::providers::openrouter::CompletionModel;

    fn client_completion(api_key: &str, _: &str) -> anyhow::Result<Self::Client> {
        Ok(Self::Client::new(api_key)?)
    }
}

#[derive(Clone)]
pub struct HuggingFace;

impl AnyEmbedding for HuggingFace {
    type Model = rig_core::providers::openai::EmbeddingModel;

    fn embedding_model(&self, params: &ModelParams, dim: usize) -> anyhow::Result<Self::Model> {
        let client = rig_core::providers::openai::Client::builder()
            .api_key(&params.api_key)
            .base_url(&params.base_url)
            .build()?;
        Ok(client.embedding_model_with_ndims(&params.model, dim))
    }
}

impl AnyCompletion for HuggingFace {
    type Client = rig_core::providers::huggingface::Client;
    type Model = rig_core::providers::huggingface::completion::CompletionModel;

    fn client_completion(api_key: &str, _: &str) -> anyhow::Result<Self::Client> {
        Ok(Self::Client::new(api_key)?)
    }
}
