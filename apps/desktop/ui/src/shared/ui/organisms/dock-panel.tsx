import type { LucideIcon } from "lucide-react";
import { Fragment, useRef, type PointerEvent, type ReactNode, type RefObject } from "react";
import { useCompactLabels, type CompactTabs } from "@/shared/hooks/useCompactLabels";
import { cn } from "@/shared/lib/utils";
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuTrigger } from "@/shared/ui/atoms/context-menu";
import { ResizeHandle } from "@/shared/ui/atoms/resize-handle";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/ui/atoms/tabs";
import { useDockDrag, type DockDropIndicator, type DockPanelTarget } from "./use-dock-drag";

export type { DockPanelTarget } from "./use-dock-drag";

/** A tab its owner registers: its id, its name (already in the user's language), icon and content. */
export interface DockPanelTab {
  id: string;
  label: string;
  /** Shown instead of the name when the strip is compact. */
  icon: LucideIcon;
  /** Shown after the name or the icon (a count); what it says is part of the tab's accessible name. */
  badge?: ReactNode;
  /** Without it, the tab shows `labels.empty`. */
  content?: ReactNode;
}

/** One group of the dock, as its owner keeps it: its tabs (ids), the one in front, its height share. */
export interface DockPanelGroup {
  id: string;
  tabs: readonly string[];
  active: string;
  /** Share of the panel's height, relative to the other groups' (flex grow). */
  size: number;
}

/** What the dock asks its owner to do; the owner changes `groups` in answer. */
export interface DockPanelActions {
  /** Bring `tab` to the front of its group. */
  show: (tab: string) => void;
  move: (tab: string, target: DockPanelTarget) => void;
  /** One step left or right along its group. */
  step: (tab: string, step: -1 | 1) => void;
  /** To the end of the group above (`-1`) or below (`1`). */
  moveToNeighbour: (tab: string, step: -1 | 1) => void;
  /** Move the border under group `index` by `delta` (a share of the panel's height, down positive). */
  resize: (index: number, delta: number) => void;
  /** Every group the same height. */
  equalize: () => void;
  /** Back to the default arrangement. */
  reset: () => void;
}

/** The dock's texts, in the user's language. */
export interface DockPanelLabels {
  /** The panel's accessible name. */
  panel: string;
  /** The tab strip's name when there is one group. */
  tabs: string;
  /** A strip's name among several (`position` counts from 1). */
  group: (position: number, count: number) => string;
  /** The border under group `position` (from 1). */
  resizeGroups: (position: number) => string;
  /** What a tab with no content shows. */
  empty: string;
  moveLeft: string;
  moveRight: string;
  moveUp: string;
  moveDown: string;
  splitDown: string;
  reset: string;
}

export interface DockPanelProps {
  /** Every tab the dock can show; a group's tab that is not here is skipped. */
  tabs: readonly DockPanelTab[];
  groups: readonly DockPanelGroup[];
  /** Smallest share of the height the owner lets a group have (announced by the borders). */
  minGroupShare: number;
  /** Whether the strips show icons instead of names (`auto`: when the names do not fit). */
  compact: CompactTabs;
  labels: DockPanelLabels;
  actions: DockPanelActions;
  /** A tab drag started (the owner may hide what would cover the drop marks). */
  onDragStart?: () => void;
  onDragEnd?: () => void;
}

/** The menu of a tab (right click, `Shift+F10` or the menu key): moves it without dragging. */
function TabMenu({
  tab,
  group,
  above,
  below,
  labels,
  actions,
}: {
  tab: string;
  group: DockPanelGroup;
  /** There is a group above / below this one. */
  above: boolean;
  below: boolean;
  labels: DockPanelLabels;
  actions: DockPanelActions;
}) {
  const index = group.tabs.indexOf(tab);
  return (
    <ContextMenuContent>
      <ContextMenuItem disabled={index <= 0} onSelect={() => { actions.step(tab, -1); }}>
        {labels.moveLeft}
      </ContextMenuItem>
      <ContextMenuItem disabled={index >= group.tabs.length - 1} onSelect={() => { actions.step(tab, 1); }}>
        {labels.moveRight}
      </ContextMenuItem>
      <ContextMenuSeparator />
      <ContextMenuItem disabled={!above} onSelect={() => { actions.moveToNeighbour(tab, -1); }}>
        {labels.moveUp}
      </ContextMenuItem>
      <ContextMenuItem disabled={!below} onSelect={() => { actions.moveToNeighbour(tab, 1); }}>
        {labels.moveDown}
      </ContextMenuItem>
      <ContextMenuItem
        disabled={group.tabs.length <= 1}
        onSelect={() => { actions.move(tab, { kind: "split", groupId: group.id, where: "below" }); }}
      >
        {labels.splitDown}
      </ContextMenuItem>
      <ContextMenuSeparator />
      <ContextMenuItem onSelect={() => { actions.reset(); }}>{labels.reset}</ContextMenuItem>
    </ContextMenuContent>
  );
}

