use crate::models::ModelMetadata;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MAX_SCAN_DEPTH: usize = 8;
const MAX_SCAN_ENTRIES: usize = 10_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportModelRequest {
    pub path: String,
    pub name: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanModelsRequest {
    pub path: String,
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelScanResult {
    pub root: String,
    pub imported: usize,
    pub skipped: usize,
    pub models: Vec<ModelMetadata>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ModelManager {
    path: PathBuf,
    models_root: Option<PathBuf>,
}

impl ModelManager {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            models_root: None,
        }
    }

    pub fn with_models_root(path: impl Into<PathBuf>, models_root: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            models_root: Some(models_root.into()),
        }
    }

    pub fn list(&self) -> Result<Vec<ModelMetadata>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let mut models =
            serde_json::from_str::<Vec<ModelMetadata>>(&fs::read_to_string(&self.path)?)?;
        models.retain(|model| {
            model.local_path.as_deref().map_or(true, |local_path| {
                self.path_is_inside_models_root(Path::new(local_path))
            })
        });
        models.sort_by(|left, right| left.display_name.cmp(&right.display_name));
        Ok(models)
    }

    pub fn import(&self, request: ImportModelRequest) -> Result<ModelMetadata> {
        let requested_path = PathBuf::from(&request.path);
        if !requested_path.exists() {
            return Err(anyhow!(
                "No existe el modelo indicado: {}",
                requested_path.display()
            ));
        }
        let model_path = self.ensure_within_models_root(&requested_path)?;

        let format = request
            .format
            .as_deref()
            .map(|value| value.to_ascii_lowercase())
            .unwrap_or_else(|| infer_format(&model_path));
        if format != "gguf" && format != "mlx" {
            return Err(anyhow!("Formato no soportado: {format}. Usa GGUF o MLX"));
        }
        if format == "gguf" && !model_path.is_file() {
            return Err(anyhow!("Un modelo GGUF debe ser un archivo .gguf"));
        }
        if format == "gguf" && model_path.extension().and_then(|ext| ext.to_str()) != Some("gguf") {
            return Err(anyhow!("Un modelo GGUF debe terminar en .gguf"));
        }
        if format == "mlx" && !model_path.is_dir() {
            return Err(anyhow!("Un modelo MLX debe importarse como carpeta local"));
        }

        let metadata = fs::metadata(&model_path)?;
        let display_name = request
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| {
                model_path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("Modelo GGUF")
                    .to_string()
            });
        let local_path = model_path.to_string_lossy().to_string();
        let mut models = self.list()?;
        models.retain(|existing| existing.local_path.as_deref() != Some(local_path.as_str()));
        let id = self.unique_id(&slugify(&display_name), &models);
        let compatible_runners = if format == "mlx" {
            vec!["mlx".to_string()]
        } else {
            vec!["llama_cpp".to_string()]
        };
        let tags = if format == "mlx" {
            vec![
                "local".to_string(),
                "mlx".to_string(),
                "apple_silicon".to_string(),
            ]
        } else {
            vec!["local".to_string(), "gguf".to_string()]
        };
        let model = ModelMetadata {
            id,
            display_name,
            local_path: Some(local_path),
            source_url: None,
            source_repository: None,
            format: format.clone(),
            quantization: if format == "gguf" {
                infer_quantization(&model_path)
            } else {
                None
            },
            parameter_count: None,
            context_window: None,
            license: None,
            license_accepted: false,
            checksum: None,
            file_size: Some(metadata.len()),
            required_memory_estimate: None,
            compatible_runners,
            tags,
            notes: None,
        };
        models.push(model.clone());
        self.save(&models)?;
        Ok(model)
    }

    pub fn import_gguf(&self, request: ImportModelRequest) -> Result<ModelMetadata> {
        self.import(ImportModelRequest {
            format: Some("gguf".to_string()),
            ..request
        })
    }

    pub fn scan(&self, request: ScanModelsRequest) -> Result<ModelScanResult> {
        let requested_root = PathBuf::from(&request.path);
        if !requested_root.exists() {
            return Err(anyhow!(
                "No existe la carpeta o modelo indicado: {}",
                requested_root.display()
            ));
        }
        let root = self.ensure_within_models_root(&requested_root)?;

        let requested_format = request
            .format
            .as_deref()
            .map(|value| value.to_ascii_lowercase());
        if let Some(format) = requested_format.as_deref() {
            if format != "gguf" && format != "mlx" {
                return Err(anyhow!("Formato no soportado: {format}. Usa GGUF o MLX"));
            }
        }

        let mut candidates = Vec::new();
        let mut errors = Vec::new();
        let mut budget = DiscoveryBudget::default();
        discover_models(
            &root,
            requested_format.as_deref(),
            &mut candidates,
            &mut errors,
            0,
            &mut budget,
        );
        candidates.sort_by(|left, right| left.0.cmp(&right.0));
        candidates.dedup_by(|left, right| {
            canonical_or_original_path(&left.0) == canonical_or_original_path(&right.0)
        });

        let mut models = Vec::new();
        for (path, format) in candidates {
            match self.import(ImportModelRequest {
                path: path.to_string_lossy().to_string(),
                name: None,
                format: Some(format),
            }) {
                Ok(model) => models.push(model),
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }

        Ok(ModelScanResult {
            root: root.to_string_lossy().to_string(),
            imported: models.len(),
            skipped: errors.len(),
            models,
            errors,
        })
    }

    pub fn resolve_registered_model_path(&self, requested: &str) -> Result<String> {
        let models = self.list()?;
        if let Some(model) = models.iter().find(|model| model.id == requested) {
            let Some(local_path) = model.local_path.as_deref() else {
                return Err(anyhow!(
                    "El modelo registrado no tiene ruta local: {requested}"
                ));
            };
            return Ok(self
                .ensure_within_models_root(Path::new(local_path))?
                .to_string_lossy()
                .to_string());
        }

        let requested_path = PathBuf::from(requested);
        let canonical_request = self.ensure_within_models_root(&requested_path)?;
        let canonical_request_text = canonical_request.to_string_lossy().to_string();
        if models.iter().any(|model| {
            model.local_path.as_deref().is_some_and(|local_path| {
                canonical_or_original_path(Path::new(local_path)) == canonical_request
            })
        }) {
            return Ok(canonical_request_text);
        }

        Err(anyhow!(
            "Modelo no registrado o fuera de la biblioteca local configurada"
        ))
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let mut models = self.list()?;
        models.retain(|model| model.id != id);
        self.save(&models)
    }

    fn save(&self, models: &[ModelMetadata]) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.path, serde_json::to_vec_pretty(models)?)?;
        Ok(())
    }

    fn unique_id(&self, base: &str, models: &[ModelMetadata]) -> String {
        let normalized = if base.is_empty() { "model" } else { base };
        let mut candidate = normalized.to_string();
        let mut index = 2;
        while models.iter().any(|model| model.id == candidate) {
            candidate = format!("{normalized}_{index}");
            index += 1;
        }
        candidate
    }

    fn ensure_within_models_root(&self, path: &Path) -> Result<PathBuf> {
        let canonical_path = path.canonicalize().with_context(|| {
            format!("No se pudo resolver la ruta del modelo: {}", path.display())
        })?;
        let Some(models_root) = self.models_root.as_deref() else {
            return Ok(canonical_path);
        };
        let canonical_root = models_root.canonicalize().with_context(|| {
            format!(
                "La raíz de modelos configurada no existe o no es accesible: {}",
                models_root.display()
            )
        })?;
        if !canonical_path.starts_with(&canonical_root) {
            return Err(anyhow!(
                "Ruta fuera de la raíz de modelos configurada: {}",
                canonical_root.display()
            ));
        }
        Ok(canonical_path)
    }

    fn path_is_inside_models_root(&self, path: &Path) -> bool {
        let Some(models_root) = self.models_root.as_deref() else {
            return true;
        };
        let Ok(canonical_path) = path.canonicalize() else {
            return false;
        };
        let Ok(canonical_root) = models_root.canonicalize() else {
            return false;
        };
        canonical_path.starts_with(canonical_root)
    }
}

