use crate::config::{AppConfig, CodeInterpreterProfile};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs as std_fs,
    path::{Component, Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
};
use tokio::{
    fs,
    io::{self, AsyncRead, AsyncReadExt},
    process::Command,
    task::JoinHandle,
    time::timeout,
};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRunRequest {
    pub purpose: String,
    pub code: String,
    #[serde(default)]
    pub project_id: Option<String>,
    pub profile: Option<String>,
    #[serde(default)]
    pub input_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeRunStatus {
    Completed,
    Failed,
    Timeout,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRunResult {
    pub run_id: String,
    pub project_id: Option<String>,
    pub status: CodeRunStatus,
    pub stdout: String,
    pub stderr: String,
    pub run_dir: String,
    pub manifest_path: String,
    pub code_path: String,
    pub stdout_path: String,
    pub stderr_path: String,
    pub input_files: Vec<String>,
    pub output_files: Vec<String>,
    pub network: String,
    pub memory: String,
    pub cpus: f32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRunSummary {
    pub run_id: String,
    pub project_id: Option<String>,
    pub purpose: String,
    pub profile: String,
    pub status: CodeRunStatus,
    pub created_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub output_files: Vec<String>,
    pub run_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRunManifest {
    pub schema_version: u32,
    pub run_id: String,
    pub project_id: Option<String>,
    pub purpose: String,
    pub profile: String,
    pub status: CodeRunStatus,
    pub created_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub code_path: String,
    pub input_dir: String,
    pub output_dir: String,
    pub stdout_path: String,
    pub stderr_path: String,
    pub input_files: Vec<String>,
    pub output_files: Vec<String>,
    pub network: String,
    pub memory: String,
    pub cpus: f32,
    pub timeout_seconds: u64,
}

struct LimitedCommandOutput {
    status: ExitStatus,
    stdout: String,
    stderr: String,
}

enum CommandRunError {
    Io(std::io::Error),
    Timeout,
}

#[derive(Clone)]
pub struct CodeInterpreter {
    config: AppConfig,
    root: PathBuf,
}

impl CodeInterpreter {
    pub fn new(config: AppConfig) -> Self {
        let root = PathBuf::from(&config.paths.runtime_dir)
            .join("code")
            .join("runs");
        Self { config, root }
    }

    pub async fn run(&self, request: CodeRunRequest) -> Result<CodeRunResult> {
        if !self.config.code_interpreter.enabled {
            return Err(anyhow!("El intérprete de código está desactivado"));
        }
        if let Some(project_id) = request.project_id.as_deref() {
            validate_id(project_id)?;
        }

        let profile_name = request
            .profile
            .as_deref()
            .unwrap_or(&self.config.code_interpreter.default_profile);
        if profile_name != "python_finance" {
            return Err(anyhow!("Perfil no soportado en v1: {profile_name}"));
        }

        let profile = self.config.code_interpreter.profiles.python_finance.clone();
        let run_id = Uuid::new_v4().to_string();
        let created_at = Utc::now();
        let run_dir = self.run_root(request.project_id.as_deref()).join(&run_id);
        let input_dir = run_dir.join("input");
        let output_dir = run_dir.join("output");
        fs::create_dir_all(&input_dir).await?;
        fs::create_dir_all(&output_dir).await?;

        let code_path = input_dir.join("main.py");
        fs::write(&code_path, &request.code).await?;
        fs::write(run_dir.join("purpose.txt"), &request.purpose).await?;
        let copied_inputs = self.copy_declared_inputs(&request, &input_dir).await?;

        let input_mount = fs::canonicalize(&input_dir).await?;
        let output_mount = fs::canonicalize(&output_dir).await?;
        let output = run_command_with_limits(
            self.command_for(&profile, &input_mount, &output_mount),
            Duration::from_secs(profile.timeout_seconds),
            self.config.code_interpreter.output_size_cap_bytes,
        )
        .await;

        let (status, stdout, stderr, output_files) = match output {
            Err(CommandRunError::Timeout) => (
                CodeRunStatus::Timeout,
                String::new(),
                "La ejecución superó el tiempo máximo configurado.".to_string(),
                Vec::new(),
            ),
            Err(CommandRunError::Io(error)) => (
                CodeRunStatus::Failed,
                String::new(),
                error.to_string(),
                Vec::new(),
            ),
            Ok(output) => {
                let output_files = collect_output_files(
                    &output_dir,
                    self.config.code_interpreter.max_output_files,
                    self.config.code_interpreter.max_output_bytes,
                );
                let status = if output.status.success() {
                    CodeRunStatus::Completed
                } else {
                    CodeRunStatus::Failed
                };
                let stdout = output.stdout;
                let stderr = output.stderr;
                match output_files {
                    Ok(files) => (status, stdout, stderr, files),
                    Err(error) => {
                        reset_output_dir(&output_dir)?;
                        (
                            CodeRunStatus::Failed,
                            stdout,
                            format!("{stderr}\nPresupuesto de salida excedido: {error}"),
                            Vec::new(),
                        )
                    }
                }
            }
        };

        let capped_stdout = cap(&stdout, self.config.code_interpreter.output_size_cap_bytes);
        let capped_stderr = cap(&stderr, self.config.code_interpreter.output_size_cap_bytes);
        let stdout_path = run_dir.join("stdout.txt");
        let stderr_path = run_dir.join("stderr.txt");
        fs::write(&stdout_path, &capped_stdout).await?;
        fs::write(&stderr_path, &capped_stderr).await?;

        let completed_at = Utc::now();
        let manifest_path = run_dir.join("manifest.json");
        let manifest = CodeRunManifest {
            schema_version: 1,
            run_id: run_id.clone(),
            project_id: request.project_id.clone(),
            purpose: request.purpose,
            profile: profile_name.to_string(),
            status: status.clone(),
            created_at,
            completed_at,
            code_path: relative_name(&run_dir, &code_path),
            input_dir: "input".to_string(),
            output_dir: "output".to_string(),
            stdout_path: "stdout.txt".to_string(),
            stderr_path: "stderr.txt".to_string(),
            input_files: copied_inputs.clone(),
            output_files: output_files.clone(),
            network: profile.network.clone(),
            memory: profile.memory.clone(),
            cpus: profile.cpus,
            timeout_seconds: profile.timeout_seconds,
        };
        fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?).await?;

        Ok(CodeRunResult {
            run_id,
            project_id: request.project_id,
            status,
            stdout: capped_stdout,
            stderr: capped_stderr,
            run_dir: run_dir.to_string_lossy().to_string(),
            manifest_path: manifest_path.to_string_lossy().to_string(),
            code_path: code_path.to_string_lossy().to_string(),
            stdout_path: stdout_path.to_string_lossy().to_string(),
            stderr_path: stderr_path.to_string_lossy().to_string(),
            input_files: copied_inputs,
            output_files,
            network: profile.network,
            memory: profile.memory,
            cpus: profile.cpus,
            timeout_seconds: profile.timeout_seconds,
        })
    }

    pub fn list_project_runs(&self, project_id: &str) -> Result<Vec<CodeRunSummary>> {
        validate_id(project_id)?;
        let runs_root = self.run_root(Some(project_id));
        if !runs_root.exists() {
            return Ok(Vec::new());
        }

        let mut summaries = Vec::new();
        for entry in std_fs::read_dir(&runs_root)? {
            let path = entry?.path();
            let manifest_path = path.join("manifest.json");
            if !manifest_path.exists() {
                continue;
            }
            let manifest: CodeRunManifest =
                serde_json::from_str(&std_fs::read_to_string(&manifest_path)?)?;
            summaries.push(CodeRunSummary {
                run_id: manifest.run_id,
                project_id: manifest.project_id,
                purpose: manifest.purpose,
                profile: manifest.profile,
                status: manifest.status,
                created_at: manifest.created_at,
                completed_at: manifest.completed_at,
                output_files: manifest.output_files,
                run_dir: path.to_string_lossy().to_string(),
            });
        }
        summaries.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(summaries)
    }

    fn run_root(&self, project_id: Option<&str>) -> PathBuf {
        match project_id {
            Some(project_id) => PathBuf::from(&self.config.paths.projects_dir)
                .join(project_id)
                .join("code")
                .join("runs"),
            None => self.root.clone(),
        }
    }

    async fn copy_declared_inputs(
        &self,
        request: &CodeRunRequest,
        input_dir: &Path,
    ) -> Result<Vec<String>> {
        let Some(project_id) = request.project_id.as_deref() else {
            if request.input_files.is_empty() {
                return Ok(Vec::new());
            }
            return Err(anyhow!(
                "Los ficheros de entrada sólo se admiten dentro de un proyecto"
            ));
        };
        if request.input_files.is_empty() {
            return Ok(Vec::new());
        }

        let project_root = PathBuf::from(&self.config.paths.projects_dir).join(project_id);
        let canonical_project_root = project_root.canonicalize().with_context(|| {
            format!(
                "No se pudo resolver el proyecto para copiar inputs: {}",
                project_root.display()
            )
        })?;
        let mut copied = Vec::new();
        for relative in &request.input_files {
            let safe_relative = safe_relative_path(relative)?;
            let source = project_root.join(&safe_relative);
            let canonical_source = source.canonicalize().with_context(|| {
                format!(
                    "No se pudo resolver el input declarado: {}",
                    source.display()
                )
            })?;
            if !canonical_source.starts_with(&canonical_project_root) {
                return Err(anyhow!("Input fuera del proyecto: {relative}"));
            }
            if !canonical_source.is_file() {
                return Err(anyhow!("Input declarado no es un fichero: {relative}"));
            }
            let target = input_dir.join(
                safe_relative
                    .file_name()
                    .ok_or_else(|| anyhow!("Input sin nombre de fichero: {relative}"))?,
            );
            fs::copy(&canonical_source, &target).await?;
            copied.push(relative.clone());
        }
        Ok(copied)
    }

    fn command_for(
        &self,
        profile: &CodeInterpreterProfile,
        input_dir: &PathBuf,
        output_dir: &PathBuf,
    ) -> Command {
        let mut command = Command::new(&self.config.code_interpreter.docker_binary);
        command.kill_on_drop(true);
        command
            .arg("run")
            .arg("--rm")
            .arg("--network")
            .arg(&profile.network)
            .arg("--memory")
            .arg(&profile.memory)
            .arg("--cpus")
            .arg(profile.cpus.to_string())
            .arg("--pids-limit")
            .arg("128")
            .arg("--cap-drop")
            .arg("ALL")
            .arg("--security-opt")
            .arg("no-new-privileges")
            .arg("--ulimit")
            .arg(format!(
                "fsize={}:{}",
                self.config.code_interpreter.max_output_bytes,
                self.config.code_interpreter.max_output_bytes
            ))
            .arg("--read-only")
            .arg("--tmpfs")
            .arg("/tmp:rw,noexec,nosuid,size=64m")
            .arg("-v")
            .arg(format!("{}:/workspace/input:ro", input_dir.display()))
            .arg("-v")
            .arg(format!("{}:/workspace/output:rw", output_dir.display()))
            .arg("-w")
            .arg("/workspace")
            .arg(&profile.image)
            .arg("python")
            .arg("/workspace/input/main.py");
        command
    }
}

fn collect_output_files(
    output_dir: &Path,
    max_files: usize,
    max_bytes: u64,
) -> Result<Vec<String>> {
    let mut files = Vec::new();
    let mut total_bytes = 0_u64;
    let mut stack = vec![output_dir.to_path_buf()];

    while let Some(directory) = stack.pop() {
        for entry in std_fs::read_dir(&directory)
            .with_context(|| format!("No se pudo leer {}", directory.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            let metadata = std_fs::symlink_metadata(&path)?;
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                stack.push(path);
                continue;
            }
            if !metadata.is_file() {
                continue;
            }
            total_bytes = total_bytes.saturating_add(metadata.len());
            if total_bytes > max_bytes {
                return Err(anyhow!(
                    "{} bytes escritos; máximo permitido {max_bytes}",
                    total_bytes
                ));
            }
            if files.len() >= max_files {
                return Err(anyhow!(
                    "{} ficheros escritos; máximo permitido {max_files}",
                    files.len() + 1
                ));
            }
            files.push(relative_name(output_dir, &path));
        }
    }
    files.sort();
    Ok(files)
}

fn reset_output_dir(output_dir: &Path) -> Result<()> {
    if output_dir.exists() {
        std_fs::remove_dir_all(output_dir)?;
    }
    std_fs::create_dir_all(output_dir)?;
    Ok(())
}

async fn run_command_with_limits(
    mut command: Command,
    timeout_duration: Duration,
    output_cap_bytes: usize,
) -> std::result::Result<LimitedCommandOutput, CommandRunError> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(CommandRunError::Io)?;
    let stdout = child.stdout.take().ok_or_else(|| {
        CommandRunError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "stdout no disponible",
        ))
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        CommandRunError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "stderr no disponible",
        ))
    })?;

    let stdout_task = tokio::spawn(read_capped_output(stdout, output_cap_bytes));
    let stderr_task = tokio::spawn(read_capped_output(stderr, output_cap_bytes));

    let status = match timeout(timeout_duration, child.wait()).await {
        Ok(result) => result.map_err(CommandRunError::Io)?,
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            let _ = stdout_task.await;
            let _ = stderr_task.await;
            return Err(CommandRunError::Timeout);
        }
    };

    let stdout = join_output_reader(stdout_task)
        .await
        .map_err(CommandRunError::Io)?;
    let stderr = join_output_reader(stderr_task)
        .await
        .map_err(CommandRunError::Io)?;

    Ok(LimitedCommandOutput {
        status,
        stdout,
        stderr,
    })
}

