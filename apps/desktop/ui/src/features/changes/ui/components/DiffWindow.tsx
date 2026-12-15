import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { PartBoundary } from "@/features/layout";
import type { DiffWindowState } from "@/features/changes/domain/types";
import { followMainWindow, showWindowState, titleThisWindow } from "@/features/changes/ui/actions/diffWindow";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { useProjectsFeed } from "@/features/projects";
import { NO_CHANGES_SLOTS, type ChangesSlots } from "./changesSlots";
import { DiffPane } from "./DiffPane";
import { DiffWindowReviewProvider } from "../hooks/diffWindowReview";

/** `Esc` in a window that is only the diff: nothing to go back to. */
const stayInDiff = () => undefined;

/**
 * The popped-out diff (TECHNICAL.md §5, Diff pane): the whole content of the `diff` window. It shows
 * what the main window says (`diff-window:state`, asked for once it listens), reloads on
 * `changes-updated` like the pane, and takes review comments for the main window's active session
 * (and its selected subagent: its content is told, `useDiffWindowReview`). `slots`: as the pane's
 * (the workbench fills them). It closes with the main window.
 */
export function DiffWindow({ slots = NO_CHANGES_SLOTS }: { slots?: ChangesSlots }) {
  const { t } = useTranslation();
  const [state, setState] = useState<DiffWindowState | null>(null);
  const diff = useChangesStore((s) => s.diff);
  const path = diff?.source.file.path ?? null;

  useEffect(() => followMainWindow(setState), []);
  // Its own stores: the projects name what a diff that needs trust offers to trust.
  useProjectsFeed();

  useEffect(() => {
    if (state) showWindowState(state);
  }, [state]);

  useEffect(() => {
    if (path !== null) titleThisWindow(t("changes.diff.window.title", { path }));
  }, [path, t]);

  return (
    <DiffWindowReviewProvider value={state?.review ?? null}>
      <div data-diff-window="" className="flex h-full min-h-0 flex-col bg-background text-foreground">
        {diff ? (
          <PartBoundary part="pane" resetKeys={[diff]}>
            <DiffPane onEscape={stayInDiff} slots={slots} />
          </PartBoundary>
        ) : (
          <p className="p-4 text-sm text-muted-foreground">
            {state ? t("changes.diff.window.noDiff") : t("changes.diff.window.waiting")}
          </p>
        )}
      </div>
    </DiffWindowReviewProvider>
  );
}
