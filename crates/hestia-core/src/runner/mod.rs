use crate::{
    config::AppConfig,
    models::{RunnerHealth, RunnerState},
};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::{
    process::{Child, Command},
    sync::{Mutex, RwLock},
    time::{sleep, Duration, Instant},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartRunnerRequest {
    #[serde(default)]
    pub runner: Option<String>,
    pub model_path: String,
    pub context_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerCapability {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub endpoint: String,
    pub formats: Vec<String>,
    pub hardware: Vec<String>,
    pub features: RunnerFeatures,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerFeatures {
    pub streaming: bool,
    pub embeddings: String,
    pub tool_calling: String,
    pub thinking_control: String,
    pub context_control: bool,
    pub openai_compatible: bool,
}

pub fn runner_capabilities(config: &AppConfig) -> Vec<RunnerCapability> {
    vec![
        RunnerCapability {
            id: "llama_cpp".to_string(),
            name: "llama.cpp".to_string(),
            enabled: config.runners.llama_cpp.enabled,
            endpoint: config.runners.llama_cpp.endpoint(),
            formats: vec!["gguf".to_string()],
            hardware: vec!["cpu".to_string(), "metal".to_string(), "cuda".to_string()],
            features: RunnerFeatures {
                streaming: true,
                embeddings: "model_dependent".to_string(),
                tool_calling: "prompt_or_template_dependent".to_string(),
                thinking_control: "limited".to_string(),
                context_control: true,
                openai_compatible: true,
            },
        },
        RunnerCapability {
            id: "mlx".to_string(),
            name: "MLX".to_string(),
            enabled: config.runners.mlx.enabled,
            endpoint: config.runners.mlx.endpoint(),
            formats: vec!["mlx".to_string()],
            hardware: vec!["apple_silicon".to_string()],
            features: RunnerFeatures {
                streaming: true,
                embeddings: "model_dependent".to_string(),
                tool_calling: "model_dependent".to_string(),
                thinking_control: "model_dependent".to_string(),
                context_control: true,
                openai_compatible: true,
            },
        },
    ]
}

#[derive(Clone)]
pub struct LlamaCppRunner {
    config: Arc<RwLock<AppConfig>>,
    child: Arc<Mutex<Option<Child>>>,
    last_error: Arc<RwLock<Option<String>>>,
    client: reqwest::Client,
}

impl LlamaCppRunner {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            child: Arc::new(Mutex::new(None)),
            last_error: Arc::new(RwLock::new(None)),
            client: reqwest::Client::new(),
        }
    }

    pub async fn start(&self, request: StartRunnerRequest) -> Result<RunnerHealth> {
        self.stop().await.ok();

        let config = self.config.read().await;
        let llama = &config.runners.llama_cpp;
        if !llama.enabled {
            return Err(anyhow!(
                "El runner llama.cpp está desactivado en la configuración"
            ));
        }

        let mut command = Command::new(&llama.binary_path);
        command
            .arg("--host")
            .arg(&llama.host)
            .arg("--port")
            .arg(llama.port.to_string())
            .arg("-m")
            .arg(&request.model_path);

        if let Some(context_tokens) = request.context_tokens {
            command.arg("-c").arg(context_tokens.to_string());
        }

        if llama.gpu_layers != "auto" {
            command.arg("--n-gpu-layers").arg(&llama.gpu_layers);
        }

        if let Some(reasoning) = llama.reasoning.as_deref().filter(|value| !value.is_empty()) {
            command.arg("--reasoning").arg(reasoning);
        }

        if let Some(format) = llama
            .reasoning_format
            .as_deref()
            .filter(|value| !value.is_empty())
        {
            command.arg("--reasoning-format").arg(format);
        }

        let child = command.spawn()?;
        *self.child.lock().await = Some(child);
        *self.last_error.write().await = None;

        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let health = self.health().await;
            if health.state != RunnerState::Starting || Instant::now() >= deadline {
                return Ok(health);
            }
            sleep(Duration::from_millis(250)).await;
        }
    }

    pub async fn stop(&self) -> Result<()> {
        if let Some(mut child) = self.child.lock().await.take() {
            child.kill().await.ok();
        }
        Ok(())
    }

    pub async fn health(&self) -> RunnerHealth {
        let config = self.config.read().await;
        let endpoint = config.runners.llama_cpp.endpoint();

        let state = match self.client.get(format!("{endpoint}/health")).send().await {
            Ok(response) if response.status().is_success() => {
                *self.last_error.write().await = None;
                RunnerState::Running
            }
            Ok(response) => {
                let status = response.status();
                if status.as_u16() == 503 {
                    *self.last_error.write().await = None;
                    RunnerState::Starting
                } else {
                    *self.last_error.write().await = Some(format!("Health HTTP {status}"));
                    RunnerState::Failed
                }
            }
            Err(error) => {
                let mut child_guard = self.child.lock().await;
                if let Some(child) = child_guard.as_mut() {
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            *child_guard = None;
                            *self.last_error.write().await =
                                Some(format!("llama-server terminó con estado {status}"));
                            RunnerState::Failed
                        }
                        Ok(None) => {
                            *self.last_error.write().await = None;
                            RunnerState::Starting
                        }
                        Err(wait_error) => {
                            *self.last_error.write().await = Some(format!(
                                "No se pudo comprobar llama-server: {wait_error}; último health: {error}"
                            ));
                            RunnerState::Failed
                        }
                    }
                } else {
                    *self.last_error.write().await = None;
                    RunnerState::Stopped
                }
            }
        };
        let last_error = self.last_error.read().await.clone();

        RunnerHealth {
            runner: "llama_cpp".to_string(),
            state,
            endpoint,
            last_error,
        }
    }

    pub async fn chat_endpoint(&self) -> String {
        let config = self.config.read().await;
        format!(
            "{}/v1/chat/completions",
            config.runners.llama_cpp.endpoint()
        )
    }
}

