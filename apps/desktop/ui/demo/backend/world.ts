/**
 * The demo backend's state and its command handlers: an in-memory stand-in for the Rust app, serving
 * the sample projects (see `content/`). It keeps just enough state for the UI's flows to behave as
 * they do against the real backend (create, restore, review, preview…); nothing touches the disk.
 */
import type { Channel } from "@tauri-apps/api/core";
import {
  events,
  type AgentCommandError,
  type AgentRunView_Serialize,
  type ChangeSetView_Serialize,
  type DirectoryEntryView,
  type DocumentCommandError,
  type FileChangeView_Serialize,
  type PendingRequestView_Serialize,
  type ProjectCommandError,
  type ProjectView,
  type ProviderView,
  type RestorableSessionView_Serialize,
  type ReviewCommandError,
  type ReviewCommentView_Serialize,
  type RunCommandError,
  type RunConfigurationView_Serialize,
  type RunView_Serialize,
  type SessionCommandError,
  type SessionSetView_Serialize,
  type SessionStatusView,
  type SessionView_Serialize,
  type WorktreeComparisonView_Serialize,
  type WorktreeView_Serialize,
} from "../../src/bindings";
import { isAgentActive, isAgentClearable } from "../../src/features/agents/domain/agentRuns";
import { appSettings } from "../../src/features/settings/domain/appSettings.fixtures";
import { sendOutput, type AllHandlers } from "./ipc";
import { noFileOnDisk, refusal, refusedHandlers } from "./refusals";
import {
  API,
  API_ROOT,
  API_WORKTREES,
  branchAt,
  COUPONS_WT,
  ROUNDING_WT,
  SHOP,
  SHOP_ROOT,
  SHOP_WORKTREES,
  addShopWorktree,
  worktreeOf,
} from "./content/project";
import { COUPONS_CHANGES, lineStats, MAIN_FILES, ROUNDING_CHANGES, type ChangedFile } from "./content/sources";
import {
  bootScript,
  firstTurnScript,
  promptBox,
  ANSWER_SCRIPTS,
  PROMPT_MARK,
  FINISH_SCRIPTS,
  LIVE_SPINNERS,
  RUN_OUTPUT,
  SESSION_SCRIPTS,
  spinnerFrame,
  submittedPrompt,
  typedPrompt,
  type Step,
} from "./content/terminals";
import { previewSurface } from "../preview/surface";
import { agentsOf, catalogItems, catalogDocument, transcriptOf } from "./content/agents";
import { documentContent, documentsOf } from "./content/documents";
import { workflowHandlers } from "./content/workflow";

const MINUTE = 60_000;
const started = Date.now();
const ago = (ms: number) => started - ms;

// ---------------------------------------------------------------------------------------------
// Sessions
// ---------------------------------------------------------------------------------------------

const PROVIDERS: ProviderView[] = [
  {
    kind: "claude",
    status: { state: "available", binaryPath: "/usr/local/bin/claude", version: "2.1.40 (Claude Code)" },
    cliCompatibility: { state: "tested", testedRange: "2.1.x" },
  },
  {
    kind: "codex",
    status: { state: "available", binaryPath: "/usr/local/bin/codex", version: "codex-cli 0.170.0" },
    cliCompatibility: { state: "tested", testedRange: "0.170.x" },
  },
];

const claudeOptions = { provider: "claude", permissionMode: "acceptEdits", model: null, effort: null, extraArgs: [] } as const;
const codexOptions = {
  provider: "codex",
  sandbox: "workspace-write",
  approval: "on-request",
  model: null,
  bypassApprovalsAndSandbox: false,
  extraArgs: [],
} as const;

interface DemoSession extends SessionView_Serialize {
  /** What it printed before the app (re)started, replayed on restore. */
  script: Step[];
}

function demoSession(
  id: string,
  project: ProjectView,
  provider: "claude" | "codex",
  name: string,
  cwd: string,
  status: SessionStatusView,
  tabOrder: number,
): DemoSession {
  return {
    id,
    projectId: project.id,
    provider,
    name,
    cwd,
    providerSessionId: `conv-${id}`,
    status,
    terminalId: null,
    tabOrder,
    launchOptions: provider === "claude" ? { ...claudeOptions, extraArgs: [] } : { ...codexOptions, extraArgs: [] },
    activeWorktree: cwd === project.root ? null : cwd,
    dangerous: false,
    script: SESSION_SCRIPTS[id] ?? [],
  };
}

/** The sessions the previous run left open (offered by the restore dialog). */
function previousSessions(): DemoSession[] {
  return [
    demoSession("s-coupons", SHOP, "claude", "checkout coupons", COUPONS_WT, { state: "working" }, 0),
    demoSession("s-rounding", SHOP, "codex", "cart rounding fix", ROUNDING_WT, { state: "waiting", reason: "permission" }, 1),
    demoSession("s-a11y", SHOP, "claude", "product page a11y", SHOP_ROOT, { state: "idle" }, 2),
    demoSession("s-notes", SHOP, "claude", "release notes 2.4", SHOP_ROOT, { state: "waiting", reason: "question" }, 3),
    demoSession("s-ratelimit", API, "codex", "rate limiter", API_ROOT, { state: "working" }, 4),
  ];
}

// ---------------------------------------------------------------------------------------------
// Terminals
// ---------------------------------------------------------------------------------------------

interface Terminal {
  id: string;
  sessionId: string;
  channel: Channel<ArrayBuffer>;
  /** Text typed at the prompt and not yet submitted (new sessions only). */
  typed: string;
  interactive: boolean;
  /** The end of what it printed last (to tell whether the input box is showing). */
  tail: string;
  /** Everything it printed (repainted after a resize). */
  history: string;
  repaint?: number;
  timers: number[];
}

const terminals = new Map<string, Terminal>();
let terminalCount = 0;

function write(terminal: Terminal, text: string): void {
  terminal.tail = text.slice(-40);
  terminal.history += text;
  sendOutput(terminal.channel, text);
}

