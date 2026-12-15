import { Power, PowerOff, Save } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView, WorkflowSetupView_Serialize } from "@/bindings";
import type { WorkContext } from "@/features/projects";
import { Button } from "@/shared/ui/atoms/button";
import { Label } from "@/shared/ui/atoms/label";
import { RadioGroup, RadioGroupItem } from "@/shared/ui/atoms/radio-group";
import { useWorkflowSetupStore } from "@/features/workflows/ui/stores/workflowSetupStore";
import { ExportToRepoButton } from "./setup/ExportToRepoButton";
import { ProfileFormFields } from "./setup/ProfileFormFields";
import {
  CHOICES,
  formOf,
  initialChoice,
  initialProfile,
  presetProfile,
  toProfile,
  type ProfileChoice,
  type ProfileForm,
} from "../../domain/profileForm";
import { useProfilePreview } from "../hooks/useProfilePreview";
import { WorkflowPreview } from "./setup/WorkflowPreview";
import { WorkflowSourceBanner } from "./setup/WorkflowSourceBanner";
import { WorkflowErrorNotice } from "./WorkflowErrorNotice";
import { pickOption } from "@/shared/lib/list";
import { relativeTo } from "@/shared/lib/paths";

/** Kinds whose backend message says what is wrong (shown next to the user's words). */
const SHOWS_MESSAGE = new Set(["invalidProfile", "unsupportedVersion"]);

function ChoiceOption({ choice }: { choice: ProfileChoice }) {
  const { t } = useTranslation();
  const id = useId();
  const hintId = useId();
  return (
    <div className="flex items-start gap-2 rounded-md border border-border p-2.5 has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-accent/40">
      <RadioGroupItem id={id} value={choice} aria-describedby={hintId} className="mt-0.5" />
      <div className="grid min-w-0 gap-0.5">
        <Label htmlFor={id}>{t(`workflows.presets.${choice}`)}</Label>
        <span id={hintId} className="text-xs break-words text-muted-foreground">
          {t(`workflows.setup.presetHints.${choice}`)}
        </span>
      </div>
    </div>
  );
}

/** The preview's place: the current context when it is this project's, else the project's root. */
function previewPlace(projectId: string, context: WorkContext | null) {
  const ours = context?.projectId === projectId;
  return { root: ours ? context.cwd : null, branch: ours ? context.branch : null };
}

