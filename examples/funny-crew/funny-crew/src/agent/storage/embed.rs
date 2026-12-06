use anyhow::{Context, Result};
use rig_core::embeddings::{Embedding, EmbeddingModel, EmbeddingsBuilder};
use rig_core::loaders::{FileLoader, PdfFileLoader};
use rig_core::{Embed, OneOrMany};
use std::path::PathBuf;
use text_splitter::{ChunkConfig, TextSplitter};
use uuid::Uuid;

#[derive(Debug, Embed, serde::Deserialize, serde::Serialize, Eq, PartialEq, Clone, Default)]
pub(super) struct EmbedDocs {
    pub id: Uuid,
    pub file_path: String,
    // pub file_name: String,
    // #[embed]
    // pub content: String,
    #[embed]
    pub context_chunk: String,
}

impl EmbedDocs {
    pub async fn new<M: EmbeddingModel>(
        model: M,
        path: &str,
        chunk_size: usize,
        chunk_overlap: usize,
    ) -> Result<Vec<(Self, OneOrMany<Embedding>)>> {
        let all_docs = Self::load_from(path).context("Failed to load documents from path")?;

        if all_docs.is_empty() {
            tracing::info!("No documents found.");
            return Ok(vec![]);
        };
        tracing::info!("Found {} documents.", all_docs.len());

        let cfg = ChunkConfig::new(chunk_size)
            .with_overlap(chunk_overlap)
            .context("Failed to create chunk configuration")?;
        let splitter = TextSplitter::new(cfg);

        let documents = all_docs
            .into_iter()
            .flat_map(|(path, content)| {
                // let file_name = path.file_name().unwrap().to_string_lossy().to_string();
                let file_path = path.to_string_lossy().to_string();
                splitter
                    .chunks(&content)
                    .enumerate()
                    .map(|(_idx, chunk)| Self {
                        id: Uuid::now_v7(),
                        file_path: file_path.clone(),
                        // file_name: file_name.clone(),
                        // content: chunk.to_string(),
                        context_chunk: format!("Source: {} | Data: {}", file_path, chunk),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        tracing::info!("Creating embeddings for {} chunks...", documents.len());
        let embeddings = EmbeddingsBuilder::new(model)
            .documents(documents)
            .context("Failed to add documents to embeddings builder")?
            .build()
            .await
            .context("Failed to create embeddings")?;
        Ok(embeddings)
    }
    // https://docs.rs/rig-core/latest/rig/loaders/index.html

    fn load_from(path: &str) -> Result<Vec<(PathBuf, String)>> {
        let txts = Self::from_utf8_file(path, "*").context("Failed to load * files")?;
        // println!("{:?}", txts.iter().map(|f| &f.0).collect::<Vec<_>>());
        let pdfs = Self::from_pdf(path).context("Failed to load PDF files")?;
        let all_docs = pdfs.into_iter().chain(txts).collect();
        Ok(all_docs)
    }

    // TODO: добавить DOCX, XLSX

    fn from_utf8_file(path: &str, extention: &str) -> Result<Vec<(PathBuf, String)>> {
        let pattern = format!("{}/**/*.{}", path, extention);
        let loader = FileLoader::with_glob(pattern.leak())
            .context("Failed to create file loader with glob pattern")?
            .read_with_path()
            .ignore_errors()
            .into_iter();

        Ok(loader.collect())
    }

    fn from_pdf(path: &str) -> Result<Vec<(PathBuf, String)>> {
        let pattern = format!("{}/**/*.pdf", path);
        let loader = PdfFileLoader::with_glob(pattern.leak())
            .context("Failed to create PDF file loader with glob pattern")?
            .load_with_path()
            .ignore_errors()
            .by_page()
            .into_iter()
            .flat_map(|(path, pages)| {
                let path = PathBuf::from(path);
                pages.into_iter().filter_map(move |(idx, res)| {
                    res.ok().map(|content| {
                        let mut new_path = path.clone();
                        new_path.set_extension(format!("page{}.pdf", idx + 1));
                        (new_path, content)
                    })
                })
            });

        Ok(loader.collect())
    }
}