function DockTabTrigger({
  tab,
  active,
  compact,
  dragged,
  menu,
  onPointerDown,
}: {
  tab: DockPanelTab;
  /** The tab in front of its group: marked with the accent underline (names and icons alike). */
  active: boolean;
  compact: boolean;
  dragged: boolean;
  menu: ReactNode;
  onPointerDown: (tab: string, event: PointerEvent<HTMLElement>) => void;
}) {
  const { id, label, icon: Icon, badge } = tab;
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>
        <TabsTrigger
          value={id}
          title={label}
          data-dock-tab={id}
          onPointerDown={(event) => {
            onPointerDown(id, event);
          }}
          className={cn("min-w-0 touch-none", compact ? "flex-none px-2" : "flex-auto", dragged && "opacity-50")}
        >
          {/* Compact: the icon alone shows; the name stays for screen readers (and as the tooltip). */}
          {compact && <Icon aria-hidden />}
          <span className={compact ? "sr-only" : "truncate"}>{label}</span>
          {badge}
          {active && (
            <span
              aria-hidden
              data-tab-indicator=""
              className="pointer-events-none absolute inset-x-1 -bottom-1 h-0.5 rounded-full bg-tab-indicator"
            />
          )}
        </TabsTrigger>
      </ContextMenuTrigger>
      {menu}
    </ContextMenu>
  );
}

/** Where a dragged tab would land in this group, drawn over it. */
function DropMark({ indicator }: { indicator: DockDropIndicator }) {
  const { target, markX } = indicator;
  if (target.kind === "split") {
    return (
      <div
        aria-hidden
        data-drop-mark={target.where}
        className={cn(
          "pointer-events-none absolute inset-x-0 z-20 h-1/2 rounded-sm border-2 border-primary/70 bg-primary/15",
          target.where === "above" ? "top-0" : "bottom-0",
        )}
      />
    );
  }
  return (
    <div aria-hidden data-drop-mark="tabs" className="pointer-events-none absolute inset-x-0 top-0 z-20 h-9 rounded-sm bg-primary/15">
      {markX !== null && <div className="absolute inset-y-1 w-0.5 bg-primary" style={{ left: markX }} />}
    </div>
  );
}

function DockGroupView({
  group,
  index,
  count,
  total,
  tabs,
  compactSetting,
  labels,
  actions,
  dragged,
  indicator,
  onTabPointerDown,
}: {
  group: DockPanelGroup;
  index: number;
  count: number;
  /** The groups' sizes added up. */
  total: number;
  tabs: ReadonlyMap<string, DockPanelTab>;
  compactSetting: CompactTabs;
  labels: DockPanelLabels;
  actions: DockPanelActions;
  dragged: string | null;
  indicator: DockDropIndicator | null;
  onTabPointerDown: (tab: string, event: PointerEvent<HTMLElement>) => void;
}) {
  const { compact, containerRef, measureRef } = useCompactLabels(compactSetting);
  const listLabel = count > 1 ? labels.group(index + 1, count) : labels.tabs;
  // Its share of the height, as a percentage: grow factors adding up to less than 1 would leave
  // part of the panel blank (sizes kept after a group goes need not add up to 1).
  const share = total > 0 ? (group.size / total) * 100 : 100;
  const shown = group.tabs.flatMap((id) => {
    const tab = tabs.get(id);
    return tab ? [tab] : [];
  });

  return (
    <div
      data-dock-group={group.id}
      data-compact={compact ? "" : undefined}
      className="relative flex min-h-0 flex-col overflow-hidden"
      style={{ flexGrow: share, flexShrink: 1, flexBasis: "0px" }}
    >
      {indicator && <DropMark indicator={indicator} />}
      <Tabs
        value={group.active}
        onValueChange={(value) => {
          if (tabs.has(value)) actions.show(value);
        }}
        className="flex min-h-0 flex-1 flex-col"
      >
        <div ref={containerRef} className="relative min-w-0 shrink-0">
          <TabsList variant="line" aria-label={listLabel} data-dock-tabs="" className="w-full justify-start border-b border-border">
            {shown.map((tab) => (
              <DockTabTrigger
                key={tab.id}
                tab={tab}
                active={group.active === tab.id}
                compact={compact}
                dragged={dragged === tab.id}
                menu={
                  <TabMenu
                    tab={tab.id}
                    group={group}
                    above={index > 0}
                    below={index < count - 1}
                    labels={labels}
                    actions={actions}
                  />
                }
                onPointerDown={onTabPointerDown}
              />
            ))}
          </TabsList>
          {/* The names at their natural width (in the strip's own padding): Auto turns the strip compact when they do not fit. */}
          <div ref={measureRef} aria-hidden className="pointer-events-none invisible absolute top-0 left-0 flex w-max gap-1 px-[3px] text-sm font-medium whitespace-nowrap">
            {shown.map((tab) => (
              <span key={tab.id} className="flex items-center gap-1.5 border border-transparent px-2">
                {tab.label}
                {tab.badge}
              </span>
            ))}
          </div>
        </div>
        {shown.map((tab) => (
          <TabsContent
            key={tab.id}
            value={tab.id}
            className="flex min-h-0 flex-1 flex-col overflow-y-auto p-2 text-sm text-muted-foreground"
          >
            {tab.content ?? labels.empty}
          </TabsContent>
        ))}
      </Tabs>
    </div>
  );
}

