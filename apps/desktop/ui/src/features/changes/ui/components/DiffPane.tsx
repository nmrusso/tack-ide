import { WrapText } from "lucide-react";
import type { ComponentType, Ref } from "react";
import { useTranslation } from "react-i18next";
import { PartBoundary } from "@/features/layout";
import type { RevisionContentView } from "@/bindings";
import type { DiffMode, OpenDiff } from "@/features/changes/domain/types";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { Button } from "@/shared/ui/atoms/button";
import { PathText } from "@/shared/ui/atoms/path-text";
import { backToTerminal } from "../actions/backToTerminal";
import { NO_CHANGES_SLOTS, type ChangesSlots, type DiffBodyProps } from "./changesSlots";
import { ChangesErrorMessage } from "./ChangesErrorMessage";
import { DiffView, type DiffViewHandle } from "./DiffView";
import { StatusLetter } from "./StatusLetter";
import { useChangesEvents } from "../hooks/useChangesEvents";
import { formatBytes } from "@/shared/lib/format";

const MODES: readonly { mode: DiffMode; labelKey: "changes.diff.split" | "changes.diff.unified" }[] = [
  { mode: "split", labelKey: "changes.diff.split" },
  { mode: "unified", labelKey: "changes.diff.unified" },
];

/** A side's text; `null` when it cannot be shown (binary or over the limit). */
function textOf(side: RevisionContentView): string | null {
  if (side.kind === "text") return side.text;
  if (side.kind === "missing") return "";
  return null;
}

/** The diff with no slot filled: the plain view, no comments. */
function PlainDiff({ source, original, modified, mode, wrap = false, onEscape, diffRef }: DiffBodyProps) {
  return (
    <DiffView
      sourceKey={source.key}
      original={original}
      modified={modified}
      mode={mode}
      wrap={wrap}
      fileName={source.file.path}
      {...(onEscape ? { onEscape } : {})}
      handleRef={diffRef}
    />
  );
}

function Notice({ children }: { children: string }) {
  return <p className="p-4 text-sm text-muted-foreground">{children}</p>;
}

function DiffBody({
  diff,
  mode,
  wrap,
  onEscape,
  diffRef,
  Diff,
}: {
  diff: OpenDiff;
  mode: DiffMode;
  wrap: boolean;
  onEscape: () => void;
  diffRef: Ref<DiffViewHandle> | undefined;
  Diff: ComponentType<DiffBodyProps>;
}) {
  const { t, i18n } = useTranslation();
  const { left, right, source } = diff;

  if (diff.status === "failed" && diff.error) {
    return (
      <div className="p-3">
        <ChangesErrorMessage
          reason={diff.error}
          directories={[source.left?.directory ?? source.worktree, source.right?.directory]}
          onRetry={() => void useChangesStore.getState().openDiff(source)}
        />
      </div>
    );
  }
  if (!left || !right) return <Notice>{t("changes.diff.loading")}</Notice>;

  for (const side of [left, right]) {
    if (side.kind === "binary") {
      return <Notice>{t("changes.diff.binary", { size: formatBytes(side.size, i18n.language) })}</Notice>;
    }
    if (side.kind === "tooLarge") {
      return <Notice>{t("changes.diff.tooLarge", { size: formatBytes(side.size, i18n.language) })}</Notice>;
    }
  }
  const original = textOf(left) ?? "";
  const modified = textOf(right) ?? "";
  if (left.kind === "missing" && right.kind === "missing") return <Notice>{t("changes.diff.empty")}</Notice>;

  return (
    <Diff
      source={source}
      original={original}
      modified={modified}
      mode={mode}
      wrap={wrap}
      onEscape={onEscape}
      diffRef={diffRef}
    />
  );
}

/**
 * The open diff, as the content of its pane in the grid (the pane's header names it, maximizes it,
 * pops it out and closes it; the terminals stay mounted and keep running), or of its own window.
 * Its layout (side by side / unified) is remembered for the next diff, "Wrap" (long lines) on this
 * machine. Listens for `changes-updated` so it reloads even while the Changes tab is not shown.
 * `slots` (filled by the workbench): the reviews' diff, whose lines take review comments (inline),
 * and their compact review bar under it that sends them. `onEscape`: what `Esc` in the diff does (by
 * default: restore the pane if maximized, else back to the terminal). `diffRef`: receives the diff
 * view's handle (its pane gives it the keyboard). `paneRef`: receives the pane's own element, which
 * can then take the keyboard itself while no diff view shows (loading, a notice, an error).
 */
export function DiffPane({
  onEscape = backToTerminal,
  diffRef,
  paneRef,
  slots = NO_CHANGES_SLOTS,
}: {
  onEscape?: () => void;
  diffRef?: Ref<DiffViewHandle>;
  paneRef?: Ref<HTMLDivElement>;
  slots?: ChangesSlots;
}) {
  const { t } = useTranslation();
  useChangesEvents();
  const diff = useChangesStore((s) => s.diff);
  const mode = useChangesStore((s) => s.diffMode);
  const setMode = useChangesStore((s) => s.setDiffMode);
  const wrap = useChangesStore((s) => s.diffWrap);
  const { Diff = PlainDiff, Review } = slots;
  if (!diff) return null;
  const { file, group } = diff.source;

  return (
    <div
      ref={paneRef}
      data-diff-pane=""
      tabIndex={paneRef ? -1 : undefined}
      className="flex h-full min-h-0 min-w-0 flex-1 flex-col bg-background outline-none"
    >
      <header className="flex h-9 shrink-0 items-center gap-2 border-b border-border px-2 text-sm">
        <StatusLetter status={file.status} />
        <PathText path={file.path} className="font-mono text-xs" />
        <span className="shrink-0 text-xs text-muted-foreground">{t(`changes.groups.${group}`)}</span>
        <div role="group" aria-label={t("changes.diff.layout")} className="ml-auto flex shrink-0 gap-0.5">
          {MODES.map((option) => (
            <Button
              key={option.mode}
              variant={mode === option.mode ? "secondary" : "ghost"}
              size="xs"
              aria-pressed={mode === option.mode}
              onClick={() => {
                setMode(option.mode);
              }}
            >
              {t(option.labelKey)}
            </Button>
          ))}
        </div>
        <Button
          variant={wrap ? "secondary" : "ghost"}
          size="xs"
          aria-pressed={wrap}
          aria-label={t("changes.diff.wrapLabel")}
          title={t("changes.diff.wrapLabel")}
          onClick={() => {
            useChangesStore.getState().setDiffWrap(!wrap);
          }}
          className="shrink-0"
        >
          <WrapText aria-hidden />
          {t("changes.diff.wrap")}
        </Button>
      </header>
      <PartBoundary part="pane" resetKeys={[diff]}>
        <DiffBody diff={diff} mode={mode} wrap={wrap} onEscape={onEscape} diffRef={diffRef} Diff={Diff} />
      </PartBoundary>
      {Review && (
        <PartBoundary part="part" resetKeys={[diff]}>
          <Review worktreePath={diff.source.worktree} compact />
        </PartBoundary>
      )}
    </div>
  );
}