/**
 * Agent CLIs repaint their screen when the terminal is resized; the demo clears it and prints the
 * session's output again at the new width (xterm's own reflow can split the cursor's line).
 */
function repaintAfterResize(terminal: Terminal): void {
  window.clearTimeout(terminal.repaint);
  terminal.repaint = window.setTimeout(() => {
    sendOutput(terminal.channel, `\x1b[H\x1b[2J\x1b[3J${terminal.history}`);
  }, 150);
}

function play(terminal: Terminal, steps: readonly Step[], done?: () => void): void {
  let at = 0;
  for (const step of steps) {
    at += step.delay;
    terminal.timers.push(window.setTimeout(() => {
      write(terminal, step.text);
    }, at));
  }
  if (done) terminal.timers.push(window.setTimeout(done, at + 1));
}

function openTerminal(sessionId: string, channel: Channel<ArrayBuffer>, interactive: boolean): Terminal {
  dropTerminal(sessionId);
  terminalCount += 1;
  const terminal: Terminal = { id: `t-${terminalCount}`, sessionId, channel, typed: "", interactive, timers: [], tail: "", history: "" };
  terminals.set(terminal.id, terminal);
  return terminal;
}

function terminalOfSession(sessionId: string): Terminal | undefined {
  return [...terminals.values()].find((t) => t.sessionId === sessionId);
}

/** Ends a session's terminal: what it still had to print is not printed. */
function dropTerminal(sessionId: string): void {
  const terminal = terminalOfSession(sessionId);
  if (!terminal) return;
  for (const timer of terminal.timers) window.clearTimeout(timer);
  window.clearTimeout(terminal.repaint);
  terminals.delete(terminal.id);
}

/** A session name as a worktree and branch name (`Product page polish` → `product-page-polish`). */
function slug(name: string): string {
  return name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "session";
}

/**
 * How fast each session's last turn replays in the live scene, in ms per line: they come to rest one
 * after another (a11y done, then the question, the permission request, and coupons keeps working).
 */
const LIVE_PACE: Record<string, number> = { "s-a11y": 260, "s-notes": 430, "s-rounding": 330, "s-coupons": 210, "s-ratelimit": 300 };

/** The opening of a script shown at once in the live scene: up to the first blank line (header and prompt). */
function splitOpening(script: readonly Step[]): [Step[], Step[]] {
  const blank = script.findIndex((step) => step.text === "\r\n");
  const cut = blank < 0 ? 0 : blank + 1;
  return [script.slice(0, cut), script.slice(cut)];
}

// ---------------------------------------------------------------------------------------------
// The world
// ---------------------------------------------------------------------------------------------

/** What a scenario starts from. */
export interface Scenario {
  /** Sessions the restore dialog offers at startup. */
  restorable: boolean;
  /** A calmer world: one project and its first three sessions (the page's hero shot). */
  focus?: boolean;
  /** Ask nothing at startup: the previous sessions come back as soon as the app asks. */
  autoRestore: boolean;
  /**
   * The page's hero loop: one project and four sessions. Restored sessions show their prompt and wait
   * for `controls.startLive()`, then replay their last turn line by line as if the agents were working
   * now, each reaching its saved status (and Inbox request) at the end.
   */
  live?: boolean;
}

