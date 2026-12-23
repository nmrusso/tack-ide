import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { useNow } from "@/shared/hooks/useNow";
import type { DocumentSession, SessionDocument } from "../../domain/types";
import { useDocumentsStore } from "../stores/documentsStore";
import { DocumentRow } from "./DocumentRow";

/** Where a key moves the keyboard from row `index` of `count`; `null`: it is not the list's. */
function rowAfterKey(key: string, index: number, count: number): number | null {
  switch (key) {
    case "ArrowDown":
      return Math.min(count - 1, index + 1);
    case "ArrowUp":
      return Math.max(0, index - 1);
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return null;
  }
}

function focusRow(list: HTMLElement | null, path: string | undefined): void {
  const row = [...(list?.querySelectorAll<HTMLElement>("[data-document]") ?? [])].find((button) => button.dataset.document === path);
  row?.focus();
}

/** A session's documents, the most recent first: one `Tab` stop, ↑ ↓ Home End among them. */
export function DocumentList({ session, documents }: { session: DocumentSession; documents: readonly SessionDocument[] }) {
  const { t } = useTranslation();
  const listRef = useRef<HTMLUListElement>(null);
  const now = useNow(60_000);
  const home = useDocumentsStore((s) => s.home);
  const shownPath = useDocumentsStore((s) => s.shown[session.id]?.document.path ?? null);
  const wantsFocus = useDocumentsStore((s) => s.wantsFocus);
  const [current, setCurrent] = useState<string | null>(null);
  // The row last used; else the document the pane shows; else the first.
  const tabStop = [current, shownPath].find((path) => path !== null && documents.some((document) => document.path === path)) ?? documents[0]?.path;

  useEffect(() => {
    if (!wantsFocus || tabStop === undefined) return;
    focusRow(listRef.current, tabStop);
    useDocumentsStore.setState({ wantsFocus: false });
  }, [wantsFocus, tabStop]);

  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    // Menus are drawn elsewhere, but their keys bubble here through React.
    if (!(event.target instanceof Element) || !listRef.current?.contains(event.target)) return;
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
    const index = documents.findIndex((document) => document.path === tabStop);
    const next = rowAfterKey(event.key, index, documents.length);
    if (next === null) return;
    event.preventDefault();
    focusRow(listRef.current, documents[next]?.path);
  };

  return (
    <ul ref={listRef} data-zebra aria-label={t("documents.panel.label")} onKeyDown={onKeyDown} className="flex flex-col gap-0.5">
      {documents.map((document) => (
        <DocumentRow
          key={document.path}
          sessionId={session.id}
          root={session.root}
          document={document}
          home={home}
          now={now}
          isShown={document.path === shownPath}
          isTabStop={document.path === tabStop}
          onFocus={setCurrent}
        />
      ))}
    </ul>
  );
}
