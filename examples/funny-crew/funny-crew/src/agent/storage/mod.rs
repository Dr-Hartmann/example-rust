mod embed;
mod inmemory;
mod sqlite;

use inmemory::InMemoryProvider;
use rig_core::vector_store::{
    TopNResults, VectorSearchRequest, VectorStoreError, VectorStoreIndexDyn, request::Filter,
};
use rig_core::wasm_compat::WasmBoxedFuture;
use serde::Deserialize;
use sqlite::SqliteProvider;

pub trait AnyEmbedding: Clone {
    type Model: rig_core::embeddings::EmbeddingModel + Clone + 'static;

    fn embedding_model(&self, params: &ModelParams, dim: usize) -> anyhow::Result<Self::Model>;
}

#[derive(Debug, Deserialize, Clone)]
pub struct CollectionParams {
    // ! Обязательные поля
    pub name: String,
    pub top_k: usize,
    pub path: String,

    #[serde(default)]
    pub storage: StorageKind,
    #[serde(default)]
    pub destination: Option<String>,
    #[serde(default = "default_chunk_size")]
    pub chunk_size: usize,
    #[serde(default = "default_chunk_overlap")]
    pub chunk_overlap: usize,
}

fn default_chunk_size() -> usize {
    512
}

fn default_chunk_overlap() -> usize {
    64
}

#[derive(Debug, Clone, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StorageKind {
    #[default]
    Sqlite,
    InMemory,
    // Qdrant,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ModelParams {
    // ! Обязательное
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
}

fn default_base_url() -> String {
    "http://localhost:1234/v1".into()
}

trait StorageProvider {
    fn reindex(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        name: &str,
        destination: &str,
        // TODO - структура 2
        path: &str,
        chunk_size: usize,
        chunk_overlap: usize,
    ) -> impl Future<Output = anyhow::Result<AnyVectorIndex>>;

    fn index(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        name: &str,
        destination: &str,
    ) -> impl Future<Output = anyhow::Result<AnyVectorIndex>>;

    fn exists(destination: &str, name: &str) -> anyhow::Result<bool>;
}

impl StorageKind {
    pub async fn reindex(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        collection: &CollectionParams,
    ) -> anyhow::Result<AnyVectorIndex> {
        match self {
            StorageKind::Sqlite => {
                let dest = collection
                    .destination
                    .as_deref()
                    .unwrap_or("./vector_store.db");

                SqliteProvider
                    .reindex(
                        provider,
                        params,
                        dim,
                        &collection.name,
                        dest,
                        &collection.path,
                        collection.chunk_size,
                        collection.chunk_overlap,
                    )
                    .await
            }
            StorageKind::InMemory => {
                InMemoryProvider
                    .reindex(
                        provider,
                        params,
                        dim,
                        "",
                        "",
                        &collection.path,
                        collection.chunk_size,
                        collection.chunk_overlap,
                    )
                    .await
            }
        }
    }

    pub async fn index(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        collection: &CollectionParams,
    ) -> anyhow::Result<AnyVectorIndex> {
        match self {
            StorageKind::Sqlite => {
                let dest = collection
                    .destination
                    .as_deref()
                    .unwrap_or("./vector_store.db");

                SqliteProvider
                    .index(provider, params, dim, &collection.name, dest)
                    .await
            }
            StorageKind::InMemory => InMemoryProvider.index(provider, params, dim, "", "").await,
        }
    }

    pub fn exists(&self, destination: Option<String>, name: &str) -> anyhow::Result<bool> {
        match self {
            StorageKind::Sqlite => {
                let dest = destination.as_deref().unwrap_or("./vector_store.db");
                SqliteProvider::exists(dest, name)
            }
            StorageKind::InMemory => InMemoryProvider::exists("", ""),
        }
    }
}

pub struct AnyVectorIndex(Box<dyn VectorStoreIndexDyn + Send + Sync + 'static>);

impl AnyVectorIndex {
    pub fn new(index: Box<dyn VectorStoreIndexDyn + Send + Sync + 'static>) -> Self {
        Self(index)
    }
}

impl VectorStoreIndexDyn for AnyVectorIndex {
    fn top_n<'a>(
        &'a self,
        req: VectorSearchRequest<Filter<serde_json::Value>>,
    ) -> WasmBoxedFuture<'a, TopNResults> {
        self.0.top_n(req)
    }

    fn top_n_ids<'a>(
        &'a self,
        req: VectorSearchRequest<Filter<serde_json::Value>>,
    ) -> WasmBoxedFuture<'a, Result<Vec<(f64, String)>, VectorStoreError>> {
        self.0.top_n_ids(req)
    }
}

// impl VectorStoreIndex for AnyVectorIndex {
//     type Filter = Filter<serde_json::Value>;

//     async fn top_n<T: for<'a> serde::Deserialize<'a> + rig::wasm_compat::WasmCompatSend>(
//         &self,
//         req: VectorSearchRequest<Self::Filter>,
//     ) -> Result<Vec<(f64, String, T)>, VectorStoreError> {
//         let results = self.0.top_n(req).await?;

//         // 2. Преобразуем каждый Value в T
//         let parsed_results = results
//             .into_iter()
//             .map(|(score, id, value)| {
//                 let typed_value = serde_json::from_value::<T>(value)
//                     .map_err(|e| VectorStoreError::JsonError(e))?;
//                 Ok((score, id, typed_value))
//             })
//             .collect::<Result<Vec<_>, VectorStoreError>>()?;

//         Ok(parsed_results)
//     }

//     async fn top_n_ids(
//         &self,
//         req: VectorSearchRequest<Self::Filter>,
//     ) -> Result<Vec<(f64, String)>, VectorStoreError> {
//         self.0.top_n_ids(req).await
//     }
// }
