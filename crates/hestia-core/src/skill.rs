use crate::models::ThinkingMode;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDocument {
    pub frontmatter: SkillFrontmatter,
    pub instructions: String,
    pub markdown: String,
}

impl SkillDocument {
    pub fn new(id: String, name: String) -> Self {
        let frontmatter = SkillFrontmatter {
            id,
            name,
            description: "Nueva capacidad reutilizable.".to_string(),
            ..SkillFrontmatter::default()
        };
        let instructions =
            "Describe aquí las instrucciones del sistema para esta skill.".to_string();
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
                "La skill debe empezar con YAML frontmatter delimitado por ---"
            ));
        }

        let body_start = trimmed[3..]
            .find("\n---")
            .ok_or_else(|| anyhow!("No se encontró el cierre del frontmatter YAML"))?
            + 3;
        let yaml = &trimmed[3..body_start];
        let instructions = trimmed[body_start + 4..].trim_start().to_string();
        let frontmatter: SkillFrontmatter = serde_yaml::from_str(yaml)?;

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

    pub fn summary(&self) -> SkillSummary {
        SkillSummary {
            id: self.frontmatter.id.clone(),
            name: self.frontmatter.name.clone(),
            description: self.frontmatter.description.clone(),
            temperature: self.frontmatter.temperature,
            thinking: format!("{:?}", self.frontmatter.thinking).to_lowercase(),
            code_interpreter_enabled: self.frontmatter.code_interpreter.enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillFrontmatter {
    pub r#type: String,
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub runner: String,
    pub preferred_model: Option<String>,
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
    pub repeat_penalty: f32,
    pub thinking: ThinkingMode,
    pub response_format: String,
    pub stop_sequences: Vec<String>,
    pub retrieval: RetrievalPreference,
    pub code_interpreter: CodeInterpreterPreference,
}

impl Default for SkillFrontmatter {
    fn default() -> Self {
        Self {
            r#type: "skill".to_string(),
            schema_version: 1,
            id: "new_skill".to_string(),
            name: "Nueva skill".to_string(),
            description: "Nueva capacidad reutilizable.".to_string(),
            runner: "llama_cpp".to_string(),
            preferred_model: None,
            temperature: 0.4,
            top_p: 0.9,
            top_k: 40,
            repeat_penalty: 1.05,
            thinking: ThinkingMode::Off,
            response_format: "markdown".to_string(),
            stop_sequences: Vec::new(),
            retrieval: RetrievalPreference::default(),
            code_interpreter: CodeInterpreterPreference::default(),
        }
    }
}

impl SkillFrontmatter {
    pub fn validate(&self) -> Result<()> {
        if self.r#type != "skill" {
            return Err(anyhow!("type debe ser skill"));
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
        if !(0.0..=2.0).contains(&self.temperature) {
            return Err(anyhow!("temperature debe estar entre 0 y 2"));
        }
        if !(0.0..=1.0).contains(&self.top_p) {
            return Err(anyhow!("top_p debe estar entre 0 y 1"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RetrievalPreference {
    pub enabled: bool,
    pub max_chunks: Option<u32>,
}

impl Default for RetrievalPreference {
    fn default() -> Self {
        Self {
            enabled: false,
            max_chunks: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CodeInterpreterPreference {
    pub enabled: bool,
    pub profile: Option<String>,
}

impl Default for CodeInterpreterPreference {
    fn default() -> Self {
        Self {
            enabled: false,
            profile: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub temperature: f32,
    pub thinking: String,
    pub code_interpreter_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SkillManager {
    root: PathBuf,
}

impl SkillManager {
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

    pub fn list(&self) -> Result<Vec<SkillSummary>> {
        fs::create_dir_all(&self.root)?;
        let mut skills = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let skill = SkillDocument::parse(&fs::read_to_string(path)?)?;
            skills.push(skill.summary());
        }
        skills.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(skills)
    }

    pub fn load(&self, id: &str) -> Result<SkillDocument> {
        validate_id(id)?;
        SkillDocument::parse(&fs::read_to_string(self.path_for(id))?)
    }

    pub fn create(&self, name: &str) -> Result<SkillDocument> {
        let id = self.unique_id(&slugify(name));
        let skill = SkillDocument::new(id, name.trim().to_string());
        self.save(&skill)?;
        Ok(skill)
    }

    pub fn save(&self, skill: &SkillDocument) -> Result<SkillDocument> {
        skill.frontmatter.validate()?;
        fs::create_dir_all(&self.root)?;
        let markdown = skill.to_markdown()?;
        fs::write(self.path_for(&skill.frontmatter.id), markdown.as_bytes())?;
        let mut saved = skill.clone();
        saved.markdown = markdown;
        Ok(saved)
    }

    pub fn duplicate(&self, id: &str) -> Result<SkillDocument> {
        let mut skill = self.load(id)?;
        skill.frontmatter.id = self.unique_id(&format!("{}_copy", skill.frontmatter.id));
        skill.frontmatter.name = format!("{} copia", skill.frontmatter.name);
        self.save(&skill)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        validate_id(id)?;
        fs::remove_file(self.path_for(id)).with_context(|| format!("No se pudo eliminar {id}"))?;
        Ok(())
    }

    pub fn import_markdown(&self, markdown: &str) -> Result<SkillDocument> {
        let mut skill = SkillDocument::parse(markdown)?;
        skill.frontmatter.id = self.unique_id(&skill.frontmatter.id);
        self.save(&skill)
    }

    pub fn export_markdown(&self, id: &str) -> Result<String> {
        self.load(id)?.to_markdown()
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
            let skill = SkillDocument::parse(&fs::read_to_string(path)?)?;
            if !self.path_for(&skill.frontmatter.id).exists() {
                self.save(&skill)?;
            }
        }
        Ok(())
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.md"))
    }

    fn unique_id(&self, base: &str) -> String {
        let normalized = if base.is_empty() { "skill" } else { base };
        let mut candidate = normalized.to_string();
        let mut index = 2;
        while self.path_for(&candidate).exists() {
            candidate = format!("{normalized}_{index}");
            index += 1;
        }
        candidate
    }
}

fn render_markdown(frontmatter: &SkillFrontmatter, instructions: &str) -> Result<String> {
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
