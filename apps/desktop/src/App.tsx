import {
  Archive,
  ArchiveRestore,
  Bot,
  BookOpen,
  ChevronDown,
  Copy,
  Download,
  FileInput,
  FileText,
  FlaskConical,
  Folder,
  FolderPlus,
  GitBranch,
  Maximize2,
  MessageSquare,
  Moon,
  Play,
  Plus,
  RefreshCw,
  Save,
  Search,
  Send,
  Server,
  Square,
  Sun,
  Trash2,
  UploadCloud,
  X
} from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import hestiaLogo from "./assets/hestia-logo.svg";
import {
  addProjectAttachment,
  archiveProject,
  buildProjectRag,
  createConversation,
  createProject,
  createProjectConversation,
  createProjectSkill,
  createProjectSubagent,
  createSkill,
  deleteConversation,
  deleteProject,
  deleteProjectAttachment,
  deleteProjectConversation,
  deleteProjectSkill,
  deleteProjectSubagent,
  deleteSkill,
  duplicateProjectSkill,
  duplicateProjectSubagent,
  duplicateSkill,
  exportProjectSkill,
  exportProjectSubagent,
  exportSkill,
  getConversation,
  getProject,
  getProjectConversation,
  getProjectSkill,
  getProjectSubagent,
  getProjectToolPolicy,
  getRunnerHealth,
  getToolManifest,
  importModel,
  getSkill,
  importProjectSkill,
  importProjectSubagent,
  importSkill,
  listApiLogs,
  listConversations,
  listModels,
  listProjectAttachments,
  listProjectConversations,
  listProjects,
  listProjectSkills,
  listProjectSubagents,
  listProjectCodeRuns,
  listRunners,
  listSkills,
  retrieveProjectContext,
  restoreProject,
  runCode,
  runProjectCode,
  runProjectSubagent,
  runProjectTool,
  saveConversation,
  saveProjectConversation,
  saveProjectInstructions,
  saveProjectSkill,
  saveProjectSubagent,
  saveProjectToolPolicy,
  saveSkill,
  scanModels,
  startRunner,
  stopRunner,
  streamChat,
  uploadProjectAttachment
} from "./api";
import type {
  ApiLogEntry,
  AttachmentMetadata,
  ChatMessage,
  CodeRunResult,
  CodeRunSummary,
  ConversationDocument,
  ConversationSummary,
  ModelMetadata,
  ProjectToolPolicy,
  ProjectDocument,
  ProjectSummary,
  RetrievedContext,
  RetrievalSettings,
  RunnerHealth,
  RunnerList,
  RunnerSummary,
  SamplingSettings,
  SkillDocument,
  SkillSummary,
  SubagentDocument,
  SubagentRunTrace,
  SubagentSummary,
  ToolManifest,
  ToolRunResult
} from "./types";

const DEFAULT_SETTINGS: SamplingSettings = {
  temperature: 0.4,
  top_p: 0.9,
  top_k: 40,
  repeat_penalty: 1.05,
  context_tokens: 8192,
  reserved_output_tokens: 1200,
  max_output_tokens: 0,
  thinking: "off"
};

const DEFAULT_RETRIEVAL: RetrievalSettings = {
  enabled: false,
  max_chunks: 4,
  min_score: 0
};

const CHAT_ATTACHMENT_ACCEPT = [
  ".md",
  ".markdown",
  ".txt",
  ".pdf",
  ".csv",
  ".json",
  "text/markdown",
  "text/plain",
  "application/pdf",
  "text/csv",
  "application/json"
].join(",");

const STARTER_MESSAGES: ChatMessage[] = [
  {
    role: "assistant",
    content:
      "Hestia está lista. Si el runner no está activo, responderé en modo local de diagnóstico para que puedas probar el flujo completo."
  }
];

const STARTER_CODE = [
  "import json",
  "principal = 125000",
  "rate = 0.045",
  "years = 7",
  "future_value = principal * (1 + rate) ** years",
  "print(json.dumps({\"future_value\": round(future_value, 2)}, indent=2))"
].join("\n");

const ESTIMATED_CHARS_PER_TOKEN = 4;
const MESSAGE_TOKEN_OVERHEAD = 4;
const ESTIMATED_RAG_CHUNK_TOKENS = 320;
const AUTO_COMPACT_THRESHOLD_PERCENT = 70;
const COMPACT_KEEP_RECENT_MESSAGES = 8;
const COMPACT_MIN_OLDER_MESSAGES = 3;
const COMPACT_SUMMARY_PREFIX = "Resumen compacto de contexto activo";

function formatNumber(value: number): string {
  return new Intl.NumberFormat("es-ES").format(value);
}

function estimateTokens(text: string | null | undefined): number {
  if (!text) return 0;
  return Math.ceil(text.length / ESTIMATED_CHARS_PER_TOKEN);
}

function clampPercent(value: number): number {
  return Math.max(0, Math.min(100, value));
}

function summaryFromConversation(conversation: ConversationDocument): ConversationSummary {
  const lastMessage = conversation.messages.at(-1)?.content ?? null;
  return {
    id: conversation.id,
    title: conversation.title,
    created_at: conversation.created_at,
    updated_at: conversation.updated_at,
    message_count: conversation.messages.length,
    last_message: lastMessage ? `${lastMessage.slice(0, 96)}${lastMessage.length > 96 ? "..." : ""}` : null
  };
}

function titleFromMessages(messages: ChatMessage[]): string {
  const firstUserMessage = messages.find((message) => message.role === "user")?.content.trim();
  if (!firstUserMessage) return "Playground";
  return `${firstUserMessage.slice(0, 42)}${firstUserMessage.length > 42 ? "..." : ""}`;
}

function roleLabel(role: ChatMessage["role"]): string {
  if (role === "assistant") return "Hestia";
  if (role === "system") return "Memoria";
  return "Bea";
}

function activeMessages(messages: ChatMessage[]): ChatMessage[] {
  return messages.filter((message) => !message.archived);
}

function canCompactMessages(messages: ChatMessage[]): boolean {
  return activeMessages(messages).length - COMPACT_KEEP_RECENT_MESSAGES >= COMPACT_MIN_OLDER_MESSAGES;
}

function transcriptForCompaction(messages: ChatMessage[]): string {
  return messages
    .map((message, index) => {
      const reasoning = message.reasoning?.trim()
        ? `\n\nRazonamiento visible asociado:\n${message.reasoning.trim()}`
        : "";
      return `### ${index + 1}. ${roleLabel(message.role)}\n${message.content.trim()}${reasoning}`;
    })
    .join("\n\n");
}

function compactSystemMessage(summary: string, compactedCount: number, keptCount: number): ChatMessage {
  return {
    role: "system",
    content: `${COMPACT_SUMMARY_PREFIX}\n\n${summary.trim()}\n\nCompactación: ${compactedCount} mensajes resumidos; ${keptCount} mensajes recientes conservados literales.`
  };
}

function citationLabel(chunk: RetrievedContext): string {
  return `${chunk.source_path}#${chunk.chunk_id}`;
}

function MarkdownMessage({ content }: { content: string }) {
  return (
    <div className="markdown-content">
      <ReactMarkdown remarkPlugins={[remarkGfm]}>
        {content}
      </ReactMarkdown>
    </div>
  );
}

type SkillScope = "global" | "project";
type ExpandedEditor = "skill" | "subagent" | "rag" | null;
type Theme = "light" | "dark";

const THEME_STORAGE_KEY = "hestia-theme";
const COLLAPSED_PANELS_STORAGE_KEY = "hestia-collapsed-panels";