#[derive(Debug, Default)]
struct DiscoveryBudget {
    visited_entries: usize,
    exhausted: bool,
}

fn infer_format(path: &Path) -> String {
    if path.is_dir() {
        return "mlx".to_string();
    }
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("gguf") => "gguf".to_string(),
        _ => "unknown".to_string(),
    }
}

fn canonical_or_original_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn infer_quantization(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?.to_ascii_lowercase();
    for marker in ["q2", "q3", "q4", "q5", "q6", "q8", "f16", "bf16"] {
        if name.contains(marker) {
            return Some(marker.to_string());
        }
    }
    None
}

fn discover_models(
    path: &Path,
    requested_format: Option<&str>,
    candidates: &mut Vec<(PathBuf, String)>,
    errors: &mut Vec<String>,
    depth: usize,
    budget: &mut DiscoveryBudget,
) {
    if budget.exhausted {
        return;
    }
    budget.visited_entries += 1;
    if budget.visited_entries > MAX_SCAN_ENTRIES {
        budget.exhausted = true;
        errors.push(format!(
            "Exploración detenida: límite de {MAX_SCAN_ENTRIES} entradas alcanzado"
        ));
        return;
    }

    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    if metadata.file_type().is_symlink() {
        errors.push(format!("{}: enlace simbólico ignorado", path.display()));
        return;
    }

    if path.is_file() {
        if wants_format(requested_format, "gguf") && is_gguf_file(path) {
            candidates.push((path.to_path_buf(), "gguf".to_string()));
        }
        return;
    }

    if !path.is_dir() {
        return;
    }

    if depth >= MAX_SCAN_DEPTH {
        errors.push(format!(
            "{}: profundidad máxima de exploración alcanzada",
            path.display()
        ));
        return;
    }

    if wants_format(requested_format, "mlx") && is_mlx_model_dir(path) {
        candidates.push((path.to_path_buf(), "mlx".to_string()));
        return;
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => discover_models(
                &entry.path(),
                requested_format,
                candidates,
                errors,
                depth + 1,
                budget,
            ),
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }
}

fn wants_format(requested_format: Option<&str>, format: &str) -> bool {
    requested_format.map_or(true, |requested| requested == format)
}

fn is_gguf_file(path: &Path) -> bool {
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.to_ascii_lowercase().starts_with("mmproj"))
    {
        return false;
    }
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gguf"))
}

fn is_mlx_model_dir(path: &Path) -> bool {
    if !path.join("config.json").is_file() {
        return false;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        entry
            .path()
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("safetensors"))
    })
}

fn slugify(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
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