async fn read_capped_output<R>(mut reader: R, cap_bytes: usize) -> io::Result<String>
where
    R: AsyncRead + Unpin,
{
    let mut output = Vec::with_capacity(cap_bytes.min(8192));
    let mut buffer = [0_u8; 8192];
    let mut truncated = false;

    loop {
        let read = reader.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        let remaining = cap_bytes.saturating_sub(output.len());
        if remaining > 0 {
            let kept = remaining.min(read);
            output.extend_from_slice(&buffer[..kept]);
            truncated |= kept < read;
        } else {
            truncated = true;
        }
    }

    let mut text = String::from_utf8_lossy(&output).to_string();
    if truncated {
        text.push_str("...");
    }
    Ok(text)
}

async fn join_output_reader(handle: JoinHandle<io::Result<String>>) -> io::Result<String> {
    handle
        .await
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?
}

fn cap(value: &str, cap_bytes: usize) -> String {
    if value.len() <= cap_bytes {
        return value.to_string();
    }

    let mut end = 0;
    for (index, character) in value.char_indices() {
        let next = index + character.len_utf8();
        if next > cap_bytes {
            break;
        }
        end = next;
    }

    format!("{}...", &value[..end])
}

fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || !id.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
    {
        return Err(anyhow!(
            "id debe usar sólo minúsculas ASCII, números y guiones bajos"
        ));
    }
    Ok(())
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

fn relative_name(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .to_string()
}