function resolveInitialTheme(): Theme {
  if (typeof window === "undefined") return "dark";
  const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
  if (stored === "light" || stored === "dark") return stored;
  return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function resolveInitialCollapsedPanels(): Set<string> {
  if (typeof window === "undefined") return new Set();
  try {
    const stored = window.localStorage.getItem(COLLAPSED_PANELS_STORAGE_KEY);
    const parsed = stored ? JSON.parse(stored) : [];
    return new Set(Array.isArray(parsed) ? parsed.filter((item) => typeof item === "string") : []);
  } catch {
    return new Set();
  }
}

type CollapsiblePanelProps = {
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  collapsed: boolean;
  icon?: ReactNode;
  panelId: string;
  subtitle?: string;
  title: string;
  onToggle: (panelId: string) => void;
};

function CollapsiblePanel({
  actions,
  children,
  className,
  collapsed,
  icon,
  panelId,
  subtitle,
  title,
  onToggle
}: CollapsiblePanelProps) {
  const titleId = `${panelId}-title`;
  const contentId = `${panelId}-content`;

  return (
    <section
      className={`panel collapsible-panel${collapsed ? " is-collapsed" : ""}${className ? ` ${className}` : ""}`}
      aria-labelledby={titleId}
    >
      <div className="section-title panel-title-row">
        <button
          className={`panel-toggle${icon ? " has-icon" : " no-icon"}${subtitle ? " has-subtitle" : ""}`}
          type="button"
          aria-expanded={!collapsed}
          aria-controls={contentId}
          title={`${collapsed ? "Expandir" : "Plegar"} ${title}`}
          onClick={() => onToggle(panelId)}
        >
          {icon ? <span className="panel-toggle-icon">{icon}</span> : null}
          <span id={titleId}>{title}</span>
          {subtitle ? <small>{subtitle}</small> : null}
          <ChevronDown className="panel-toggle-chevron" size={15} aria-hidden="true" />
        </button>
        {actions ? <div className="button-row panel-actions">{actions}</div> : null}
      </div>
      <div id={contentId} className="collapsible-panel-body" hidden={collapsed}>
        {children}
      </div>
    </section>
  );
}

export function App() {
  const [theme, setTheme] = useState<Theme>(resolveInitialTheme);
  const [collapsedPanels, setCollapsedPanels] = useState<Set<string>>(resolveInitialCollapsedPanels);
  const [health, setHealth] = useState<RunnerHealth | null>(null);
  const [runnerList, setRunnerList] = useState<RunnerList | null>(null);
  const [selectedRunnerId, setSelectedRunnerId] = useState("llama_cpp");
  const [models, setModels] = useState<ModelMetadata[]>([]);
  const [selectedModelId, setSelectedModelId] = useState<string | null>(null);
  const [modelPath, setModelPath] = useState("");
  const [modelFormat, setModelFormat] = useState<"gguf" | "mlx">("gguf");
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(null);
  const [projectDraft, setProjectDraft] = useState<ProjectDocument | null>(null);
  const [projectName, setProjectName] = useState("");
  const [projectInstructions, setProjectInstructions] = useState("");
  const [conversations, setConversations] = useState<ConversationSummary[]>([]);
  const [selectedConversationId, setSelectedConversationId] = useState<string | null>(null);
  const [projectConversations, setProjectConversations] = useState<ConversationSummary[]>([]);
  const [selectedProjectConversationId, setSelectedProjectConversationId] = useState<string | null>(null);
  const [skills, setSkills] = useState<SkillSummary[]>([]);
  const [projectSkills, setProjectSkills] = useState<SkillSummary[]>([]);
  const [selectedSkillId, setSelectedSkillId] = useState<string | null>(null);
  const [selectedSkillScope, setSelectedSkillScope] = useState<SkillScope>("global");
  const [skillDraft, setSkillDraft] = useState<SkillDocument | null>(null);
  const [projectSubagents, setProjectSubagents] = useState<SubagentSummary[]>([]);
  const [selectedSubagentId, setSelectedSubagentId] = useState<string | null>(null);
  const [subagentDraft, setSubagentDraft] = useState<SubagentDocument | null>(null);
  const [subagentInput, setSubagentInput] = useState("");
  const [subagentRun, setSubagentRun] = useState<SubagentRunTrace | null>(null);
  const [attachments, setAttachments] = useState<AttachmentMetadata[]>([]);
  const [attachmentPath, setAttachmentPath] = useState("");
  const [pendingAttachmentNames, setPendingAttachmentNames] = useState<string[]>([]);
  const [recentChatAttachments, setRecentChatAttachments] = useState<AttachmentMetadata[]>([]);
  const [deletingAttachmentId, setDeletingAttachmentId] = useState<string | null>(null);
  const [retrievalSettings, setRetrievalSettings] = useState<RetrievalSettings>(DEFAULT_RETRIEVAL);
  const [retrievalPreview, setRetrievalPreview] = useState<RetrievedContext[]>([]);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [prompt, setPrompt] = useState("");
  const [settings, setSettings] = useState<SamplingSettings>(DEFAULT_SETTINGS);
  const [logs, setLogs] = useState<ApiLogEntry[]>([]);
  const [isSending, setIsSending] = useState(false);
  const [isCompacting, setIsCompacting] = useState(false);
  const [isUploadingAttachment, setIsUploadingAttachment] = useState(false);
  const [status, setStatus] = useState("Preparando el hogar local");
  const [importExportText, setImportExportText] = useState("");
  const [transferTarget, setTransferTarget] = useState<"skill" | "subagent">("skill");
  const [code, setCode] = useState(STARTER_CODE);
  const [codeResult, setCodeResult] = useState<CodeRunResult | null>(null);
  const [codeRuns, setCodeRuns] = useState<CodeRunSummary[]>([]);
  const [isRunningCode, setIsRunningCode] = useState(false);
  const [toolManifest, setToolManifest] = useState<ToolManifest | null>(null);
  const [toolPolicy, setToolPolicy] = useState<ProjectToolPolicy | null>(null);
  const [toolPath, setToolPath] = useState("instructions.md");
  const [toolResult, setToolResult] = useState<ToolRunResult | null>(null);
  const [expandedEditor, setExpandedEditor] = useState<ExpandedEditor>(null);
  const [selectedRagChunkIndex, setSelectedRagChunkIndex] = useState(0);
  const chatAttachmentInputRef = useRef<HTMLInputElement | null>(null);
  const expandedEditorRef = useRef<HTMLDivElement | null>(null);
  const expandedEditorTextareaRef = useRef<HTMLTextAreaElement | null>(null);

  const selectedSkill = useMemo(
    () =>
      selectedSkillScope === "project"
        ? projectSkills.find((skill) => skill.id === selectedSkillId) ?? null
        : skills.find((skill) => skill.id === selectedSkillId) ?? null,
    [projectSkills, selectedSkillId, selectedSkillScope, skills]
  );

  const selectedModel = useMemo(
    () => models.find((model) => model.id === selectedModelId) ?? null,
    [models, selectedModelId]
  );

  const selectedRunner = useMemo<RunnerSummary | null>(
    () => runnerList?.data.find((runner) => runner.id === selectedRunnerId) ?? null,
    [runnerList, selectedRunnerId]
  );

  const displayedHealth = selectedRunner?.health ?? health;

  const activeProjects = useMemo(() => projects.filter((project) => project.status === "active"), [projects]);
  const archivedProjects = useMemo(() => projects.filter((project) => project.status === "archived"), [projects]);
  const selectedProjectSummary = useMemo(
    () => projects.find((project) => project.id === selectedProjectId) ?? null,
    [projects, selectedProjectId]
  );
  const selectedProjectIsArchived =
    selectedProjectSummary?.status === "archived" || projectDraft?.manifest.status === "archived";
  const selectedProjectCanEdit = !selectedProjectId || !selectedProjectIsArchived;
  const selectedSkillScopeLabel = selectedSkillScope === "project" ? "Skill de proyecto" : "Skill global";
  const selectedSkillEditorLabel = selectedSkillId ? selectedSkillScopeLabel : "Sin skill";
  const activeSkillModeLabel = selectedSkillId
    ? selectedSkillScope === "project"
      ? "skill local"
      : "skill global"
    : "sin skill";
  const canCreateProjectSkill = Boolean(selectedProjectId && selectedProjectCanEdit);
  const transferScopeLabel =
    transferTarget === "skill"
      ? selectedSkillEditorLabel
      : "Subagente local";
  const canExportTransfer =
    transferTarget === "skill" ? Boolean(selectedSkillId) : Boolean(selectedProjectId && selectedSubagentId);
  const canImportTransfer =
    importExportText.trim().length > 0 &&
    (transferTarget === "skill" || Boolean(selectedProjectId));
  const transferPlaceholder =
    transferTarget === "skill"
      ? "Markdown YAML de la skill seleccionada"
      : "Markdown YAML del subagente seleccionado";
  const canRegenerate = messages.some((message) => !message.archived && message.role === "user");
  const expandedEditorTitle =
    expandedEditor === "skill"
      ? skillDraft?.frontmatter.name || "Editor de skill"
      : expandedEditor === "rag"
        ? "Chunk RAG"
        : subagentDraft?.frontmatter.name || "Editor de subagente";
  const expandedEditorSubtitle =
    expandedEditor === "skill"
      ? selectedSkillScopeLabel
      : expandedEditor === "rag"
        ? "Evidencia recuperada"
        : selectedProjectId
          ? "Subagente del proyecto"
          : "Sin proyecto seleccionado";
  const selectedRagChunk =
    retrievalPreview.length > 0
      ? retrievalPreview[Math.min(selectedRagChunkIndex, retrievalPreview.length - 1)]
      : null;

  const compatibleModels = useMemo(
    () => models.filter((model) => model.compatible_runners.includes(selectedRunnerId)),
    [models, selectedRunnerId]
  );

  const activeConversations = selectedProjectId ? projectConversations : conversations;
  const activeConversationId = selectedProjectId ? selectedProjectConversationId : selectedConversationId;

  const selectedConversation = useMemo(
    () => activeConversations.find((conversation) => conversation.id === activeConversationId) ?? null,
    [activeConversationId, activeConversations]
  );

  const activeThreadMessages = useMemo(() => activeMessages(messages), [messages]);
  const archivedThreadMessageCount = messages.length - activeThreadMessages.length;
  const visibleMessages = activeThreadMessages.length === 0 ? STARTER_MESSAGES : activeThreadMessages;
  const composerAttachments = useMemo(
    () => (recentChatAttachments.length > 0 ? recentChatAttachments : attachments.slice(-2).reverse()),
    [attachments, recentChatAttachments]
  );
  const hiddenComposerAttachmentCount = Math.max(attachments.length - composerAttachments.length, 0);
  const contextBudget = useMemo(() => {
    const draftPrompt = prompt.trim();
    const nextMessages = draftPrompt
      ? [...activeThreadMessages, { role: "user" as const, content: draftPrompt }]
      : activeThreadMessages;
    const conversationTokens = nextMessages.reduce(
      (total, message) => total + estimateTokens(message.content) + MESSAGE_TOKEN_OVERHEAD,
      0
    );
    const skillTokens = estimateTokens(skillDraft?.instructions);
    const projectTokens = estimateTokens(
      projectInstructions.trim() ? `Instrucciones visibles del proyecto:\n\n${projectInstructions}` : ""
    );
    const currentRagTokens = retrievalPreview.reduce(
      (total, chunk) => total + estimateTokens(`${chunk.source_path}#${chunk.chunk_id}\n${chunk.text}`),
      0
    );
    const plannedRagTokens =
      currentRagTokens === 0 && retrievalSettings.enabled && attachments.length > 0
        ? retrievalSettings.max_chunks * ESTIMATED_RAG_CHUNK_TOKENS
        : 0;
    const ragTokens = currentRagTokens || plannedRagTokens;
    const inputTokens = conversationTokens + skillTokens + projectTokens + ragTokens;
    const outputReserve = Math.max(settings.reserved_output_tokens, settings.max_output_tokens);
    const inputBudget = Math.max(settings.context_tokens - outputReserve, 0);
    const ratio = inputBudget > 0 ? inputTokens / inputBudget : 1;
    const level = ratio >= 0.95 ? "danger" : ratio >= AUTO_COMPACT_THRESHOLD_PERCENT / 100 ? "warn" : "ok";

    return {
      archivedMessages: archivedThreadMessageCount,
      availableInputTokens: Math.max(inputBudget - inputTokens, 0),
      conversationTokens,
      inputBudget,
      inputTokens,
      level,
      outputReserve,
      percent: clampPercent(ratio * 100),
      projectTokens,
      ragLabel:
        currentRagTokens > 0
          ? `${retrievalPreview.length} citas RAG`
          : plannedRagTokens > 0
            ? `${retrievalSettings.max_chunks} chunks RAG posibles`
            : "Sin RAG en contexto",
      ragTokens,
      skillTokens
    };
  }, [
    activeThreadMessages,
    archivedThreadMessageCount,
    attachments.length,
    projectInstructions,
    prompt,
    retrievalPreview,
    retrievalSettings.enabled,
    retrievalSettings.max_chunks,
    settings.context_tokens,
    settings.max_output_tokens,
    settings.reserved_output_tokens,
    skillDraft?.instructions
  ]);

  const refresh = useCallback(async () => {
    try {
      const [runnerHealth, nextRunners, nextModels, nextConversations, nextSkills, nextLogs, nextProjects] = await Promise.all([
        getRunnerHealth(),
        listRunners(),
        listModels(),
        listConversations(),
        listSkills(),
        listApiLogs(),
        listProjects()
      ]);
      setHealth(runnerHealth);
      setRunnerList(nextRunners);
      setSelectedRunnerId((current) =>
        nextRunners.data.some((runner) => runner.id === current) ? current : nextRunners.active_runner
      );
      setModels(nextModels);
      setConversations(nextConversations);
      setSkills(nextSkills);
      setLogs(nextLogs);
      setProjects(nextProjects);
      setStatus("Sincronizado con el núcleo local");

      if (!selectedModelId && nextModels.length > 0) {
        setSelectedModelId(nextModels[0].id);
        setModelPath(nextModels[0].local_path ?? "");
        setModelFormat(nextModels[0].format === "mlx" ? "mlx" : "gguf");
      }

      if (!selectedProjectId) {
        const nextActiveProject = nextProjects.find((project) => project.status === "active");
        if (nextActiveProject) {
          setSelectedProjectId(nextActiveProject.id);
        }
      }

      if (!selectedProjectId && !selectedConversationId) {
        if (nextConversations.length > 0) {
          setSelectedConversationId(nextConversations[0].id);
        } else {
          const created = await createConversation("Playground");
          setSelectedConversationId(created.id);
          setConversations([summaryFromConversation(created)]);
          setMessages(created.messages);
        }
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "No se pudo contactar con la API local");
    }
  }, [selectedConversationId, selectedModelId, selectedProjectId, selectedSkillId]);

  const togglePanel = useCallback((panelId: string) => {
    setCollapsedPanels((current) => {
      const next = new Set(current);
      if (next.has(panelId)) {
        next.delete(panelId);
      } else {
        next.add(panelId);
      }
      return next;
    });
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      /* almacenamiento no disponible: se mantiene sólo en sesión */
    }
  }, [theme]);

  useEffect(() => {
    try {
      window.localStorage.setItem(COLLAPSED_PANELS_STORAGE_KEY, JSON.stringify([...collapsedPanels]));
    } catch {
      /* almacenamiento no disponible: los paneles plegados viven sólo en sesión */
    }
  }, [collapsedPanels]);

  useEffect(() => {
    setPendingAttachmentNames([]);
    setRecentChatAttachments([]);
    setDeletingAttachmentId(null);
  }, [selectedProjectId]);

  useEffect(() => {
    if (!selectedProjectId || attachments.length === 0) return;
    setRetrievalSettings((current) => (current.enabled ? current : { ...current, enabled: true }));
  }, [attachments.length, selectedProjectId]);

  useEffect(() => {
    setSelectedRagChunkIndex((current) =>
      retrievalPreview.length === 0 ? 0 : Math.min(current, retrievalPreview.length - 1)
    );
  }, [retrievalPreview.length]);

  useEffect(() => {
    if (selectedProjectId || !selectedConversationId) return;

    getConversation(selectedConversationId)
      .then((conversation) => {
        setMessages(conversation.messages);
      })
      .catch((error) => {
        setStatus(error instanceof Error ? error.message : "No se pudo cargar el hilo");
      });
  }, [selectedConversationId, selectedProjectId]);

  useEffect(() => {
    if (!selectedProjectId) {
      setProjectDraft(null);
      setProjectName("");
      setProjectInstructions("");
      setProjectConversations([]);
      setSelectedProjectConversationId(null);
      setProjectSkills([]);
      setProjectSubagents([]);
      setSelectedSubagentId(null);
      setSubagentDraft(null);
      setAttachments([]);
      setCodeRuns([]);
      setToolManifest(null);
      setToolPolicy(null);
      setToolResult(null);
      return;
    }

    Promise.all([
      getProject(selectedProjectId),
      listProjectConversations(selectedProjectId),
      listProjectSkills(selectedProjectId),
      listProjectSubagents(selectedProjectId),
      listProjectAttachments(selectedProjectId),
      listProjectCodeRuns(selectedProjectId),
      getToolManifest(),
      getProjectToolPolicy(selectedProjectId)
    ])
      .then(async ([
        project,
        nextConversations,
        nextSkills,
        nextSubagents,
        nextAttachments,
        nextCodeRuns,
        nextToolManifest,
        nextToolPolicy
      ]) => {
        setProjectDraft(project);
        setProjectName(project.manifest.name);
        setProjectInstructions(project.instructions);
        setProjectConversations(nextConversations);
        setProjectSkills(nextSkills);
        setProjectSubagents(nextSubagents);
        setAttachments(nextAttachments);
        setCodeRuns(nextCodeRuns);
        setToolManifest(nextToolManifest);
        setToolPolicy(nextToolPolicy);

        const selectedProjectSkillMissing =
          selectedSkillScope === "project" &&
          selectedSkillId &&
          !nextSkills.some((skill) => skill.id === selectedSkillId);
        if (selectedProjectSkillMissing) {
          setSelectedSkillId(null);
        }

        const hasSelectedSubagent =
          selectedSubagentId && nextSubagents.some((subagent) => subagent.id === selectedSubagentId);
        if (nextSubagents.length > 0 && !hasSelectedSubagent) {
          setSelectedSubagentId(nextSubagents[0].id);
        } else if (nextSubagents.length === 0) {
          setSelectedSubagentId(null);
        }

        const hasSelectedConversation =
          selectedProjectConversationId &&
          nextConversations.some((conversation) => conversation.id === selectedProjectConversationId);
        if (!hasSelectedConversation) {
          if (nextConversations.length > 0) {
            setSelectedProjectConversationId(nextConversations[0].id);
          } else if (project.manifest.status === "archived") {
            setSelectedProjectConversationId(null);
            setMessages([]);
          } else {
            const created = await createProjectConversation(selectedProjectId, "Playground");
            setSelectedProjectConversationId(created.id);
            setProjectConversations([summaryFromConversation(created)]);
            setMessages(created.messages);
          }
        }
      })
      .catch((error) => {
        setStatus(error instanceof Error ? error.message : "No se pudo cargar el proyecto");
      });
  }, [
    selectedProjectConversationId,
    selectedProjectId,
    selectedSkillId,
    selectedSkillScope,
    selectedSubagentId,
    skills
  ]);

  useEffect(() => {
    if (!selectedProjectId || !selectedProjectConversationId) return;

    getProjectConversation(selectedProjectId, selectedProjectConversationId)
      .then((conversation) => {
        setMessages(conversation.messages);
      })
      .catch((error) => {
        setStatus(error instanceof Error ? error.message : "No se pudo cargar el hilo de proyecto");
      });
  }, [selectedProjectConversationId, selectedProjectId]);

  useEffect(() => {
    if (!selectedSkillId) {
      setSkillDraft(null);
      return;
    }

    const loader =
      selectedSkillScope === "project" && selectedProjectId
        ? getProjectSkill(selectedProjectId, selectedSkillId)
        : getSkill(selectedSkillId);

    loader
      .then((skill) => {
        setSkillDraft(skill);
        setSettings((current) => ({
          ...current,
          temperature: skill.frontmatter.temperature,
          top_p: skill.frontmatter.top_p,
          top_k: skill.frontmatter.top_k,
          repeat_penalty: skill.frontmatter.repeat_penalty,
          thinking: skill.frontmatter.thinking
        }));
      })
      .catch((error) => {
        setStatus(error instanceof Error ? error.message : "No se pudo cargar la skill");
      });
  }, [selectedProjectId, selectedSkillId, selectedSkillScope]);

  useEffect(() => {
    if (!expandedEditor) return;
    const focusTimer = window.setTimeout(() => expandedEditorTextareaRef.current?.focus(), 0);

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setExpandedEditor(null);
        return;
      }

      if (event.key !== "Tab" || !expandedEditorRef.current) return;
      const focusableElements = expandedEditorRef.current.querySelectorAll<HTMLElement>(
        'button:not([disabled]), input:not([disabled]), textarea:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])'
      );
      if (focusableElements.length === 0) return;

      const first = focusableElements[0];
      const last = focusableElements[focusableElements.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }

    document.addEventListener("keydown", handleKeyDown);
    return () => {
      window.clearTimeout(focusTimer);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [expandedEditor]);

  useEffect(() => {
    if (!selectedProjectId || !selectedSubagentId) {
      setSubagentDraft(null);
      return;
    }

    getProjectSubagent(selectedProjectId, selectedSubagentId)
      .then((subagent) => setSubagentDraft(subagent))
      .catch((error) => {
        setStatus(error instanceof Error ? error.message : "No se pudo cargar el subagente");
      });
  }, [selectedProjectId, selectedSubagentId]);

  async function appendLocalAssistantMessage(content: string) {
    const nextMessages: ChatMessage[] = [...messages, { role: "assistant", content }];
    setMessages(nextMessages);
    await persistConversation(nextMessages);
  }

  async function compactConversation(sourceMessages: ChatMessage[], mode: "manual" | "auto"): Promise<ChatMessage[]> {
    if (!canCompactMessages(sourceMessages)) {
      setStatus("No hay suficiente historial antiguo para compactar");
      return sourceMessages;
    }
    if (displayedHealth?.state !== "running") {
      setStatus("Arranca el runner local para compactar con el modelo");
      return sourceMessages;
    }

    const archivedMessages = sourceMessages.filter((message) => message.archived);
    const currentActiveMessages = activeMessages(sourceMessages);
    const splitIndex = Math.max(currentActiveMessages.length - COMPACT_KEEP_RECENT_MESSAGES, 0);
    const messagesToCompact = currentActiveMessages.slice(0, splitIndex);
    const recentMessages = currentActiveMessages.slice(splitIndex);
    const transcript = transcriptForCompaction(messagesToCompact);

    setIsCompacting(true);
    setStatus(mode === "auto" ? "Compactando contexto antes de responder" : "Compactando contexto");

    try {
      let summary = "";
      await streamChat(
        [
          {
            role: "system",
            content:
              "Eres el módulo de compactación de Hestia. Resume una conversación larga para conservar contexto útil con muy pocos tokens. No respondas a la conversación: crea memoria operativa."
          },
          {
            role: "user",
            content: [
              "Resume el transcript en español, breve y accionable.",
              "Conserva: decisiones, objetivos, preferencias de la usuaria, archivos o rutas mencionadas, estado del trabajo, restricciones, errores abiertos y próximos pasos.",
              "No inventes. No añadas saludo. No incluyas razonamiento paso a paso; sólo memoria útil.",
              "",
              "Formato:",
              "- Contexto esencial:",
              "- Decisiones y preferencias:",
              "- Estado actual:",
              "- Pendientes:",
              "",
              "Transcript a compactar:",
              transcript
            ].join("\n")
          }
        ],
        { ...settings, temperature: 0.1, thinking: "off", max_output_tokens: 0 },
        null,
        { runner: selectedRunnerId },
        (delta) => {
          summary += delta;
        }
      );

      if (!summary.trim()) {
        throw new Error("El modelo no devolvió resumen de compactación");
      }

      const compactedMessages = [
        ...archivedMessages,
        ...messagesToCompact.map((message) => ({ ...message, archived: true })),
        compactSystemMessage(summary, messagesToCompact.length, recentMessages.length),
        ...recentMessages
      ];
      setMessages(compactedMessages);
      await persistConversation(compactedMessages);
      setStatus(
        mode === "auto"
          ? `Contexto compactado al superar ${AUTO_COMPACT_THRESHOLD_PERCENT}%`
          : "Contexto compactado"
      );
      return compactedMessages;
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "No se pudo compactar el contexto");
      return sourceMessages;
    } finally {
      setIsCompacting(false);
    }
  }

  async function handleSlashCommand(commandLine: string): Promise<boolean> {
    const [rawCommand] = commandLine.trim().split(/\s+/);
    const command = rawCommand.toLowerCase();

    if (command === "/compact") {
      setPrompt("");
      await compactConversation(messages, "manual");
      return true;
    }

    if (command === "/context") {
      setPrompt("");
      await appendLocalAssistantMessage(
        [
          `Contexto estimado: ${formatNumber(contextBudget.inputTokens)} / ${formatNumber(contextBudget.inputBudget)} tokens de entrada (${Math.round(contextBudget.percent)}%).`,
          `Margen: ${formatNumber(contextBudget.availableInputTokens)} tokens.`,
          `RAG: ${contextBudget.ragLabel}.`,
          `Mensajes archivados fuera del contexto activo: ${formatNumber(contextBudget.archivedMessages)}.`,
          `Compactación automática: ${AUTO_COMPACT_THRESHOLD_PERCENT}%.`
        ].join("\n")
      );
      setStatus("Contexto informado en el hilo");
      return true;
    }

    if (command === "/retry") {
      setPrompt("");
      await handleRegenerateLastResponse();
      return true;
    }

    if (command === "/help" || command === "/commands") {
      setPrompt("");
      await appendLocalAssistantMessage(
        [
          "Comandos disponibles:",
          "/compact - resume el historial antiguo y conserva los últimos turnos literales.",
          "/context - muestra el uso estimado de contexto y el estado RAG.",
          "/retry - regenera la última respuesta con los ajustes actuales.",
          "/help - muestra esta lista."
        ].join("\n")
      );
      setStatus("Comandos mostrados");
      return true;
    }

    if (command.startsWith("/")) {
      setStatus(`Comando no reconocido: ${command}`);
      return true;
    }

    return false;
  }

  async function generateAssistantResponse(
    outgoing: ChatMessage[],
    retrievalQuery: string,
    statusLabel: string
  ) {
    if (!selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para seguir trabajando en él");
      return;
    }

    setMessages([...outgoing, { role: "assistant", content: "" }]);
    setIsSending(true);
    setStatus(statusLabel);

    try {
      const effectiveRetrievalSettings =
        selectedProjectId && attachments.length > 0
          ? { ...retrievalSettings, enabled: true }
          : retrievalSettings;
      if (effectiveRetrievalSettings.enabled !== retrievalSettings.enabled) {
        setRetrievalSettings(effectiveRetrievalSettings);
      }

      let nextRetrievedContext: RetrievedContext[] = [];
      if (selectedProjectId && effectiveRetrievalSettings.enabled) {
        nextRetrievedContext = await retrieveProjectContext(selectedProjectId, retrievalQuery, effectiveRetrievalSettings);
        setRetrievalPreview(nextRetrievedContext);
      } else {
        setRetrievalPreview([]);
      }

      let assistantContent = "";
      let assistantReasoning = "";
      const contextMessages = activeMessages(outgoing);
      const streamResult = await streamChat(
        contextMessages,
        settings,
        selectedSkillId,
        {
          projectId: selectedProjectId,
          runner: selectedRunnerId,
          retrieval: effectiveRetrievalSettings,
          retrievedContext: nextRetrievedContext
        },
        (delta) => {
          assistantContent += delta;
          setMessages((current) => {
            if (current.length === 0) return current;
            const copy = [...current];
            const last = copy[copy.length - 1];
            copy[copy.length - 1] = { ...last, content: `${last.content}${delta}` };
            return copy;
          });
        },
        (delta) => {
          assistantReasoning += delta;
          setMessages((current) => {
            if (current.length === 0) return current;
            const copy = [...current];
            const last = copy[copy.length - 1];
            copy[copy.length - 1] = {
              ...last,
              reasoning: `${last.reasoning ?? ""}${delta}`
            };
            return copy;
          });
        }
      );
      const completedMessages: ChatMessage[] = [
        ...outgoing,
        {
          role: "assistant",
          content: assistantContent,
          reasoning: assistantReasoning || null
        }
      ];
      setMessages(completedMessages);
      await persistConversation(completedMessages);
      if (streamResult.finishReason === "length") {
        setStatus("Respuesta truncada por límite del runner; sube contexto o reintenta");
      } else if (!streamResult.completed) {
        setStatus("El stream terminó sin cierre limpio; puedes reintentar");
      } else {
        setStatus("Respuesta completada");
      }
      await refresh();
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Error al generar la respuesta");
    } finally {
      setIsSending(false);
    }
  }

  async function handleSend() {
    const trimmed = prompt.trim();
    if (!trimmed || isSending || isCompacting) return;

    if (trimmed.startsWith("/") && (await handleSlashCommand(trimmed))) {
      return;
    }

    let baseMessages = messages;
    if (contextBudget.percent >= AUTO_COMPACT_THRESHOLD_PERCENT && canCompactMessages(messages)) {
      baseMessages = await compactConversation(messages, "auto");
    }

    const outgoing: ChatMessage[] = [...baseMessages, { role: "user", content: trimmed }];
    setPrompt("");
    await generateAssistantResponse(outgoing, trimmed, "Generando respuesta");
  }

  async function handleRegenerateLastResponse() {
    if (isSending || isCompacting) return;
    if (!selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para regenerar respuestas");
      return;
    }

    let lastUserIndex = -1;
    for (let index = messages.length - 1; index >= 0; index -= 1) {
      if (!messages[index].archived && messages[index].role === "user") {
        lastUserIndex = index;
        break;
      }
    }
    if (lastUserIndex < 0) {
      setStatus("No hay un turno de usuario para reintentar");
      return;
    }

    const outgoing = messages.slice(0, lastUserIndex + 1);
    const lastUserMessage = outgoing[lastUserIndex].content;
    await generateAssistantResponse(outgoing, lastUserMessage, "Regenerando con los parámetros actuales");
  }

  async function handleCreateSkill(scope: SkillScope) {
    if (scope === "project" && !selectedProjectId) {
      setStatus("Selecciona un proyecto para crear una skill de proyecto");
      return;
    }
    if (scope === "project" && !selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para crear skills locales");
      return;
    }

    const created =
      scope === "project" && selectedProjectId
        ? await createProjectSkill(selectedProjectId, "Nueva skill")
        : await createSkill("Nueva skill");
    if (scope === "project" && selectedProjectId) {
      setProjectSkills(await listProjectSkills(selectedProjectId));
      setSelectedSkillScope("project");
    } else {
      await refresh();
      setSelectedSkillScope("global");
    }
    setSelectedSkillId(created.frontmatter.id);
    setStatus(scope === "project" ? "Skill de proyecto creada" : "Skill global creada");
  }

  async function persistConversation(nextMessages: ChatMessage[]) {
    const currentConversation =
      selectedConversation ??
      (activeConversationId
        ? {
            id: activeConversationId,
            title: titleFromMessages(nextMessages),
            created_at: new Date().toISOString(),
            updated_at: new Date().toISOString(),
            message_count: nextMessages.length,
            last_message: nextMessages.at(-1)?.content ?? null
          }
        : null);
    const conversation = currentConversation
      ? {
          id: currentConversation.id,
          title:
            currentConversation.title === "Playground" || currentConversation.title === "Nuevo hilo"
              ? titleFromMessages(nextMessages)
              : currentConversation.title,
          created_at: currentConversation.created_at,
          updated_at: currentConversation.updated_at,
          messages: nextMessages
        }
      : selectedProjectId
        ? await createProjectConversation(selectedProjectId, titleFromMessages(nextMessages))
        : await createConversation(titleFromMessages(nextMessages));

    const payload = {
      ...conversation,
      messages: nextMessages
    };
    const saved = selectedProjectId
      ? await saveProjectConversation(selectedProjectId, payload)
      : await saveConversation(payload);
    if (selectedProjectId) {
      setSelectedProjectConversationId(saved.id);
      setProjectConversations((current) => [
        summaryFromConversation(saved),
        ...current.filter((item) => item.id !== saved.id)
      ]);
    } else {
      setSelectedConversationId(saved.id);
      setConversations((current) => [
        summaryFromConversation(saved),
        ...current.filter((item) => item.id !== saved.id)
      ]);
    }
  }

  async function handleCreateConversation() {
    const created = selectedProjectId
      ? await createProjectConversation(selectedProjectId, "Nuevo hilo")
      : await createConversation("Nuevo hilo");
    if (selectedProjectId) {
      setSelectedProjectConversationId(created.id);
      setProjectConversations((current) => [summaryFromConversation(created), ...current]);
    } else {
      setSelectedConversationId(created.id);
      setConversations((current) => [summaryFromConversation(created), ...current]);
    }
    setMessages(created.messages);
  }

  async function handleDeleteConversation() {
    if (!activeConversationId) return;
    if (selectedProjectId) {
      await deleteProjectConversation(selectedProjectId, activeConversationId);
      const nextConversations = await listProjectConversations(selectedProjectId);
      setProjectConversations(nextConversations);
      setSelectedProjectConversationId(nextConversations[0]?.id ?? null);
    } else {
      await deleteConversation(activeConversationId);
      const nextConversations = await listConversations();
      setConversations(nextConversations);
      setSelectedConversationId(nextConversations[0]?.id ?? null);
    }
    setMessages([]);
  }

  async function handleImportModel() {
    const path = modelPath.trim();
    if (!path) {
      setStatus("Indica una ruta de modelo o carpeta local");
      return;
    }
    const imported = await importModel(path, undefined, modelFormat);
    setSelectedModelId(imported.id);
    setModelPath(imported.local_path ?? path);
    setSelectedRunnerId(imported.compatible_runners[0] ?? selectedRunnerId);
    await refresh();
    setStatus("Modelo importado desde ruta exacta");
  }

  async function handleScanModels() {
    const path = modelPath.trim();
    if (!path) {
      setStatus("Indica una carpeta para explorar modelos locales");
      return;
    }
    const result = await scanModels(path, modelFormat);
    const nextModels = await listModels();
    setModels(nextModels);
    const firstCompatible =
      result.models.find((model) => model.compatible_runners.includes(selectedRunnerId)) ??
      result.models[0] ??
      null;
    if (firstCompatible) {
      setSelectedModelId(firstCompatible.id);
      setSelectedRunnerId(firstCompatible.compatible_runners[0] ?? selectedRunnerId);
      setModelFormat(firstCompatible.format === "mlx" ? "mlx" : "gguf");
      setModelPath(firstCompatible.local_path ?? result.root);
    }
    const suffix = result.skipped > 0 ? `; ${result.skipped} omitidos` : "";
    setStatus(
      result.imported > 0
        ? `Carpeta explorada: ${result.imported} modelos registrados${suffix}`
        : `No se encontraron modelos ${modelFormat.toUpperCase()} en esa carpeta${suffix}`
    );
  }

  async function handleStartRunner() {
    const path = selectedModel?.local_path ?? modelPath;
    if (!path) {
      setStatus("Indica la ruta de un modelo GGUF antes de arrancar el runner");
      return;
    }
    setHealth(await startRunner(path, settings.context_tokens, selectedRunnerId));
    setStatus("Runner solicitado");
  }

  async function handleStopRunner() {
    await stopRunner();
    await refresh();
    setStatus("Runner detenido");
  }

  async function handleSaveSkill() {
    if (!skillDraft) return;
    const payload = {
      ...skillDraft,
      frontmatter: {
        ...skillDraft.frontmatter,
        temperature: settings.temperature,
        top_p: settings.top_p,
        top_k: settings.top_k,
        repeat_penalty: settings.repeat_penalty,
        thinking: settings.thinking
      }
    };
    const saved =
      selectedSkillScope === "project" && selectedProjectId
        ? await saveProjectSkill(selectedProjectId, payload)
        : await saveSkill(payload);
    setSkillDraft(saved);
    if (selectedSkillScope === "project" && selectedProjectId) {
      setProjectSkills(await listProjectSkills(selectedProjectId));
    } else {
      await refresh();
    }
    setStatus("Skill guardada");
  }

  async function handleSaveExpandedEditor(closeAfterSave = false) {
    if (expandedEditor === "skill") {
      await handleSaveSkill();
    } else if (expandedEditor === "subagent") {
      await handleSaveSubagent();
    }
    if (closeAfterSave) {
      setExpandedEditor(null);
    }
  }

  async function handleExportSkill() {
    if (!selectedSkillId) return;
    setImportExportText(
      selectedSkillScope === "project" && selectedProjectId
        ? await exportProjectSkill(selectedProjectId, selectedSkillId)
        : await exportSkill(selectedSkillId)
    );
  }

  async function handleImportSkill() {
    const imported =
      selectedSkillScope === "project" && selectedProjectId
        ? await importProjectSkill(selectedProjectId, importExportText)
        : await importSkill(importExportText);
    if (selectedSkillScope === "project" && selectedProjectId) {
      setProjectSkills(await listProjectSkills(selectedProjectId));
      setSelectedSkillScope("project");
    } else {
      await refresh();
      setSelectedSkillScope("global");
    }
    setSelectedSkillId(imported.frontmatter.id);
  }

  async function handleDeleteSkill() {
    if (!selectedSkillId) return;
    if (selectedSkillScope === "project" && selectedProjectId) {
      await deleteProjectSkill(selectedProjectId, selectedSkillId);
      setProjectSkills(await listProjectSkills(selectedProjectId));
    } else {
      await deleteSkill(selectedSkillId);
      await refresh();
    }
    setSelectedSkillId(null);
    setSkillDraft(null);
  }

  async function handleDuplicateSkill() {
    if (!selectedSkillId) return;
    const duplicated =
      selectedSkillScope === "project" && selectedProjectId
        ? await duplicateProjectSkill(selectedProjectId, selectedSkillId)
        : await duplicateSkill(selectedSkillId);
    if (selectedSkillScope === "project" && selectedProjectId) {
      setProjectSkills(await listProjectSkills(selectedProjectId));
    } else {
      await refresh();
    }
    setSelectedSkillId(duplicated.frontmatter.id);
  }

  async function handleRunCode() {
    setIsRunningCode(true);
    setCodeResult(null);
    try {
      const result = selectedProjectId
        ? await runProjectCode(selectedProjectId, code, "Cálculo verificable desde el proyecto local")
        : await runCode(code, "Cálculo verificable desde el playground local");
      setCodeResult(result);
      if (selectedProjectId) {
        setCodeRuns(await listProjectCodeRuns(selectedProjectId));
      }
      setStatus("Ejecución de código terminada");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "No se pudo ejecutar el código");
    } finally {
      setIsRunningCode(false);
    }
  }

  async function handleCreateProject() {
    const created = await createProject("Nuevo proyecto");
    setProjects(await listProjects());
    setSelectedProjectId(created.manifest.id);
    setProjectDraft(created);
    setProjectName(created.manifest.name);
    setProjectInstructions(created.instructions);
    setMessages([]);
    setRetrievalPreview([]);
    setStatus("Proyecto creado");
  }

  async function handleToggleProjectArchive() {
    if (!selectedProjectId) return;
    const updated = selectedProjectIsArchived
      ? await restoreProject(selectedProjectId)
      : await archiveProject(selectedProjectId);
    setProjects(await listProjects());
    setSelectedProjectId(updated.manifest.id);
    setProjectDraft(updated);
    setProjectName(updated.manifest.name);
    setProjectInstructions(updated.instructions);
    setStatus(selectedProjectIsArchived ? "Proyecto reactivado" : "Proyecto archivado");
  }

  async function handleDeleteProject() {
    if (!selectedProjectId) return;
    await deleteProject(selectedProjectId);
    const nextProjects = await listProjects();
    setProjects(nextProjects);
    setSelectedProjectId(nextProjects.find((project) => project.status === "active")?.id ?? null);
    setProjectName("");
    setMessages([]);
    setRetrievalPreview([]);
    setStatus("Proyecto eliminado");
  }

  async function handleSaveProjectInstructions() {
    if (!selectedProjectId) return;
    if (!selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para modificar sus instrucciones");
      return;
    }
    const saved = await saveProjectInstructions(selectedProjectId, projectInstructions, projectName);
    setProjectDraft(saved);
    setProjectName(saved.manifest.name);
    setProjectInstructions(saved.instructions);
    setProjects(await listProjects());
    setStatus("Proyecto guardado");
  }

  async function handleAddAttachment() {
    if (!selectedProjectId || !attachmentPath.trim()) return;
    if (!selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para adjuntar archivos");
      return;
    }
    const added = await addProjectAttachment(selectedProjectId, attachmentPath);
    setAttachmentPath("");
    setAttachments(await listProjectAttachments(selectedProjectId));
    setRecentChatAttachments([added]);
    setRetrievalSettings((current) => ({ ...current, enabled: true }));
    setStatus(`Adjunto indexado: ${added.file_name}`);
  }

  async function handleChatAttachmentFiles(files: FileList | null) {
    const selectedFiles = files ? Array.from(files) : [];
    if (selectedFiles.length === 0) return;
    if (!selectedProjectId) {
      setStatus("Selecciona un proyecto para adjuntar archivos");
      return;
    }
    if (!selectedProjectCanEdit) {
      setStatus("Reactiva el proyecto para adjuntar archivos");
      return;
    }

    setIsUploadingAttachment(true);
    setPendingAttachmentNames(selectedFiles.map((file) => file.name));
    setStatus("Adjuntando e indexando archivo");
    try {
      const uploaded: AttachmentMetadata[] = [];
      for (const file of selectedFiles) {
        uploaded.push(await uploadProjectAttachment(selectedProjectId, file));
      }
      setAttachments(await listProjectAttachments(selectedProjectId));
      setRecentChatAttachments(uploaded);
      setRetrievalSettings((current) => ({ ...current, enabled: true }));
      setStatus(
        uploaded.length === 1
          ? `Adjunto indexado: ${uploaded[0].file_name}`
          : `${uploaded.length} adjuntos indexados`
      );
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "No se pudo adjuntar el archivo");
    } finally {
      setIsUploadingAttachment(false);
      setPendingAttachmentNames([]);
      if (chatAttachmentInputRef.current) {
        chatAttachmentInputRef.current.value = "";
      }
    }
  }

  async function handleDeleteAttachment(attachment: AttachmentMetadata) {
    if (!selectedProjectId) return;
    setDeletingAttachmentId(attachment.id);
    setStatus(`Eliminando adjunto: ${attachment.file_name}`);
    try {
      await deleteProjectAttachment(selectedProjectId, attachment.id);
      setAttachments((current) => current.filter((item) => item.id !== attachment.id));
      setRecentChatAttachments((current) => current.filter((item) => item.id !== attachment.id));
      setRetrievalPreview((current) => current.filter((chunk) => chunk.source_id !== attachment.id));
      setStatus(`Adjunto eliminado: ${attachment.file_name}`);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "No se pudo eliminar el adjunto");
    } finally {
      setDeletingAttachmentId(null);
    }
  }

  async function handleBuildRag() {
    if (!selectedProjectId) return;
    const index = await buildProjectRag(selectedProjectId);
    setAttachments(await listProjectAttachments(selectedProjectId));
    setStatus(`Índice local reconstruido: ${index.chunk_count} chunks`);
  }

  async function handleCreateSubagent() {
    if (!selectedProjectId) return;
    const created = await createProjectSubagent(selectedProjectId, "Nuevo subagente");
    setProjectSubagents(await listProjectSubagents(selectedProjectId));
    setSelectedSubagentId(created.frontmatter.id);
    setSubagentDraft(created);
  }

  async function handleSaveSubagent() {
    if (!selectedProjectId || !subagentDraft) return;
    const saved = await saveProjectSubagent(selectedProjectId, subagentDraft);
    setSubagentDraft(saved);
    setSelectedSubagentId(saved.frontmatter.id);
    setProjectSubagents(await listProjectSubagents(selectedProjectId));
    setStatus("Subagente guardado");
  }

  async function handleDuplicateSubagent() {
    if (!selectedProjectId || !selectedSubagentId) return;
    const duplicated = await duplicateProjectSubagent(selectedProjectId, selectedSubagentId);
    setProjectSubagents(await listProjectSubagents(selectedProjectId));
    setSelectedSubagentId(duplicated.frontmatter.id);
  }

  async function handleDeleteSubagent() {
    if (!selectedProjectId || !selectedSubagentId) return;
    await deleteProjectSubagent(selectedProjectId, selectedSubagentId);
    const nextSubagents = await listProjectSubagents(selectedProjectId);
    setProjectSubagents(nextSubagents);
    setSelectedSubagentId(nextSubagents[0]?.id ?? null);
    setSubagentDraft(null);
  }

  async function handleExportSubagent() {
    if (!selectedProjectId || !selectedSubagentId) return;
    setImportExportText(await exportProjectSubagent(selectedProjectId, selectedSubagentId));
  }

  async function handleImportSubagent() {
    if (!selectedProjectId) return;
    const imported = await importProjectSubagent(selectedProjectId, importExportText);
    setProjectSubagents(await listProjectSubagents(selectedProjectId));
    setSelectedSubagentId(imported.frontmatter.id);
  }

  async function handleExportTransfer() {
    if (transferTarget === "skill") {
      await handleExportSkill();
      setStatus("Skill exportada como Markdown");
      return;
    }
    await handleExportSubagent();
    setStatus("Subagente exportado como Markdown");
  }

  async function handleImportTransfer() {
    if (transferTarget === "skill") {
      await handleImportSkill();
      setStatus("Skill importada desde Markdown");
      return;
    }
    await handleImportSubagent();
    setStatus("Subagente importado desde Markdown");
  }

  async function handleRunSubagent() {
    if (!selectedProjectId || !selectedSubagentId) return;
    setSubagentRun(null);
    const trace = await runProjectSubagent(selectedProjectId, selectedSubagentId, {
      document: subagentInput || prompt || messages.at(-1)?.content || ""
    });
    setSubagentRun(trace);
    setStatus(`Subagente ${trace.status}`);
  }

  async function handleListProjectFiles() {
    if (!selectedProjectId) return;
    setToolResult(await runProjectTool(selectedProjectId, "project.list_files"));
    setStatus("Herramienta de lectura ejecutada");
  }

  async function handleReadProjectFile() {
    if (!selectedProjectId) return;
    setToolResult(await runProjectTool(selectedProjectId, "project.read_text_file", { path: toolPath }));
    setStatus("Fichero de proyecto leído");
  }

  async function handleSaveToolPolicy() {
    if (!selectedProjectId || !toolPolicy) return;
    setToolPolicy(await saveProjectToolPolicy(selectedProjectId, toolPolicy));
    setStatus("Política de herramientas guardada");
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <img className="brand-logo" src={hestiaLogo} alt="" />
          <div className="brand-copy">
            <h1>Hestia</h1>
            <p>Control local soberano</p>
          </div>
          <div className="brand-controls" role="group" aria-label="Controles de vista">
            <button
              className="icon-button"
              title="Actualizar"
              aria-label="Actualizar"
              onClick={() => void refresh()}
            >
              <RefreshCw size={15} />
            </button>
            <button
              className={`icon-button theme-toggle${theme === "light" ? " is-active" : ""}`}
              title="Modo claro"
              aria-label="Modo claro"
              aria-pressed={theme === "light"}
              onClick={() => setTheme("light")}
            >
              <Sun size={15} />
            </button>
            <button
              className={`icon-button theme-toggle${theme === "dark" ? " is-active" : ""}`}
              title="Modo oscuro"
              aria-label="Modo oscuro"
              aria-pressed={theme === "dark"}
              onClick={() => setTheme("dark")}
            >
              <Moon size={15} />
            </button>
          </div>
        </div>

        <CollapsiblePanel
          panelId="left-runner"
          title="Runner"
          icon={<Server size={17} />}
          collapsed={collapsedPanels.has("left-runner")}
          onToggle={togglePanel}
        >
          <div className={`status-pill ${displayedHealth?.state ?? "failed"}`}>
            <span>{displayedHealth?.state ?? "sin conexión"}</span>
            <small>{displayedHealth?.endpoint ?? "127.0.0.1"}</small>
          </div>
          {displayedHealth?.last_error ? <p className="muted">{displayedHealth.last_error}</p> : null}
          <label className="field runner-select">
            <span>Backend</span>
            <select
              value={selectedRunnerId}
              onChange={(event) => {
                setSelectedRunnerId(event.target.value);
                const nextModel = models.find((model) =>
                  model.compatible_runners.includes(event.target.value)
                );
                if (nextModel) {
                  setSelectedModelId(nextModel.id);
                  setModelPath(nextModel.local_path ?? "");
                  setModelFormat(nextModel.format === "mlx" ? "mlx" : "gguf");
                }
              }}
            >
              {runnerList?.data.map((runner) => (
                <option key={runner.id} value={runner.id}>
                  {runner.name}
                </option>
              )) ?? <option value="llama_cpp">llama.cpp</option>}
            </select>
          </label>
          <p className="muted">
            {selectedRunner
              ? `${selectedRunner.formats.join(", ")} · ${selectedRunner.hardware.join(", ")}`
              : "Capacidades no cargadas"}
          </p>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-projects"
          title="Proyectos"
          icon={<Folder size={17} />}
          collapsed={collapsedPanels.has("left-projects")}
          onToggle={togglePanel}
          actions={
            <>
              <button className="icon-button" title="Nuevo proyecto" onClick={() => void handleCreateProject()}>
                <FolderPlus size={17} />
              </button>
              <button
                className="icon-button"
                title={selectedProjectIsArchived ? "Reactivar proyecto" : "Archivar proyecto"}
                disabled={!selectedProjectId}
                onClick={() => void handleToggleProjectArchive()}
              >
                {selectedProjectIsArchived ? <ArchiveRestore size={17} /> : <Archive size={17} />}
              </button>
              <button
                className="icon-button danger"
                title="Eliminar proyecto"
                disabled={!selectedProjectId}
                onClick={() => void handleDeleteProject()}
              >
                <Trash2 size={17} />
              </button>
            </>
          }
        >
          <div className="project-list">
            {activeProjects.length === 0 ? (
              <p className="muted">Sin proyectos activos.</p>
            ) : (
              activeProjects.map((project) => (
                <button
                  key={project.id}
                  className={project.id === selectedProjectId ? "project-item active" : "project-item"}
                  onClick={() => {
                    setSelectedProjectId(project.id);
                    setMessages([]);
                    setRetrievalPreview([]);
                  }}
                >
                  <strong>{project.name}</strong>
                  <span>{project.id}</span>
                </button>
              ))
            )}
            {archivedProjects.length > 0 ? (
              <>
                <p className="mini-label">Archivados</p>
                {archivedProjects.map((project) => (
                  <button
                    key={project.id}
                    className={project.id === selectedProjectId ? "project-item archived active" : "project-item archived"}
                    onClick={() => {
                      setSelectedProjectId(project.id);
                      setMessages([]);
                      setRetrievalPreview([]);
                    }}
                  >
                    <strong>{project.name}</strong>
                    <span>{project.id}</span>
                  </button>
                ))}
              </>
            ) : null}
          </div>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-models"
          title="Modelos locales"
          collapsed={collapsedPanels.has("left-models")}
          onToggle={togglePanel}
          actions={
            <>
              <button className="icon-button" title="Arrancar runner" onClick={() => void handleStartRunner()}>
                <Play size={17} />
              </button>
              <button className="icon-button" title="Detener runner" onClick={() => void handleStopRunner()}>
                <Square size={17} />
              </button>
            </>
          }
        >
          <input
            className="model-path"
            value={modelPath}
            onChange={(event) => setModelPath(event.target.value)}
            placeholder={modelFormat === "mlx" ? "/ruta/a/biblioteca-o-modelo-mlx" : "/ruta/a/carpeta-con-gguf-o-modelo.gguf"}
          />
          <div className="model-actions">
            <button
              className="utility-action"
              type="button"
              disabled={!modelPath.trim()}
              onClick={() => void handleImportModel()}
            >
              <FileInput size={16} />
              <span>Importar ruta</span>
            </button>
            <button
              className="utility-action"
              type="button"
              disabled={!modelPath.trim()}
              onClick={() => void handleScanModels()}
            >
              <Search size={16} />
              <span>Explorar carpeta</span>
            </button>
          </div>
          <label className="field runner-select">
            <span>Formato a buscar</span>
            <select value={modelFormat} onChange={(event) => setModelFormat(event.target.value as "gguf" | "mlx")}>
              <option value="gguf">GGUF</option>
              <option value="mlx">MLX</option>
            </select>
          </label>
          <div className="model-list">
            {compatibleModels.length === 0 ? (
              <p className="muted">Importa un modelo compatible con este runner.</p>
            ) : (
              compatibleModels.map((model) => (
                <button
                  key={model.id}
                  className={model.id === selectedModelId ? "model-item active" : "model-item"}
                  onClick={() => {
                    setSelectedModelId(model.id);
                    setModelPath(model.local_path ?? "");
                    setModelFormat(model.format === "mlx" ? "mlx" : "gguf");
                  }}
                >
                  <strong>{model.display_name}</strong>
                  <span>{model.quantization ?? model.format}</span>
                </button>
              ))
            )}
          </div>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-history"
          title="Historial"
          icon={<MessageSquare size={17} />}
          collapsed={collapsedPanels.has("left-history")}
          onToggle={togglePanel}
          actions={
            <>
              <button className="icon-button" title="Nuevo hilo" onClick={() => void handleCreateConversation()}>
                <Plus size={17} />
              </button>
              <button
                className="icon-button danger"
                title="Eliminar hilo"
                onClick={() => void handleDeleteConversation()}
              >
                <Trash2 size={17} />
              </button>
            </>
          }
        >
          <div className="conversation-list">
            {activeConversations.length === 0 ? (
              <p className="muted">Sin hilos guardados.</p>
            ) : (
              activeConversations.map((conversation) => (
                <button
                  key={conversation.id}
                  className={
                    conversation.id === activeConversationId
                      ? "conversation-item active"
                      : "conversation-item"
                  }
                  onClick={() => {
                    if (selectedProjectId) {
                      setSelectedProjectConversationId(conversation.id);
                    } else {
                      setSelectedConversationId(conversation.id);
                    }
                  }}
                >
                  <strong>{conversation.title}</strong>
                  <span>{conversation.last_message ?? `${conversation.message_count} mensajes`}</span>
                </button>
              ))
            )}
          </div>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-skills"
          title="Skills"
          className="grow"
          collapsed={collapsedPanels.has("left-skills")}
          onToggle={togglePanel}
        >
          <div className="skill-create-actions">
            <button type="button" onClick={() => void handleCreateSkill("global")}>
              <Plus size={15} />
              <span>Nueva global</span>
            </button>
            <button
              type="button"
              disabled={!canCreateProjectSkill}
              onClick={() => void handleCreateSkill("project")}
            >
              <Plus size={15} />
              <span>Nueva de proyecto</span>
            </button>
          </div>
          <div className="skill-list">
            <button
              type="button"
              className={!selectedSkillId ? "skill-item skill-item-none active" : "skill-item skill-item-none"}
              onClick={() => {
                setSelectedSkillId(null);
                setSkillDraft(null);
                setStatus("Modo sin skill: el modelo responde sólo con proyecto, RAG e hilo");
              }}
            >
              <strong>Sin skill</strong>
              <span>Chat directo con el modelo seleccionado.</span>
            </button>
            {selectedProjectId ? <p className="mini-label">Del proyecto actual</p> : null}
            {selectedProjectId && projectSkills.length === 0 ? (
              <p className="muted">Sin skills locales.</p>
            ) : null}
            {selectedProjectId
              ? projectSkills.map((skill) => (
                  <button
                    key={`project-${skill.id}`}
                    className={
                      skill.id === selectedSkillId && selectedSkillScope === "project"
                        ? "skill-item active"
                        : "skill-item"
                    }
                    onClick={() => {
                      setSelectedSkillId(skill.id);
                      setSelectedSkillScope("project");
                    }}
                  >
                    <strong>{skill.name}</strong>
                    <span>{skill.description}</span>
                  </button>
                ))
              : null}
            <p className="mini-label">Biblioteca global</p>
            {skills.map((skill) => (
              <button
                key={`global-${skill.id}`}
                className={
                  skill.id === selectedSkillId && selectedSkillScope === "global"
                    ? "skill-item active"
                    : "skill-item"
                }
                onClick={() => {
                  setSelectedSkillId(skill.id);
                  setSelectedSkillScope("global");
                }}
              >
                <strong>{skill.name}</strong>
                <span>{skill.description}</span>
              </button>
            ))}
          </div>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-attachments"
          title="Adjuntos"
          icon={<FileText size={17} />}
          collapsed={collapsedPanels.has("left-attachments")}
          onToggle={togglePanel}
          actions={
            <>
              <button
                className="icon-button"
                title="Adjuntar ruta local"
                disabled={!selectedProjectId || !selectedProjectCanEdit || !attachmentPath.trim()}
                onClick={() => void handleAddAttachment()}
              >
                <UploadCloud size={17} />
              </button>
              <button
                className="icon-button"
                title="Reconstruir índice RAG"
                disabled={!selectedProjectId}
                onClick={() => void handleBuildRag()}
              >
                <Search size={17} />
              </button>
            </>
          }
        >
          <input
            className="model-path"
            value={attachmentPath}
            onChange={(event) => setAttachmentPath(event.target.value)}
            aria-label="Ruta local para adjuntar al proyecto"
            placeholder="/ruta/al/documento.md"
          />
          <div className="attachment-list">
            {attachments.length === 0 ? (
              <p className="muted">Sin adjuntos de proyecto.</p>
            ) : (
              attachments.map((attachment) => (
                <div className="attachment-item" key={attachment.id}>
                  <div className="attachment-copy">
                    <strong>{attachment.file_name}</strong>
                    <span>{attachment.chunk_count} chunks</span>
                  </div>
                  <button
                    className="attachment-delete icon-button"
                    type="button"
                    title="Eliminar adjunto"
                    aria-label={`Eliminar adjunto ${attachment.file_name}`}
                    disabled={!selectedProjectCanEdit || deletingAttachmentId === attachment.id}
                    onClick={() => void handleDeleteAttachment(attachment)}
                  >
                    <X size={14} />
                  </button>
                </div>
              ))
            )}
          </div>
        </CollapsiblePanel>

        <CollapsiblePanel
          panelId="left-subagents"
          title="Subagentes"
          icon={<Bot size={17} />}
          collapsed={collapsedPanels.has("left-subagents")}
          onToggle={togglePanel}
          actions={
            <button className="icon-button" title="Nuevo subagente" onClick={() => void handleCreateSubagent()}>
              <Plus size={17} />
            </button>
          }
        >
          <div className="subagent-list">
            {projectSubagents.length === 0 ? (
              <p className="muted">Sin subagentes locales.</p>
            ) : (
              projectSubagents.map((subagent) => (
                <button
                  key={subagent.id}
                  className={subagent.id === selectedSubagentId ? "subagent-item active" : "subagent-item"}
                  onClick={() => setSelectedSubagentId(subagent.id)}
                >
                  <strong>{subagent.name}</strong>
                  <span>{subagent.step_count} pasos</span>
                </button>
              ))
            )}
          </div>
        </CollapsiblePanel>
      </aside>

      <main className="workspace">
        <section className="chat-pane">
          <div className="chat-toolbar">
            <div>
              <strong>
                {projectDraft?.manifest.name ?? "Playground"} · {selectedSkill?.name ?? "Sin skill"}
              </strong>
              <span>
                {status} · {activeSkillModeLabel}
              </span>
            </div>
            <div className="toolbar-metrics">
              <div
                className={`context-meter level-${contextBudget.level}`}
                title={`Entrada estimada ${formatNumber(contextBudget.inputTokens)} / ${formatNumber(
                  contextBudget.inputBudget
                )}; salida reservada ${formatNumber(contextBudget.outputReserve)}; ${contextBudget.ragLabel}`}
              >
                <span>Contexto</span>
                <span>
                  {formatNumber(contextBudget.inputTokens)} / {formatNumber(contextBudget.inputBudget)}
                </span>
                <div className="context-meter-track" aria-hidden="true">
                  <i style={{ width: `${contextBudget.percent}%` }} />
                </div>
              </div>
              <span>{settings.thinking}</span>
            </div>
          </div>

          <div className="messages">
            {visibleMessages.map((message, index) => {
              const isLast = index === visibleMessages.length - 1;
              const isStreaming = isSending && isLast && message.role === "assistant";
              const author = message.role === "assistant" ? "Hestia" : message.role === "system" ? "Memoria" : "Tú";
              return (
                <article key={`${message.role}-${index}`} className={`message ${message.role}`}>
                  <span className="message-avatar" aria-hidden="true">
                    {message.role === "assistant" ? "H" : message.role === "system" ? "M" : "Tú"}
                  </span>
                  <div className="message-body">
                    <span className="message-role">{author}</span>
                    <div className="message-bubble">
                      {message.reasoning ? (
                        <details className="reasoning">
                          <summary>Razonamiento</summary>
                          <p>{message.reasoning}</p>
                        </details>
                      ) : null}
                      {isStreaming && !message.content ? (
                        <span className="typing-dots" aria-label="Hestia está escribiendo">
                          <i />
                          <i />
                          <i />
                        </span>
                      ) : (
                        <MarkdownMessage content={message.content || "..."} />
                      )}
                      {message.content ? (
                        <button
                          className="message-copy icon-button"
                          type="button"
                          title="Copiar mensaje"
                          aria-label="Copiar mensaje"
                          onClick={() => {
                            void navigator.clipboard?.writeText(message.content);
                          }}
                        >
                          <Copy size={13} />
                        </button>
                      ) : null}
                    </div>
                  </div>
                </article>
              );
            })}
          </div>

          <div className="composer">
            <button
              className="composer-attach icon-button"
              type="button"
              title="Adjuntar"
              aria-label="Adjuntar archivo al chat"
              disabled={isUploadingAttachment || isSending || isCompacting || !selectedProjectCanEdit}
              onClick={() => {
                if (!selectedProjectId) {
                  setStatus("Selecciona un proyecto para adjuntar archivos");
                  return;
                }
                chatAttachmentInputRef.current?.click();
              }}
            >
              <Plus size={19} />
            </button>
            <input
              ref={chatAttachmentInputRef}
              className="visually-hidden"
              type="file"
              multiple
              accept={CHAT_ATTACHMENT_ACCEPT}
              onChange={(event) => void handleChatAttachmentFiles(event.currentTarget.files)}
            />
            <textarea
              value={prompt}
              onChange={(event) => setPrompt(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
                  void handleSend();
                }
              }}
              placeholder={selectedProjectCanEdit ? "Escribe una prueba local... o /compact" : "Proyecto archivado"}
              disabled={isCompacting || !selectedProjectCanEdit}
            />
            <div className="composer-actions">
              <button
                className="secondary-button"
                type="button"
                title="Regenerar última respuesta con los tokens actuales"
                disabled={!canRegenerate || isSending || isCompacting || isUploadingAttachment || !selectedProjectCanEdit}
                onClick={() => void handleRegenerateLastResponse()}
              >
                <RefreshCw size={17} />
                <span>Reintentar</span>
              </button>
              <button
                className="primary-button"
                onClick={() => void handleSend()}
                disabled={isSending || isCompacting || isUploadingAttachment || !selectedProjectCanEdit}
              >
                <Send size={18} />
                <span>{isCompacting ? "Compactando" : isSending ? "Enviando" : "Enviar"}</span>
              </button>
            </div>
            {pendingAttachmentNames.length > 0 || composerAttachments.length > 0 ? (
              <div className="composer-attachments" aria-live="polite">
                {pendingAttachmentNames.map((fileName) => (
                  <span className="composer-attachment-chip pending" key={`pending-${fileName}`}>
                    <FileText size={14} />
                    <span>Adjuntando {fileName}</span>
                  </span>
                ))}
                {composerAttachments.map((attachment) => (
                  <span className="composer-attachment-chip" key={attachment.id}>
                    <FileText size={14} />
                    <span title={attachment.file_name}>
                      {attachment.file_name} · {attachment.chunk_count} chunks
                    </span>
                    <button
                      type="button"
                      title="Eliminar adjunto"
                      aria-label={`Eliminar adjunto ${attachment.file_name}`}
                      disabled={!selectedProjectCanEdit || deletingAttachmentId === attachment.id}
                      onClick={() => void handleDeleteAttachment(attachment)}
                    >
                      <X size={13} />
                    </button>
                  </span>
                ))}
                {hiddenComposerAttachmentCount > 0 ? (
                  <span className="composer-attachment-chip muted-chip">
                    +{hiddenComposerAttachmentCount} más en Adjuntos
                  </span>
                ) : null}
                {attachments.length > 0 ? (
                  <span
                    className={
                      retrievalSettings.enabled
                        ? "composer-attachment-chip rag-state"
                        : "composer-attachment-chip rag-state warn"
                    }
                  >
                    {retrievalSettings.enabled ? "RAG activo" : "RAG apagado: no entra en contexto"}
                  </span>
                ) : null}
              </div>
            ) : null}
            <div className="composer-hint">
              <span>
                {isUploadingAttachment
                  ? "Adjuntando e indexando..."
                  : isCompacting
                  ? "Compactando memoria activa..."
                  : selectedProjectCanEdit
                  ? <>Pulsa <kbd>⌘</kbd> <kbd>Enter</kbd> para enviar</>
                  : "Proyecto archivado · reactívalo para escribir"}
              </span>
              <span>{status}</span>
            </div>
          </div>
        </section>

        <aside className="control-pane">
          <CollapsiblePanel
            panelId="right-project"
            title="Proyecto"
            icon={<BookOpen size={17} />}
            collapsed={collapsedPanels.has("right-project")}
            onToggle={togglePanel}
            actions={
              <button
                className="icon-button"
                title="Guardar proyecto"
                disabled={!selectedProjectId || !projectDraft || !selectedProjectCanEdit || !projectName.trim()}
                onClick={() => void handleSaveProjectInstructions()}
              >
                <Save size={17} />
              </button>
            }
          >
            {projectDraft ? (
              <>
                <p className="muted">
                  {projectDraft.manifest.status === "archived" ? "Archivado" : "Activo"} · {projectDraft.manifest.id}
                </p>
                <label className="field">
                  <span>Nombre</span>
                  <input
                    value={projectName}
                    disabled={!selectedProjectCanEdit}
                    onChange={(event) => setProjectName(event.target.value)}
                  />
                </label>
                <label className="field">
                  <span>Instrucciones</span>
                  <textarea
                    className="project-instructions"
                    value={projectInstructions}
                    disabled={!selectedProjectCanEdit}
                    onChange={(event) => setProjectInstructions(event.target.value)}
                  />
                </label>
              </>
            ) : (
              <p className="muted">Crea o selecciona un proyecto.</p>
            )}
          </CollapsiblePanel>

          <CollapsiblePanel
            panelId="right-retrieval"
            title="Recuperación"
            icon={<Search size={17} />}
            collapsed={collapsedPanels.has("right-retrieval")}
            onToggle={togglePanel}
            actions={
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={retrievalSettings.enabled}
                  onChange={(event) =>
                    setRetrievalSettings({ ...retrievalSettings, enabled: event.target.checked })
                  }
                />
                <span>RAG</span>
              </label>
            }
          >
            <TokenInput
              label="Chunks"
              value={retrievalSettings.max_chunks}
              onChange={(value) => setRetrievalSettings({ ...retrievalSettings, max_chunks: value })}
            />
            <ControlSlider
              label="Score mín."
              min={0}
              max={1}
              step={0.01}
              value={retrievalSettings.min_score}
              onChange={(value) => setRetrievalSettings({ ...retrievalSettings, min_score: value })}
            />
          </CollapsiblePanel>

          <CollapsiblePanel
            panelId="right-sampling"
            title="Muestreo"
            collapsed={collapsedPanels.has("right-sampling")}
            onToggle={togglePanel}
          >
            <ControlSlider
              label="Temperatura"
              min={0}
              max={2}
              step={0.05}
              value={settings.temperature}
              onChange={(value) => setSettings({ ...settings, temperature: value })}
            />
            <ControlSlider
              label="Top-p"
              min={0}
              max={1}
              step={0.01}
              value={settings.top_p}
              onChange={(value) => setSettings({ ...settings, top_p: value })}
            />
            <ControlSlider
              label="Top-k"
              min={0}
              max={200}
              step={1}
              value={settings.top_k}
              onChange={(value) => setSettings({ ...settings, top_k: value })}
            />
            <ControlSlider
              label="Penalización"
              min={1}
              max={2}
              step={0.01}
              value={settings.repeat_penalty}
              onChange={(value) => setSettings({ ...settings, repeat_penalty: value })}
            />
            <label className="field">
              <span>Thinking</span>
              <select
                value={settings.thinking}
                onChange={(event) =>
                  setSettings({ ...settings, thinking: event.target.value as SamplingSettings["thinking"] })
                }
              >
                <option value="off">Off</option>
                <option value="balanced">Balanced</option>
                <option value="deep">Deep</option>
              </select>
            </label>
          </CollapsiblePanel>

          <CollapsiblePanel
            panelId="right-tokens"
            title="Tokens"
            collapsed={collapsedPanels.has("right-tokens")}
            onToggle={togglePanel}
          >
            <TokenInput
              label="Contexto"
              value={settings.context_tokens}
              onChange={(value) => setSettings({ ...settings, context_tokens: value })}
            />
            <TokenInput
              label="Reserva"
              value={settings.reserved_output_tokens}
              onChange={(value) => setSettings({ ...settings, reserved_output_tokens: value })}
            />
            <div className={`context-detail level-${contextBudget.level}`}>
              <div className="context-detail-head">
                <span>Uso estimado</span>
                <strong>{Math.round(contextBudget.percent)}%</strong>
              </div>
              <div className="context-detail-track" aria-hidden="true">
                <i style={{ width: `${contextBudget.percent}%` }} />
              </div>
              <div className="context-detail-grid">
                <span>Entrada</span>
                <strong>
                  {formatNumber(contextBudget.inputTokens)} / {formatNumber(contextBudget.inputBudget)}
                </strong>
                <span>Margen</span>
                <strong>{formatNumber(contextBudget.availableInputTokens)}</strong>
                <span>Salida reservada</span>
                <strong>{formatNumber(contextBudget.outputReserve)}</strong>
                <span>RAG</span>
                <strong>{contextBudget.ragLabel}</strong>
                <span>Compactación</span>
                <strong>{AUTO_COMPACT_THRESHOLD_PERCENT}% auto</strong>
                <span>Archivados</span>
                <strong>{formatNumber(contextBudget.archivedMessages)}</strong>
              </div>
            </div>
            <div className="command-list" aria-label="Comandos del chat">
              <span>Comandos</span>
              <code>/compact</code>
              <code>/context</code>
              <code>/retry</code>
              <code>/help</code>
            </div>
          </CollapsiblePanel>

          <CollapsiblePanel
            panelId="right-skill-editor"
            title="Editor de skill"
            subtitle={selectedSkillEditorLabel}
            icon={<BookOpen size={17} />}
            collapsed={collapsedPanels.has("right-skill-editor")}
            onToggle={togglePanel}
            actions={
              <>
                <button
                  className="icon-button"
                  title="Abrir editor amplio"
                  disabled={!skillDraft}
                  onClick={() => setExpandedEditor("skill")}
                >
                  <Maximize2 size={17} />
                </button>
                <button className="icon-button" title="Duplicar" disabled={!skillDraft} onClick={() => void handleDuplicateSkill()}>
                  <Copy size={17} />
                </button>
                <button className="icon-button" title="Guardar" disabled={!skillDraft} onClick={() => void handleSaveSkill()}>
                  <Save size={17} />
                </button>
                <button className="icon-button danger" title="Eliminar" disabled={!skillDraft} onClick={() => void handleDeleteSkill()}>
                  <Trash2 size={17} />
                </button>
              </>
            }
          >
            {skillDraft ? (
              <div className="editor-fields">
                <label className="field">
                  <span>Nombre</span>
                  <input
                    value={skillDraft.frontmatter.name}
                    onChange={(event) =>
                      setSkillDraft({
                        ...skillDraft,
                        frontmatter: { ...skillDraft.frontmatter, name: event.target.value }
                      })
                    }
                  />
                </label>
                <label className="field">
                  <span>Descripción</span>
                  <input
                    value={skillDraft.frontmatter.description}
                    onChange={(event) =>
                      setSkillDraft({
                        ...skillDraft,
                        frontmatter: { ...skillDraft.frontmatter, description: event.target.value }
                      })
                    }
                  />
                </label>
                <label className="field">
                  <span>Instrucciones</span>
                  <textarea
                    className="skill-textarea"
                    value={skillDraft.instructions}
                    onChange={(event) => setSkillDraft({ ...skillDraft, instructions: event.target.value })}
                  />
                </label>
              </div>
            ) : (
              <p className="muted">Sin skill seleccionada. El chat usará el modelo directamente.</p>
            )}
          </CollapsiblePanel>

          <CollapsiblePanel
            panelId="right-subagent"
            title="Subagente"
            icon={<GitBranch size={17} />}
            collapsed={collapsedPanels.has("right-subagent")}
            onToggle={togglePanel}
            actions={
              <>
                <button
                  className="icon-button"
                  title="Abrir editor amplio"
                  disabled={!subagentDraft}
                  onClick={() => setExpandedEditor("subagent")}
                >
                  <Maximize2 size={17} />
                </button>
                <button className="icon-button" title="Duplicar subagente" onClick={() => void handleDuplicateSubagent()}>
                  <Copy size={17} />
                </button>
                <button className="icon-button" title="Guardar subagente" onClick={() => void handleSaveSubagent()}>
                  <Save size={17} />
                </button>
                <button className="icon-button danger" title="Eliminar subagente" onClick={() => void handleDeleteSubagent()}>
                  <Trash2 size={17} />
                </button>
              </>
            }
          >
            {subagentDraft ? (
              <div className="editor-fields">
                <textarea
                  className="subagent-textarea"
                  value={subagentDraft.markdown}
                  onChange={(event) => setSubagentDraft({ ...subagentDraft, markdown: event.target.value })}
                />
                <textarea
                  className="subagent-input"
                  value={subagentInput}
                  onChange={(event) => setSubagentInput(event.target.value)}
                  placeholder="Entrada document para ejecutar el subagente"
                />
                <button className="primary-button full-width" onClick={() => void handleRunSubagent()}>
                  <Play size={17} />
                  <span>Ejecutar subagente</span>
                </button>
              </div>
            ) : (
              <p className="muted">Selecciona o crea un subagente local.</p>
            )}
          </CollapsiblePanel>
        </aside>
      </main>

      <section className="lower-panel">
        <div className="utility-panel transfer">
          <div className="section-title">
            <div className="section-title-left stacked-title">
              <UploadCloud size={17} />
              <span>Markdown</span>
              <small>{transferScopeLabel}</small>
            </div>
          </div>
          <div className="segmented-control" aria-label="Tipo de recurso portable">
            <button
              className={transferTarget === "skill" ? "active" : ""}
              type="button"
              onClick={() => setTransferTarget("skill")}
            >
              Skill
            </button>
            <button
              className={transferTarget === "subagent" ? "active" : ""}
              type="button"
              disabled={!selectedProjectId}
              onClick={() => setTransferTarget("subagent")}
            >
              Subagente
            </button>
          </div>
          <div className="utility-actions">
            <button
              className="utility-action"
              type="button"
              disabled={!canExportTransfer}
              onClick={() => void handleExportTransfer()}
            >
              <Download size={16} />
              <span>Exportar</span>
            </button>
            <button
              className="utility-action"
              type="button"
              disabled={!canImportTransfer}
              onClick={() => void handleImportTransfer()}
            >
              <FileInput size={16} />
              <span>Importar</span>
            </button>
          </div>
          <textarea
            aria-label={transferPlaceholder}
            value={importExportText}
            onChange={(event) => setImportExportText(event.target.value)}
            placeholder={transferPlaceholder}
          />
        </div>

        <div className="utility-panel">
          <div className="section-title">
            <div className="section-title-left stacked-title">
              <FlaskConical size={17} />
              <span>Python</span>
              <small>reproducible</small>
            </div>
            <button className="icon-button" title="Ejecutar" onClick={() => void handleRunCode()} disabled={isRunningCode}>
              <Play size={17} />
            </button>
          </div>
          <textarea aria-label="Código Python reproducible" value={code} onChange={(event) => setCode(event.target.value)} />
          <pre className="run-output">{codeResult ? codeResult.stdout || codeResult.stderr : "Salida pendiente"}</pre>
          {codeResult ? (
            <div className="artifact-list">
              <span>{codeResult.status}</span>
              <small>{codeResult.run_dir}</small>
              <small>{codeResult.output_files.length} ficheros de salida</small>
            </div>
          ) : null}
          {codeRuns.length > 0 ? (
            <div className="artifact-list compact">
              {codeRuns.slice(0, 3).map((run) => (
                <span key={run.run_id}>
                  {run.status} · {run.purpose}
                </span>
              ))}
            </div>
          ) : null}
        </div>

        <div className="utility-panel citations">
          <div className="section-title">
            <div className="section-title-left stacked-title">
              <Search size={17} />
              <span>Contexto RAG</span>
              <small>{retrievalPreview.length} chunks recuperados</small>
            </div>
          </div>
          {retrievalPreview.length === 0 ? (
            <p className={attachments.length > 0 && !retrievalSettings.enabled ? "rag-empty warning" : "muted"}>
              {attachments.length === 0
                ? "Sin adjuntos recuperables."
                : retrievalSettings.enabled
                  ? "Sin contexto recuperado todavía. Se recuperará al enviar."
                  : "RAG apagado: los adjuntos no entrarán en contexto."}
            </p>
          ) : (
            <div className="citation-list">
              {retrievalPreview.map((chunk, index) => (
                <button
                  type="button"
                  className={index === selectedRagChunkIndex ? "citation-row active" : "citation-row"}
                  key={`${chunk.source_id}-${chunk.chunk_id}`}
                  onClick={() => {
                    setSelectedRagChunkIndex(index);
                    setExpandedEditor("rag");
                  }}
                >
                  <strong title={citationLabel(chunk)}>{citationLabel(chunk)}</strong>
                  <span>{index + 1}/{retrievalPreview.length}</span>
                  <small>score {chunk.score.toFixed(3)}</small>
                  <p>{chunk.text}</p>
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="utility-panel trace">
          <div className="section-title">
            <span>Traza subagente</span>
          </div>
          {subagentRun ? (
            <div className="trace-list">
              <strong>{subagentRun.status}</strong>
              {subagentRun.steps.map((step) => (
                <div className="trace-row" key={step.id}>
                  <span>{step.id}</span>
                  <small>{step.skill_name}</small>
                  <p>{step.error ?? step.output_summary}</p>
                </div>
              ))}
            </div>
          ) : (
            <p className="muted">Sin ejecuciones todavía.</p>
          )}
        </div>

        <div className="utility-panel tools">
          <div className="section-title">
            <div className="section-title-left stacked-title">
              <FileText size={17} />
              <span>Archivos</span>
              <small>{attachments.length} adjuntos · {toolManifest ? "ficheros internos" : "Sin manifiesto"}</small>
            </div>
            <div className="button-row">
              <button className="utility-action compact-action" title="Listar ficheros" onClick={() => void handleListProjectFiles()}>
                <Search size={17} />
                <span>Listar</span>
              </button>
            </div>
          </div>
          <div className="attachment-inline">
            <label className="compact-field">
              <span>Adjuntar ruta local</span>
              <input
                aria-label="Ruta local para adjuntar al proyecto"
                value={attachmentPath}
                onChange={(event) => setAttachmentPath(event.target.value)}
                placeholder="/ruta/al/documento.md"
              />
            </label>
            <button
              className="utility-action"
              title="Adjuntar archivo al proyecto"
              disabled={!selectedProjectId || !selectedProjectCanEdit || !attachmentPath.trim()}
              onClick={() => void handleAddAttachment()}
            >
              <UploadCloud size={17} />
              <span>Adjuntar</span>
            </button>
          </div>
          <label className="compact-field">
            <span>Leer fichero interno</span>
            <input aria-label="Ruta de fichero del proyecto" value={toolPath} onChange={(event) => setToolPath(event.target.value)} />
          </label>
          <button className="primary-button full-width" onClick={() => void handleReadProjectFile()}>
            <FileText size={17} />
            <span>Leer fichero</span>
          </button>
          <div className="artifact-list compact">
            <small>{toolPolicy ? `${toolPolicy.allowed_tools.length} herramientas permitidas` : "Sin política"}</small>
            {attachments.slice(0, 3).map((attachment) => (
              <span key={attachment.id}>
                {attachment.file_name} · {attachment.chunk_count} chunks
              </span>
            ))}
          </div>
          <pre className="run-output">
            {toolResult ? JSON.stringify(toolResult.output, null, 2) : "Sin ejecución"}
          </pre>
          {toolResult?.audit_path ? <small className="muted">{toolResult.audit_path}</small> : null}
        </div>

        <div className="utility-panel logs">
          <div className="section-title">
            <span>Actividad API</span>
          </div>
          {logs.length === 0 ? (
            <p className="muted">Sin peticiones todavía.</p>
          ) : (
            logs.slice(0, 8).map((log) => (
              <div className="log-row" key={log.id}>
                <strong>{log.route}</strong>
                <span>{log.status}</span>
                <small>{log.latency_ms} ms</small>
              </div>
            ))
          )}
        </div>
      </section>

      {expandedEditor ? (
        <div
          className="editor-modal-backdrop"
          onMouseDown={() => setExpandedEditor(null)}
        >
          <div
            ref={expandedEditorRef}
            className="editor-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="expanded-editor-title"
            onMouseDown={(event) => event.stopPropagation()}
          >
            <header className="editor-modal-header">
              <div className="section-title-left stacked-title">
                {expandedEditor === "skill" ? <BookOpen size={18} /> : expandedEditor === "rag" ? <Search size={18} /> : <GitBranch size={18} />}
                <span id="expanded-editor-title">{expandedEditorTitle}</span>
                <small>{expandedEditorSubtitle}</small>
              </div>
              <button className="icon-button" title="Cerrar editor" onClick={() => setExpandedEditor(null)}>
                <X size={18} />
              </button>
            </header>

            {expandedEditor === "skill" && skillDraft ? (
              <div className="expanded-editor-fields">
                <div className="expanded-editor-meta">
                  <label className="field">
                    <span>Nombre</span>
                    <input
                      value={skillDraft.frontmatter.name}
                      onChange={(event) =>
                        setSkillDraft({
                          ...skillDraft,
                          frontmatter: { ...skillDraft.frontmatter, name: event.target.value }
                        })
                      }
                    />
                  </label>
                  <label className="field">
                    <span>Descripción</span>
                    <input
                      value={skillDraft.frontmatter.description}
                      onChange={(event) =>
                        setSkillDraft({
                          ...skillDraft,
                          frontmatter: { ...skillDraft.frontmatter, description: event.target.value }
                        })
                      }
                    />
                  </label>
                </div>
                <label className="field expanded-editor-body">
                  <span>Instrucciones</span>
                  <textarea
                    ref={expandedEditorTextareaRef}
                    className="expanded-editor-textarea"
                    value={skillDraft.instructions}
                    onChange={(event) => setSkillDraft({ ...skillDraft, instructions: event.target.value })}
                  />
                </label>
              </div>
            ) : null}

            {expandedEditor === "subagent" && subagentDraft ? (
              <label className="field expanded-editor-body">
                <span>Markdown YAML del subagente</span>
                <textarea
                  ref={expandedEditorTextareaRef}
                  className="expanded-editor-textarea code"
                  value={subagentDraft.markdown}
                  onChange={(event) => setSubagentDraft({ ...subagentDraft, markdown: event.target.value })}
                />
              </label>
            ) : null}

            {expandedEditor === "rag" && selectedRagChunk ? (
              <div className="rag-modal-content">
                <div className="rag-modal-meta">
                  <span>{selectedRagChunkIndex + 1} / {retrievalPreview.length}</span>
                  <strong>{citationLabel(selectedRagChunk)}</strong>
                  <span>Score {selectedRagChunk.score.toFixed(3)}</span>
                  {selectedRagChunk.page !== null ? <span>Página {selectedRagChunk.page}</span> : null}
                </div>
                <pre className="rag-modal-text">{selectedRagChunk.text}</pre>
              </div>
            ) : null}

            <footer className="editor-modal-footer">
              {expandedEditor === "rag" && selectedRagChunk ? (
                <>
                  <button
                    className="utility-action"
                    type="button"
                    disabled={selectedRagChunkIndex === 0}
                    onClick={() => setSelectedRagChunkIndex((current) => Math.max(0, current - 1))}
                  >
                    <span>Anterior</span>
                  </button>
                  <button
                    className="utility-action"
                    type="button"
                    disabled={selectedRagChunkIndex >= retrievalPreview.length - 1}
                    onClick={() =>
                      setSelectedRagChunkIndex((current) => Math.min(retrievalPreview.length - 1, current + 1))
                    }
                  >
                    <span>Siguiente</span>
                  </button>
                  <button
                    className="utility-action"
                    type="button"
                    onClick={() => void navigator.clipboard?.writeText(citationLabel(selectedRagChunk))}
                  >
                    <Copy size={16} />
                    <span>Copiar cita</span>
                  </button>
                  <button
                    className="utility-action"
                    type="button"
                    onClick={() =>
                      void navigator.clipboard?.writeText(`${citationLabel(selectedRagChunk)}\n\n${selectedRagChunk.text}`)
                    }
                  >
                    <Copy size={16} />
                    <span>Copiar chunk</span>
                  </button>
                  <button className="primary-button" type="button" onClick={() => setExpandedEditor(null)}>
                    <span>Cerrar</span>
                  </button>
                </>
              ) : (
                <>
                  <button className="utility-action" type="button" onClick={() => setExpandedEditor(null)}>
                    <span>Cerrar</span>
                  </button>
                  <button className="utility-action" type="button" onClick={() => void handleSaveExpandedEditor(false)}>
                    <Save size={16} />
                    <span>Guardar</span>
                  </button>
                  <button className="primary-button" type="button" onClick={() => void handleSaveExpandedEditor(true)}>
                    <Save size={17} />
                    <span>Guardar y cerrar</span>
                  </button>
                </>
              )}
            </footer>
          </div>
        </div>
      ) : null}
    </div>
  );
}

interface ControlSliderProps {
  label: string;
  min: number;
  max: number;
  step: number;
  value: number;
  onChange: (value: number) => void;
}

function ControlSlider({ label, min, max, step, value, onChange }: ControlSliderProps) {
  return (
    <label className="field">
      <span>
        {label}
        <strong>{value}</strong>
      </span>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </label>
  );
}

interface TokenInputProps {
  label: string;
  value: number;
  onChange: (value: number) => void;
}

function TokenInput({ label, value, onChange }: TokenInputProps) {
  return (
    <label className="field inline">
      <span>{label}</span>
      <input
        type="number"
        min={1}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </label>
  );
}
