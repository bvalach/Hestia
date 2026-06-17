use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiLogEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub route: String,
    pub model: String,
    pub skill_id: Option<String>,
    pub stream: bool,
    pub status: String,
    pub latency_ms: u128,
}

#[derive(Debug, Clone)]
pub struct ApiLogStore {
    path: PathBuf,
}

impl ApiLogStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn append(&self, entry: ApiLogEntry) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::to_string(&entry)?)?;
        Ok(())
    }

    pub fn list_recent(&self, limit: usize) -> Result<Vec<ApiLogEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }

        let mut entries = fs::read_to_string(&self.path)?
            .lines()
            .filter_map(|line| serde_json::from_str::<ApiLogEntry>(line).ok())
            .collect::<Vec<_>>();
        entries.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));
        entries.truncate(limit);
        Ok(entries)
    }
}