export function createWorld(scenario: Scenario) {
  const live = scenario.live ?? false;
  const openProjects: ProjectView[] = scenario.focus || live ? [SHOP] : [SHOP, API];
  const previous = scenario.focus ? previousSessions().slice(0, 3) : live ? previousSessions().slice(0, 4) : previousSessions();
  const sessions = new Map<string, DemoSession>();
  const restorable = new Map<string, DemoSession>(scenario.restorable ? previous.map((s) => [s.id, s]) : []);
  let sessionCount = 0;
  const comments: ReviewCommentView_Serialize[] = [];
  let commentCount = 0;
  const sets: SessionSetView_Serialize[] = [savedSet()];
  const requests = new Map<string, PendingRequestView_Serialize[]>(initialRequests().map((r) => [r.sessionId, [r]]));
  /** The live scene's requests arrive when their session gets to them. */
  const pending = live ? new Map<string, PendingRequestView_Serialize[]>() : requests;
  /** Live sessions waiting for `startLive`. */
  const liveQueue: (() => void)[] = [];
  const runs: RunView_Serialize[] = [];
  /** Sessions closed in this run (a saved set brings them back). */
  const parked = new Map<string, DemoSession>();
  const resourceTimers = new Map<string, number>();
  /** Subagents the user cleared: no longer listed. */
  const clearedAgents = new Set<string>();

  const listedAgents = (sessionId: string) => agentsOf(sessionId, started).filter((run) => !clearedAgents.has(run.id));

  function clearAgent(run: AgentRunView_Serialize): void {
    clearedAgents.add(run.id);
    void events.agentsChanged.emit({ change: "dismissed", sessionId: run.sessionId, run });
  }

  function emitStatus(session: DemoSession, status: SessionStatusView): void {
    session.status = status;
    void events.sessionChanged.emit({ change: "statusChanged", sessionId: session.id, status, terminalId: session.terminalId ?? null });
  }

  function isAskingInTerminal(session: DemoSession): boolean {
    return session.status.state === "waiting" && session.status.reason === "permission" && session.id in ANSWER_SCRIPTS;
  }

  /** The session's pending request answered (from the Inbox or its terminal): it gets back to work. */
  function answer(session: DemoSession, terminal: Terminal, allowed: boolean): void {
    pending.delete(session.id);
    void events.pendingRequestsChanged.emit({ sessionId: session.id, requests: [] });
    emitStatus(session, { state: "working" });
    play(terminal, ANSWER_SCRIPTS[session.id]?.(allowed) ?? [], () => {
      emitStatus(session, { state: "idle" });
    });
  }

  /** The session as the backend reports it (without the demo's scrollback). */
  function view(session: DemoSession): SessionView_Serialize {
    return Object.fromEntries(Object.entries(session).filter(([key]) => key !== "script")) as SessionView_Serialize;
  }

  /** Starts a session's terminal: its saved scrollback (restore) or a fresh prompt (new). */
  function launch(session: DemoSession, channel: Channel<ArrayBuffer>, fresh: boolean): SessionView_Serialize {
    const terminal = openTerminal(session.id, channel, fresh);
    session.terminalId = terminal.id;
    sessions.set(session.id, session);
    if (fresh) {
      session.status = { state: "starting" };
      const folder = session.cwd.replace(SHOP_ROOT, "acme-shop").replace(API_ROOT, "acme-api");
      play(terminal, bootScript(session.provider, folder, branchAt(session.cwd)), () => {
        emitStatus(session, { state: "idle" });
      });
    } else if (live) {
      const [opening, rest] = splitOpening(session.script);
      const final = session.status;
      session.status = { state: "working" };
      play(terminal, [{ delay: 60, text: opening.map((step) => step.text).join("") }]);
      liveQueue.push(() => {
        playLive(session, terminal, rest, final);
      });
    } else {
      // Resuming reprints the conversation at once, the way an agent CLI does on `--resume`.
      play(terminal, [{ delay: 60, text: session.script.map((step) => step.text).join("") }]);
    }
    return view(session);
  }

  /** Replays the rest of a live session's turn, then settles it: saved status, request, spinner. */
  function playLive(session: DemoSession, terminal: Terminal, rest: readonly Step[], final: SessionStatusView): void {
    const pace = LIVE_PACE[session.id] ?? 300;
    const paced = rest.map((step) => ({ delay: Math.max(step.delay, step.text === "\r\n" ? 80 : pace), text: step.text }));
    play(terminal, paced, () => {
      emitStatus(session, final);
      const waiting = requests.get(session.id);
      if (waiting) {
        pending.set(session.id, waiting);
        void events.pendingRequestsChanged.emit({ sessionId: session.id, requests: waiting });
      }
      const spinner = LIVE_SPINNERS[session.id];
      if (spinner && final.state === "working") {
        let frame = 0;
        terminal.timers.push(
          window.setInterval(() => {
            frame += 1;
            write(terminal, spinnerFrame(spinner(Math.floor(frame / 4)), frame));
          }, 250),
        );
      }
    });
  }

  function changedFilesOf(root: string): ChangedFile[] {
    if (root === COUPONS_WT) return COUPONS_CHANGES;
    if (root === ROUNDING_WT) return ROUNDING_CHANGES;
    return [];
  }

  function changeEntry(file: ChangedFile): FileChangeView_Serialize {
    return {
      path: file.path,
      previousPath: null,
      status: file.before === null ? "added" : file.after === null ? "deleted" : "modified",
      ...lineStats(file),
    };
  }

  function changeSet(directory: string): ChangeSetView_Serialize {
    const root = worktreeOf(directory);
    const files = changedFilesOf(root);
    const worktree = SHOP_WORKTREES.find((w) => w.path === root) ?? API_WORKTREES[0];
    return {
      root,
      branch: branchAt(root),
      head: worktree?.head ?? "0000000",
      base: "main",
      mergeBase: root === SHOP_ROOT || root === API_ROOT ? worktree?.head ?? null : "4f2c9a1",
      uncommitted: files.filter((f) => !f.committed).map(changeEntry),
      onBranch: files.filter((f) => f.committed).map(changeEntry),
    };
  }

  function fileAt(root: string, path: string): string | null {
    const changed = changedFilesOf(root).find((f) => f.path === path);
    if (changed) return changed.after;
    return MAIN_FILES[path] ?? (root === API_ROOT ? "" : null);
  }

  /** A file as a worktree's branch has it: what its agent has not committed is not there. */
  function committedFileAt(root: string, path: string): string | null {
    const changed = changedFilesOf(root).find((f) => f.path === path);
    return changed && !changed.committed ? changed.before : fileAt(root, path);
  }

  function worktreeView(root: string): WorktreeView_Serialize {
    const worktree = [...SHOP_WORKTREES, ...API_WORKTREES].find((w) => w.path === root);
    return { root, branch: branchAt(root), head: worktree?.head ?? null, main: worktree?.isMain ?? false, available: true };
  }

  /** The files of `paths` that read differently at each side, from `left` to `right`. */
  function differences(paths: readonly string[], left: (path: string) => string | null, right: (path: string) => string | null) {
    return [...new Set(paths)]
      .map((path) => ({ path, before: left(path), after: right(path), committed: false }))
      .filter((file) => file.before !== file.after)
      .map(changeEntry);
  }

  function compare(left: string, right: string): WorktreeComparisonView_Serialize {
    const files = [...changedFilesOf(left), ...changedFilesOf(right)];
    return {
      left: worktreeView(left),
      right: worktreeView(right),
      committed: differences(files.filter((f) => f.committed).map((f) => f.path), (path) => committedFileAt(left, path), (path) => committedFileAt(right, path)),
      uncommitted: differences(files.filter((f) => !f.committed).map((f) => f.path), (path) => fileAt(left, path), (path) => fileAt(right, path)),
    };
  }

  function listDir(root: string, path: string): DirectoryEntryView[] {
    const base = path === root ? "" : `${path.slice(root.length + 1)}/`;
    const files = new Set(Object.keys(MAIN_FILES));
    for (const file of changedFilesOf(root)) if (file.after !== null) files.add(file.path);
    if (root === API_ROOT) {
      files.clear();
      for (const file of ["README.md", "package.json", "src/server.ts", "src/middleware/auth.ts", "src/middleware/rateLimit.ts"]) {
        files.add(file);
      }
    }
    const entries = new Map<string, DirectoryEntryView>();
    for (const file of files) {
      if (!file.startsWith(base)) continue;
      const rest = file.slice(base.length);
      const [name, ...deeper] = rest.split("/");
      if (!name) continue;
      const directory = deeper.length > 0;
      entries.set(name, {
        name,
        path: `${path}/${name}`,
        kind: directory ? "directory" : "file",
        symlink: false,
        hidden: name.startsWith("."),
        ignored: false,
        size: directory ? 0 : (MAIN_FILES[file]?.length ?? 400),
      });
    }
    if (base === "" && root !== API_ROOT) {
      entries.set("node_modules", { name: "node_modules", path: `${path}/node_modules`, kind: "directory", symlink: false, hidden: false, ignored: true, size: 0 });
    }
    return [...entries.values()].sort((a, b) =>
      a.kind === b.kind ? a.name.localeCompare(b.name) : a.kind === "directory" ? -1 : 1,
    );
  }

  /** Types text at a session's prompt, as the real app does (never submitted). */
  function typeInto(sessionId: string, text: string): void {
    const terminal = terminalOfSession(sessionId);
    if (!terminal) return;
    for (const timer of terminal.timers) window.clearTimeout(timer);
    terminal.timers = [];
    const box = terminal.tail.endsWith(PROMPT_MARK) ? "" : `\r\x1b[2K${promptBox()}`;
    write(terminal, `${box}${typedPrompt(text)}`);
    const session = sessions.get(sessionId);
    if (session) emitStatus(session, { state: "idle" });
  }

  /** The unsent comments of a session on a worktree, as the one message they are sent in. */
  function composeReview(scope: { sessionId: string; worktreePath: string; note?: string | null }) {
    const drafts = comments.filter((c) => c.sessionId === scope.sessionId && c.worktreePath === scope.worktreePath && c.state === "draft");
    return { drafts, message: reviewMessage(drafts, scope.note ?? null, scope.worktreePath) };
  }

  function runConfiguration(projectId: string): RunConfigurationView_Serialize[] {
    if (projectId !== SHOP.id) return [];
    return [
      {
        key: "script:dev",
        projectId,
        name: "dev",
        command: "pnpm dev",
        cwd: ".",
        env: [],
        port: { var: "PORT", defaultPort: 5173 },
        urlPattern: null,
        origin: "packageScript",
        saved: false,
      },
      {
        key: "script:test",
        projectId,
        name: "test",
        command: "pnpm test",
        cwd: ".",
        env: [],
        port: null,
        urlPattern: null,
        origin: "packageScript",
        saved: false,
      },
    ];
  }

  const runChannels = new Map<string, Channel<ArrayBuffer>>();

  const handlers: AllHandlers = {
    ...refusedHandlers(),

    // Never answers: the status bar's backend indicator (a development aid) stays out of the shots.
    ping: () => new Promise<string>(() => undefined),
    getStorageStatus: () => ({ kind: "ready", schemaVersion: "1", migratedFrom: null, backupPath: null }),
    setNotificationTexts: () => undefined,
    listProviders: () => PROVIDERS,
    listProviderModels: () => [],
    suggestSessionName: (query) =>
      `${query.provider === "claude" ? "Claude" : "Codex"} ${[...sessions.values()].filter((s) => s.projectId === query.projectId).length + 1}`,
    getUiLanguage: () => "en",
    setUiLanguage: (command) => command.language,
    getSettings: () => appSettings(),
    updateSettings: () => appSettings(),
    resetSettings: () => appSettings(),
    languageServerDefaults: () => ({}),
    listLanguageServers: () => [],

    // Projects and worktrees
    listOpenProjects: () => openProjects,
    listRecentProjects: () => openProjects.map((p, i) => ({ id: p.id, name: p.name, root: p.root, isOpen: true, lastOpenedAt: ago(i * 90 * MINUTE) })),
    openProject: () => SHOP,
    closeProject: () => null,
    updateProjectSettings: (command) => ({ ...(openProjects.find((p) => p.id === command.projectId) ?? SHOP), ...command }),
    setProjectTrust: (command) => {
      const index = openProjects.findIndex((p) => p.id === command.projectId);
      const project = openProjects[index];
      if (!project) throw refusal<ProjectCommandError>("notFound", "no such project");
      const changed = { ...project, trusted: command.trusted };
      openProjects[index] = changed;
      return changed;
    },
    getFolderTrust: (query) => {
      const project = openProjects.find((p) => query.path === p.root || query.path.startsWith(`${p.root}/`));
      return { trusted: project?.trusted ?? false, projectId: project?.id ?? null };
    },
    listProjectWorktrees: (query) => (query.projectId === SHOP.id ? SHOP_WORKTREES : API_WORKTREES),
    createProjectWorktree: (command) => ({ path: `${SHOP_ROOT}/.worktrees/${command.name}`, branch: command.name, head: "4f2c9a1", isMain: false, locked: false, prunable: false }),

    // Sessions
    listOpenSessions: () => [...sessions.values()].map(view),
    listRestorableSessions: () =>
      [...restorable.values()].map((s): RestorableSessionView_Serialize => {
        const project = s.projectId === SHOP.id ? SHOP : API;
        return {
          id: s.id,
          name: s.name ?? null,
          provider: s.provider,
          projectId: project.id,
          projectName: project.name,
          projectRoot: project.root,
          projectOpen: true,
          cwd: s.cwd,
          status: s.status,
          lastActiveAt: ago((s.tabOrder + 1) * 7 * MINUTE),
          restorable: true,
          notRestorableReason: null,
        };
      }),
    restoreSession: (command, channel) => {
      const session =
        restorable.get(command.sessionId) ?? parked.get(command.sessionId) ?? previous.find((s) => s.id === command.sessionId);
      if (!session) throw refusal<SessionCommandError>("notFound", "no such session");
      restorable.delete(command.sessionId);
      parked.delete(command.sessionId);
      return launch(session, channel, false);
    },
    discardRestorableSessions: (command) => {
      for (const id of command.sessionIds) restorable.delete(id);
      return null;
    },
    defaultLaunchOptions: (query) => (query.provider === "claude" ? { ...claudeOptions, extraArgs: [] } : { ...codexOptions, extraArgs: [] }),
    createSession: (command, channel) => {
      sessionCount += 1;
      const project = openProjects.find((p) => p.id === command.projectId) ?? SHOP;
      const name = command.name ?? `${command.provider === "codex" ? "Codex" : "Claude"} ${sessionCount}`;
      // Like the real backend: `<root>/.claude/worktrees/<name>` on a new branch `<name>`.
      const given = command.worktree?.name?.trim() ?? "";
      const worktreeName = command.worktree?.create ? (given.length > 0 ? given : slug(name)) : null;
      const worktree = worktreeName ? `${project.root}/.claude/worktrees/${worktreeName}` : project.root;
      if (worktreeName) addShopWorktree(worktree, worktreeName);
      const session = demoSession(`s-new-${sessionCount}`, project, command.provider, name, worktree, { state: "starting" }, sessions.size);
      const created = launch(session, channel, true);
      void events.sessionChanged.emit({ change: "created", session: created });
      return created;
    },
    restartSession: (command, channel) => {
      const session = sessions.get(command.sessionId);
      if (!session) throw refusal<SessionCommandError>("notFound", "no such session");
      return launch(session, channel, true);
    },
    attachSessionOutput: (command, channel) => {
      const terminal = terminalOfSession(command.sessionId);
      if (!terminal) throw refusal<SessionCommandError>("notFound", "no such session");
      terminal.channel = channel;
      sendOutput(channel, terminal.history);
      return null;
    },
    renameSession: (command) => {
      const session = sessions.get(command.sessionId);
      if (!session) throw refusal<SessionCommandError>("notFound", "no such session");
      session.name = command.name;
      void events.sessionChanged.emit({ change: "renamed", sessionId: command.sessionId, name: command.name });
      return view(session);
    },
    closeSession: (command) => {
      close(command.sessionId);
      return null;
    },
    reorderSessions: (command) => {
      command.sessionIds.forEach((id, index) => {
        const session = sessions.get(id);
        if (session) session.tabOrder = index;
      });
      return [...sessions.values()].map(view);
    },
    setActiveSession: () => null,
    nextWaitingSession: (query) => {
      const waiting = [...sessions.values()].filter((s) => s.status.state === "waiting" && s.id !== query.activeSessionId);
      return waiting[0]?.id ?? null;
    },
    sessionLocation: (query) => {
      const session = sessions.get(query.sessionId);
      const cwd = session?.cwd ?? SHOP_ROOT;
      return { cwd, branch: branchAt(cwd), source: { kind: "restored" }, since: ago(20 * MINUTE) };
    },
    typeIntoSession: (command) => {
      typeInto(command.sessionId, command.text);
      return null;
    },

    // Terminals
    writeTerminal: (command) => {
      const terminal = terminals.get(command.terminalId);
      if (!terminal) return null;
      const session = sessions.get(terminal.sessionId);
      if (!terminal.interactive) {
        // A session asking for permission in its own terminal (Codex): y / a allow, n denies.
        const key = command.data.toLowerCase();
        if (session && isAskingInTerminal(session) && ["y", "a", "n"].includes(key)) answer(session, terminal, key !== "n");
        return null;
      }
      for (const char of command.data) {
        if (char === "\r") {
          terminal.interactive = false;
          write(terminal, submittedPrompt(terminal.typed));
          if (session) emitStatus(session, { state: "working" });
          play(terminal, firstTurnScript());
        } else if (char === "\x7f") {
          if (terminal.typed.length > 0) {
            terminal.typed = terminal.typed.slice(0, -1);
            write(terminal, "\b \b");
          }
        } else if (char >= " ") {
          terminal.typed += char;
          write(terminal, char);
        }
      }
      return null;
    },
    resizeTerminal: (command) => {
      const terminal = terminals.get(command.terminalId);
      if (terminal) repaintAfterResize(terminal);
      return null;
    },
    killTerminal: () => null,
    // The demo prints little: it never waits for the page to take its output.
    acknowledgeOutput: () => undefined,

    // Session sets
    listSessionSets: (query) => sets.filter((s) => s.projectId === query.projectId),
    saveSessionSet: (command) => {
      const projectSessions = [...sessions.values()].filter((s) => s.projectId === command.projectId);
      const set: SessionSetView_Serialize = {
        id: `set-${sets.length + 1}`,
        projectId: command.projectId,
        kind: "group",
        name: command.name,
        createdAt: Date.now(),
        updatedAt: Date.now(),
        sessionCount: projectSessions.length,
        entries: projectSessions.map((s) => ({
          layoutSlot: s.id,
          name: s.name ?? null,
          provider: s.provider,
          launchOptions: s.launchOptions,
          dangerous: false,
          cwd: s.cwd,
          worktree: s.activeWorktree ?? null,
          conversationId: s.providerSessionId ?? null,
          sessionId: s.id,
        })),
        layoutJson: command.layoutJson,
      };
      sets.push(set);
      if (command.closeSessions) for (const session of projectSessions) close(session.id);
      void events.sessionSetsChanged.emit({ projectId: command.projectId });
      return set;
    },
    saveSessionForLater: (command) => {
      const session = sessions.get(command.sessionId);
      if (!session) throw new Error("notFound");
      const set: SessionSetView_Serialize = {
        id: `set-${sets.length + 1}`,
        projectId: session.projectId,
        kind: "single",
        name: session.name ?? "Session",
        createdAt: Date.now(),
        updatedAt: Date.now(),
        sessionCount: 1,
        entries: [
          {
            layoutSlot: session.id,
            name: session.name ?? null,
            provider: session.provider,
            launchOptions: session.launchOptions,
            dangerous: false,
            cwd: session.cwd,
            worktree: session.activeWorktree ?? null,
            conversationId: session.providerSessionId ?? null,
            sessionId: session.id,
          },
        ],
        layoutJson: "null",
      };
      sets.push(set);
      close(session.id);
      void events.sessionSetsChanged.emit({ projectId: session.projectId });
      return set;
    },
    updateSessionSet: (command) => {
      const set = sets.find((s) => s.id === command.setId) ?? sets[0];
      if (!set) throw new Error("notFound");
      set.layoutJson = command.layoutJson;
      set.updatedAt = Date.now();
      return set;
    },
    renameSessionSet: (command) => {
      const set = sets.find((s) => s.id === command.setId) ?? sets[0];
      if (!set) throw new Error("notFound");
      set.name = command.name;
      return set;
    },
    deleteSessionSet: (command) => {
      const index = sets.findIndex((s) => s.id === command.setId);
      if (index >= 0) sets.splice(index, 1);
      return null;
    },
    restoreSessionSet: (command) => {
      const set = sets.find((s) => s.id === command.setId);
      if (!set) throw refusal<SessionCommandError>("notFound", "no such set");
      for (const entry of set.entries) {
        const before = parked.get(entry.layoutSlot) ?? previous.find((s) => s.id === entry.layoutSlot);
        if (before) parked.set(before.id, before);
      }
      return {
        setId: set.id,
        layoutJson: set.layoutJson,
        forgotten: command.forget,
        entries: set.entries.map((entry) => ({ result: "resume" as const, layoutSlot: entry.layoutSlot, sessionId: entry.layoutSlot, cwd: entry.cwd, cwdMissing: false })),
      };
    },

    // Subagents
    listSessionAgents: (query) => listedAgents(query.sessionId),
    readAgentTranscript: (query) => transcriptOf(query.agentId),
    watchAgentTranscript: () => null,
    unwatchAgentTranscript: () => null,
    dismissAgent: (command) => {
      const run = agentsOf(command.sessionId, started).find((r) => r.id === command.agentId);
      if (!run) throw refusal<AgentCommandError>("notFound", "no such subagent");
      if (!isAgentClearable(run)) throw refusal<AgentCommandError>("stillRunning", "the subagent is still running");
      if (!clearedAgents.has(run.id)) clearAgent(run);
      return null;
    },
    dismissFinishedAgents: (command) => {
      const ended = listedAgents(command.sessionId).filter((run) => !isAgentActive(run));
      ended.forEach(clearAgent);
      return ended.map((run) => run.id);
    },

    // Inbox
    listPendingRequests: () => [...pending.values()].flat(),
    answerPendingRequest: (command) => {
      const session = sessions.get(command.sessionId);
      const terminal = terminalOfSession(command.sessionId);
      if (session && terminal) answer(session, terminal, command.answer.kind !== "deny");
      return null;
    },

    // Files
    listDirectory: (query) => listDir(worktreeOf(query.root), query.path),
    readFile: (query) => {
      const root = worktreeOf(query.root);
      const content = fileAt(root, query.path.startsWith("/") ? query.path.slice(root.length + 1) : query.path) ?? "";
      return { kind: "text", content, version: { hash: `h-${query.path.length}`, modifiedMs: started } };
    },
    writeFile: () => ({ hash: "h-saved", modifiedMs: Date.now() }),
    findFiles: (query) =>
      Object.keys(MAIN_FILES)
        .filter((p) => p.toLowerCase().includes(query.query.toLowerCase()))
        .slice(0, query.limit)
        .map((p) => ({ name: p.split("/").pop() ?? p, path: `${query.root}/${p}`, relativePath: p })),
    watchRoot: (command) => command.root,
    unwatchRoot: () => null,
    worktreeFileStatus: (query) => {
      const root = worktreeOf(query.root);
      return {
        root,
        entries: changedFilesOf(root)
          .filter((f) => !f.committed)
          .map((f) => ({ path: f.path, status: f.before === null ? ("untracked" as const) : ("modified" as const), staged: false })),
        truncated: false,
      };
    },
    fileLineChanges: () => [],
    revealInSystem: () => null,

    // The documents of a session
    listDocuments: ({ sessionId }) => documentsOf(sessionId, started),
    readDocument: async ({ sessionId, path }) => {
      const content = await documentContent(sessionId, path);
      if (content === null) throw refusal<DocumentCommandError>("notRecorded", "Not a document of this session.");
      return content;
    },
    // The paths its terminal prints are its documents already.
    recordPrintedPath: ({ sessionId, path }) => documentsOf(sessionId, started).find((document) => document.path === path) ?? noFileOnDisk(),
    previewPrintedImage: async ({ sessionId, path }) => {
      const content = await documentContent(sessionId, path);
      return content?.kind === "image" ? content.data : null;
    },

    // Changes and reviews
    listChanges: (query) => changeSet(query.directory),
    // The demo's branches were never pushed.
    listPushedChanges: (query) => ({
      root: worktreeOf(query.directory),
      head: null,
      mergeBase: null,
      files: [],
      isOutdated: false,
      notPushed: 0,
      notHere: 0,
    }),
    readFileAtRevision: (query) => {
      const root = worktreeOf(query.directory);
      const set = changeSet(root);
      // The other side of a worktree comparison: the head of another worktree.
      const other = [COUPONS_WT, ROUNDING_WT].find((path) => path !== root && worktreeView(path).head === query.revision);
      if (other) {
        const text = committedFileAt(other, query.path);
        return text === null ? { kind: "missing" } : { kind: "text", text };
      }
      const file = changedFilesOf(root).find((f) => f.path === query.path);
      if (!file) {
        const text = MAIN_FILES[query.path];
        return text === undefined ? { kind: "missing" } : { kind: "text", text };
      }
      const wantsBefore =
        (query.revision === set.mergeBase && set.mergeBase !== set.head) || (query.revision === set.head && !file.committed);
      const text = query.revision === null ? file.after : wantsBefore ? file.before : file.after;
      return text === null ? { kind: "missing" } : { kind: "text", text };
    },
    setBaseBranch: () => null,
    refreshChanges: () => null,
    listWorktreeChanges: () => ({
      repository: SHOP_ROOT,
      base: "main",
      worktrees: SHOP_WORKTREES.map((w) => ({
        worktree: worktreeView(w.path),
        changes: changeSet(w.path),
      })),
      atRiskFiles: [{ path: "src/cart/totals.ts", worktrees: [COUPONS_WT, ROUNDING_WT] }],
    }),
    compareWorktrees: (query) => compare(worktreeOf(query.left), worktreeOf(query.right)),
    listReviewComments: (query) => comments.filter((c) => c.sessionId === query.sessionId && c.worktreePath === query.worktreePath),
    addReviewComment: (command) => {
      commentCount += 1;
      const session = sessions.get(command.sessionId);
      const comment: ReviewCommentView_Serialize = {
        id: `rc-${commentCount}`,
        projectId: session?.projectId ?? SHOP.id,
        sessionId: command.sessionId,
        subagentId: command.subagentId ?? null,
        worktreePath: command.worktreePath,
        file: command.file,
        side: command.side,
        startLine: command.startLine,
        endLine: command.endLine,
        snippet: command.snippet,
        body: command.body,
        state: "draft",
        createdAt: Date.now(),
        sentAt: null,
      };
      comments.push(comment);
      void events.reviewCommentsChanged.emit({ sessionId: command.sessionId, worktreePath: command.worktreePath });
      return comment;
    },
    updateReviewComment: (command) => {
      const comment = comments.find((c) => c.id === command.commentId);
      if (!comment) throw new Error("notFound");
      comment.body = command.body;
      return comment;
    },
    deleteReviewComment: (command) => {
      const index = comments.findIndex((c) => c.id === command.commentId);
      if (index >= 0) comments.splice(index, 1);
      return null;
    },
    previewReview: (query) => {
      const { drafts, message } = composeReview(query);
      // Nothing in the sample changes reads as a file reference or hides a character.
      return { message, target: { kind: "session" }, commentCount: drafts.length, warnings: { pathReferences: [], invisibleCharacters: [] } };
    },
    sendReview: (command) => {
      const { drafts, message } = composeReview(command);
      if (message !== command.previewedMessage) throw refusal<ReviewCommandError>("previewOutdated", "the review changed since its preview");
      for (const comment of drafts) {
        comment.state = "sent";
        comment.sentAt = Date.now();
      }
      typeInto(command.sessionId, message);
      void events.reviewCommentsChanged.emit({ sessionId: command.sessionId, worktreePath: command.worktreePath });
      return { delivery: "delivered", target: { kind: "session" }, sentAt: Date.now(), message, comments: drafts };
    },
    pullRequestFor: () => null,
    refreshPullRequest: () => null,

    // Skills catalog
    listCatalog: (query) => catalogItems(query.root ?? null),
    readCatalogItem: (query) => catalogDocument(query.path),
    watchCatalog: () => null,
    unwatchCatalog: () => null,

    // Resources
    resourceUsage: () => resourceSample(),
    watchResourceUsage: (command) => {
      window.clearInterval(resourceTimers.get(command.detail));
      const tick = () => {
        void events.resourceUsageChanged.emit({ usage: { ...resourceSample(), detail: command.detail } });
      };
      window.setTimeout(tick, 150);
      resourceTimers.set(command.detail, window.setInterval(tick, Math.max(1000, command.intervalMs)));
      return null;
    },
    unwatchResourceUsage: (command) => {
      window.clearInterval(resourceTimers.get(command.detail));
      resourceTimers.delete(command.detail);
    },

    // Runs and preview
    listRunConfigurations: (query) => runConfiguration(query.projectId),
    listRuns: () => runs,
    startRun: (command) => {
      const configuration = runConfiguration(command.projectId).find((c) => c.key === command.configurationKey);
      const run: RunView_Serialize = {
        id: `run-${runs.length + 1}`,
        projectId: command.projectId,
        configurationKey: command.configurationKey,
        name: configuration?.name ?? "dev",
        worktree: command.worktree,
        sessionId: command.sessionId,
        subagentId: command.subagentId ?? null,
        terminalId: `t-run-${runs.length + 1}`,
        port: 5173,
        url: null,
        status: "running",
        exitCode: null,
        failure: null,
        startedAt: Date.now(),
        endedAt: null,
      };
      runs.push(run);
      window.setTimeout(() => {
        run.url = "http://localhost:5173/";
        void events.runsChanged.emit({ runs: [...runs] });
      }, 1200);
      void events.runsChanged.emit({ runs: [...runs] });
      return run;
    },
    stopRun: (command) => {
      const run = runs.find((r) => r.id === command.runId);
      if (!run) throw new Error("notFound");
      run.status = "stopped";
      run.endedAt = Date.now();
      void events.runsChanged.emit({ runs: [...runs] });
      return run;
    },
    restartRun: (command) => {
      const run = runs.find((r) => r.id === command.runId);
      if (!run) throw refusal<RunCommandError>("runNotFound", "no such run");
      return run;
    },
    stopAllRuns: () => 0,
    forgetRun: () => null,
    attachRunOutput: (command, channel) => {
      runChannels.set(command.runId, channel);
      let at = 0;
      for (const step of RUN_OUTPUT) {
        at += step.delay;
        window.setTimeout(() => {
          sendOutput(channel, step.text);
        }, at);
      }
      return null;
    },
    ...previewSurface.handlers((sessionId, text) => {
      typeInto(sessionId, text);
    }),

    ...workflowHandlers(),
  };

  function close(sessionId: string): void {
    const session = sessions.get(sessionId);
    if (!session) return;
    dropTerminal(sessionId);
    sessions.delete(sessionId);
    session.terminalId = null;
    parked.set(sessionId, session);
    void events.sessionChanged.emit({ change: "closed", sessionId, projectId: session.projectId });
  }

  /** Demo controls the capture script drives (`window.__demo`). */
  const controls = {
    /** Ends the session's turn: a closing summary, the prompt, and Idle. */
    finishTurn(sessionId: string): void {
      const session = sessions.get(sessionId);
      const terminal = terminalOfSession(sessionId);
      if (!session || !terminal) return;
      for (const timer of terminal.timers) window.clearTimeout(timer);
      terminal.timers = [];
      play(terminal, FINISH_SCRIPTS[sessionId] ?? [{ delay: 0, text: promptBox() }]);
      emitStatus(session, { state: "idle" });
    },
    /** The live scene: every restored session starts working now. */
    startLive(): void {
      for (const start of liveQueue.splice(0)) start();
    },
    setStatus(sessionId: string, status: SessionStatusView): void {
      const session = sessions.get(sessionId);
      if (session) emitStatus(session, status);
    },
  };

  return { handlers, sessions, pending, controls };
}

