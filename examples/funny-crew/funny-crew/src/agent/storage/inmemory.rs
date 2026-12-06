use super::{AnyEmbedding, AnyVectorIndex, ModelParams, StorageProvider, embed::EmbedDocs};
use rig_core::vector_store::in_memory_store::InMemoryVectorStore;

pub struct InMemoryProvider;

impl StorageProvider for InMemoryProvider {
    async fn reindex(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        _name: &str,
        _destination: &str,
        path: &str,
        chunk_size: usize,
        chunk_overlap: usize,
    ) -> anyhow::Result<AnyVectorIndex> {
        let embedding_model = provider.embedding_model(params, dim)?;

        let embeddings =
            EmbedDocs::new(embedding_model.clone(), path, chunk_size, chunk_overlap).await?;

        let vector_store = InMemoryVectorStore::from_documents(embeddings);
        let index = vector_store.index(embedding_model);
        Ok(AnyVectorIndex::new(Box::new(index)))
    }

    fn exists(_destination: &str, _name: &str) -> anyhow::Result<bool> {
        Ok(false)
    }

    async fn index(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        _name: &str,
        _destination: &str,
    ) -> anyhow::Result<AnyVectorIndex> {
        let embedding_model = provider.embedding_model(params, dim)?;
        let vector_store = InMemoryVectorStore::<EmbedDocs>::default();
        let index = vector_store.index(embedding_model);
        Ok(AnyVectorIndex::new(Box::new(index)))
    }
}
