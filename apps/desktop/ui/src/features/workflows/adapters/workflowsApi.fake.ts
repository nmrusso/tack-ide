import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import type {
  ArtifactsChangedEvent,
  ArtifactView_Serialize,
  PlanView_Serialize,
  SessionWorkflowView_Serialize,
  TaskListView_Serialize,
  TaskProgressView_Serialize,
  TaskView,
  WorkflowCommandError,
  WorkflowFeaturesView_Serialize,
  WorkflowPresetOptionView_Serialize,
  WorkflowPreviewView_Serialize,
  WorkflowProfileDraft_Serialize,
  WorkflowSetupView_Serialize,
} from "@/bindings";
import type * as WorkflowsApi from "./workflowsApi";

/**
 * In-memory backend for the workflows api in tests: what each call answers. Tests mutate it and call
 * `emitChanged` to simulate an agent writing. Use with `vi.mock("@/features/workflows/adapters/workflowsApi", …)`.
 */
export interface FakeWorkflowsBackend {
  /** What `resolveWorkflow` answers, or the error it rejects with. */
  workflow: SessionWorkflowView_Serialize | WorkflowCommandError;
  artifacts: ArtifactView_Serialize[];
  /** The listing was cut. */
  isCut: boolean;
  /** Task lists by file path; one that is asked for and not here could not be read. */
  taskLists: Record<string, TaskListView_Serialize>;
  /** The answer with the task lists was cut. */
  taskListsCut: boolean;
  /** Document text by file path. */
  documents: Record<string, string>;
  plans: PlanView_Serialize[] | WorkflowCommandError;
  /** The plans index was cut. */
  plansCut: boolean;
  /** What `listFeatures` answers (`dir: null`: the profile has no `{feature}`). */
  features: WorkflowFeaturesView_Serialize | WorkflowCommandError;
  /** The project's workflow setup; the setup calls change it like the backend would. */
  setup: WorkflowSetupView_Serialize;
  /** What `preview` answers; by default it is derived from the profile asked for. */
  preview: ((profile: WorkflowProfileDraft_Serialize) => WorkflowPreviewView_Serialize) | WorkflowCommandError;
  /** Watched roots, in call order (unwatch removes). */
  watched: string[];
  emitChanged: (event: ArtifactsChangedEvent) => void;
  /** How many `listen` registrations are alive. */
  readonly listeners: number;
}

export const ROOT = "/work/alpha";

export function progressOf(tasks: readonly TaskView[]): TaskProgressView_Serialize {
  return {
    done: tasks.filter((task) => task.state === "done").length,
    total: tasks.length,
    blocked: tasks.filter((task) => task.state === "blocked").length,
    current: tasks.find((task) => task.state === "inProgress")?.text ?? null,
  };
}

export function task(text: string, state: TaskView["state"], depth = 0, line = 1): TaskView {
  return { text, state, depth, line };
}

export const PLAN_PATH = ".CHANGELOG/m7-workflows/PLAN.md";
export const FEATURE_PATH = ".CHANGELOG/m7-workflows/feature.md";
const NOTES_PATH = ".CHANGELOG/m7-workflows/notes.md";

export const PLAN_TASKS: TaskView[] = [
  task("T1 Build the backend", "done", 0, 10),
  task("T2 Build the panel", "inProgress", 0, 12),
  task("Write the tests", "pending", 1, 13),
  task("T3 Ship it", "blocked", 0, 14),
];

const MARKERS = { pending: "[ ]", inProgress: "[>]", done: "[x]", blocked: "[!]", section: null };