/** Keyboard step of a border between groups (percent of the panel's height), and with Shift. */
const KEY_STEP = 5;
const BIG_KEY_STEP = 15;

/**
 * The border between two groups: drag it (or focus it and use `↑`/`↓`, `Shift` for bigger steps) to
 * share the height differently; double-click gives every group the same. An ARIA window splitter
 * whose value is the upper group's share.
 */
function GroupSeparator({
  index,
  groups,
  minGroupShare,
  label,
  actions,
  stackRef,
}: {
  index: number;
  groups: readonly DockPanelGroup[];
  minGroupShare: number;
  label: string;
  actions: DockPanelActions;
  stackRef: RefObject<HTMLDivElement | null>;
}) {
  const total = groups.reduce((sum, group) => sum + group.size, 0);
  const share = total > 0 ? Math.round(((groups[index]?.size ?? 0) / total) * 100) : 0;
  const minShare = Math.round(minGroupShare * 100);

  return (
    <ResizeHandle
      orientation="horizontal"
      label={label}
      value={share}
      min={minShare}
      max={100 - minShare}
      step={KEY_STEP}
      bigStep={BIG_KEY_STEP}
      // The owner keeps every group above its least share: the keys and drags hand it a change.
      onChange={(next) => {
        actions.resize(index, (next - share) / 100);
      }}
      onDragResize={({ delta }) => {
        const height = stackRef.current?.getBoundingClientRect().height ?? 0;
        if (height > 0) actions.resize(index, delta / height);
      }}
      onReset={() => {
        actions.equalize();
      }}
      className="my-1 h-1 shrink-0 border-t border-border hover:bg-primary/30 focus-visible:bg-primary/50"
    />
  );
}

/**
 * A small dock of tabs in groups stacked top to bottom (the right panel). Tabs drag to reorder, to
 * another group, or onto a group's top or bottom to split it into stacked groups (resizable between
 * them); each tab's menu does the same from the keyboard. Every group shows its own tab, and each tab
 * is in one group only, so its content is mounted once. Controlled: the owner keeps `groups` and
 * changes them when `actions` are called.
 */
export function DockPanel({ tabs, groups, minGroupShare, compact, labels, actions, onDragStart, onDragEnd }: DockPanelProps) {
  const total = groups.reduce((sum, group) => sum + group.size, 0);
  const byId = new Map(tabs.map((tab) => [tab.id, tab]));
  const stackRef = useRef<HTMLDivElement>(null);
  // Pressing a tab shows it; dragged to another group, its old group shows again what it showed.
  const pressed = useRef<{ tab: string; groupId: string; shown: string } | null>(null);
  const { dragged, indicator, onTabPointerDown } = useDockDrag(
    stackRef,
    (tab, target) => {
      actions.move(tab, target);
      const before = pressed.current;
      if (before?.tab === tab && before.shown !== tab && target.groupId !== before.groupId) actions.show(before.shown);
    },
    { onDragStart, onDragEnd },
  );
  const onPressTab = (tab: string, event: PointerEvent<HTMLElement>) => {
    const group = groups.find((candidate) => candidate.tabs.includes(tab));
    pressed.current = group ? { tab, groupId: group.id, shown: group.active } : null;
    onTabPointerDown(tab, event);
  };

  return (
    <aside aria-label={labels.panel} className="flex min-h-0 min-w-0 flex-col overflow-hidden border-l border-border bg-sidebar p-2">
      <div ref={stackRef} className="flex min-h-0 flex-1 flex-col">
        {groups.map((group, index) => (
          <Fragment key={group.id}>
            {index > 0 && (
              <GroupSeparator
                index={index - 1}
                groups={groups}
                minGroupShare={minGroupShare}
                label={labels.resizeGroups(index)}
                actions={actions}
                stackRef={stackRef}
              />
            )}
            <DockGroupView
              group={group}
              index={index}
              count={groups.length}
              total={total}
              tabs={byId}
              compactSetting={compact}
              labels={labels}
              actions={actions}
              dragged={dragged}
              indicator={indicator?.target.groupId === group.id ? indicator : null}
              onTabPointerDown={onPressTab}
            />
          </Fragment>
        ))}
      </div>
    </aside>
  );
}
