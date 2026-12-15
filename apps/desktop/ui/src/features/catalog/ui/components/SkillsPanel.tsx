import { Search, TextCursorInput } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { PartBoundary } from "@/features/layout";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { filterCatalog, groupBySource } from "@/features/catalog/domain/catalogItems";
import { catalogOf, useCatalogStore } from "@/features/catalog/ui/stores/catalogStore";
import type { WorkContext } from "@/features/projects";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { SectionHeading, type SectionTone } from "@/shared/ui/atoms/section-heading";
import { PanelStatus, WatchOffNote } from "@/shared/ui/molecules/panel-status";
import { CatalogItemDetail } from "./CatalogItemDetail";
import { CatalogKindIcon } from "./CatalogKindIcon";
import { blockerText, shadowedText, sourceLabel } from "./describeCatalog";
import { useCatalogWatch } from "../hooks/useCatalogWatch";
import { typeItemIntoSession } from "../actions/inSession";
import { useItemBlocker } from "../hooks/useItemBlocker";

/** Each source's heading color: the project's own, the user's, plugins', Codex's. */
const SOURCE_TONES: Record<CatalogItem["source"]["kind"], SectionTone> = {
  project: "blue",
  user: "green",
  plugin: "violet",
  codex: "teal",
};

/**
 * Skills tab (TECHNICAL.md §3.5 Catalog): the skills, commands, agents and prompts a session of the
 * work context can use, grouped by source (Project / User / Plugin / Codex) in the backend's order,
 * overridden definitions marked; a search filters them. Selecting one shows its file; "Use in session"
 * types it into the context's session. Kept live while mounted.
 */
export function SkillsPanel({ context }: { context: WorkContext | null }) {
  const { t } = useTranslation();
  const root = context?.cwd ?? null;
  const sessionId = context?.sessionId ?? null;
  const openItem = useCatalogStore((s) => s.openItem);
  const items = useCatalogStore((s) => catalogOf(s, root).items);
  const [query, setQuery] = useState("");
  useCatalogWatch(root, sessionId);

  return (
    <section aria-label={t("catalog.panel.label")} className="flex min-h-0 flex-col gap-2 text-sm">
      <PartBoundary part="part" resetKeys={[openItem, items]}>
        {openItem !== null ? (
          <CatalogItemDetail root={root} sessionId={sessionId} />
        ) : (
          <CatalogList root={root} sessionId={sessionId} query={query} onQuery={setQuery} />
        )}
      </PartBoundary>
    </section>
  );
}

interface CatalogListProps {
  root: string | null;
  sessionId: string | null;
  query: string;
  onQuery: (query: string) => void;
}

function CatalogList({ root, sessionId, query, onQuery }: CatalogListProps) {
  const { t } = useTranslation();
  const entry = useCatalogStore((s) => catalogOf(s, root));
  const watchFailed = useCatalogStore((s) => s.watchFailed);
  const load = useCatalogStore((s) => s.load);
  const shown = filterCatalog(entry.items, query);

  return (
    <>
      <label className="flex items-center gap-1.5 rounded-md border border-input px-2 focus-within:border-ring">
        <Search aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
        <input
          type="search"
          value={query}
          onChange={(event) => {
            onQuery(event.target.value);
          }}
          aria-label={t("catalog.panel.search")}
          placeholder={t("catalog.panel.search")}
          className="h-7 min-w-0 flex-1 bg-transparent text-xs text-foreground outline-none placeholder:text-muted-foreground"
        />
      </label>
      {entry.status === "loading" && entry.items.length === 0 && (
        <PanelStatus state="loading">{t("catalog.panel.loading")}</PanelStatus>
      )}
      {entry.status === "error" && entry.error !== null && (
        <PanelStatus state="error" retry={{ label: t("common.retry"), onRetry: () => void load(root) }}>
          {t(`catalog.errors.${entry.error.kind}`)}
        </PanelStatus>
      )}
      {entry.status === "ready" && entry.items.length === 0 && (
        <PanelStatus state="empty">{t("catalog.panel.empty")}</PanelStatus>
      )}
      {entry.items.length > 0 && shown.length === 0 && (
        <PanelStatus state="empty">{t("catalog.panel.noMatches", { query: query.trim() })}</PanelStatus>
      )}
      {groupBySource(shown).map((group) => {
        const label = sourceLabel(t, group.source);
        return (
          <section key={group.key} aria-label={label} className="flex flex-col gap-0.5">
            <SectionHeading tone={SOURCE_TONES[group.source.kind]} className="mt-1">
              {label}
            </SectionHeading>
            <ul data-zebra="" className="flex flex-col">
              {group.items.map((item) => (
                <CatalogRow key={item.path} item={item} sessionId={sessionId} />
              ))}
            </ul>
          </section>
        );
      })}
      {watchFailed && <WatchOffNote>{t("catalog.panel.watchFailed")}</WatchOffNote>}
    </>
  );
}

function CatalogRow({ item, sessionId }: { item: CatalogItem; sessionId: string | null }) {
  const { t } = useTranslation();
  const showItem = useCatalogStore((s) => s.showItem);
  const blocker = useItemBlocker(item, sessionId);
  const shadowed = item.shadowedBy ?? null;

  // Items nothing can type (an `AGENTS.md`, a skill only the agent uses) offer no button at all.
  const offersUse = blocker?.reason !== "instructions" && blocker?.reason !== "notInvocable";
  const useLabel =
    blocker === null ? t("catalog.use.button") : t("catalog.use.unavailable", { reason: blockerText(t, blocker) });

  return (
    <li className="group flex items-start gap-1 rounded hover:bg-accent">
      <button
        type="button"
        title={item.path}
        onClick={() => void showItem(item.path)}
        className="flex min-w-0 flex-1 items-start gap-1.5 px-1 py-1 text-left"
      >
        <CatalogKindIcon kind={item.kind} className="mt-0.5" />
        <span className="flex min-w-0 flex-col">
          <span className={cn("truncate text-xs font-medium text-foreground", shadowed && "text-muted-foreground line-through")}>
            {item.qualifiedName}
          </span>
          {item.description && <span className="line-clamp-2 text-xs text-muted-foreground">{item.description}</span>}
          {shadowed && <span className="text-[0.7rem] text-warning">{shadowedText(t, shadowed)}</span>}
        </span>
      </button>
      {offersUse && (
        <span title={useLabel} className="mt-0.5 mr-0.5">
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={useLabel}
            disabled={blocker !== null}
            onClick={() => void typeItemIntoSession(item, sessionId)}
            className="opacity-60 group-hover:opacity-100 focus-visible:opacity-100"
          >
            <TextCursorInput aria-hidden />
          </Button>
        </span>
      )}
    </li>
  );
}
