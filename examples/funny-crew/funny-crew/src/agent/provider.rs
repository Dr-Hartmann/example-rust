use super::{CompletionParams, EmbeddingParams, storage::AnyEmbedding, tools::ToolKind};
use rig_core::agent::{Agent, AgentBuilder};
use rig_core::client::CompletionClient;
use rig_core::completion::{CompletionModel, Prompt};

pub struct ProviderAgent<M: CompletionModel>(pub Agent<M>);

impl<M: CompletionModel + 'static> ProviderAgent<M> {
    pub async fn prompt(&self, text: &str) -> anyhow::Result<String> {
        Ok(self.0.prompt(text).await?)
    }

    // pub async fn prompt_typed<T>(&self, text: &str) -> anyhow::Result<T>
    // where
    //     T: JsonSchema + DeserializeOwned + Send + 'static,
    // {
    //     Ok(self.0.prompt_typed(text).await?)
    // }

    pub fn new(
        completion: &CompletionParams,
        provider: impl AnyCompletion<Model = M>,
    ) -> anyhow::Result<Self> {
        let builder = provider.builder(&completion)?;
        let toolset = ToolKind::build(&completion.tools);
        Ok(Self(builder.tools(toolset).build()))
    }

    pub async fn new_with_index(
        completion: &CompletionParams,
        embedding: &EmbeddingParams,
        provider_completion: impl AnyCompletion<Model = M>,
        provider_embedding: impl AnyEmbedding,
    ) -> anyhow::Result<Self> {
        let mut builder = provider_completion.builder(&completion)?;

        for collection in &embedding.collections {
            tracing::debug!(
                "Получение Llm-индексов: {:?}, {}",
                collection.storage,
                collection.name
            );

            // let reindex = if collection
            //     .storage
            //     .exists(collection.destination.clone(), &collection.name)
            //     .context("Failed to check if collection exists")?
            // {
            //     ui.ask_user(&format!(
            //         "Коллекция '{}' уже существует. {}",
            //         collection.name, "Дозаписать коллекцию?"
            //     ))
            //     .await
            //     .context("Failed to get user input for collection overwrite")?
            // } else {
            //     false
            // };

            let reindex = !collection
                .storage
                .exists(collection.destination.clone(), &collection.name)?;

            let index = if reindex {
                collection
                    .storage
                    .reindex(
                        provider_embedding.clone(),
                        &embedding.params,
                        embedding.dim,
                        &collection,
                    )
                    .await
            } else {
                collection
                    .storage
                    .index(
                        provider_embedding.clone(),
                        &embedding.params,
                        embedding.dim,
                        &collection,
                    )
                    .await
            }?;

            builder = builder.dynamic_context(collection.top_k, index);
        }

        let toolset = ToolKind::build(&completion.tools);
        Ok(Self(builder.tools(toolset).build()))
    }
}

pub trait AnyCompletion: 'static {
    type Client: CompletionClient<CompletionModel = Self::Model>;
    type Model: CompletionModel + 'static;

    fn client_completion(api_key: &str, base_url: &str) -> anyhow::Result<Self::Client>;

    fn builder(&self, params: &CompletionParams) -> anyhow::Result<AgentBuilder<Self::Model>> {
        let client = Self::client_completion(&params.params.api_key, &params.params.base_url)?;
        let model = client.completion_model(&params.params.model);

        Ok(AgentBuilder::new(model)
            .preamble(&params.system_prompt)
            .max_tokens(params.max_tokens)
            .temperature(params.temperature)
            .default_max_turns(5))
    }
}
