use crate::{
    conversation::ConversationManager, rag::RagManager, skill::SkillManager,
    subagent::SubagentManager,
};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    #[serde(default = "default_project_status")]
    pub status: ProjectStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub instructions_path: String,
    pub chats_dir: String,
    pub attachments_dir: String,
    pub skills_dir: String,
    pub subagents_dir: String,
    pub rag_dir: String,
    #[serde(default = "default_code_dir")]
    pub code_dir: String,
    #[serde(default = "default_tools_dir")]
    pub tools_dir: String,
    #[serde(default = "default_tool_runs_dir")]
    pub tool_runs_dir: String,
}

impl ProjectManifest {
    fn new(id: String, name: String) -> Self {
        let now = Utc::now();
        Self {
            schema_version: 1,
            id,
            name,
            status: ProjectStatus::Active,
            created_at: now,
            updated_at: now,
            instructions_path: "instructions.md".to_string(),
            chats_dir: "chats".to_string(),
            attachments_dir: "attachments".to_string(),
            skills_dir: "skills".to_string(),
            subagents_dir: "subagents".to_string(),
            rag_dir: "rag".to_string(),
            code_dir: "code".to_string(),
            tools_dir: "tools".to_string(),
            tool_runs_dir: "tool_runs".to_string(),
        }
    }