function initialRequests(): PendingRequestView_Serialize[] {
  return [
    // Codex has no external approval: a waiting Codex session can only be opened (it asks in its
    // terminal), as the real Inbox shows it.
    {
      id: "waiting-s-rounding",
      sessionId: "s-rounding",
      kind: "openSession",
      agentId: null,
      agentType: null,
      agentDescription: null,
      toolName: null,
      summary: "",
      detail: { kind: "none" },
      toolInputJson: "null",
      unshownFields: [],
      suggestions: [],
      cwd: null,
      receivedAt: ago(2 * MINUTE),
    },
    {
      id: "req-2",
      sessionId: "s-notes",
      kind: "question",
      agentId: null,
      agentType: null,
      agentDescription: null,
      toolName: "AskUserQuestion",
      summary: "Which audience should the notes be written for?",
      detail: {
        kind: "questions",
        questions: [
          {
            question: "Which audience should the notes be written for?",
            header: "Audience",
            multiSelect: false,
            options: [
              { label: "Customers", description: "What changed in the shop" },
              { label: "Developers", description: "APIs, migrations, internals" },
              { label: "Both", description: "Two sections" },
            ],
          },
        ],
      },
      toolInputJson: "{}",
      unshownFields: [],
      suggestions: [],
      cwd: SHOP_ROOT,
      receivedAt: ago(5 * MINUTE),
    },
  ];
}

