import { useEffect, useState } from "react";
import type { ProjectView, ProviderKindView, ProviderView } from "@/bindings";
import { useProjectsStore } from "@/features/projects";
import { useProvidersStore } from "@/features/providers";
import { useAsyncSubmit } from "@/shared/hooks/useAsyncSubmit";
import { pickOption } from "@/shared/lib/list";
import { launchOptionsToSend, reservedLaunchArgument } from "../../domain/launchOptions";
import type { LaunchOptions, SessionErrorKind, SessionRefusal } from "../../domain/types";
import { worktreeNameFrom } from "../../domain/worktreeNameTemplate";
import { createSession, launchDefaults, suggestedSessionName } from "../actions/sessionActions";
import { useSessionsUiStore } from "../stores/sessionsUiStore";

const isAvailable = (provider: ProviderView) => provider.status.state === "available";

/** Errors about the worktree name: the name field shows them. */
const WORKTREE_NAME_ERRORS: readonly SessionErrorKind[] = ["invalidWorktreeName", "worktreeNameTaken"];

/** What the New session form shows and what its fields do (one per opening: mount it per opening). */
export interface NewSessionForm {
  /** The detected providers; `null` while detecting. */
  providers: ProviderView[] | null;
  available: ProviderView[];
  /** The user's choice while it stays available, else the first available one. */
  provider: ProviderKindView | null;
  chooseProvider: (value: string) => void;
  /** The project the dialog opened for, while it is open: not asked. `null`: the form asks for it. */
  openedFor: ProjectView | null;
  projects: ProjectView[];
  project: string;
  setProject: (projectId: string) => void;
  worktreeMode: ProjectView["worktreeMode"];
  /** The session gets its own worktree (mode `create`, or `ask` with the box checked). */
  withWorktree: boolean;
  changeCreateWorktree: (create: boolean) => void;
  /** What the user typed, else the project's template filled in with the session's default name. */
  worktreeName: string;
  changeWorktreeName: (name: string) => void;
  worktreeNameRefused: boolean;
  /** The launch options' key (project and provider); `null` until both are chosen. */
  launchKey: string | null;
  /** The launch options for that key; `undefined` while their defaults load. */
  launch: LaunchOptions | undefined;
  changeLaunch: (options: LaunchOptions) => void;
  error: SessionErrorKind | null;
  /** What the backend said about `error` (`SessionRefusal.message`). */
  errorMessage: string | undefined;
  creating: boolean;
  canCreate: boolean;
  submit: () => void;
}

/**
 * The New session form's state: provider, project (the one the dialog opened for, else the chosen
 * one, at first the active one), its own worktree when the project's worktree mode asks for one, and
 * launch options per project and provider (prefilled with the last ones used there). The session is
 * not named here: the backend gives it its default name. `submit` creates it and calls `onCreated`
 * once it is created.
 */
export function useNewSessionForm(onCreated: () => void): NewSessionForm {
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  // Read once: the form mounts per opening.
  const [forProject] = useState(() => useSessionsUiStore.getState().dialogProjectId);
  const providers = useProvidersStore((s) => s.providers);
  const [chosenProvider, setChosenProvider] = useState<ProviderKindView | null>(null);
  const [chosenProject, setChosenProject] = useState(activeProjectId);
  const openProject = (id: string | null) => projects.find((p) => p.id === id);
  const openedFor = openProject(forProject) ?? null;
  const target = openedFor ?? openProject(chosenProject) ?? projects[0];
  const project = target?.id ?? "";
  const worktreeMode = target?.worktreeMode ?? "off";
  // Opened by a refusal (a session started from a project's menu): it says why.
  const [openedBy] = useState(() => useSessionsUiStore.getState().dialogRefusal);
  const { busy: creating, error: refusal, setError, run } = useAsyncSubmit<SessionRefusal>(openedBy);
  const error = refusal?.kind ?? null;
  const [createWorktree, setCreateWorktree] = useState(false);
  // What the user typed as worktree name; `null` while it follows the project's template.
  const [typedWorktreeName, setTypedWorktreeName] = useState<string | null>(null);

  const available = providers?.filter(isAvailable) ?? [];
  const provider = available.find((p) => p.kind === chosenProvider)?.kind ?? available[0]?.kind ?? null;
  // Launch options per project and provider: prefilled with the last ones used there, then edited.
  const [launchByKey, setLaunchByKey] = useState<Readonly<Record<string, LaunchOptions>>>({});
  // The default name per project and provider, as last answered.
  const [defaultNames, setDefaultNames] = useState<Readonly<Record<string, string | null>>>({});
  const launchKey = provider !== null && project !== "" ? `${project}\n${provider}` : null;
  const launch = launchKey === null ? undefined : launchByKey[launchKey];
  // An extra argument the app passes itself: the launch options say which, inline.
  const launchRefused = launch !== undefined && reservedLaunchArgument(launch) !== null;
  const canCreate = provider !== null && project !== "" && !creating && !launchRefused;

  useEffect(() => {
    if (provider === null || project === "") return;
    const key = `${project}\n${provider}`;
    let current = true;
    void launchDefaults(project, provider).then((options) => {
      if (!current) return;
      setLaunchByKey((known) => (key in known ? known : { ...known, [key]: options }));
    });
    return () => {
      current = false;
    };
  }, [project, provider]);

  // Only the worktree's name is made from the default name.
  useEffect(() => {
    if (provider === null || project === "" || worktreeMode === "off") return;
    const key = `${project}\n${provider}`;
    let current = true;
    void suggestedSessionName(project, provider).then((suggested) => {
      if (current) setDefaultNames((known) => ({ ...known, [key]: suggested }));
    });
    return () => {
      current = false;
    };
  }, [project, provider, worktreeMode]);

  const template = target?.worktreeNameTemplate ?? "{session}";
  const defaultName = launchKey === null ? "" : (defaultNames[launchKey] ?? "");
  const worktreeName = typedWorktreeName ?? worktreeNameFrom(template, defaultName, provider ?? "claude");
  const withWorktree = worktreeMode === "create" || (worktreeMode === "ask" && createWorktree);

  const submit = () => {
    if (!canCreate) return;
    // The proposed worktree name is not sent: the backend makes it again and numbers one that is taken.
    const chosenWorktreeName = typedWorktreeName?.trim() ?? "";
    run(
      () =>
        createSession({
          projectId: project,
          provider,
          launchOptions: launch ? launchOptionsToSend(launch) : null,
          ...(worktreeMode === "off" ? {} : { worktree: { create: withWorktree, name: chosenWorktreeName || null } }),
        }),
      onCreated,
    );
  };

  return {
    providers,
    available,
    provider,
    chooseProvider: (value) => {
      if (providers === null) return;
      const kind = pickOption(providers.map((p) => p.kind), value);
      if (kind !== null) setChosenProvider(kind);
    },
    openedFor,
    projects,
    project,
    setProject: setChosenProject,
    worktreeMode,
    withWorktree,
    changeCreateWorktree: (create) => {
      setCreateWorktree(create);
      setError(null);
    },
    worktreeName,
    changeWorktreeName: (value) => {
      setTypedWorktreeName(value);
      setError(null);
    },
    worktreeNameRefused: error !== null && WORKTREE_NAME_ERRORS.includes(error),
    launchKey,
    launch,
    changeLaunch: (options) => {
      if (launchKey === null) return;
      setLaunchByKey((known) => ({ ...known, [launchKey]: options }));
    },
    error,
    errorMessage: refusal?.message,
    creating,
    canCreate,
    submit,
  };
}
