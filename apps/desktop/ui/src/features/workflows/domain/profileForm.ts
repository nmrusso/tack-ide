import type {
  ArtifactDraft_Serialize,
  FeatureSourceView,
  TaskMarkersDraft_Serialize,
  WorkflowPresetView,
  WorkflowProfileDraft_Serialize,
  WorkflowSetupView_Serialize,
} from "@/bindings";

/** What the preset picker offers: a bundled preset, or a profile of the user's own. */
export type ProfileChoice = WorkflowPresetView | "custom";

export const CHOICES: readonly ProfileChoice[] = ["sdd", "specKit", "kiro", "custom"];

/** The markers a `tasks` artifact gets when it is made one (the backend's defaults). */
export const DEFAULT_MARKERS: TaskMarkersDraft_Serialize = {
  pending: "[ ]",
  inProgress: "[>]",
  done: "[x]",
  blocked: "[!]",
  section: null,
};

/** An artifact row of the form, with a key that survives reordering. */
export interface ArtifactRow {
  key: number;
  artifact: ArtifactDraft_Serialize;
}

/** The form's fields; `toProfile` turns them into the profile the backend takes. */
export interface ProfileForm {
  name: string;
  rows: ArtifactRow[];
  ticketRegex: string;
  ticketUrl: string;
  featureDir: string;
  featureFrom: FeatureSourceView;
}

let nextKey = 1;

/** A fresh, blank artifact row (a document). */
export function blankRow(): ArtifactRow {
  return { key: nextKey++, artifact: { id: "", label: "", pattern: "", isGlob: false, kind: "doc", markers: null } };
}

export function formOf(profile: WorkflowProfileDraft_Serialize): ProfileForm {
  return {
    name: profile.name,
    rows: profile.artifacts.map((artifact) => ({ key: nextKey++, artifact: structuredClone(artifact) })),
    ticketRegex: profile.ticket?.fromBranch ?? "",
    ticketUrl: profile.ticket?.url ?? "",
    featureDir: profile.feature?.dir ?? "",
    featureFrom: profile.feature?.from ?? "branch",
  };
}

/** The profile the form describes: a blank regex is no ticket, a blank folder no `{feature}`. */
export function toProfile(form: ProfileForm): WorkflowProfileDraft_Serialize {
  const ticketRegex = form.ticketRegex.trim();
  const ticketUrl = form.ticketUrl.trim();
  const featureDir = form.featureDir.trim();
  return {
    name: form.name.trim(),
    ticket: ticketRegex === "" ? null : { fromBranch: ticketRegex, url: ticketUrl === "" ? null : ticketUrl },
    feature: featureDir === "" ? null : { dir: featureDir, from: form.featureFrom },
    artifacts: form.rows.map(({ artifact }) => ({
      ...artifact,
      label: artifact.label.trim(),
      pattern: artifact.pattern.trim(),
      markers: artifact.kind === "tasks" ? (artifact.markers ?? DEFAULT_MARKERS) : null,
    })),
  };
}

/** The profile of a preset, as the backend offers it. */
export function presetProfile(
  setup: WorkflowSetupView_Serialize,
  preset: WorkflowPresetView,
): WorkflowProfileDraft_Serialize | null {
  return setup.presets.find((option) => option.preset === preset)?.profile ?? null;
}

/** What the picker starts on: the preset in effect, Custom for a profile of the user's own, else the detected one (or SDD). */
export function initialChoice(setup: WorkflowSetupView_Serialize): ProfileChoice {
  if (setup.source === "app" || setup.source === "detected") return setup.preset ?? "custom";
  return setup.detected ?? "sdd";
}

/** The profile the form starts from for a choice. */
export function initialProfile(setup: WorkflowSetupView_Serialize, choice: ProfileChoice): WorkflowProfileDraft_Serialize {
  if (choice === "custom") {
    return setup.profile ?? presetProfile(setup, setup.detected ?? "sdd") ?? EMPTY_PROFILE;
  }
  return presetProfile(setup, choice) ?? EMPTY_PROFILE;
}

const EMPTY_PROFILE: WorkflowProfileDraft_Serialize = { name: "", ticket: null, feature: null, artifacts: [] };

/** Moves `rows[index]` by `delta` places (out of range: unchanged). */
export function moveRow(rows: readonly ArtifactRow[], index: number, delta: -1 | 1): ArtifactRow[] {
  const target = index + delta;
  const moved = rows[index];
  if (moved === undefined || target < 0 || target >= rows.length) return [...rows];
  const next = rows.filter((_, i) => i !== index);
  next.splice(target, 0, moved);
  return next;
}