/** The bundled presets as the backend offers them (Project settings → Artifacts). */
function presetOptions(): WorkflowPresetOptionView_Serialize[] {
  const doc = (id: string, label: string, pattern: string, isGlob = false) => ({
    id,
    label,
    pattern,
    isGlob,
    kind: "doc" as const,
    markers: null,
  });
  return [
    {
      preset: "sdd",
      name: "SDD",
      profile: {
        name: "SDD",
        ticket: { fromBranch: "^(?P<id>[A-Z]+-\\d+)$", url: null },
        feature: null,
        artifacts: [
          { id: "plan", label: "Plan", pattern: ".CHANGELOG/{ticket}/PLAN.md", isGlob: false, kind: "tasks", markers: MARKERS },
          doc("feature", "Feature", ".CHANGELOG/{ticket}/feature.md"),
          doc("tests", "Tests", ".CHANGELOG/{ticket}/tests.md"),
          doc("other", "Other", ".CHANGELOG/{ticket}/*.md", true),
        ],
      },
    },
    {
      preset: "specKit",
      name: "Spec Kit",
      profile: {
        name: "Spec Kit",
        ticket: null,
        feature: { dir: "specs", from: "branch" },
        artifacts: [
          doc("spec", "Spec", "specs/{feature}/spec.md"),
          doc("plan", "Plan", "specs/{feature}/plan.md"),
          { id: "tasks", label: "Tasks", pattern: "specs/{feature}/tasks.md", isGlob: false, kind: "tasks", markers: MARKERS },
          doc("other", "Other", "specs/{feature}/**/*.md", true),
        ],
      },
    },
    {
      preset: "kiro",
      name: "Kiro",
      profile: {
        name: "Kiro",
        ticket: null,
        feature: { dir: ".kiro/specs", from: "branch" },
        artifacts: [
          doc("requirements", "Requirements", ".kiro/specs/{feature}/requirements.md"),
          doc("design", "Design", ".kiro/specs/{feature}/design.md"),
          {
            id: "tasks",
            label: "Tasks",
            pattern: ".kiro/specs/{feature}/tasks.md",
            isGlob: false,
            kind: "tasks",
            markers: { ...MARKERS, inProgress: "[-]" },
          },
          doc("other", "Other", ".kiro/specs/{feature}/*.md", true),
        ],
      },
    },
  ];
}

/** The profile of a bundled preset. */
export function presetProfileOf(preset: WorkflowPresetOptionView_Serialize["preset"]): WorkflowProfileDraft_Serialize {
  const option = presetOptions().find((p) => p.preset === preset);
  if (!option) throw new Error(`no preset ${preset}`);
  return option.profile;
}

export const PROJECT_ID = "p-alpha";
export const REPO_FILE = `${ROOT}/.tack/workflow.toml`;

/** A setup with nothing set in the app, `detected` (or nothing) recognized in the repository. */
export function detectedSetup(detected: WorkflowSetupView_Serialize["detected"] = "sdd"): WorkflowSetupView_Serialize {
  const presets = presetOptions();
  const profile = presets.find((option) => option.preset === detected)?.profile ?? null;
  return {
    projectId: PROJECT_ID,
    source: detected === null ? "none" : "detected",
    preset: detected,
    profile,
    detected,
    repoFile: REPO_FILE,
    problem: null,
    presets,
  };
}

/** What a profile would show on branch `m7-workflows`: the files of its `path` artifacts, the first one existing. */
function previewOf(profile: WorkflowProfileDraft_Serialize): WorkflowPreviewView_Serialize {
  const ticket = profile.ticket === null ? null : { id: "m7-workflows", url: null };
  const feature = profile.feature === null ? null : "001-photos";
  return {
    root: ROOT,
    branch: "m7-workflows",
    ticket,
    feature,
    artifacts: profile.artifacts.map((artifact, index) => {
      const needs = artifact.pattern.includes("{ticket}") && ticket === null ? "ticket" : null;
      const path = artifact.pattern.replace("{ticket}", ticket?.id ?? "").replace("{feature}", feature ?? "");
      return {
        id: artifact.id || artifact.label.toLowerCase(),
        label: artifact.label,
        kind: artifact.kind,
        files:
          needs !== null || artifact.isGlob
            ? []
            : [{ path, exists: index === 0, progress: index === 0 && artifact.kind === "tasks" ? progressOf(PLAN_TASKS) : null }],
        missingVariable: needs,
      };
    }),
    isCut: false,
  };
}

