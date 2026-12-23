import { useEffect, useRef, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { usePaneMaximizeStore, usePanelLayoutStore } from "@/features/layout";
import { scopedShortcutFor } from "@/shared/shortcuts";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import type { DocumentSession } from "../../domain/types";
import { escapeFromDocuments } from "../actions/documentPanels";
import { useDocumentsStore, useSessionDocuments } from "../stores/documentsStore";
import { DocumentList } from "./DocumentList";

/** Tells the store which session's documents the user has in front, so its new ones are not counted. */
function useInFront(sessionId: string | null): void {
  const isPanelShown = usePanelLayoutStore((s) => !s.right.collapsed);
  const isPaneMaximized = usePaneMaximizeStore((s) => s.paneId !== null);
  const inFront = isPanelShown && !isPaneMaximized ? sessionId : null;
  useEffect(() => {
    useDocumentsStore.getState().setInView(inFront);
    return () => {
      useDocumentsStore.getState().setInView(null);
    };
  }, [inFront]);
}

/**
 * Documents tab (TECHNICAL.md §5, Documents): the files the active session gave the user to read, the
 * most recent first, wherever they are. `Esc` gives the keyboard back to the terminal.
 */
export function DocumentsPanel({ session }: { session: DocumentSession | null }) {
  const { t } = useTranslation();
  const ref = useRef<HTMLElement>(null);
  const isEmpty = useDocumentsStore((s) => session === null || (s.lists[session.id]?.length ?? 0) === 0);
  const isLoading = useDocumentsStore((s) => session !== null && (s.loadStates[session.id] ?? "loading") === "loading");
  const wantsFocus = useDocumentsStore((s) => s.wantsFocus);
  useInFront(session?.id ?? null);

  // With no row to take it, the panel takes the keyboard: until the rows come, while they are read.
  useEffect(() => {
    if (!wantsFocus || !isEmpty) return;
    ref.current?.focus();
    if (!isLoading) useDocumentsStore.setState({ wantsFocus: false });
  }, [wantsFocus, isEmpty, isLoading]);

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    // An open menu's own Esc closes it; its keys bubble here through React.
    if (!(event.target instanceof Element) || !ref.current?.contains(event.target)) return;
    if (scopedShortcutFor("panel", event.nativeEvent) !== "terminal.focus") return;
    event.preventDefault();
    event.stopPropagation();
    escapeFromDocuments();
  };

  return (
    <section ref={ref} tabIndex={-1} aria-label={t("documents.panel.label")} onKeyDown={onKeyDown} className="flex min-h-0 flex-col text-sm outline-none">
      {session === null ? (
        <PanelStatus state="empty">{t("documents.panel.noSession")}</PanelStatus>
      ) : (
        <SessionDocuments key={session.id} session={session} />
      )}
    </section>
  );
}

function SessionDocuments({ session }: { session: DocumentSession }) {
  const { t } = useTranslation();
  const { id } = session;
  const documents = useSessionDocuments(id);
  const isListed = useDocumentsStore((s) => s.lists[id] !== undefined);
  const hasFailed = useDocumentsStore((s) => s.loadStates[id] === "failed");
  // Again each time it is shown: nothing says that a file is gone.
  useEffect(() => {
    void useDocumentsStore.getState().load(id);
  }, [id]);

  if (hasFailed) {
    return (
      <PanelStatus
        state="error"
        retry={{
          label: t("common.retry"),
          onRetry: () => {
            void useDocumentsStore.getState().load(id);
          },
        }}
      >
        {t("documents.panel.listFailed")}
      </PanelStatus>
    );
  }
  if (documents.length > 0) return <DocumentList session={session} documents={documents} />;
  if (!isListed) return <PanelStatus state="loading">{t("documents.panel.loading")}</PanelStatus>;
  return <NoDocuments />;
}

const AGENTS = ["claude", "codex"] as const;

/** What will appear here, for each agent: Codex tells less about what it does. */
function NoDocuments() {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-2 text-xs text-muted-foreground">
      <p className="font-medium text-foreground">{t("documents.panel.empty.title")}</p>
      <p>{t("documents.panel.empty.body")}</p>
      <dl className="flex flex-col gap-2">
        {AGENTS.map((agent) => (
          <div key={agent}>
            <dt className="font-medium text-foreground">{t(`providers.cliNames.${agent}`)}</dt>
            <dd>{t(`documents.panel.empty.${agent}`)}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
