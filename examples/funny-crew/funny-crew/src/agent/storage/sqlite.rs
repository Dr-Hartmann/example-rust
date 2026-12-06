use super::{AnyEmbedding, AnyVectorIndex, ModelParams, StorageProvider, embed::EmbedDocs};
use rig_core::vector_store::InsertDocuments;
use rig_sqlite::{Column, ColumnValue, SqliteVectorStore, SqliteVectorStoreTable};
use rusqlite::{Connection, ffi::sqlite3_auto_extension};
use sqlite_vec::sqlite3_vec_init;
use std::sync::RwLock;

static TABLE: RwLock<Option<String>> = RwLock::new(None);

fn init_sqlite_vec() {
    unsafe {
        let _ = sqlite3_auto_extension(Some(std::mem::transmute(sqlite3_vec_init as *const ())));
    }
}

pub struct SqliteProvider;

impl StorageProvider for SqliteProvider {
    async fn reindex(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        name: &str,
        destination: &str,
        path: &str,
        chunk_size: usize,
        chunk_overlap: usize,
    ) -> anyhow::Result<AnyVectorIndex> {
        init_sqlite_vec();

        let conn = Connection::open(destination)?;
        {
            let mut table_guard = TABLE
                .write()
                .map_err(|_| anyhow::anyhow!("Table lock poisoned"))?;
            *table_guard = Some(name.to_string());
        }

        let embedding_model = provider.embedding_model(params, dim)?;
        let vector_store: SqliteVectorStore<_, EmbedDocs> =
            SqliteVectorStore::new(conn.into(), &embedding_model).await?;

        let embeddings =
            EmbedDocs::new(embedding_model.clone(), path, chunk_size, chunk_overlap).await?;
        vector_store.insert_documents(embeddings).await?;

        let index = vector_store.index(embedding_model);
        Ok(AnyVectorIndex::new(Box::new(index)))
    }

    async fn index(
        &self,
        provider: impl AnyEmbedding,
        params: &ModelParams,
        dim: usize,
        name: &str,
        destination: &str,
    ) -> anyhow::Result<AnyVectorIndex> {
        init_sqlite_vec();

        let conn = Connection::open(destination)?;
        {
            let mut table_guard = TABLE
                .write()
                .map_err(|_| anyhow::anyhow!("Table lock poisoned"))?;
            *table_guard = Some(name.to_string());
        }

        let embedding_model = provider.embedding_model(params, dim)?;
        let vector_store: SqliteVectorStore<_, EmbedDocs> =
            SqliteVectorStore::new(conn.into(), &embedding_model).await?;
        let index = vector_store.index(embedding_model);
        Ok(AnyVectorIndex::new(Box::new(index)))
    }

    fn exists(destination: &str, name: &str) -> anyhow::Result<bool> {
        init_sqlite_vec();

        let conn = Connection::open(destination)?;
        let mut stmt = conn.prepare(
            "SELECT EXISTS(
                SELECT 1 FROM sqlite_master 
                WHERE name = ?1 OR name LIKE ?2
            )",
        )?;

        let like_pattern = format!("{}_%", name);

        let exists: bool = stmt.query_row([name, &like_pattern], |row| row.get(0))?;
        Ok(exists)
    }
}

// ! TODO: как автоматизировать аннотацией?
impl SqliteVectorStoreTable for EmbedDocs {
    fn name() -> &'static str {
        let table_guard = TABLE.read().expect("Table lock poisoned");
        let name_str = table_guard.as_deref().unwrap_or("default_table");
        Box::leak(name_str.to_string().into_boxed_str())
    }

    fn schema() -> Vec<Column> {
        vec![
            Column::new("id", "TEXT PRIMARY KEY"),
            Column::new("file_path", "TEXT"),
            Column::new("context_chunk", "TEXT"),
        ]
    }

    fn id(&self) -> String {
        self.id.to_string()
    }

    fn column_values(&self) -> Vec<(&'static str, Box<dyn ColumnValue>)> {
        vec![
            ("id", Box::new(self.id.to_string())),
            ("file_path", Box::new(self.file_path.clone())),
            ("context_chunk", Box::new(self.context_chunk.clone())),
        ]
    }
}
