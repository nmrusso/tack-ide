import type { IDockviewPanelProps } from "dockview-react";
import { ExternalLink, GitCompareArrows } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { usePaneFocus, type PaneHeaderProps } from "@/features/layout";
import { Button } from "@/shared/ui/atoms/button";
import { PathText } from "@/shared/ui/atoms/path-text";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { popOutDiff } from "@/features/changes/ui/actions/diffWindow";
import type { ChangesSlots } from "./changesSlots";
import { DiffPane } from "./DiffPane";
import type { DiffViewHandle } from "./DiffView";

/**
 * The pane showing the open diff, named after its file; focusing it gives the diff the keyboard, or
 * the pane itself while no diff view shows (loading, a notice, an error), so it never stays behind.
 * `slots`: what the workbench put in it (the reviews' diff and review bar).
 */
export function DiffPanel({ api, slots }: IDockviewPanelProps & { slots: ChangesSlots }) {
  const { t } = useTranslation();
  const path = useChangesStore((s) => s.diff?.source.file.path ?? null);
  const title = path === null ? null : t("changes.diff.label", { path });
  useEffect(() => {
    if (title !== null) api.setTitle(title);
  }, [api, title]);
  const diffRef = useRef<DiffViewHandle>(null);
  const paneRef = useRef<HTMLDivElement>(null);
  usePaneFocus(api, () => {
    if (diffRef.current) diffRef.current.focus();
    else paneRef.current?.focus();
  });
  return <DiffPane diffRef={diffRef} paneRef={paneRef} slots={slots} />;
}

/**
 * The diff pane's header: the file it compares, Maximize, "Open in a new window" (the diff moves to
 * its own OS window and keeps following); closing closes the diff.
 */
export function DiffHeader({ Frame }: PaneHeaderProps) {
  const { t } = useTranslation();
  const path = useChangesStore((s) => s.diff?.source.file.path ?? "");
  return (
    <Frame
      title={
        <>
          {/* Seen: a diff icon and the path, cut in the middle so the file name stays; heard: "Diff of …". */}
          <GitCompareArrows aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
          <span className="sr-only">{t("changes.diff.label", { path })}</span>
          <span aria-hidden className="flex min-w-0 flex-1">
            <PathText path={path} className="font-mono" />
          </span>
        </>
      }
      actions={
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={t("changes.diff.popOut")}
          title={t("changes.diff.popOut")}
          onPointerDown={(event) => {
            event.stopPropagation();
          }}
          onClick={(event) => {
            event.stopPropagation();
            void popOutDiff();
          }}
          className="opacity-60 hover:opacity-100 focus-visible:opacity-100"
        >
          <ExternalLink aria-hidden />
        </Button>
      }
      maximizeLabels={{ maximize: t("changes.diff.maximize"), restore: t("changes.diff.restore") }}
      closeLabel={t("changes.diff.close")}
    />
  );
}