/** The review message, in the shape the real backend composes it (`reviews` review_composer). */
function reviewMessage(comments: readonly ReviewCommentView_Serialize[], note: string | null, worktree: string): string {
  let message = `Code review of your changes in \`${worktree}\`. Please apply these comments.\n`;
  if (note?.trim()) message += `\n${note.trim()}\n`;
  comments.forEach((comment, index) => {
    const range = comment.startLine === comment.endLine ? `${comment.startLine}` : `${comment.startLine}-${comment.endLine}`;
    const side = comment.side === "old" ? " (before the change)" : "";
    message += `\n## ${index + 1}. \`${comment.file}:${range}\`${side}\n\n\`\`\`\n${comment.snippet}\n\`\`\`\n\n${comment.body}\n`;
  });
  return message;
}

function savedSet(): SessionSetView_Serialize {
  const entry = (id: string, name: string, provider: "claude" | "codex", cwd: string) => ({
    layoutSlot: id,
    name,
    provider,
    launchOptions: provider === "claude" ? { ...claudeOptions, extraArgs: [] } : { ...codexOptions, extraArgs: [] },
    dangerous: false,
    cwd,
    worktree: cwd === SHOP_ROOT ? null : cwd,
    conversationId: `conv-${id}`,
    sessionId: null,
  });
  return {
    id: "set-1",
    projectId: SHOP.id,
    kind: "group",
    name: "Release prep",
    createdAt: started - 3 * 24 * 60 * MINUTE,
    updatedAt: started - 26 * 60 * MINUTE,
    sessionCount: 2,
    entries: [entry("s-a11y", "product page a11y", "claude", SHOP_ROOT), entry("s-notes", "release notes 2.4", "claude", SHOP_ROOT)],
    layoutJson: "null",
  };
}