/** A project on branch `m7-workflows` with the SDD profile: a plan, a feature doc and a glob doc. */
export function sddBackend(): FakeWorkflowsBackend {
  const progress = progressOf(PLAN_TASKS);
  const backend: FakeWorkflowsBackend = {
    workflow: {
      root: ROOT,
      branch: "m7-workflows",
      profile: { name: "SDD", version: 1 },
      ticket: { id: "m7-workflows", url: "https://tracker.example.com/issue/m7-workflows" },
    },
    artifacts: [
      {
        id: "plan",
        label: "Plan",
        kind: "tasks",
        files: [{ path: PLAN_PATH, exists: true, progress }],
        missingVariable: null,
      },
      {
        id: "feature",
        label: "Feature",
        kind: "doc",
        files: [{ path: FEATURE_PATH, exists: true, progress: null }],
        missingVariable: null,
      },
      {
        id: "tests",
        label: "Tests",
        kind: "doc",
        files: [{ path: ".CHANGELOG/m7-workflows/tests.md", exists: false, progress: null }],
        missingVariable: null,
      },
      {
        id: "other",
        label: "Other",
        kind: "doc",
        files: [{ path: NOTES_PATH, exists: true, progress: null }],
        missingVariable: null,
      },
    ],
    isCut: false,
    taskLists: {
      [PLAN_PATH]: { artifactId: "plan", path: PLAN_PATH, exists: true, progress, tasks: PLAN_TASKS, isCut: false },
    },
    taskListsCut: false,
    documents: {
      [FEATURE_PATH]: "# Feature\n\nShows the **artifacts**.\n\n| a | b |\n| - | - |\n| 1 | 2 |\n",
      [NOTES_PATH]: "# Notes\n\n<script>alert(1)</script>\n",
    },
    plans: [],
    plansCut: false,
    features: { dir: null, features: [], current: null, branchFeature: null },
    setup: detectedSetup("sdd"),
    preview: previewOf,
    watched: [],
    emitChanged: () => undefined,
    listeners: 0,
  };
  return backend;
}

/** A rejection shaped like the backend's (`{ kind, message }`), carried by an `Error`. */
function rejection(error: WorkflowCommandError): Promise<never> {
  return Promise.reject(Object.assign(new Error(error.message), error));
}

const notFound: WorkflowCommandError = { kind: "notFound", message: "no such file" };

function isError(value: object): value is WorkflowCommandError {
  return "kind" in value && "message" in value;
}

function answer<T extends object>(value: T | WorkflowCommandError): Promise<T> {
  return isError(value) ? rejection(value) : Promise.resolve(value);
}

/** The progress of the first task list that has one, as the backend answers for a session's badge. */
function firstProgress(artifacts: readonly ArtifactView_Serialize[]): TaskProgressView_Serialize | null {
  const files = artifacts.filter((artifact) => artifact.kind === "tasks").flatMap((artifact) => artifact.files);
  return structuredClone(files.find((file) => file.exists && file.progress !== null)?.progress ?? null);
}

