import type {
  ApiLogEntry,
  AttachmentMetadata,
  ChatMessage,
  CodeRunResult,
  CodeRunSummary,
  ConversationDocument,
  ConversationSummary,
  ModelMetadata,
  ModelScanResult,
  ProjectToolPolicy,
  ProjectDocument,
  ProjectSummary,
  RetrievedContext,
  RetrievalSettings,
  RunnerHealth,
  RunnerList,
  SamplingSettings,
  SkillDocument,
  SkillSummary,
  SubagentDocument,
  SubagentRunTrace,
  SubagentSummary,
  ToolManifest,
  ToolRunResult
} from "./types";

const API_BASE = import.meta.env.VITE_HESTIA_API_URL ?? "http://127.0.0.1:11440";
const API_TOKEN = (import.meta.env.VITE_HESTIA_API_TOKEN ?? "").trim();
const THINK_OPEN = "<think>";
const THINK_CLOSE = "</think>";

export interface StreamChatResult {
  completed: boolean;
  finishReason: string | null;
}

function apiHeaders(headers: HeadersInit = {}): HeadersInit {
  return {
    "content-type": "application/json",
    ...(API_TOKEN ? { "x-hestia-token": API_TOKEN } : {}),
    ...headers
  };
}

function authHeaders(headers: HeadersInit = {}): HeadersInit {
  return {
    ...(API_TOKEN ? { "x-hestia-token": API_TOKEN } : {}),
    ...headers
  };
}

function createThoughtRouter(onContent: (delta: string) => void, onReasoning: (delta: string) => void) {
  let buffer = "";
  let insideReasoning = false;

  const emit = (delta: string) => {
    if (!delta) return;
    if (insideReasoning) {
      onReasoning(delta);
    } else {
      onContent(delta);
    }
  };

  const route = (delta: string) => {
    buffer += delta;

    while (buffer.length > 0) {
      const tag = insideReasoning ? THINK_CLOSE : THINK_OPEN;
      const tagIndex = buffer.indexOf(tag);

      if (tagIndex >= 0) {
        emit(buffer.slice(0, tagIndex));
        buffer = buffer.slice(tagIndex + tag.length);
        insideReasoning = !insideReasoning;
        continue;
      }

      const pendingLength = Math.min(tag.length - 1, buffer.length);
      const safeLength = buffer.length - pendingLength;
      if (safeLength === 0) return;

      emit(buffer.slice(0, safeLength));
      buffer = buffer.slice(safeLength);
    }
  };

  const flush = () => {
    emit(buffer);
    buffer = "";
  };

  return { route, flush };
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    ...init,
    headers: apiHeaders(init?.headers)
  });

  if (!response.ok) {
    const detail = await response.text();
    throw new Error(detail || `HTTP ${response.status}`);
  }

  return response.json() as Promise<T>;
}

export function getRunnerHealth(): Promise<RunnerHealth> {
  return request<RunnerHealth>("/hestia/runner/health");
}

export function listRunners(): Promise<RunnerList> {
  return request<RunnerList>("/hestia/runners");
}

export function listConversations(): Promise<ConversationSummary[]> {
  return request<ConversationSummary[]>("/hestia/conversations");
}

export function createConversation(title = "Nuevo hilo"): Promise<ConversationDocument> {
  return request<ConversationDocument>("/hestia/conversations", {
    method: "POST",
    body: JSON.stringify({ title })
  });
}

export function getConversation(id: string): Promise<ConversationDocument> {
  return request<ConversationDocument>(`/hestia/conversations/${encodeURIComponent(id)}`);
}

export function saveConversation(
  conversation: ConversationDocument
): Promise<ConversationDocument> {
  return request<ConversationDocument>(
    `/hestia/conversations/${encodeURIComponent(conversation.id)}`,
    {
      method: "PUT",
      body: JSON.stringify(conversation)
    }
  );
}