#[derive(Clone)]
pub struct MlxRunner {
    config: Arc<RwLock<AppConfig>>,
    child: Arc<Mutex<Option<Child>>>,
    last_error: Arc<RwLock<Option<String>>>,
    client: reqwest::Client,
}

impl MlxRunner {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            child: Arc::new(Mutex::new(None)),
            last_error: Arc::new(RwLock::new(None)),
            client: reqwest::Client::new(),
        }
    }

    pub async fn start(&self, request: StartRunnerRequest) -> Result<RunnerHealth> {
        self.stop().await.ok();

        let config = self.config.read().await;
        let mlx = &config.runners.mlx;
        if !mlx.enabled {
            return Err(anyhow!(
                "El runner MLX está desactivado en la configuración"
            ));
        }

        let mut command = Command::new(&mlx.python_path);
        command
            .arg("-m")
            .arg(&mlx.server_module)
            .arg("--model")
            .arg(&request.model_path)
            .arg("--host")
            .arg(&mlx.host)
            .arg("--port")
            .arg(mlx.port.to_string());

        for arg in &mlx.extra_args {
            command.arg(arg);
        }

        let child = command.spawn()?;
        *self.child.lock().await = Some(child);
        *self.last_error.write().await = None;

        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            let health = self.health().await;
            if health.state != RunnerState::Starting || Instant::now() >= deadline {
                return Ok(health);
            }
            sleep(Duration::from_millis(300)).await;
        }
    }

    pub async fn stop(&self) -> Result<()> {
        if let Some(mut child) = self.child.lock().await.take() {
            child.kill().await.ok();
        }
        Ok(())
    }

    pub async fn health(&self) -> RunnerHealth {
        let config = self.config.read().await;
        let endpoint = config.runners.mlx.endpoint();

        let state = if endpoint_healthy(&self.client, &endpoint).await {
            *self.last_error.write().await = None;
            RunnerState::Running
        } else {
            let mut child_guard = self.child.lock().await;
            if let Some(child) = child_guard.as_mut() {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        *child_guard = None;
                        *self.last_error.write().await =
                            Some(format!("MLX server terminó con estado {status}"));
                        RunnerState::Failed
                    }
                    Ok(None) => {
                        *self.last_error.write().await = None;
                        RunnerState::Starting
                    }
                    Err(error) => {
                        *self.last_error.write().await =
                            Some(format!("No se pudo comprobar MLX server: {error}"));
                        RunnerState::Failed
                    }
                }
            } else {
                *self.last_error.write().await = None;
                RunnerState::Stopped
            }
        };
        let last_error = self.last_error.read().await.clone();

        RunnerHealth {
            runner: "mlx".to_string(),
            state,
            endpoint,
            last_error,
        }
    }

    pub async fn chat_endpoint(&self) -> String {
        let config = self.config.read().await;
        format!("{}/v1/chat/completions", config.runners.mlx.endpoint())
    }
}

async fn endpoint_healthy(client: &reqwest::Client, endpoint: &str) -> bool {
    if let Ok(response) = client.get(format!("{endpoint}/health")).send().await {
        if response.status().is_success() {
            return true;
        }
    }

    client
        .get(format!("{endpoint}/v1/models"))
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}
