use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use lopdf::Document;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::HashSet,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};
use uuid::Uuid;

const EMBEDDING_DIMENSIONS: usize = 256;
const CHUNK_TARGET_CHARS: usize = 1_200;
const CHUNK_OVERLAP_CHARS: usize = 160;
const MAX_ATTACHMENT_BYTES: u64 = 20 * 1024 * 1024;
const MAX_ATTACHMENT_TEXT_CHARS: usize = 250_000;
const MAX_ATTACHMENT_CHUNKS: usize = 250;
const MAX_ATTACHMENTS_PER_PROJECT: usize = 100;
const MAX_RAG_TOTAL_CHUNKS: usize = 1_000;
const MAX_PDF_PAGES: usize = 80;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddAttachmentRequest {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentMetadata {
    pub id: String,
    pub file_name: String,
    pub source_path: String,
    pub stored_path: String,
    pub added_at: DateTime<Utc>,
    pub size_bytes: u64,
    pub text_chars: usize,
    pub chunk_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AttachmentManifest {
    pub attachments: Vec<AttachmentMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagIndex {
    pub built_at: DateTime<Utc>,
    pub embedding_model: String,
    pub chunk_count: usize,
    pub chunks: Vec<IndexedChunk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexedChunk {
    pub source_id: String,
    pub source_path: String,
    pub chunk_id: String,
    pub text: String,
    pub page: Option<u32>,
    pub start_char: usize,
    pub end_char: usize,
    pub embedding: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalRequest {
    pub query: String,
    #[serde(default = "default_max_chunks")]
    pub max_chunks: usize,
    #[serde(default)]
    pub min_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievedContext {
    pub source_id: String,
    pub source_path: String,
    pub chunk_id: String,
    pub score: f32,
    pub text: String,
    pub page: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct RagManager {
    project_root: PathBuf,
}

impl RagManager {
    pub fn new(project_root: impl Into<PathBuf>) -> Self {
        Self {
            project_root: project_root.into(),
        }
    }

    pub fn list_attachments(&self) -> Result<Vec<AttachmentMetadata>> {
        Ok(self.load_manifest()?.attachments)
    }

    pub fn add_attachment(&self, request: AddAttachmentRequest) -> Result<AttachmentMetadata> {
        let source = PathBuf::from(request.path.trim());
        if !source.is_file() {
            return Err(anyhow!("El adjunto no existe o no es un archivo"));
        }
        let source = source
            .canonicalize()
            .context("No se pudo resolver la ruta del adjunto")?;
        let metadata = validate_attachment_source(&source)?;
        let text = extract_text(&source)?;
        ensure_text_budget(&text)?;
        let chunks = split_text(&text);
        if chunks.len() > MAX_ATTACHMENT_CHUNKS {
            return Err(anyhow!(
                "Adjunto demasiado grande para indexar: {} chunks; máximo {MAX_ATTACHMENT_CHUNKS}",
                chunks.len()
            ));
        }

        fs::create_dir_all(self.attachments_dir())?;
        let file_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .map(sanitize_file_name)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| anyhow!("Nombre de archivo inválido"))?;
        let stored_name = self.unique_attachment_name(&file_name);
        let stored_path = self.attachments_dir().join(&stored_name);
        fs::copy(&source, &stored_path)?;

        let attachment = AttachmentMetadata {
            id: Uuid::new_v4().to_string(),
            file_name: stored_name,
            source_path: source.to_string_lossy().to_string(),
            stored_path: stored_path.to_string_lossy().to_string(),
            added_at: Utc::now(),
            size_bytes: metadata.len(),
            text_chars: text.chars().count(),
            chunk_count: chunks.len(),
        };

        let mut manifest = self.load_manifest()?;
        manifest
            .attachments
            .retain(|item| item.stored_path != attachment.stored_path);
        if manifest.attachments.len() >= MAX_ATTACHMENTS_PER_PROJECT {
            return Err(anyhow!(
                "Demasiados adjuntos en el proyecto: máximo {MAX_ATTACHMENTS_PER_PROJECT}"
            ));
        }
        manifest.attachments.push(attachment.clone());
        self.save_manifest(&manifest)?;
        self.build_index()?;
        Ok(attachment)
    }

    pub fn add_uploaded_attachment(
        &self,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<AttachmentMetadata> {
        if bytes.is_empty() {
            return Err(anyhow!("El adjunto está vacío"));
        }
        if bytes.len() as u64 > MAX_ATTACHMENT_BYTES {
            return Err(anyhow!(
                "Adjunto demasiado grande: {} bytes; máximo {MAX_ATTACHMENT_BYTES}",
                bytes.len()
            ));
        }

        let file_name = sanitize_file_name(file_name);
        if file_name.is_empty() {
            return Err(anyhow!("Nombre de archivo inválido"));
        }
        ensure_supported_attachment_extension(Path::new(&file_name))?;

        let manifest = self.load_manifest()?;
        if manifest.attachments.len() >= MAX_ATTACHMENTS_PER_PROJECT {
            return Err(anyhow!(
                "Demasiados adjuntos en el proyecto: máximo {MAX_ATTACHMENTS_PER_PROJECT}"
            ));
        }

        fs::create_dir_all(self.attachments_dir())?;
        let stored_name = self.unique_attachment_name(&file_name);
        let stored_path = self.attachments_dir().join(&stored_name);
        fs::write(&stored_path, bytes)?;

        match self.record_stored_attachment(
            stored_name,
            stored_path.clone(),
            format!("upload:{file_name}"),
        ) {
            Ok(attachment) => Ok(attachment),
            Err(error) => {
                let _ = fs::remove_file(&stored_path);
                Err(error)
            }
        }
    }

    pub fn delete_attachment(&self, attachment_id: &str) -> Result<AttachmentMetadata> {
        let mut manifest = self.load_manifest()?;
        let Some(index) = manifest
            .attachments
            .iter()
            .position(|attachment| attachment.id == attachment_id)
        else {
            return Err(anyhow!("Adjunto no encontrado"));
        };

        let attachment = manifest.attachments.remove(index);
        self.remove_stored_attachment_file(&attachment)?;
        self.save_manifest(&manifest)?;
        self.build_index()?;
        Ok(attachment)
    }

    pub fn build_index(&self) -> Result<RagIndex> {
        fs::create_dir_all(self.rag_dir())?;
        let manifest = self.load_manifest()?;
        let mut chunks = Vec::new();

        for attachment in manifest.attachments {
            let text = extract_text(Path::new(&attachment.stored_path))
                .with_context(|| format!("No se pudo extraer texto de {}", attachment.file_name))?;
            ensure_text_budget(&text)?;
            let attachment_chunks = split_text(&text);
            if attachment_chunks.len() > MAX_ATTACHMENT_CHUNKS {
                return Err(anyhow!(
                    "{} supera el máximo de {MAX_ATTACHMENT_CHUNKS} chunks",
                    attachment.file_name
                ));
            }
            if chunks.len() + attachment_chunks.len() > MAX_RAG_TOTAL_CHUNKS {
                return Err(anyhow!(
                    "Índice RAG demasiado grande: máximo {MAX_RAG_TOTAL_CHUNKS} chunks por proyecto"
                ));
            }
            for (index, chunk) in attachment_chunks.into_iter().enumerate() {
                let chunk_id = format!("chunk_{index:05}");
                chunks.push(IndexedChunk {
                    source_id: attachment.id.clone(),
                    source_path: format!("attachments/{}", attachment.file_name),
                    chunk_id,
                    page: None,
                    start_char: chunk.start_char,
                    end_char: chunk.end_char,
                    embedding: embed_text(&chunk.text),
                    text: chunk.text,
                });
            }
        }

        let index = RagIndex {
            built_at: Utc::now(),
            embedding_model: "local_lexical_hash_v1".to_string(),
            chunk_count: chunks.len(),
            chunks,
        };
        fs::write(self.index_path(), serde_json::to_vec_pretty(&index)?)?;
        Ok(index)
    }

    pub fn retrieve(&self, request: RetrievalRequest) -> Result<Vec<RetrievedContext>> {
        if request.query.trim().is_empty() {
            return Ok(Vec::new());
        }

        let index = self.load_or_build_index()?;
        let query_embedding = embed_text(&request.query);
        let query_terms = tokenize(&request.query).into_iter().collect::<HashSet<_>>();
        let mut scored = index
            .chunks
            .into_iter()
            .map(|chunk| {
                let lexical_overlap = token_overlap(&query_terms, &chunk.text);
                let score = cosine_similarity(&query_embedding, &chunk.embedding) + lexical_overlap;
                (score, chunk)
            })
            .filter(|(score, _)| *score >= request.min_score)
            .collect::<Vec<_>>();

        scored.sort_by(|(left_score, left), (right_score, right)| {
            right_score
                .partial_cmp(left_score)
                .unwrap_or(Ordering::Equal)
                .then_with(|| left.source_path.cmp(&right.source_path))
        });

        Ok(scored
            .into_iter()
            .take(request.max_chunks.max(1).min(12))
            .map(|(score, chunk)| RetrievedContext {
                source_id: chunk.source_id,
                source_path: chunk.source_path,
                chunk_id: chunk.chunk_id,
                score,
                text: chunk.text,
                page: chunk.page,
            })
            .collect())
    }

    fn load_or_build_index(&self) -> Result<RagIndex> {
        if self.index_path().exists() {
            return Ok(serde_json::from_str(&fs::read_to_string(
                self.index_path(),
            )?)?);
        }
        self.build_index()
    }

    fn load_manifest(&self) -> Result<AttachmentManifest> {
        fs::create_dir_all(self.rag_dir())?;
        if !self.attachments_manifest_path().exists() {
            return Ok(AttachmentManifest::default());
        }
        Ok(serde_json::from_str(&fs::read_to_string(
            self.attachments_manifest_path(),
        )?)?)
    }

    fn save_manifest(&self, manifest: &AttachmentManifest) -> Result<()> {
        fs::create_dir_all(self.rag_dir())?;
        fs::write(
            self.attachments_manifest_path(),
            serde_json::to_vec_pretty(manifest)?,
        )?;
        Ok(())
    }

    fn unique_attachment_name(&self, file_name: &str) -> String {
        let path = Path::new(file_name);
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("file");
        let extension = path.extension().and_then(|value| value.to_str());
        let mut index = 1;
        let mut candidate = file_name.to_string();
        while self.attachments_dir().join(&candidate).exists() {
            candidate = match extension {
                Some(extension) => format!("{stem}_{index}.{extension}"),
                None => format!("{stem}_{index}"),
            };
            index += 1;
        }
        candidate
    }

    fn attachments_dir(&self) -> PathBuf {
        self.project_root.join("attachments")
    }

    fn rag_dir(&self) -> PathBuf {
        self.project_root.join("rag")
    }

    fn index_path(&self) -> PathBuf {
        self.rag_dir().join("index.json")
    }

    fn attachments_manifest_path(&self) -> PathBuf {
        self.rag_dir().join("attachments.json")
    }

    fn remove_stored_attachment_file(&self, attachment: &AttachmentMetadata) -> Result<()> {
        let stored_path = PathBuf::from(&attachment.stored_path);
        if !stored_path.exists() {
            return Ok(());
        }

        let attachments_dir = self.attachments_dir().canonicalize().with_context(|| {
            format!(
                "No se pudo resolver la carpeta de adjuntos para eliminar {}",
                attachment.file_name
            )
        })?;
        let canonical_path = stored_path.canonicalize().with_context(|| {
            format!(
                "No se pudo resolver el adjunto almacenado {}",
                attachment.file_name
            )
        })?;
        if !canonical_path.starts_with(&attachments_dir) {
            return Err(anyhow!(
                "Ruta de adjunto fuera de la carpeta del proyecto: {}",
                attachment.file_name
            ));
        }
        fs::remove_file(canonical_path)?;
        Ok(())
    }

    fn record_stored_attachment(
        &self,
        stored_name: String,
        stored_path: PathBuf,
        source_path: String,
    ) -> Result<AttachmentMetadata> {
        let text = extract_text(&stored_path)?;
        ensure_text_budget(&text)?;
        let chunks = split_text(&text);
        if chunks.len() > MAX_ATTACHMENT_CHUNKS {
            return Err(anyhow!(
                "Adjunto demasiado grande para indexar: {} chunks; máximo {MAX_ATTACHMENT_CHUNKS}",
                chunks.len()
            ));
        }
        let metadata = fs::metadata(&stored_path)?;
        let attachment = AttachmentMetadata {
            id: Uuid::new_v4().to_string(),
            file_name: stored_name,
            source_path,
            stored_path: stored_path.to_string_lossy().to_string(),
            added_at: Utc::now(),
            size_bytes: metadata.len(),
            text_chars: text.chars().count(),
            chunk_count: chunks.len(),
        };

        let mut manifest = self.load_manifest()?;
        manifest
            .attachments
            .retain(|item| item.stored_path != attachment.stored_path);
        if manifest.attachments.len() >= MAX_ATTACHMENTS_PER_PROJECT {
            return Err(anyhow!(
                "Demasiados adjuntos en el proyecto: máximo {MAX_ATTACHMENTS_PER_PROJECT}"
            ));
        }
        manifest.attachments.push(attachment.clone());
        self.save_manifest(&manifest)?;
        self.build_index()?;
        Ok(attachment)
    }
}

#[derive(Debug)]
struct TextChunk {
    text: String,
    start_char: usize,
    end_char: usize,
}

fn extract_text(path: &Path) -> Result<String> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match extension.as_str() {
        "md" | "markdown" | "txt" | "csv" | "json" => {
            validate_attachment_source(path)?;
            Ok(fs::read_to_string(path)?)
        }
        "pdf" => extract_pdf_text(path),
        other => Err(anyhow!("Formato de adjunto no soportado todavía: {other}")),
    }
}

fn extract_pdf_text(path: &Path) -> Result<String> {
    validate_attachment_source(path)?;
    let document = Document::load(path)?;
    let pages = document.get_pages().keys().copied().collect::<Vec<_>>();
    if pages.len() > MAX_PDF_PAGES {
        return Err(anyhow!(
            "PDF demasiado largo: {} páginas; máximo {MAX_PDF_PAGES}",
            pages.len()
        ));
    }
    document
        .extract_text(&pages)
        .context("No se pudo extraer texto del PDF")
}

fn validate_attachment_source(path: &Path) -> Result<fs::Metadata> {
    ensure_supported_attachment_extension(path)?;
    let metadata = fs::metadata(path)?;
    if metadata.len() > MAX_ATTACHMENT_BYTES {
        return Err(anyhow!(
            "Adjunto demasiado grande: {} bytes; máximo {MAX_ATTACHMENT_BYTES}",
            metadata.len()
        ));
    }
    Ok(metadata)
}

fn ensure_supported_attachment_extension(path: &Path) -> Result<()> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(
        extension.as_str(),
        "md" | "markdown" | "txt" | "csv" | "json" | "pdf"
    ) {
        return Err(anyhow!(
            "Formato de adjunto no soportado todavía: {extension}"
        ));
    }
    Ok(())
}

fn ensure_text_budget(text: &str) -> Result<()> {
    let text_chars = text.chars().count();
    if text_chars > MAX_ATTACHMENT_TEXT_CHARS {
        return Err(anyhow!(
            "Adjunto demasiado largo: {text_chars} caracteres; máximo {MAX_ATTACHMENT_TEXT_CHARS}"
        ));
    }
    Ok(())
}

fn split_text(text: &str) -> Vec<TextChunk> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let chars = normalized.chars().collect::<Vec<_>>();
    if chars.is_empty() {
        return Vec::new();
    }

    let mut chunks = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let mut end = (start + CHUNK_TARGET_CHARS).min(chars.len());
        if end < chars.len() {
            while end > start + CHUNK_TARGET_CHARS / 2 && !chars[end - 1].is_whitespace() {
                end -= 1;
            }
        }
        let text = chars[start..end]
            .iter()
            .collect::<String>()
            .trim()
            .to_string();
        if !text.is_empty() {
            chunks.push(TextChunk {
                text,
                start_char: start,
                end_char: end,
            });
        }
        if end == chars.len() {
            break;
        }
        start = end.saturating_sub(CHUNK_OVERLAP_CHARS);
    }
    chunks
}

fn embed_text(text: &str) -> Vec<f32> {
    let mut vector = vec![0.0_f32; EMBEDDING_DIMENSIONS];
    for token in tokenize(text) {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        token.hash(&mut hasher);
        let index = (hasher.finish() as usize) % EMBEDDING_DIMENSIONS;
        vector[index] += 1.0;
    }
    normalize(&mut vector);
    vector
}

fn normalize(vector: &mut [f32]) {
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if norm > 0.0 {
        for value in vector {
            *value /= norm;
        }
    }
}

fn cosine_similarity(left: &[f32], right: &[f32]) -> f32 {
    left.iter()
        .zip(right.iter())
        .map(|(left, right)| left * right)
        .sum::<f32>()
}

fn token_overlap(query_terms: &HashSet<String>, text: &str) -> f32 {
    if query_terms.is_empty() {
        return 0.0;
    }
    let text_terms = tokenize(text).into_iter().collect::<HashSet<_>>();
    let hits = query_terms
        .iter()
        .filter(|term| text_terms.contains(*term))
        .count();
    hits as f32 / query_terms.len() as f32
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_ascii_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| part.len() > 2)
        .map(ToOwned::to_owned)
        .collect()
}

fn sanitize_file_name(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn default_max_chunks() -> usize {
    4
}
