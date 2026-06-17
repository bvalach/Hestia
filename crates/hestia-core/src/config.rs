use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{env, fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub app: AppSection,
    pub paths: PathsConfig,
    pub api: ApiConfig,
    pub runners: RunnersConfig,
    pub code_interpreter: CodeInterpreterConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSection::default(),
            paths: PathsConfig::default(),
            api: ApiConfig::default(),
            runners: RunnersConfig::default(),
            code_interpreter: CodeInterpreterConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let local_path = Path::new("config/local.yaml");
        let mut config = if local_path.exists() {
            serde_yaml::from_str::<Self>(&fs::read_to_string(local_path)?)?
        } else {
            Self::default()
        };
        config.expand_paths();
        Ok(config)
    }

    pub fn skills_dir(&self) -> String {
        format!("{}/skills", self.paths.runtime_dir)
    }

    pub fn models_file(&self) -> String {
        format!("{}/models.json", self.paths.runtime_dir)
    }

    pub fn conversations_dir(&self) -> String {
        format!("{}/conversations", self.paths.runtime_dir)
    }

    pub fn api_bind_addr(&self) -> String {
        format!("{}:{}", self.api.host, self.api.port)
    }

    fn expand_paths(&mut self) {
        self.paths.models_dir = expand_home(&self.paths.models_dir);
        self.paths.projects_dir = expand_home(&self.paths.projects_dir);
        self.paths.cache_dir = expand_home(&self.paths.cache_dir);
        self.paths.logs_dir = expand_home(&self.paths.logs_dir);
        self.paths.downloads_dir = expand_home(&self.paths.downloads_dir);
        self.paths.runtime_dir = expand_home(&self.paths.runtime_dir);
        self.runners.llama_cpp.binary_path = expand_home(&self.runners.llama_cpp.binary_path);
        self.runners.mlx.python_path = expand_home(&self.runners.mlx.python_path);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSection {
    pub telemetry: bool,
    pub language: String,
}

impl Default for AppSection {
    fn default() -> Self {
        Self {
            telemetry: false,
            language: "es".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PathsConfig {
    pub models_dir: String,
    pub projects_dir: String,
    pub cache_dir: String,
    pub logs_dir: String,
    pub downloads_dir: String,
    pub runtime_dir: String,
}

impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            models_dir: "${HOME}/Hestia/models".to_string(),
            projects_dir: "${HOME}/Hestia/projects".to_string(),
            cache_dir: "${HOME}/Hestia/cache".to_string(),
            logs_dir: "${HOME}/Hestia/logs".to_string(),
            downloads_dir: "${HOME}/Hestia/downloads".to_string(),
            runtime_dir: "runtime".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub allow_lan: bool,
    pub auth_token: Option<String>,
    pub allowed_origins: Vec<String>,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            host: "127.0.0.1".to_string(),
            port: 11440,
            allow_lan: false,
            auth_token: None,
            allowed_origins: vec![
                "http://127.0.0.1:1420".to_string(),
                "http://localhost:1420".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RunnersConfig {
    pub llama_cpp: LlamaCppConfig,
    pub mlx: MlxConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LlamaCppConfig {
    pub enabled: bool,
    pub binary_path: String,
    pub host: String,
    pub port: u16,
    pub gpu_layers: String,
    pub reasoning: Option<String>,
    pub reasoning_format: Option<String>,
}

impl Default for LlamaCppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            binary_path: "${HOME}/.local/bin/llama-server".to_string(),
            host: "127.0.0.1".to_string(),
            port: 11441,
            gpu_layers: "auto".to_string(),
            reasoning: Some("auto".to_string()),
            reasoning_format: None,
        }
    }
}

impl LlamaCppConfig {
    pub fn endpoint(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MlxConfig {
    pub enabled: bool,
    pub python_path: String,
    pub server_module: String,
    pub host: String,
    pub port: u16,
    pub extra_args: Vec<String>,
}

impl Default for MlxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            python_path: "${HOME}/.local/share/hestia/mlx/bin/python".to_string(),
            server_module: "mlx_lm.server".to_string(),
            host: "127.0.0.1".to_string(),
            port: 11442,
            extra_args: Vec::new(),
        }
    }
}

impl MlxConfig {
    pub fn endpoint(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CodeInterpreterConfig {
    pub enabled: bool,
    pub docker_binary: String,
    pub default_profile: String,
    pub output_size_cap_bytes: usize,
    pub max_output_files: usize,
    pub max_output_bytes: u64,
    pub profiles: CodeInterpreterProfiles,
}

impl Default for CodeInterpreterConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            docker_binary: "docker".to_string(),
            default_profile: "python_finance".to_string(),
            output_size_cap_bytes: 65_536,
            max_output_files: 32,
            max_output_bytes: 10_485_760,
            profiles: CodeInterpreterProfiles::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CodeInterpreterProfiles {
    pub python_finance: CodeInterpreterProfile,
}

impl Default for CodeInterpreterProfiles {
    fn default() -> Self {
        Self {
            python_finance: CodeInterpreterProfile::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CodeInterpreterProfile {
    pub image: String,
    pub network: String,
    pub memory: String,
    pub cpus: f32,
    pub timeout_seconds: u64,
}

impl Default for CodeInterpreterProfile {
    fn default() -> Self {
        Self {
            image: "hestia/python-finance:local".to_string(),
            network: "none".to_string(),
            memory: "2g".to_string(),
            cpus: 2.0,
            timeout_seconds: 120,
        }
    }
}

fn expand_home(value: &str) -> String {
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    value.replace("${HOME}", &home)
}