/** The page's form, started from the setup the backend answered (remounted on every answer). */
function SetupEditor({
  project,
  context,
  setup,
  onEditFile,
}: {
  project: ProjectView;
  context: WorkContext | null;
  setup: WorkflowSetupView_Serialize;
  onEditFile: (path: string) => void;
}) {
  const { t } = useTranslation();
  const busy = useWorkflowSetupStore((s) => s.busy);
  const actionError = useWorkflowSetupStore((s) => s.actionError);
  const readOnly = setup.source === "repo";
  const [initial] = useState(() => {
    const choice = initialChoice(setup);
    const profile = readOnly ? setup.profile : initialProfile(setup, choice);
    return { choice, form: profile === null ? null : formOf(profile) };
  });
  const [choice, setChoice] = useState<ProfileChoice>(initial.choice);
  const [form, setForm] = useState<ProfileForm | null>(initial.form);
  const profile = form === null ? null : toProfile(form);
  const preview = useProfilePreview(project.id, profile, previewPlace(project.id, context));
  const repoPath = relativeTo(project.root, setup.repoFile);

  const dirty =
    choice !== initial.choice ||
    JSON.stringify(profile) !== JSON.stringify(initial.form === null ? null : toProfile(initial.form));
  const exportable = setup.profile !== null && (setup.source === "app" || setup.source === "detected");

  const pick = (next: ProfileChoice) => {
    setChoice(next);
    if (next === "custom") return;
    const chosen = presetProfile(setup, next);
    if (chosen) setForm(formOf(chosen));
  };

  const save = () => {
    const store = useWorkflowSetupStore.getState();
    if (choice === "custom") {
      if (profile !== null) void store.save({ profile });
    } else {
      void store.save({ preset: choice });
    }
  };

  return (
    <div className="flex flex-col gap-5">
      <WorkflowSourceBanner
        setup={setup}
        repoPath={repoPath}
        onEditFile={() => {
          onEditFile(setup.repoFile);
        }}
      />

      {!readOnly && (
        <div className="grid gap-2">
          <RadioGroup
            value={choice}
            onValueChange={(value) => {
              const next = pickOption(CHOICES, value);
              if (next !== null) pick(next);
            }}
            aria-label={t("workflows.setup.profile")}
            className="grid gap-2 sm:grid-cols-2"
          >
            {CHOICES.map((option) => (
              <ChoiceOption key={option} choice={option} />
            ))}
          </RadioGroup>
          {choice !== "custom" && (
            <p className="text-xs text-muted-foreground">{t("workflows.setup.presetReadOnly")}</p>
          )}
        </div>
      )}

      {form !== null && (
        <ProfileFormFields form={form} disabled={readOnly || choice !== "custom"} onChange={setForm} />
      )}

      {profile !== null && <WorkflowPreview state={preview} />}

      {!readOnly && (
        <div className="flex flex-col gap-2 border-t border-border pt-4">
          {actionError !== null && (
            <p role="alert" className="text-xs break-words text-destructive">
              {t("workflows.setup.actions.failed")} {t(`workflows.errors.${actionError.kind}`)}
              {SHOWS_MESSAGE.has(actionError.kind) && ` ${actionError.message}`}
            </p>
          )}
          <div className="flex flex-wrap items-center gap-2">
            <Button type="button" disabled={busy !== null} onClick={save}>
              <Save aria-hidden />
              {busy === "save" ? t("workflows.setup.actions.saving") : t("workflows.setup.actions.save")}
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={busy !== null}
              onClick={() => {
                void useWorkflowSetupStore.getState().setOff(setup.source !== "off");
              }}
            >
              {setup.source === "off" ? <Power aria-hidden /> : <PowerOff aria-hidden />}
              {setup.source === "off" ? t("workflows.setup.actions.turnOn") : t("workflows.setup.actions.turnOff")}
            </Button>
            <div className="ml-auto">
              <ExportToRepoButton
                path={repoPath}
                disabled={busy !== null || !exportable || dirty}
                disabledReason={dirty ? t("workflows.setup.actions.exportUnsaved") : null}
                onExport={() => {
                  void useWorkflowSetupStore.getState().exportToRepo();
                }}
              />
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

interface ArtifactsSettingsPageProps {
  project: ProjectView;
  /** The work context (the workbench's): the preview looks there when it is this project's. */
  context: WorkContext | null;
  /** Opens the repository's profile file in the editor ("Edit file"). */
  onEditFile: (path: string) => void;
}

/**
 * Project settings → Artifacts (TECHNICAL.md §3.5 Workflows): where the profile comes from, the preset
 * or a profile of the user's own (stored in the app), a live preview, Off, and Export to the repository.
 */
export function ArtifactsSettingsPage({ project, context, onEditFile }: ArtifactsSettingsPageProps) {
  const { t } = useTranslation();
  const status = useWorkflowSetupStore((s) => s.status);
  const setup = useWorkflowSetupStore((s) => s.setup);
  const revision = useWorkflowSetupStore((s) => s.revision);
  const loadError = useWorkflowSetupStore((s) => s.loadError);

  useEffect(() => {
    void useWorkflowSetupStore.getState().load(project.id);
    return () => {
      useWorkflowSetupStore.getState().close();
    };
  }, [project.id]);

  return (
    <div className="flex flex-col gap-4">
      <p className="text-sm text-muted-foreground">{t("workflows.setup.intro")}</p>
      {(status === "idle" || status === "loading") && (
        <p className="text-sm text-muted-foreground">{t("workflows.setup.loading")}</p>
      )}
      {status === "error" && loadError !== null && (
        <WorkflowErrorNotice
          error={loadError}
          onRetry={() => {
            void useWorkflowSetupStore.getState().load(project.id);
          }}
        />
      )}
      {status === "ready" && setup !== null && (
        <SetupEditor key={revision} project={project} context={context} setup={setup} onEditFile={onEditFile} />
      )}
    </div>
  );
}
