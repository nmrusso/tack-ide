import { Plus } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView, ProviderKindView } from "@/bindings";
import { loadProviders, useProvidersStore } from "@/features/providers";
import { Button } from "@/shared/ui/atoms/button";
import { ContextMenuItem } from "@/shared/ui/atoms/context-menu";
import { createSession, openNewSessionDialog } from "../actions/sessionActions";

/** The project header's "+": the new-session dialog with this project chosen. */
export function NewSessionInProjectButton({ project }: { project: ProjectView }) {
  const { t } = useTranslation();
  const label = t("sessions.project.newIn", { project: project.name });
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      aria-label={label}
      title={label}
      onClick={() => {
        openNewSessionDialog(project.id);
      }}
      className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
    >
      <Plus aria-hidden />
    </Button>
  );
}

/**
 * Starts an unnamed session of `provider` in the project; if the backend refuses, the dialog says why.
 * A project that asks about a worktree for each session (mode Ask) gets the dialog instead.
 */
function startIn(project: ProjectView, provider: ProviderKindView) {
  if (project.worktreeMode === "ask") {
    openNewSessionDialog(project.id);
    return;
  }
  void createSession({ projectId: project.id, provider, name: null }).then((refused) => {
    if (refused) openNewSessionDialog(project.id, refused);
  });
}

/**
 * The new-session items of a project's right-click menu: Claude or Codex right away (unnamed), or
 * the dialog. A provider known to be unavailable is disabled.
 */
export function ProjectSessionMenuItems({ project }: { project: ProjectView }) {
  const { t } = useTranslation();
  const providers = useProvidersStore((s) => s.providers);
  // Mounted when the menu opens: detect again, so the items say what can start now.
  useEffect(() => {
    void loadProviders();
  }, []);
  const unavailable = (kind: ProviderKindView) =>
    providers !== null && !providers.some((p) => p.kind === kind && p.status.state === "available");

  return (
    <>
      <ContextMenuItem disabled={unavailable("claude")} onSelect={() => { startIn(project, "claude"); }}>
        {t("sessions.project.newClaude")}
      </ContextMenuItem>
      <ContextMenuItem disabled={unavailable("codex")} onSelect={() => { startIn(project, "codex"); }}>
        {t("sessions.project.newCodex")}
      </ContextMenuItem>
      <ContextMenuItem
        onSelect={() => {
          openNewSessionDialog(project.id);
        }}
      >
        {t("sessions.project.newSession")}
      </ContextMenuItem>
    </>
  );
}
