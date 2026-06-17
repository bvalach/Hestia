export type ChatRole = "system" | "user" | "assistant";

export interface ChatMessage {
  role: ChatRole;
  content: string;
  reasoning?: string | null;
  archived?: boolean;
}

export interface ConversationSummary {
  id: string;
  title: string;
  created_at: string;
  updated_at: string;
  message_count: number;
  last_message: string | null;
}

export interface ConversationDocument {
  id: string;
  title: string;
  created_at: string;
  updated_at: string;
  messages: ChatMessage[];
}

export type ProjectStatus = "active" | "archived";

export interface ProjectSummary {
  id: string;
  name: string;
  status: ProjectStatus;
  updated_at: string;
}

export interface ProjectDocument {
  manifest: {
    schema_version: number;
    id: string;
    name: string;
    status: ProjectStatus;
    created_at: string;
    updated_at: string;
    instructions_path: string;
    chats_dir: string;
    attachments_dir: string;
    skills_dir: string;
    subagents_dir: string;
    rag_dir: string;
    code_dir: string;
    tools_dir: string;
    tool_runs_dir: string;
  };
  instructions: string;
}

export interface SamplingSettings {
  temperature: number;
  top_p: number;
  top_k: number;
  repeat_penalty: number;
  context_tokens: number;
  reserved_output_tokens: number;
  max_output_tokens: number;
  thinking: "off" | "balanced" | "deep";
}

export interface SkillSummary {
  id: string;
  name: string;
  description: string;
  temperature: number;
  thinking: string;
  code_interpreter_enabled: boolean;
}

export interface SkillDocument {
  frontmatter: {
    type: "skill";
    schema_version: number;
    id: string;
    name: string;
    description: string;
    runner: string;
    preferred_model: string | null;
    temperature: number;
    top_p: number;
    top_k: number;
    repeat_penalty: number;
    thinking: "off" | "balanced" | "deep";
    response_format: string;
    stop_sequences: string[];
    retrieval: {
      enabled: boolean;
      max_chunks?: number;
    };
    code_interpreter: {
      enabled: boolean;
      profile?: string;
    };
  };
  instructions: string;
  markdown: string;
}

export interface SubagentSummary {
  id: string;
  name: string;
  description: string;
  step_count: number;
}

export interface SubagentDocument {
  frontmatter: {
    type: "subagent";
    schema_version: number;
    id: string;
    name: string;
    description: string;
    inputs: Array<{
      id: string;
      type: string;
      required: boolean;
    }>;
    steps: Array<{
      id: string;
      skill: string;
      input: Record<string, string>;
    }>;
    tools: string[];
    mcp: {
      enabled: boolean;
    };
  };
  instructions: string;
  markdown: string;
}

export interface SubagentRunTrace {
  id: string;
  subagent_id: string;
  subagent_name: string;
  started_at: string;
  completed_at: string;
  status: string;
  final_output: string;
  steps: Array<{
    id: string;
    skill_id: string;
    skill_name: string;
    input_summary: string;
    output_summary: string;
    output: string;
    error: string | null;
  }>;
}

export interface AttachmentMetadata {
  id: string;
  file_name: string;
  source_path: string;
  stored_path: string;
  added_at: string;
  size_bytes: number;
  text_chars: number;
  chunk_count: number;
}

export interface RetrievedContext {
  source_id: string;
  source_path: string;
  chunk_id: string;
  score: number;
  text: string;
  page: number | null;
}

export interface RetrievalSettings {
  enabled: boolean;
  max_chunks: number;
  min_score: number;
}

export interface ApiLogEntry {
  id: string;
  timestamp: string;
  route: string;
  model: string;
  skill_id: string | null;
  stream: boolean;
  status: string;
  latency_ms: number;
}

export interface RunnerHealth {
  runner: string;
  state: "stopped" | "starting" | "running" | "failed";
  endpoint: string;
  last_error?: string | null;
}

export interface RunnerSummary {
  id: string;
  name: string;
  enabled: boolean;
  endpoint: string;
  formats: string[];
  hardware: string[];
  features: {
    streaming: boolean;
    embeddings: string;
    tool_calling: string;
    thinking_control: string;
    context_control: boolean;
    openai_compatible: boolean;
  };
  health: RunnerHealth;
  active: boolean;
}

export interface RunnerList {
  active_runner: string;
  data: RunnerSummary[];
}

export interface ModelMetadata {
  id: string;
  display_name: string;
  local_path: string | null;
  source_url: string | null;
  source_repository: string | null;
  format: string;
  quantization: string | null;
  parameter_count: string | null;
  context_window: number | null;
  license: string | null;
  license_accepted: boolean;
  checksum: string | null;
  file_size: number | null;
  required_memory_estimate: string | null;
  compatible_runners: string[];
  tags: string[];
  notes: string | null;
}

export interface ModelScanResult {
  root: string;
  imported: number;
  skipped: number;
  models: ModelMetadata[];
  errors: string[];
}

export interface CodeRunResult {
  run_id: string;
  project_id: string | null;
  status: "completed" | "failed" | "timeout";
  stdout: string;
  stderr: string;
  run_dir: string;
  manifest_path: string;
  code_path: string;
  stdout_path: string;
  stderr_path: string;
  input_files: string[];
  output_files: string[];
  network: "none";
  memory: string;
  cpus: number;
  timeout_seconds: number;
}

export interface CodeRunSummary {
  run_id: string;
  project_id: string | null;
  purpose: string;
  profile: string;
  status: "completed" | "failed" | "timeout";
  created_at: string;
  completed_at: string;
  output_files: string[];
  run_dir: string;
}

export interface ToolManifest {
  schema_version: number;
  builtins: Array<{
    id: string;
    name: string;
    description: string;
    permission: "read_only" | "risky";
    input_schema: unknown;
  }>;
  mcp_servers: Array<{
    id: string;
    name: string;
    description: string;
    enabled: boolean;
    read_only: boolean;
    command: string;
    args: string[];
  }>;
}

export interface ProjectToolPolicy {
  schema_version: number;
  allowed_tools: string[];
  allowed_mcp_servers: string[];
  require_confirmation_for_risky: boolean;
}

export interface ToolRunResult {
  id: string;
  tool_id: string;
  status: "completed" | "denied" | "failed";
  output: unknown;
  error: string | null;
  audit_path: string;
}