export async function deleteConversation(id: string): Promise<void> {
  const response = await fetch(`${API_BASE}/hestia/conversations/${encodeURIComponent(id)}`, {
    method: "DELETE",
    headers: apiHeaders()
  });
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function listProjects(): Promise<ProjectSummary[]> {
  return request<ProjectSummary[]>("/hestia/projects");
}

export function createProject(name: string): Promise<ProjectDocument> {
  return request<ProjectDocument>("/hestia/projects", {
    method: "POST",
    body: JSON.stringify({ name })
  });
}

export function getProject(id: string): Promise<ProjectDocument> {
  return request<ProjectDocument>(`/hestia/projects/${encodeURIComponent(id)}`);
}

export function archiveProject(id: string): Promise<ProjectDocument> {
  return request<ProjectDocument>(`/hestia/projects/${encodeURIComponent(id)}/archive`, {
    method: "POST"
  });
}

export function restoreProject(id: string): Promise<ProjectDocument> {
  return request<ProjectDocument>(`/hestia/projects/${encodeURIComponent(id)}/restore`, {
    method: "POST"
  });
}

export async function deleteProject(id: string): Promise<void> {
  const response = await fetch(`${API_BASE}/hestia/projects/${encodeURIComponent(id)}`, {
    method: "DELETE",
    headers: apiHeaders()
  });
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function saveProjectInstructions(
  id: string,
  instructions: string,
  name?: string
): Promise<ProjectDocument> {
  return request<ProjectDocument>(`/hestia/projects/${encodeURIComponent(id)}/instructions`, {
    method: "POST",
    body: JSON.stringify({ instructions, name })
  });
}

export function listProjectConversations(projectId: string): Promise<ConversationSummary[]> {
  return request<ConversationSummary[]>(
    `/hestia/projects/${encodeURIComponent(projectId)}/conversations`
  );
}

export function createProjectConversation(
  projectId: string,
  title = "Nuevo hilo"
): Promise<ConversationDocument> {
  return request<ConversationDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/conversations`,
    {
      method: "POST",
      body: JSON.stringify({ title })
    }
  );
}

export function getProjectConversation(
  projectId: string,
  conversationId: string
): Promise<ConversationDocument> {
  return request<ConversationDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/conversations/${encodeURIComponent(conversationId)}`
  );
}

export function saveProjectConversation(
  projectId: string,
  conversation: ConversationDocument
): Promise<ConversationDocument> {
  return request<ConversationDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/conversations/${encodeURIComponent(conversation.id)}`,
    {
      method: "PUT",
      body: JSON.stringify(conversation)
    }
  );
}

export async function deleteProjectConversation(
  projectId: string,
  conversationId: string
): Promise<void> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/conversations/${encodeURIComponent(conversationId)}`,
    { method: "DELETE", headers: apiHeaders() }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function listModels(): Promise<ModelMetadata[]> {
  return request<ModelMetadata[]>("/hestia/models");
}

export function importModel(path: string, name?: string, format?: "gguf" | "mlx"): Promise<ModelMetadata> {
  return request<ModelMetadata>("/hestia/models/import", {
    method: "POST",
    body: JSON.stringify({ path, name, format })
  });
}

export function scanModels(path: string, format?: "gguf" | "mlx"): Promise<ModelScanResult> {
  return request<ModelScanResult>("/hestia/models/scan", {
    method: "POST",
    body: JSON.stringify({ path, format })
  });
}

export function startRunner(
  modelPath: string,
  contextTokens: number,
  runner?: string | null
): Promise<RunnerHealth> {
  return request<RunnerHealth>("/hestia/runner/start", {
    method: "POST",
    body: JSON.stringify({ runner, model_path: modelPath, context_tokens: contextTokens })
  });
}

export async function stopRunner(): Promise<void> {
  const response = await fetch(`${API_BASE}/hestia/runner/stop`, {
    method: "POST",
    headers: apiHeaders()
  });
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function listSkills(): Promise<SkillSummary[]> {
  return request<SkillSummary[]>("/hestia/skills");
}

export function getSkill(id: string): Promise<SkillDocument> {
  return request<SkillDocument>(`/hestia/skills/${encodeURIComponent(id)}`);
}

export function saveSkill(skill: SkillDocument): Promise<SkillDocument> {
  return request<SkillDocument>(
    `/hestia/skills/${encodeURIComponent(skill.frontmatter.id)}`,
    {
      method: "PUT",
      body: JSON.stringify(skill)
    }
  );
}

export function createSkill(name: string): Promise<SkillDocument> {
  return request<SkillDocument>("/hestia/skills", {
    method: "POST",
    body: JSON.stringify({ name })
  });
}

export function duplicateSkill(id: string): Promise<SkillDocument> {
  return request<SkillDocument>(`/hestia/skills/${encodeURIComponent(id)}/duplicate`, {
    method: "POST"
  });
}

export async function exportSkill(id: string): Promise<string> {
  const response = await fetch(`${API_BASE}/hestia/skills/${encodeURIComponent(id)}/export`, {
    headers: apiHeaders()
  });
  if (!response.ok) {
    throw new Error(await response.text());
  }
  return response.text();
}

export function importSkill(markdown: string): Promise<SkillDocument> {
  return request<SkillDocument>("/hestia/skills/import", {
    method: "POST",
    body: JSON.stringify({ markdown })
  });
}

export async function deleteSkill(id: string): Promise<void> {
  const response = await fetch(`${API_BASE}/hestia/skills/${encodeURIComponent(id)}`, {
    method: "DELETE",
    headers: apiHeaders()
  });
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function listProjectSkills(projectId: string): Promise<SkillSummary[]> {
  return request<SkillSummary[]>(`/hestia/projects/${encodeURIComponent(projectId)}/skills`);
}

export function createProjectSkill(projectId: string, name: string): Promise<SkillDocument> {
  return request<SkillDocument>(`/hestia/projects/${encodeURIComponent(projectId)}/skills`, {
    method: "POST",
    body: JSON.stringify({ name })
  });
}

export function getProjectSkill(projectId: string, id: string): Promise<SkillDocument> {
  return request<SkillDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(id)}`
  );
}

export function saveProjectSkill(projectId: string, skill: SkillDocument): Promise<SkillDocument> {
  return request<SkillDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(skill.frontmatter.id)}`,
    {
      method: "PUT",
      body: JSON.stringify(skill)
    }
  );
}

export function duplicateProjectSkill(projectId: string, id: string): Promise<SkillDocument> {
  return request<SkillDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(id)}/duplicate`,
    { method: "POST" }
  );
}

export async function deleteProjectSkill(projectId: string, id: string): Promise<void> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(id)}`,
    { method: "DELETE", headers: apiHeaders() }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function importProjectSkill(projectId: string, markdown: string): Promise<SkillDocument> {
  return request<SkillDocument>(`/hestia/projects/${encodeURIComponent(projectId)}/skills/import`, {
    method: "POST",
    body: JSON.stringify({ markdown })
  });
}

export async function exportProjectSkill(projectId: string, id: string): Promise<string> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(id)}/export`,
    { headers: apiHeaders() }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
  return response.text();
}

export function listProjectSubagents(projectId: string): Promise<SubagentSummary[]> {
  return request<SubagentSummary[]>(`/hestia/projects/${encodeURIComponent(projectId)}/subagents`);
}

export function createProjectSubagent(projectId: string, name: string): Promise<SubagentDocument> {
  return request<SubagentDocument>(`/hestia/projects/${encodeURIComponent(projectId)}/subagents`, {
    method: "POST",
    body: JSON.stringify({ name })
  });
}

export function getProjectSubagent(projectId: string, id: string): Promise<SubagentDocument> {
  return request<SubagentDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(id)}`
  );
}

