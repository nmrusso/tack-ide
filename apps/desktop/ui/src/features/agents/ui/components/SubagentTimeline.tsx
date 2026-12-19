import { Bot, ChevronDown, ChevronRight, FilePen, FileText, Globe, Search, SquareTerminal, Wrench, type LucideIcon } from "lucide-react";
import { defaultRangeExtractor, useVirtualizer, type Range } from "@tanstack/react-virtual";
import { memo, useCallback, useId, useLayoutEffect, useMemo, useRef, useState, type ComponentProps, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { MarkdownContent } from "@/features/files";
import { joinPath } from "@/shared/lib/paths";
import { cn } from "@/shared/lib/utils";
import { InlineDiff } from "@/shared/ui/molecules/inline-diff";
import {
  diffLines,
  outputLineCount,
  toolKind,
  type TimelineItem,
  type ToolKind,
  type ToolResult,
} from "../../domain/transcriptTimeline";
import { useKeptEntries } from "../hooks/useKeptEntries";

/** Where Markdown links resolve: relative to `root`, opening files under it in the app. */
export interface MarkdownTarget {
  root: string;
  onOpenFile: (path: string) => void;
}

const TOOL_ICONS: Record<ToolKind, LucideIcon> = {
  shell: SquareTerminal,
  edit: FilePen,
  read: FileText,
  search: Search,
  web: Globe,
  agent: Bot,
  other: Wrench,
};

function Caption({ children, className }: { children: string; className?: string | undefined }) {
  return (
    <span className={cn("mb-0.5 block text-[0.65rem] font-medium tracking-wide text-muted-foreground uppercase", className)}>
      {children}
    </span>
  );
}

/** Markdown of a prompt or a message, its links resolved under the subagent's folder. */
/** The document a subagent's Markdown is read as, in its root: its links resolve from there. */
const SUBAGENT_DOCUMENT = "subagent.md";

export function TimelineMarkdown({ text, target }: { text: string; target: MarkdownTarget }) {
  return (
    <div className="text-sm text-foreground [&_.markdown-body]:text-sm">
      <MarkdownContent
        source={text}
        documentPath={joinPath(target.root, SUBAGENT_DOCUMENT)}
        root={target.root}
        onOpenFile={target.onOpenFile}
      />
    </div>
  );
}

const OUTPUT_BOX = "mt-1 max-h-80 overflow-auto rounded-sm bg-background/60 p-1.5 font-mono text-xs";

/** Past this many entries the timeline draws only those in view (plus the ones it must keep). */
const VIRTUALIZE_AFTER = 200;
/** An entry's height before it is measured (a one-line tool call is about this tall). */
const ESTIMATED_ENTRY_PX = 48;
/** The space between entries (`gap-2`). */
const ENTRY_GAP_PX = 8;
/** Entries drawn past each edge of the view (scrolling shows them already laid out). */
const OVERSCAN = 8;

/** Opens or closes a tool output (by its entry's key); outputs the user never toggled: errors open. */
type ToggleOutput = (key: string, open: boolean) => void;

/** A tool's output: a diff in color (it keeps its columns), else wrapped text; "(cut)" when the backend shortened it. */
function OutputText({ result }: { result: ToolResult }) {
  const { t } = useTranslation();
  const diff = result.isError ? null : diffLines(result.text);
  const truncated = result.truncated && <span className="text-muted-foreground"> {t("agents.view.truncated")}</span>;
  if (diff) {
    return (
      <div className={cn(OUTPUT_BOX, "text-muted-foreground")}>
        <InlineDiff lines={diff} labels={{ added: t("common.diff.added"), removed: t("common.diff.removed") }} />
        {truncated}
      </div>
    );
  }
  return (
    <pre
      className={cn(
        OUTPUT_BOX,
        "break-all whitespace-pre-wrap",
        result.isError ? "text-destructive" : "text-muted-foreground",
      )}
    >
      {result.text}
      {truncated}
    </pre>
  );
}

/**
 * A result folded behind a toggle ("Output (12 lines)"); errors start open. Whether it is open is
 * kept by the timeline, so an entry drawn again (scrolled back into view) shows it as it was left.
 */
function ToolOutput({ result, open, onToggle }: { result: ToolResult; open: boolean; onToggle: (open: boolean) => void }) {
  const { t } = useTranslation();
  const outputId = useId();
  const count = outputLineCount(result.text);
  if (count === 0) {
    return <p className="mt-0.5 text-xs text-muted-foreground">{t("agents.view.noOutput")}</p>;
  }
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <div>
      <button
        type="button"
        aria-expanded={open}
        aria-controls={outputId}
        onClick={() => {
          onToggle(!open);
        }}
        className={cn(
          "mt-0.5 flex items-center gap-0.5 rounded-sm text-xs hover:text-foreground",
          result.isError ? "text-destructive" : "text-muted-foreground",
        )}
      >
        <Chevron aria-hidden className="size-3" />
        {result.isError ? t("agents.view.error", { count }) : t("agents.view.output", { count })}
      </button>
      {open && (
        <div id={outputId}>
          <OutputText result={result} />
        </div>
      )}
    </div>
  );
}

