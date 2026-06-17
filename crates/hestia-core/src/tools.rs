use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolManifest {
    pub schema_version: u32,
    pub builtins: Vec<ToolDefinition>,
    pub mcp_servers: Vec<McpServerDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub permission: ToolPermission,
    pub input_schema: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolPermission {
    ReadOnly,
    Risky,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub read_only: bool,
    pub command: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectToolPolicy {
    pub schema_version: u32,
    pub allowed_tools: Vec<String>,
    pub allowed_mcp_servers: Vec<String>,
    pub require_confirmation_for_risky: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRunRequest {
    pub tool_id: String,
    #[serde(default)]
    pub input: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolRunStatus {
    Completed,
    Denied,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRunResult {
    pub id: String,
    pub tool_id: String,
    pub status: ToolRunStatus,
    pub output: Value,
    pub error: Option<String>,
    pub audit_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRunAudit {
    pub schema_version: u32,
    pub id: String,
    pub tool_id: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub status: ToolRunStatus,
    pub input: Value,
    pub output_summary: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ToolManager {
    path: PathBuf,
}

impl ToolManager {
    pub fn new(runtime_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: runtime_dir.into().join("tools").join("manifest.yaml"),
        }
    }

    pub fn ensure_ready(&self) -> Result<()> {
        if self.path.exists() {
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.path, serde_yaml::to_string(&ToolManifest::default())?)?;
        Ok(())
    }

    pub fn load_manifest(&self) -> Result<ToolManifest> {
        self.ensure_ready()?;
        let manifest: ToolManifest = serde_yaml::from_str(&fs::read_to_string(&self.path)?)?;
        if manifest.schema_version != 1 {
            return Err(anyhow!(
                "schema_version de manifiesto de herramientas no soportado: {}",
                manifest.schema_version
            ));
        }
        Ok(manifest)
    }

    pub fn save_manifest(&self, manifest: &ToolManifest) -> Result<ToolManifest> {
        if manifest.schema_version != 1 {
            return Err(anyhow!(
                "schema_version de manifiesto de herramientas no soportado: {}",
                manifest.schema_version
            ));
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.path, serde_yaml::to_string(manifest)?)?;
        Ok(manifest.clone())
    }

    pub fn load_policy(&self, project_root: &Path) -> Result<ProjectToolPolicy> {
        let path = policy_path(project_root);
        if !path.exists() {
            return Ok(ProjectToolPolicy::default());
        }
        let policy: ProjectToolPolicy = serde_yaml::from_str(&fs::read_to_string(&path)?)?;
        if policy.schema_version != 1 {
            return Err(anyhow!(
                "schema_version de política de herramientas no soportado: {}",
                policy.schema_version
            ));
        }
        Ok(policy)
    }

    pub fn save_policy(
        &self,
        project_root: &Path,
        policy: &ProjectToolPolicy,
    ) -> Result<ProjectToolPolicy> {
        if policy.schema_version != 1 {
            return Err(anyhow!(
                "schema_version de política de herramientas no soportado: {}",
                policy.schema_version
            ));
        }
        let path = policy_path(project_root);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_yaml::to_string(policy)?)?;
        Ok(policy.clone())
    }

    pub fn run_tool(&self, project_root: &Path, request: ToolRunRequest) -> Result<ToolRunResult> {
        let started_at = Utc::now();
        let manifest = self.load_manifest()?;
        let policy = self.load_policy(project_root)?;
        let tool = manifest
            .builtins
            .iter()
            .find(|tool| tool.id == request.tool_id)
            .ok_or_else(|| anyhow!("Herramienta no registrada: {}", request.tool_id))?;

        if !policy.allowed_tools.iter().any(|id| id == &request.tool_id) {
            return self.audit(
                project_root,
                request,
                started_at,
                ToolRunStatus::Denied,
                json!({}),
                Some("Herramienta no permitida por la política del proyecto".to_string()),
            );
        }
        if matches!(tool.permission, ToolPermission::Risky) && policy.require_confirmation_for_risky
        {
            return self.audit(
                project_root,
                request,
                started_at,
                ToolRunStatus::Denied,
                json!({}),
                Some("Las herramientas de riesgo requieren confirmación externa".to_string()),
            );
        }

        match request.tool_id.as_str() {
            "project.list_files" => {
                let output = json!({ "files": list_project_files(project_root, 240)? });
                self.audit(
                    project_root,
                    request,
                    started_at,
                    ToolRunStatus::Completed,
                    output,
                    None,
                )
            }
            "project.read_text_file" => {
                let relative_path = request
                    .input
                    .get("path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| anyhow!("Falta input.path"))?;
                let output = json!({
                    "path": relative_path,
                    "text": read_project_text_file(project_root, relative_path, 24_000)?
                });
                self.audit(
                    project_root,
                    request,
                    started_at,
                    ToolRunStatus::Completed,
                    output,
                    None,
                )
            }
            "mcp.list_servers" => {
                let output = json!({ "servers": manifest.mcp_servers });
                self.audit(
                    project_root,
                    request,
                    started_at,
                    ToolRunStatus::Completed,
                    output,
                    None,
                )
            }
            _ => self.audit(
                project_root,
                request,
                started_at,
                ToolRunStatus::Failed,
                json!({}),
                Some("Herramienta registrada pero sin ejecutor interno".to_string()),
            ),
        }
    }

    fn audit(
        &self,
        project_root: &Path,
        request: ToolRunRequest,
        started_at: DateTime<Utc>,
        status: ToolRunStatus,
        output: Value,
        error: Option<String>,
    ) -> Result<ToolRunResult> {
        let id = Uuid::new_v4().to_string();
        let audit_dir = project_root.join("tool_runs");
        fs::create_dir_all(&audit_dir)?;
        let audit_path = audit_dir.join(format!("{id}.json"));
        let output_summary = summarize_value(&output);
        let audit = ToolRunAudit {
            schema_version: 1,
            id: id.clone(),
            tool_id: request.tool_id.clone(),
            started_at,
            completed_at: Utc::now(),
            status: status.clone(),
            input: request.input,
            output_summary,
            error: error.clone(),
        };
        fs::write(&audit_path, serde_json::to_vec_pretty(&audit)?)?;
        Ok(ToolRunResult {
            id,
            tool_id: request.tool_id,
            status,
            output,
            error,
            audit_path: audit_path.to_string_lossy().to_string(),
        })
    }
}

impl Default for ToolManifest {
    fn default() -> Self {
        Self {
            schema_version: 1,
            builtins: vec![
                ToolDefinition {
                    id: "project.list_files".to_string(),
                    name: "Listar ficheros del proyecto".to_string(),
                    description: "Devuelve rutas relativas dentro del proyecto activo.".to_string(),
                    permission: ToolPermission::ReadOnly,
                    input_schema: json!({ "type": "object", "additionalProperties": false }),
                },
                ToolDefinition {
                    id: "project.read_text_file".to_string(),
                    name: "Leer fichero textual del proyecto".to_string(),
                    description:
                        "Lee un fichero textual permitido dentro del proyecto activo con límite de tamaño."
                            .to_string(),
                    permission: ToolPermission::ReadOnly,
                    input_schema: json!({
                        "type": "object",
                        "required": ["path"],
                        "properties": { "path": { "type": "string" } },
                        "additionalProperties": false
                    }),
                },
                ToolDefinition {
                    id: "mcp.list_servers".to_string(),
                    name: "Listar servidores MCP registrados".to_string(),
                    description: "Muestra los servidores MCP locales configurados, sin ejecutarlos."
                        .to_string(),
                    permission: ToolPermission::ReadOnly,
                    input_schema: json!({ "type": "object", "additionalProperties": false }),
                },
            ],
            mcp_servers: Vec::new(),
        }
    }
}

impl Default for ProjectToolPolicy {
    fn default() -> Self {
        Self {
            schema_version: 1,
            allowed_tools: vec![
                "project.list_files".to_string(),
                "project.read_text_file".to_string(),
                "mcp.list_servers".to_string(),
            ],
            allowed_mcp_servers: Vec::new(),
            require_confirmation_for_risky: true,
        }
    }
}

fn policy_path(project_root: &Path) -> PathBuf {
    project_root.join("tools").join("policy.yaml")
}

fn list_project_files(project_root: &Path, limit: usize) -> Result<Vec<String>> {
    let mut files = Vec::new();
    collect_files(project_root, project_root, &mut files, limit)?;
    files.sort();
    Ok(files)
}

fn collect_files(root: &Path, current: &Path, files: &mut Vec<String>, limit: usize) -> Result<()> {
    if files.len() >= limit {
        return Ok(());
    }
    for entry in fs::read_dir(current)? {
        if files.len() >= limit {
            break;
        }
        let path = entry?.path();
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if matches!(name, "rag" | "code" | "tool_runs") {
            continue;
        }
        if metadata.is_dir() {
            collect_files(root, &path, files, limit)?;
        } else if metadata.is_file() {
            files.push(
                path.strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .to_string(),
            );
        }
    }
    Ok(())
}

fn read_project_text_file(project_root: &Path, relative: &str, cap_chars: usize) -> Result<String> {
    let safe_relative = safe_relative_path(relative)?;
    let path = project_root.join(&safe_relative);
    let canonical_project_root = project_root.canonicalize()?;
    let canonical_path = path
        .canonicalize()
        .with_context(|| format!("No se pudo resolver {}", path.display()))?;
    if !canonical_path.starts_with(&canonical_project_root) {
        return Err(anyhow!("Ruta fuera del proyecto: {relative}"));
    }
    if !is_text_extension(&canonical_path) {
        return Err(anyhow!(
            "Sólo se leen extensiones textuales md/txt/json/csv/yaml/yml"
        ));
    }
    let text = fs::read_to_string(&canonical_path)?;
    Ok(text.chars().take(cap_chars).collect())
}

fn safe_relative_path(path: &str) -> Result<PathBuf> {
    let relative = PathBuf::from(path);
    if relative.is_absolute()
        || relative
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::RootDir))
    {
        return Err(anyhow!("Ruta relativa no permitida: {path}"));
    }
    Ok(relative)
}

fn is_text_extension(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("md" | "txt" | "json" | "csv" | "yaml" | "yml")
    )
}

fn summarize_value(value: &Value) -> String {
    let serialized = serde_json::to_string(value).unwrap_or_default();
    if serialized.chars().count() <= 220 {
        serialized
    } else {
        format!("{}...", serialized.chars().take(220).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("hestia-tools-{name}-{}", Uuid::new_v4()))
    }

    #[test]
    fn summarize_value_truncates_on_character_boundaries() {
        let value = json!({ "text": "á".repeat(220) });
        let summary = summarize_value(&value);
        assert!(summary.ends_with("..."));
    }

    #[cfg(unix)]
    #[test]
    fn list_project_files_does_not_follow_directory_symlinks() {
        let project_root = temp_root("project");
        let external_root = temp_root("external");
        fs::create_dir_all(&project_root).unwrap();
        fs::create_dir_all(&external_root).unwrap();
        fs::write(project_root.join("local.md"), "local").unwrap();
        fs::write(external_root.join("secret.md"), "secret").unwrap();
        std::os::unix::fs::symlink(&external_root, project_root.join("external")).unwrap();

        let files = list_project_files(&project_root, 240).unwrap();
        assert_eq!(files, vec!["local.md".to_string()]);

        fs::remove_dir_all(project_root).ok();
        fs::remove_dir_all(external_root).ok();
    }
}
