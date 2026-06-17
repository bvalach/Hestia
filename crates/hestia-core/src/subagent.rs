use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentDocument {
    pub frontmatter: SubagentFrontmatter,
    pub instructions: String,
    pub markdown: String,
}

impl SubagentDocument {
    pub fn new(id: String, name: String) -> Self {
        let frontmatter = SubagentFrontmatter {
            id,
            name,
            description: "Flujo declarativo sobre skills locales.".to_string(),
            inputs: vec![SubagentInput {
                id: "document".to_string(),
                input_type: "text".to_string(),
                required: true,
            }],
            steps: vec![SubagentStep {
                id: "draft".to_string(),
                skill: "writing_clear_es".to_string(),
                input: HashMap::from([("document".to_string(), "document".to_string())]),
            }],
            ..SubagentFrontmatter::default()
        };
        let instructions =
            "Describe aquí el flujo, límites y salida esperada del subagente.".to_string();
        let markdown = render_markdown(&frontmatter, &instructions).unwrap_or_default();
        Self {
            frontmatter,
            instructions,
            markdown,
        }
    }

    pub fn parse(markdown: &str) -> Result<Self> {
        let trimmed = markdown.trim_start();
        if !trimmed.starts_with("---") {
            return Err(anyhow!(
                "El subagente debe empezar con YAML frontmatter delimitado por ---"
            ));
        }

        let body_start = trimmed[3..]
            .find("\n---")
            .ok_or_else(|| anyhow!("No se encontró el cierre del frontmatter YAML"))?
            + 3;
        let yaml = &trimmed[3..body_start];
        let instructions = trimmed[body_start + 4..].trim_start().to_string();
        let frontmatter: SubagentFrontmatter = serde_yaml::from_str(yaml)?;

        frontmatter.validate()?;

        Ok(Self {
            frontmatter,
            instructions,
            markdown: markdown.to_string(),
        })
    }

    pub fn to_markdown(&self) -> Result<String> {
        render_markdown(&self.frontmatter, &self.instructions)
    }