/** Points the mocked api module at `backend`. */
export function installFakeBackend(api: typeof WorkflowsApi, backend: FakeWorkflowsBackend): void {
  const changed = fakeEvent<ArtifactsChangedEvent>();
  backend.emitChanged = changed.emit;
  Object.defineProperty(backend, "listeners", { configurable: true, get: () => changed.listeners() });

  vi.mocked(api.resolveWorkflow).mockImplementation(() => answer(backend.workflow));
  vi.mocked(api.listArtifacts).mockImplementation(() =>
    isError(backend.workflow)
      ? rejection(backend.workflow)
      : Promise.resolve({ artifacts: structuredClone(backend.artifacts), isCut: backend.isCut }),
  );
  vi.mocked(api.readPlanProgress).mockImplementation(() =>
    isError(backend.workflow) ? rejection(backend.workflow) : Promise.resolve(firstProgress(backend.artifacts)),
  );
  vi.mocked(api.readTaskLists).mockImplementation((_location, files) =>
    Promise.resolve({
      lists: files.map((file) => structuredClone(backend.taskLists[file.path])).filter((list) => list !== undefined),
      isCut: backend.taskListsCut,
    }),
  );
  vi.mocked(api.readDocument).mockImplementation((_root, path) => {
    const content = backend.documents[path];
    return content === undefined ? rejection(notFound) : Promise.resolve({ path, content });
  });
  vi.mocked(api.listPlans).mockImplementation(() =>
    isError(backend.plans) ? rejection(backend.plans) : Promise.resolve({ plans: backend.plans, isCut: backend.plansCut }),
  );
  vi.mocked(api.watchArtifacts).mockImplementation((location) => {
    backend.watched.push(location.root);
    return Promise.resolve();
  });
  vi.mocked(api.unwatchArtifacts).mockImplementation((root) => {
    backend.watched = backend.watched.filter((watched) => watched !== root);
    return Promise.resolve();
  });
  vi.mocked(api.listFeatures).mockImplementation(() => answer(structuredClone(backend.features)));
  const setupAnswer = () => Promise.resolve(structuredClone(backend.setup));
  vi.mocked(api.getSetup).mockImplementation(setupAnswer);
  vi.mocked(api.savePreset).mockImplementation((_projectId, preset) => {
    const option = backend.setup.presets.find((p) => p.preset === preset);
    backend.setup = { ...backend.setup, source: "app", preset, profile: option?.profile ?? null };
    return setupAnswer();
  });
  vi.mocked(api.saveCustomProfile).mockImplementation((_projectId, profile) => {
    backend.setup = { ...backend.setup, source: "app", preset: null, profile: structuredClone(profile) };
    return setupAnswer();
  });
  vi.mocked(api.setOff).mockImplementation((_projectId, off) => {
    const detected = backend.setup.detected;
    const profile = backend.setup.presets.find((p) => p.preset === detected)?.profile ?? null;
    backend.setup = off
      ? { ...backend.setup, source: "off", preset: null, profile: null }
      : { ...backend.setup, source: detected === null ? "none" : "detected", preset: detected, profile };
    return setupAnswer();
  });
  vi.mocked(api.exportToRepo).mockImplementation(() => {
    backend.setup = { ...backend.setup, source: "repo", preset: null };
    return setupAnswer();
  });
  vi.mocked(api.preview).mockImplementation((_projectId, profile) =>
    isError(backend.preview) ? rejection(backend.preview) : Promise.resolve(backend.preview(profile)),
  );
  vi.mocked(api.onArtifactsChanged).mockImplementation(changed.listen);
}

/** The mock factory for `vi.mock("@/features/workflows/adapters/workflowsApi", …)`: real guard, mocked calls. */
export async function mockWorkflowsApi(
  importOriginal: <T>() => Promise<T>,
): Promise<typeof WorkflowsApi> {
  const actual = await importOriginal<typeof WorkflowsApi>();
  return {
    isWorkflowCommandError: actual.isWorkflowCommandError,
    resolveWorkflow: vi.fn(),
    listArtifacts: vi.fn(),
    readPlanProgress: vi.fn(),
    readTaskLists: vi.fn(),
    readDocument: vi.fn(),
    listPlans: vi.fn(),
    watchArtifacts: vi.fn(),
    unwatchArtifacts: vi.fn(),
    listFeatures: vi.fn(),
    getSetup: vi.fn(),
    savePreset: vi.fn(),
    saveCustomProfile: vi.fn(),
    setOff: vi.fn(),
    exportToRepo: vi.fn(),
    preview: vi.fn(),
    onArtifactsChanged: vi.fn(),
  };
}
