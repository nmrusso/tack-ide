import { ChevronDown, ChevronRight, CircleArrowUp } from "lucide-react";
import { useId, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { openExternal } from "@/shared/adapters/opener";
import { resolveLink, type MarkdownLink } from "@/shared/lib/markdownLinks";
import { Button } from "@/shared/ui/atoms/button";
import { Markdown, type MarkdownLabels } from "@/shared/ui/organisms/markdown";
import { ProgressBar } from "@/shared/ui/atoms/progress-bar";
import { isUpdateShown, type UpdatePhase } from "../../domain/updatePhase";
import { useUpdateStore } from "../stores/updateStore";
import { formatBytes } from "@/shared/lib/format";

/** Release notes have no folder: their relative links lead nowhere. */
const resolveNotesLink = (href: string) => resolveLink("", href);

/** http links open in the browser; nothing else goes anywhere. */
const openNotesLink = (link: MarkdownLink) => {
  if (link.kind === "external") void openExternal(link.href);
};

/** The update's notes, as Markdown. */
function ReleaseNotes({ notes }: { notes: string }) {
  const { t } = useTranslation();
  const labels = useMemo<MarkdownLabels>(
    () => ({
      externalLink: (href) => t("updates.notes.externalLink", { href }),
      image: (alt) => t("updates.notes.image", { alt }),
      imageUnavailable: (src) => t("updates.notes.imageUnavailable", { src }),
      overLimit: t("common.plainText.overLimit"),
      failed: t("common.plainText.failed"),
    }),
    [t],
  );
  return <Markdown source={notes} resolveLink={resolveNotesLink} onOpenLink={openNotesLink} labels={labels} />;
}

function DownloadProgressBar({ phase }: { phase: Extract<UpdatePhase, { kind: "installing" }> }) {
  const { t, i18n } = useTranslation();
  const { downloadedBytes, totalBytes } = phase;
  const known = totalBytes !== null && totalBytes > 0;
  const percent = known ? Math.min(100, Math.round((downloadedBytes / totalBytes) * 100)) : null;
  const downloaded = formatBytes(downloadedBytes, i18n.language);
  return (
    <div className="flex items-center gap-2">
      <ProgressBar label={t("updates.notice.downloading")} value={percent} className="w-48" />
      <span className="text-muted-foreground tabular-nums">
        {known ? t("updates.notice.progress", { downloaded, total: formatBytes(totalBytes, i18n.language) }) : downloaded}
      </span>
    </div>
  );
}

/** The buttons and status for where the install is. */
function UpdateActions({ phase, onLater }: { phase: UpdatePhase; onLater: () => void }) {
  const { t } = useTranslation();
  const { install, restart } = useUpdateStore.getState();
  const later = (
    <Button size="xs" variant="ghost" onClick={onLater}>
      {t("updates.notice.later")}
    </Button>
  );

  switch (phase.kind) {
    case "offered":
    case "installFailed":
      return (
        <>
          {phase.kind === "installFailed" && (
            <p role="alert" className="text-destructive">
              {t(`updates.errors.${phase.error}`)}
            </p>
          )}
          <div className="flex items-center gap-1">
            <Button size="xs" onClick={() => void install()}>
              {phase.kind === "installFailed" ? t("common.retry") : t("updates.notice.install")}
            </Button>
            {later}
          </div>
        </>
      );
    case "installing":
      return (
        <div className="flex flex-wrap items-center gap-3">
          <Button size="xs" disabled>
            {t("updates.notice.installing")}
          </Button>
          <DownloadProgressBar phase={phase} />
        </div>
      );
    case "installed":
    case "restarting":
    case "restartFailed":
      return (
        <>
          <p>{t("updates.notice.installed")}</p>
          {phase.kind === "restartFailed" && (
            <p role="alert" className="text-destructive">
              {t("updates.errors.restartFailed")}
            </p>
          )}
          <div className="flex items-center gap-1">
            <Button size="xs" disabled={phase.kind === "restarting"} onClick={() => void restart()}>
              {phase.kind === "restarting" ? t("updates.notice.restarting") : t("updates.notice.restart")}
            </Button>
            {phase.kind !== "restarting" && later}
          </div>
        </>
      );
  }
}

/**
 * "Update available" strip above the app (AppImage builds with the updater only): the new version,
 * its notes (Markdown, on demand), and Install / Later. Nothing downloads until Install; then a
 * progress bar and "Restart to update" (the update also applies on the next start by itself). Later
 * hides it until the next start. `onClosed`: the strip went away by the user's choice (the keyboard
 * goes back to the terminal). It only shows the update store: `useUpdatesEvents` fills it.
 */
export function UpdateNotice({ onClosed }: { onClosed?: () => void }) {
  const { t } = useTranslation();
  const titleId = useId();
  const notesId = useId();
  const [notesOpen, setNotesOpen] = useState(false);
  const update = useUpdateStore((s) => s.update);
  const phase = useUpdateStore((s) => s.phase);
  const shown = useUpdateStore(isUpdateShown);

  if (!shown || !update) return null;

  const notes = update.notes?.trim() ?? "";
  const installed = phase.kind === "installed" || phase.kind === "restarting" || phase.kind === "restartFailed";
  return (
    <section
      aria-label={t("updates.notice.label")}
      aria-describedby={titleId}
      className="flex items-start gap-2 border-b border-border bg-primary/10 px-3 py-1.5 text-xs text-foreground"
    >
      <CircleArrowUp aria-hidden className="mt-0.5 size-3.5 shrink-0 text-primary" />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex flex-wrap items-baseline gap-x-2">
          <strong id={titleId} className="font-semibold">
            {installed
              ? t("updates.notice.titleInstalled", { version: update.version })
              : t("updates.notice.title", { version: update.version })}
          </strong>
          <span className="text-muted-foreground">
            {t("updates.notice.current", { currentVersion: update.currentVersion })}
          </span>
          {notes !== "" && (
            <Button
              size="xs"
              variant="link"
              className="h-auto px-0"
              aria-expanded={notesOpen}
              aria-controls={notesId}
              onClick={() => {
                setNotesOpen((open) => !open);
              }}
            >
              {notesOpen ? <ChevronDown aria-hidden /> : <ChevronRight aria-hidden />}
              {t("updates.notice.notes")}
            </Button>
          )}
        </div>
        {notes !== "" && notesOpen && (
          <div id={notesId} className="max-h-48 overflow-auto rounded-md border border-border bg-background px-3 py-2">
            <ReleaseNotes notes={notes} />
          </div>
        )}
        <UpdateActions
          phase={phase}
          onLater={() => {
            useUpdateStore.getState().later();
            onClosed?.();
          }}
        />
      </div>
    </section>
  );
}