/** Where a virtualized entry sits (`index`, `start`) and how the virtualizer measures it. */
interface EntryPlace {
  index?: number | undefined;
  start?: number | undefined;
  measure?: ((element: HTMLElement | null) => void) | undefined;
}

/**
 * An entry's list item: in the flow, or placed at its top in a virtualized timeline (`kind` and
 * `itemKey` become its `data-kind` and `data-key`).
 */
function EntryItem({
  kind,
  itemKey,
  index,
  start,
  measure,
  className,
  ...props
}: ComponentProps<"li"> & EntryPlace & { kind: TimelineItem["kind"]; itemKey: string }) {
  if (index === undefined || start === undefined || measure === undefined) {
    return <li data-kind={kind} className={className} {...props} />;
  }
  return (
    <li
      ref={measure}
      data-kind={kind}
      data-index={index}
      data-key={itemKey}
      className={cn("absolute top-0 left-0 w-full", className)}
      style={{ transform: `translateY(${String(start)}px)` }}
      {...props}
    />
  );
}

interface EntryProps extends EntryPlace {
  item: TimelineItem;
  target: MarkdownTarget;
  /** Whether the user opened (or closed) its output; `undefined`: never toggled. */
  open: boolean | undefined;
  onToggle: ToggleOutput;
}

/** A tool call in one line (the command of Bash, the path of Edit/Read, the URL of WebFetch…). */
function ToolCall({
  item,
  open,
  onToggle,
  ...place
}: EntryPlace & {
  item: Extract<TimelineItem, { kind: "tool" }>;
  open: boolean | undefined;
  onToggle: ToggleOutput;
}) {
  const { t } = useTranslation();
  const kind = toolKind(item.name);
  const Icon = TOOL_ICONS[kind];
  const summary = kind === "shell" && item.summary ? `$ ${item.summary}` : item.summary;
  return (
    <EntryItem
      {...place}
      kind={item.kind}
      itemKey={item.key}
      data-tool={kind}
      data-error={item.result?.isError ?? false}
      className={cn(
        "rounded-md border border-border bg-muted/40 px-2 py-1",
        item.result?.isError && "border-destructive/50",
      )}
    >
      <div className="flex min-w-0 items-center gap-1.5 font-mono text-xs">
        <Icon aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
        <span className="shrink-0 font-semibold text-foreground">{item.name}</span>
        <span className="min-w-0 truncate text-muted-foreground" title={item.summary}>
          {summary}
        </span>
        {item.result === null && (
          <span className="ml-auto shrink-0 font-sans text-sky-400">{t("agents.view.running")}</span>
        )}
      </div>
      {item.result && (
        <ToolOutput
          result={item.result}
          open={open ?? item.result.isError}
          onToggle={(next) => {
            onToggle(item.key, next);
          }}
        />
      )}
    </EntryItem>
  );
}

/**
 * One step of the timeline. Memoized on its props: appending lines draws only the new entries (an
 * entry already there keeps its item object, see `appendToTimeline`).
 */
const TimelineEntry = memo(function TimelineEntry({ item, target, open, onToggle, ...place }: EntryProps) {
  const { t } = useTranslation();
  switch (item.kind) {
    case "prompt":
      return (
        <EntryItem {...place} kind={item.kind} itemKey={item.key} className="rounded-md border-l-2 border-primary/60 bg-primary/5 px-2 py-1">
          <Caption>{t("agents.view.prompt")}</Caption>
          <TimelineMarkdown text={item.text} target={target} />
        </EntryItem>
      );
    case "message":
      return (
        <EntryItem {...place} kind={item.kind} itemKey={item.key} className="px-0.5">
          <Caption>{t("agents.view.message")}</Caption>
          <TimelineMarkdown text={item.text} target={target} />
        </EntryItem>
      );
    case "tool":
      return <ToolCall {...place} item={item} open={open} onToggle={onToggle} />;
    case "result":
      return (
        <EntryItem {...place} kind={item.kind} itemKey={item.key} data-error={item.result.isError} className="px-0.5">
          <Caption>{t("agents.view.result")}</Caption>
          <ToolOutput
            result={item.result}
            open={open ?? item.result.isError}
            onToggle={(next) => {
              onToggle(item.key, next);
            }}
          />
        </EntryItem>
      );
    case "raw":
      return (
        <EntryItem {...place} kind={item.kind} itemKey={item.key} className="px-0.5">
          <Caption>{t("agents.view.raw")}</Caption>
          <pre className="max-h-24 overflow-auto font-mono text-xs break-all whitespace-pre-wrap text-muted-foreground">
            {item.text}
            {item.truncated && <span> {t("agents.view.truncated")}</span>}
          </pre>
        </EntryItem>
      );
  }
});

