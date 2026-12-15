import { useEffect, useState } from "react";
import type { ProjectView, ProviderKindView, ProviderView } from "@/bindings";
import { useProjectsStore } from "@/features/projects";
import { useProvidersStore } from "@/features/providers";
import { useAsyncSubmit } from "@/shared/hooks/useAsyncSubmit";
import { pickOption } from "@/shared/lib/list";
import { launchOptionsToSend, reservedLaunchArgument } from "../../domain/launchOptions";
import { validateSessionName } from "../../domain/sessionName";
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
  /** What the user typed, else the default name the session would get (empty until it is known). */
  name: string;
  /** That default name while it is the one shown; `null` once the user typed (or emptied) the field. */
  suggestedName: string | null;
  changeName: (name: string) => void;
  /** The name is what the backend would refuse (`emptyName`, `nameTooLong`). */
  nameRefused: boolean;
  projects: ProjectView[];
  project: string;
  setProject: (projectId: string) => void;
  worktreeMode: ProjectView["worktreeMode"];
  /** The session gets its own worktree (mode `create`, or `ask` with the box checked). */
  withWorktree: boolean;
  changeCreateWorktree: (create: boolean) => void;
  /** What the user typed, else the project's template filled in. */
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
 * The New session form's state: provider, name (the default one for the provider and project until the
 * user types; sent only when typed, so the backend names an untouched one), project (the one the dialog opened for,
 * else the active one), its own worktree when the project's worktree mode asks for one, and launch
 * options per project and provider (prefilled with the last ones used there). `submit` validates the
 * name, creates the session and calls `onCreated` once it is created.
 */
export function useNewSessionForm(onCreated: () => void): NewSessionForm {
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  // Read once: the form mounts per opening.
  const [forProject] = useState(() => useSessionsUiStore.getState().dialogProjectId);
  const providers = useProvidersStore((s) => s.providers);
  const [chosenProvider, setChosenProvider] = useState<ProviderKindView | null>(null);
  // What the user typed as name; `null` while it follows the default name.
  const [typedName, setTypedName] = useState<string | null>(null);
  const [project, setProject] = useState(
    [forProject, activeProjectId].find((id) => projects.some((p) => p.id === id)) ?? projects[0]?.id ?? "",
  );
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
  const suggestedName = typedName !== null || launchKey === null ? null : (defaultNames[launchKey] ?? null);
  const name = typedName ?? suggestedName ?? "";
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
    void suggestedSessionName(project, provider).then((suggested) => {
      if (current) setDefaultNames((known) => ({ ...known, [key]: suggested }));
    });
    return () => {
      current = false;
    };
  }, [project, provider]);

  const chosen = projects.find((p) => p.id === project);
  const worktreeMode = chosen?.worktreeMode ?? "off";
  const template = chosen?.worktreeNameTemplate ?? "{session}";
  const worktreeName = typedWorktreeName ?? worktreeNameFrom(template, name, provider ?? "claude");
  const withWorktree = worktreeMode === "create" || (worktreeMode === "ask" && createWorktree);

  const submit = () => {
    if (!canCreate) return;
    // An untouched default name is not sent: the backend gives the next free one, taken meanwhile or not.
    const typed = typedName?.trim() ?? "";
    const chosenName = typed === "" ? null : typed;
    const invalidName = chosenName !== null ? validateSessionName(chosenName) : null;
    if (invalidName) {
      setError({ kind: invalidName, message: "" });
      return;
    }
    // Nor is the worktree's name made from it: the backend numbers one that is taken.
    const chosenWorktreeName = typedWorktreeName ?? (chosenName === null ? "" : worktreeName);
    run(
      () =>
        createSession({
          projectId: project,
          provider,
          name: chosenName,
          launchOptions: launch ? launchOptionsToSend(launch) : null,
          ...(worktreeMode === "off" ? {} : { worktree: { create: withWorktree, name: chosenWorktreeName.trim() || null } }),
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
    name,
    suggestedName,
    changeName: (value) => {
      setTypedName(value);
      setError(null);
    },
    nameRefused: error === "nameTooLong" || error === "emptyName",
    projects,
    project,
    setProject,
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