    fn summary(&self) -> ProjectSummary {
        ProjectSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            status: self.status,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub status: ProjectStatus,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub manifest: ProjectManifest,
    pub instructions: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveProjectInstructionsRequest {
    pub instructions: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProjectManager {
    root: PathBuf,
}

impl ProjectManager {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn list(&self) -> Result<Vec<ProjectSummary>> {
        fs::create_dir_all(&self.root)?;
        let mut projects = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            if !path.is_dir() {
                continue;
            }
            let manifest_path = path.join("project.yaml");
            if manifest_path.exists() {
                let manifest = self.read_manifest(&manifest_path)?;
                if path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .is_some_and(|directory_id| directory_id == manifest.id)
                {
                    projects.push(manifest.summary());
                }
            }
        }
        projects.sort_by(|left, right| {
            project_status_rank(left.status)
                .cmp(&project_status_rank(right.status))
                .then_with(|| right.updated_at.cmp(&left.updated_at))
        });
        Ok(projects)
    }

    pub fn create(&self, request: CreateProjectRequest) -> Result<ProjectDocument> {
        let name = request.name.trim();
        if name.is_empty() {
            return Err(anyhow!("El proyecto necesita un nombre"));
        }
        let id = self.unique_id(&slugify(name));
        let manifest = ProjectManifest::new(id.clone(), name.to_string());
        let root = self.path_for(&id);
        fs::create_dir_all(root.join(&manifest.chats_dir))?;
        fs::create_dir_all(root.join(&manifest.attachments_dir))?;
        fs::create_dir_all(root.join(&manifest.skills_dir))?;
        fs::create_dir_all(root.join(&manifest.subagents_dir))?;
        fs::create_dir_all(root.join(&manifest.rag_dir))?;
        fs::create_dir_all(root.join(&manifest.code_dir).join("runs"))?;
        fs::create_dir_all(root.join(&manifest.tools_dir))?;
        fs::create_dir_all(root.join(&manifest.tool_runs_dir))?;
        fs::write(
            root.join(&manifest.instructions_path),
            format!(
                "# {}\n\nContexto, límites y preferencias del proyecto.\n",
                manifest.name
            ),
        )?;
        self.save_manifest(&manifest)?;
        self.load(&id)
    }

    pub fn load(&self, id: &str) -> Result<ProjectDocument> {
        validate_id(id)?;
        let manifest = self.read_manifest_for_id(id)?;
        let instructions = fs::read_to_string(self.path_for(id).join(&manifest.instructions_path))
            .unwrap_or_default();
        Ok(ProjectDocument {
            manifest,
            instructions,
        })
    }

    pub fn save_instructions(
        &self,
        id: &str,
        request: SaveProjectInstructionsRequest,
    ) -> Result<ProjectDocument> {
        validate_id(id)?;
        let mut manifest = self.read_manifest_for_id(id)?;
        let mut instructions = request.instructions;
        if let Some(name) = request.name {
            let name = name.trim();
            if name.is_empty() {
                return Err(anyhow!("El proyecto necesita un nombre"));
            }
            if manifest.name != name {
                instructions = rename_project_heading(&instructions, &manifest.name, name);
            }
            manifest.name = name.to_string();
        }
        fs::write(
            self.path_for(id).join(&manifest.instructions_path),
            instructions.as_bytes(),
        )?;
        manifest.updated_at = Utc::now();
        self.save_manifest(&manifest)?;
        self.load(id)
    }

    pub fn archive(&self, id: &str) -> Result<ProjectDocument> {
        self.set_status(id, ProjectStatus::Archived)
    }

    pub fn restore(&self, id: &str) -> Result<ProjectDocument> {
        self.set_status(id, ProjectStatus::Active)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        validate_id(id)?;
        let path = self.path_for(id);
        if path.exists() {
            fs::remove_dir_all(path)?;
        }
        Ok(())
    }

    pub fn root_for(&self, id: &str) -> Result<PathBuf> {
        validate_id(id)?;
        let root = self.path_for(id);
        if !root.join("project.yaml").exists() {
            return Err(anyhow!("Proyecto no encontrado: {id}"));
        }
        self.read_manifest_for_id(id)?;
        Ok(root)
    }

    pub fn conversation_manager(&self, id: &str) -> Result<ConversationManager> {
        Ok(ConversationManager::new(
            self.root_for(id)?
                .join("chats")
                .to_string_lossy()
                .to_string(),
        ))
    }

    pub fn skill_manager(&self, id: &str) -> Result<SkillManager> {
        Ok(SkillManager::new(
            self.root_for(id)?
                .join("skills")
                .to_string_lossy()
                .to_string(),
        ))
    }

    pub fn subagent_manager(&self, id: &str) -> Result<SubagentManager> {
        Ok(SubagentManager::new(
            self.root_for(id)?
                .join("subagents")
                .to_string_lossy()
                .to_string(),
        ))
    }

    pub fn rag_manager(&self, id: &str) -> Result<RagManager> {
        Ok(RagManager::new(self.root_for(id)?))
    }

    fn set_status(&self, id: &str, status: ProjectStatus) -> Result<ProjectDocument> {
        validate_id(id)?;
        let mut manifest = self.read_manifest_for_id(id)?;
        manifest.status = status;
        manifest.updated_at = Utc::now();
        self.save_manifest(&manifest)?;
        self.load(id)
    }

    fn save_manifest(&self, manifest: &ProjectManifest) -> Result<()> {
        fs::create_dir_all(self.path_for(&manifest.id))?;
        fs::write(
            self.path_for(&manifest.id).join("project.yaml"),
            serde_yaml::to_string(manifest)?,
        )?;
        Ok(())
    }

    fn read_manifest_for_id(&self, id: &str) -> Result<ProjectManifest> {
        let manifest = self.read_manifest(&self.path_for(id).join("project.yaml"))?;
        if manifest.id != id {
            return Err(anyhow!(
                "El id del manifiesto no coincide con el directorio del proyecto"
            ));
        }
        Ok(manifest)
    }

    fn read_manifest(&self, path: &Path) -> Result<ProjectManifest> {
        let manifest: ProjectManifest = serde_yaml::from_str(&fs::read_to_string(path)?)?;
        if manifest.schema_version != 1 {
            return Err(anyhow!(
                "schema_version de proyecto no soportado: {}",
                manifest.schema_version
            ));
        }
        validate_id(&manifest.id)?;
        validate_project_entry(&manifest.instructions_path, "instructions_path")?;
        validate_project_entry(&manifest.chats_dir, "chats_dir")?;
        validate_project_entry(&manifest.attachments_dir, "attachments_dir")?;
        validate_project_entry(&manifest.skills_dir, "skills_dir")?;
        validate_project_entry(&manifest.subagents_dir, "subagents_dir")?;
        validate_project_entry(&manifest.rag_dir, "rag_dir")?;
        validate_project_entry(&manifest.code_dir, "code_dir")?;
        validate_project_entry(&manifest.tools_dir, "tools_dir")?;
        validate_project_entry(&manifest.tool_runs_dir, "tool_runs_dir")?;
        Ok(manifest)
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(id)
    }

    fn unique_id(&self, base: &str) -> String {
        let normalized = if base.is_empty() { "project" } else { base };
        let mut candidate = normalized.to_string();
        let mut index = 2;
        while self.path_for(&candidate).exists() {
            candidate = format!("{normalized}_{index}");
            index += 1;
        }
        candidate
    }
}

fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || !id.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
    {
        return Err(anyhow!(
            "id debe usar solo minúsculas ASCII, números y guiones bajos"
        ));
    }
    Ok(())
}

fn validate_project_entry(value: &str, field: &str) -> Result<()> {
    let path = Path::new(value);
    let mut components = path.components();
    let Some(component) = components.next() else {
        return Err(anyhow!("{field} no puede estar vacío"));
    };
    if components.next().is_some() || !matches!(component, Component::Normal(_)) {
        return Err(anyhow!(
            "{field} debe ser un nombre relativo simple dentro del proyecto"
        ));
    }
    Ok(())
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

fn default_code_dir() -> String {
    "code".to_string()
}

fn default_tools_dir() -> String {
    "tools".to_string()
}

fn default_tool_runs_dir() -> String {
    "tool_runs".to_string()
}

fn default_project_status() -> ProjectStatus {
    ProjectStatus::Active
}

fn project_status_rank(status: ProjectStatus) -> u8 {
    match status {
        ProjectStatus::Active => 0,
        ProjectStatus::Archived => 1,
    }
}

fn rename_project_heading(instructions: &str, previous_name: &str, next_name: &str) -> String {
    let previous_heading = format!("# {previous_name}");
    let Some(rest) = instructions.strip_prefix(&previous_heading) else {
        return instructions.to_string();
    };
    if rest.is_empty() || rest.starts_with('\n') || rest.starts_with("\r\n") {
        return format!("# {next_name}{rest}");
    }
    instructions.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("hestia-project-test-{}", Uuid::new_v4()))
    }

    #[test]
    fn load_rejects_manifest_paths_outside_project_format() {
        let root = temp_root();
        let project_root = root.join("alpha");
        fs::create_dir_all(&project_root).unwrap();
        let mut manifest = ProjectManifest::new("alpha".to_string(), "Alpha".to_string());
        manifest.instructions_path = "../secret.md".to_string();
        fs::write(
            project_root.join("project.yaml"),
            serde_yaml::to_string(&manifest).unwrap(),
        )
        .unwrap();

        let manager = ProjectManager::new(&root);
        let error = manager.load("alpha").unwrap_err().to_string();
        assert!(error.contains("instructions_path"));

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn load_rejects_manifest_id_mismatch() {
        let root = temp_root();
        let project_root = root.join("alpha");
        fs::create_dir_all(&project_root).unwrap();
        let manifest = ProjectManifest::new("beta".to_string(), "Beta".to_string());
        fs::write(
            project_root.join("project.yaml"),
            serde_yaml::to_string(&manifest).unwrap(),
        )
        .unwrap();

        let manager = ProjectManager::new(&root);
        let error = manager.load("alpha").unwrap_err().to_string();
        assert!(error.contains("no coincide"));

        fs::remove_dir_all(root).ok();
    }
}