interface TimelineListProps {
  label: string;
  items: readonly TimelineItem[];
  target: MarkdownTarget;
  toggles: ReadonlyMap<string, boolean>;
  onToggle: ToggleOutput;
}

/**
 * A long timeline: only the entries in view are drawn (and those holding the keyboard or a text
 * selection, so neither is lost while scrolling). `scroller` is the element that scrolls it;
 * `onResize` is told when its height changed as entries got measured.
 */
function VirtualTimeline({
  label,
  items,
  target,
  toggles,
  onToggle,
  scroller,
  onResize,
}: TimelineListProps & { scroller: RefObject<HTMLElement | null>; onResize: () => void }) {
  const list = useRef<HTMLOListElement>(null);
  const { kept, onFocus, onBlur } = useKeptEntries(list);
  const indexOf = useMemo(() => new Map(items.map((item, index) => [item.key, index])), [items]);

  const rangeExtractor = useCallback(
    (range: Range) => {
      const drawn = new Set(defaultRangeExtractor(range));
      const at = (key: string | null) => (key === null ? undefined : indexOf.get(key));
      const focused = at(kept.focused);
      if (focused !== undefined) drawn.add(focused);
      const [from, to] = kept.selected === null ? [] : kept.selected.map(at);
      if (from !== undefined && to !== undefined) {
        for (let index = Math.min(from, to); index <= Math.max(from, to); index += 1) drawn.add(index);
      }
      return [...drawn].sort((a, b) => a - b);
    },
    [indexOf, kept],
  );

  // TanStack Virtual returns fresh functions each render on purpose; nothing here is memoized on them.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => ESTIMATED_ENTRY_PX,
    getItemKey: (index) => items[index]?.key ?? index,
    gap: ENTRY_GAP_PX,
    overscan: OVERSCAN,
    rangeExtractor,
  });
  const height = virtualizer.getTotalSize();

  useLayoutEffect(() => {
    onResize();
  }, [height, onResize]);

  return (
    <ol ref={list} aria-label={label} className="relative" style={{ height }} onFocus={onFocus} onBlur={onBlur}>
      {virtualizer.getVirtualItems().map((row) => {
        const item = items[row.index];
        if (!item) return null;
        return (
          <TimelineEntry
            key={item.key}
            item={item}
            target={target}
            open={toggles.get(item.key)}
            onToggle={onToggle}
            index={row.index}
            start={row.start}
            measure={virtualizer.measureElement}
          />
        );
      })}
    </ol>
  );
}

/**
 * The subagent's work, in order: prompt, messages, tool calls with their results. Past
 * `VIRTUALIZE_AFTER` entries only those in view are drawn: `scroller` is the element that scrolls the
 * timeline, and `onResize` keeps the latest in view as entries get measured.
 */
export function SubagentTimeline({
  label,
  items,
  target,
  scroller,
  onResize,
}: {
  label: string;
  items: readonly TimelineItem[];
  target: MarkdownTarget;
  scroller: RefObject<HTMLElement | null>;
  onResize: () => void;
}) {
  const [toggles, setToggles] = useState<ReadonlyMap<string, boolean>>(() => new Map());
  const onToggle = useCallback<ToggleOutput>((key, open) => {
    setToggles((now) => new Map(now).set(key, open));
  }, []);

  if (items.length > VIRTUALIZE_AFTER) {
    return (
      <VirtualTimeline
        label={label}
        items={items}
        target={target}
        toggles={toggles}
        onToggle={onToggle}
        scroller={scroller}
        onResize={onResize}
      />
    );
  }
  return (
    <ol aria-label={label} className="flex flex-col gap-2">
      {items.map((item) => (
        <TimelineEntry key={item.key} item={item} target={target} open={toggles.get(item.key)} onToggle={onToggle} />
      ))}
    </ol>
  );
}
