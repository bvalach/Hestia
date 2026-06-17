use crate::models::ChatMessage;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationDocument {
    pub id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub messages: Vec<ChatMessage>,
}

impl ConversationDocument {
    pub fn new(title: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            created_at: now,
            updated_at: now,
            messages: Vec::new(),
        }
    }

    pub fn summary(&self) -> ConversationSummary {
        ConversationSummary {
            id: self.id.clone(),
            title: self.title.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            message_count: self.messages.len(),
            last_message: self
                .messages
                .last()
                .map(|message| abbreviate(&message.content, 96)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub message_count: usize,
    pub last_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateConversationRequest {
    pub title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConversationManager {
    root: PathBuf,
}

impl ConversationManager {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn list(&self) -> Result<Vec<ConversationSummary>> {
        fs::create_dir_all(&self.root)?;
        let mut conversations = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            conversations.push(self.read_file(&path)?.summary());
        }
        conversations.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
        Ok(conversations)
    }

    pub fn create(&self, request: CreateConversationRequest) -> Result<ConversationDocument> {
        let title = request
            .title
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| "Nuevo hilo".to_string());
        let conversation = ConversationDocument::new(title);
        self.save(&conversation)
    }

    pub fn load(&self, id: &str) -> Result<ConversationDocument> {
        validate_id(id)?;
        self.read_file(&self.path_for(id))
    }

    pub fn save(&self, conversation: &ConversationDocument) -> Result<ConversationDocument> {
        validate_id(&conversation.id)?;
        fs::create_dir_all(&self.root)?;
        let mut saved = conversation.clone();
        saved.updated_at = Utc::now();
        fs::write(self.path_for(&saved.id), serde_json::to_vec_pretty(&saved)?)?;
        Ok(saved)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        validate_id(id)?;
        let path = self.path_for(id);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    fn read_file(&self, path: &Path) -> Result<ConversationDocument> {
        Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.json"))
    }
}

fn validate_id(id: &str) -> Result<()> {
    if Uuid::parse_str(id).is_err() {
        return Err(anyhow!("id de conversación inválido"));
    }
    Ok(())
}

fn abbreviate(value: &str, max_chars: usize) -> String {
    let mut output = value.chars().take(max_chars).collect::<String>();
    if value.chars().count() > max_chars {
        output.push_str("...");
    }
    output
}