    pub fn summary(&self) -> SubagentSummary {
        SubagentSummary {
            id: self.frontmatter.id.clone(),
            name: self.frontmatter.name.clone(),
            description: self.frontmatter.description.clone(),
            step_count: self.frontmatter.steps.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SubagentFrontmatter {
    pub r#type: String,
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub inputs: Vec<SubagentInput>,
    pub steps: Vec<SubagentStep>,
    pub tools: Vec<String>,
    pub mcp: SubagentMcp,
}

impl Default for SubagentFrontmatter {
    fn default() -> Self {
        Self {
            r#type: "subagent".to_string(),
            schema_version: 1,
            id: "new_subagent".to_string(),
            name: "Nuevo subagente".to_string(),
            description: "Flujo declarativo sobre skills locales.".to_string(),
            inputs: Vec::new(),
            steps: Vec::new(),
            tools: Vec::new(),
            mcp: SubagentMcp::default(),
        }
    }
}

impl SubagentFrontmatter {
    pub fn validate(&self) -> Result<()> {
        if self.r#type != "subagent" {
            return Err(anyhow!("type debe ser subagent"));
        }
        if self.schema_version != 1 {
            return Err(anyhow!(
                "schema_version no soportado: {}",
                self.schema_version
            ));
        }
        validate_id(&self.id)?;
        if self.name.trim().is_empty() {
            return Err(anyhow!("name no puede estar vacío"));
        }
        if self.steps.is_empty() {
            return Err(anyhow!("Un subagente necesita al menos un step"));
        }
        if self.mcp.enabled {
            return Err(anyhow!("Los subagentes v1 no ejecutan servidores MCP"));
        }
        for tool in &self.tools {
            if tool != "code_interpreter" {
                return Err(anyhow!(
                    "Herramienta de subagente no permitida en v1: {tool}"
                ));
            }
        }
        for input in &self.inputs {
            validate_id(&input.id)?;
            if input.input_type.trim().is_empty() {
                return Err(anyhow!("input.type no puede estar vacío"));
            }
        }
        for step in &self.steps {
            validate_id(&step.id)?;
            validate_id(&step.skill)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentInput {
    pub id: String,
    #[serde(rename = "type")]
    pub input_type: String,
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentStep {
    pub id: String,
    pub skill: String,
    #[serde(default)]
    pub input: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SubagentMcp {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub step_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentRunRequest {
    #[serde(default)]
    pub inputs: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentRunTrace {
    pub id: String,
    pub subagent_id: String,
    pub subagent_name: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub status: String,
    pub final_output: String,
    pub steps: Vec<SubagentStepTrace>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentStepTrace {
    pub id: String,
    pub skill_id: String,
    pub skill_name: String,
    pub input_summary: String,
    pub output_summary: String,
    pub output: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SubagentManager {
    root: PathBuf,
}

impl SubagentManager {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn ensure_ready(&self, examples_dir: impl AsRef<Path>) -> Result<()> {
        fs::create_dir_all(&self.root)?;
        if self.list()?.is_empty() {
            self.seed_from_examples(examples_dir)?;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<SubagentSummary>> {
        fs::create_dir_all(&self.root)?;
        let mut subagents = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let subagent = SubagentDocument::parse(&fs::read_to_string(path)?)?;
            subagents.push(subagent.summary());
        }
        subagents.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(subagents)
    }

    pub fn load(&self, id: &str) -> Result<SubagentDocument> {
        validate_id(id)?;
        SubagentDocument::parse(&fs::read_to_string(self.path_for(id))?)
    }

    pub fn create(&self, name: &str) -> Result<SubagentDocument> {
        let id = self.unique_id(&slugify(name));
        let subagent = SubagentDocument::new(id, name.trim().to_string());
        self.save(&subagent)
    }

    pub fn save(&self, subagent: &SubagentDocument) -> Result<SubagentDocument> {
        subagent.frontmatter.validate()?;
        fs::create_dir_all(&self.root)?;
        let markdown = subagent.to_markdown()?;
        fs::write(self.path_for(&subagent.frontmatter.id), markdown.as_bytes())?;
        let mut saved = subagent.clone();
        saved.markdown = markdown;
        Ok(saved)
    }

    pub fn duplicate(&self, id: &str) -> Result<SubagentDocument> {
        let mut subagent = self.load(id)?;
        subagent.frontmatter.id = self.unique_id(&format!("{}_copy", subagent.frontmatter.id));
        subagent.frontmatter.name = format!("{} copia", subagent.frontmatter.name);
        subagent.markdown = subagent.to_markdown()?;
        self.save(&subagent)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        validate_id(id)?;
        fs::remove_file(self.path_for(id)).with_context(|| format!("No se pudo eliminar {id}"))?;
        Ok(())
    }

    pub fn import_markdown(&self, markdown: &str) -> Result<SubagentDocument> {
        let mut subagent = SubagentDocument::parse(markdown)?;
        subagent.frontmatter.id = self.unique_id(&subagent.frontmatter.id);
        self.save(&subagent)
    }

    pub fn export_markdown(&self, id: &str) -> Result<String> {
        self.load(id)?.to_markdown()
    }

    pub fn save_trace(&self, trace: &SubagentRunTrace, project_root: &Path) -> Result<()> {
        let root = project_root.join("subagent_runs");
        fs::create_dir_all(&root)?;
        fs::write(
            root.join(format!("{}.json", trace.id)),
            serde_json::to_vec_pretty(trace)?,
        )?;
        Ok(())
    }

    fn seed_from_examples(&self, examples_dir: impl AsRef<Path>) -> Result<()> {
        let examples_dir = examples_dir.as_ref();
        if !examples_dir.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(examples_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let subagent = SubagentDocument::parse(&fs::read_to_string(path)?)?;
            if !self.path_for(&subagent.frontmatter.id).exists() {
                self.save(&subagent)?;
            }
        }
        Ok(())
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.md"))
    }

    fn unique_id(&self, base: &str) -> String {
        let normalized = if base.is_empty() { "subagent" } else { base };
        let mut candidate = normalized.to_string();
        let mut index = 2;
        while self.path_for(&candidate).exists() {
            candidate = format!("{normalized}_{index}");
            index += 1;
        }
        candidate
    }
}

fn render_markdown(frontmatter: &SubagentFrontmatter, instructions: &str) -> Result<String> {
    Ok(format!(
        "---\n{}---\n\n{}\n",
        serde_yaml::to_string(frontmatter)?,
        instructions.trim()
    ))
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

pub fn new_trace_id() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("hestia-subagent-test-{}", Uuid::new_v4()))
    }

    #[test]
    fn save_uses_validated_frontmatter_id_not_embedded_markdown_id() {
        let root = temp_root();
        let manager = SubagentManager::new(&root);
        let mut subagent = SubagentDocument::new("safe_id".to_string(), "Safe".to_string());
        subagent.markdown = r#"---
type: subagent
schema_version: 1
id: unexpected_id
name: Unexpected
description: Unexpected path
inputs: []
steps:
  - id: draft
    skill: writing_clear_es
    input: {}
tools: []
mcp:
  enabled: false
---

Unexpected body.
"#
        .to_string();

        let saved = manager.save(&subagent).unwrap();

        assert_eq!(saved.frontmatter.id, "safe_id");
        assert!(root.join("safe_id.md").exists());
        assert!(!root.join("unexpected_id.md").exists());
        assert_eq!(manager.load("safe_id").unwrap().frontmatter.id, "safe_id");

        fs::remove_dir_all(root).ok();
    }
}