export function saveProjectSubagent(
  projectId: string,
  subagent: SubagentDocument
): Promise<SubagentDocument> {
  return request<SubagentDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(subagent.frontmatter.id)}`,
    {
      method: "PUT",
      body: JSON.stringify(subagent)
    }
  );
}

export function duplicateProjectSubagent(
  projectId: string,
  id: string
): Promise<SubagentDocument> {
  return request<SubagentDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(id)}/duplicate`,
    { method: "POST" }
  );
}

export async function deleteProjectSubagent(projectId: string, id: string): Promise<void> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(id)}`,
    { method: "DELETE", headers: apiHeaders() }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function importProjectSubagent(
  projectId: string,
  markdown: string
): Promise<SubagentDocument> {
  return request<SubagentDocument>(
    `/hestia/projects/${encodeURIComponent(projectId)}/subagents/import`,
    {
      method: "POST",
      body: JSON.stringify({ markdown })
    }
  );
}

export async function exportProjectSubagent(projectId: string, id: string): Promise<string> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(id)}/export`,
    { headers: apiHeaders() }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
  return response.text();
}

export function runProjectSubagent(
  projectId: string,
  id: string,
  inputs: Record<string, string>
): Promise<SubagentRunTrace> {
  return request<SubagentRunTrace>(
    `/hestia/projects/${encodeURIComponent(projectId)}/subagents/${encodeURIComponent(id)}/run`,
    {
      method: "POST",
      body: JSON.stringify({ inputs })
    }
  );
}