const GB = 1024 * 1024 * 1024;
const MB = 1024 * 1024;

function resourceSample() {
  const jitter = (base: number) => Math.round((base + (Math.random() - 0.5) * base * 0.3) * 100) / 100;
  const row = (sessionId: string, name: string, provider: string, project: string, cpu: number, memory: number) => ({
    kind: "session" as const,
    sessionId,
    terminalId: null,
    name,
    provider,
    projectName: project,
    cpuPercent: jitter(cpu),
    memoryBytes: memory,
    processCount: 3,
    top: [
      { pid: 41200 + Math.round(cpu), name: provider === "claude" ? "claude" : "codex", cpuPercent: jitter(cpu * 0.8), memoryBytes: memory * 0.7 },
      { pid: 41300 + Math.round(cpu), name: "node", cpuPercent: jitter(cpu * 0.2), memoryBytes: memory * 0.3 },
    ],
  });
  const rows = [
    row("s-coupons", "checkout coupons", "claude", "acme-shop", 2.6, 0.42 * GB),
    row("s-rounding", "cart rounding fix", "codex", "acme-shop", 0.3, 0.18 * GB),
    row("s-a11y", "product page a11y", "claude", "acme-shop", 0.1, 0.31 * GB),
    row("s-notes", "release notes 2.4", "claude", "acme-shop", 0.2, 0.29 * GB),
    row("s-ratelimit", "rate limiter", "codex", "acme-api", 1.4, 0.21 * GB),
    { kind: "app" as const, sessionId: null, terminalId: null, name: "tack-ide", provider: null, projectName: null, cpuPercent: jitter(0.6), memoryBytes: 310 * MB, processCount: 4, top: [] },
  ];
  return {
    detail: "full" as const,
    sampledAt: Date.now(),
    cpuCount: 16,
    rows,
    totals: {
      cpuPercent: rows.reduce((sum, r) => sum + r.cpuPercent, 0),
      memoryBytes: rows.reduce((sum, r) => sum + r.memoryBytes, 0),
      processCount: rows.reduce((sum, r) => sum + r.processCount, 0),
    },
  };
}