export function listProjectAttachments(projectId: string): Promise<AttachmentMetadata[]> {
  return request<AttachmentMetadata[]>(
    `/hestia/projects/${encodeURIComponent(projectId)}/attachments`
  );
}

export function addProjectAttachment(
  projectId: string,
  path: string
): Promise<AttachmentMetadata> {
  return request<AttachmentMetadata>(
    `/hestia/projects/${encodeURIComponent(projectId)}/attachments`,
    {
      method: "POST",
      body: JSON.stringify({ path })
    }
  );
}

export async function uploadProjectAttachment(
  projectId: string,
  file: File
): Promise<AttachmentMetadata> {
  const formData = new FormData();
  formData.append("file", file, file.name);
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/attachments/upload`,
    {
      method: "POST",
      headers: authHeaders(),
      body: formData
    }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
  return response.json() as Promise<AttachmentMetadata>;
}

export async function deleteProjectAttachment(
  projectId: string,
  attachmentId: string
): Promise<void> {
  const response = await fetch(
    `${API_BASE}/hestia/projects/${encodeURIComponent(projectId)}/attachments/${encodeURIComponent(attachmentId)}`,
    {
      method: "DELETE",
      headers: apiHeaders()
    }
  );
  if (!response.ok) {
    throw new Error(await response.text());
  }
}

export function buildProjectRag(projectId: string): Promise<{ chunk_count: number }> {
  return request<{ chunk_count: number }>(
    `/hestia/projects/${encodeURIComponent(projectId)}/rag/build`,
    { method: "POST" }
  );
}

export function retrieveProjectContext(
  projectId: string,
  query: string,
  settings: RetrievalSettings
): Promise<RetrievedContext[]> {
  return request<RetrievedContext[]>(
    `/hestia/projects/${encodeURIComponent(projectId)}/rag/retrieve`,
    {
      method: "POST",
      body: JSON.stringify({
        query,
        max_chunks: settings.max_chunks,
        min_score: settings.min_score
      })
    }
  );
}

export function listApiLogs(): Promise<ApiLogEntry[]> {
  return request<ApiLogEntry[]>("/hestia/logs");
}

export function runCode(code: string, purpose: string): Promise<CodeRunResult> {
  return request<CodeRunResult>("/hestia/code-runs", {
    method: "POST",
    body: JSON.stringify({ code, purpose, profile: "python_finance" })
  });
}

export function listProjectCodeRuns(projectId: string): Promise<CodeRunSummary[]> {
  return request<CodeRunSummary[]>(`/hestia/projects/${encodeURIComponent(projectId)}/code-runs`);
}

export function runProjectCode(
  projectId: string,
  code: string,
  purpose: string,
  inputFiles: string[] = []
): Promise<CodeRunResult> {
  return request<CodeRunResult>(`/hestia/projects/${encodeURIComponent(projectId)}/code-runs`, {
    method: "POST",
    body: JSON.stringify({ code, purpose, profile: "python_finance", input_files: inputFiles })
  });
}

export function getToolManifest(): Promise<ToolManifest> {
  return request<ToolManifest>("/hestia/tools/manifest");
}

export function getProjectToolPolicy(projectId: string): Promise<ProjectToolPolicy> {
  return request<ProjectToolPolicy>(
    `/hestia/projects/${encodeURIComponent(projectId)}/tools/policy`
  );
}

export function saveProjectToolPolicy(
  projectId: string,
  policy: ProjectToolPolicy
): Promise<ProjectToolPolicy> {
  return request<ProjectToolPolicy>(
    `/hestia/projects/${encodeURIComponent(projectId)}/tools/policy`,
    {
      method: "PUT",
      body: JSON.stringify(policy)
    }
  );
}

export function runProjectTool(
  projectId: string,
  toolId: string,
  input: Record<string, unknown> = {}
): Promise<ToolRunResult> {
  return request<ToolRunResult>(`/hestia/projects/${encodeURIComponent(projectId)}/tools/run`, {
    method: "POST",
    body: JSON.stringify({ tool_id: toolId, input })
  });
}

export async function streamChat(
  messages: ChatMessage[],
  settings: SamplingSettings,
  skillId: string | null,
  context: {
    projectId?: string | null;
    runner?: string | null;
    retrieval?: RetrievalSettings;
    retrievedContext?: RetrievedContext[];
  },
  onDelta: (delta: string) => void,
  onReasoningDelta?: (delta: string) => void
): Promise<StreamChatResult> {
  const generationSettings = {
    temperature: settings.temperature,
    top_p: settings.top_p,
    top_k: settings.top_k,
    repeat_penalty: settings.repeat_penalty,
    context_tokens: settings.context_tokens,
    thinking: settings.thinking
  };
  const explicitOutputLimit = settings.max_output_tokens > 0 ? { max_output_tokens: settings.max_output_tokens } : {};
  const response = await fetch(`${API_BASE}/v1/chat/completions`, {
    method: "POST",
    headers: apiHeaders(),
    body: JSON.stringify({
      model: "local",
      messages,
      stream: true,
      runner: context.runner ?? undefined,
      skill: skillId,
      project_id: context.projectId ?? undefined,
      retrieval: context.retrieval,
      retrieved_context: context.retrievedContext,
      ...generationSettings,
      ...explicitOutputLimit
    })
  });

  if (!response.ok || !response.body) {
    throw new Error((await response.text()) || `HTTP ${response.status}`);
  }

  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  let finishReason: string | null = null;
  let sawDone = false;
  const thoughtRouter = createThoughtRouter(onDelta, (delta) => onReasoningDelta?.(delta));

  const processEvent = (event: string): boolean => {
    const dataLines = event
      .split("\n")
      .filter((candidate) => candidate.startsWith("data:"));

    for (const line of dataLines) {
      const payload = line.replace(/^data:\s*/, "");
      if (!payload) continue;

      if (payload === "[DONE]") {
        sawDone = true;
        return true;
      }

      try {
        const parsed = JSON.parse(payload);
        const choice = parsed.choices?.[0];
        const delta = choice?.delta?.content;
        const reasoningDelta =
          choice?.delta?.reasoning_content ??
          choice?.delta?.reasoning ??
          choice?.delta?.thinking;
        if (typeof choice?.finish_reason === "string") {
          finishReason = choice.finish_reason;
        }
        if (typeof delta === "string") {
          thoughtRouter.route(delta);
        }
        if (typeof reasoningDelta === "string") {
          onReasoningDelta?.(reasoningDelta);
        }
      } catch {
        onDelta(payload);
      }
    }

    return false;
  };

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    const parts = buffer.split("\n\n");
    buffer = parts.pop() ?? "";

    for (const part of parts) {
      if (processEvent(part)) {
        thoughtRouter.flush();
        return { completed: true, finishReason };
      }
    }
  }

  buffer += decoder.decode();
  const trailing = buffer.trim();
  if (trailing) {
    processEvent(trailing);
  }
  thoughtRouter.flush();

  return {
    completed: sawDone || finishReason === "stop",
    finishReason
  };
}
