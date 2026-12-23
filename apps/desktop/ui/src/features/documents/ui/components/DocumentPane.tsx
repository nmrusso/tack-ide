import type { IDockviewPanelProps } from "dockview-react";
import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { FileIcon, useImageLabels } from "@/features/files";
import type { PaneHeaderProps } from "@/features/layout";
import { pictureState } from "@/shared/lib/imageSize";
import { baseName } from "@/shared/lib/paths";
import { scopedShortcutFor } from "@/shared/shortcuts";
import { ImageSizeButton } from "@/shared/ui/molecules/image-view";
import { imagePosition } from "../../domain/documentList";
import { sessionOfDocumentPanel, type DocumentPanelParams } from "../../domain/documentPanel";
import type { DocumentSession, SessionDocument } from "../../domain/types";
import { escapeFromDocuments } from "../actions/documentPanels";
import { useDocumentContent } from "../hooks/useDocumentContent";
import { useDocumentsStore, useSessionDocuments, useShownDocument } from "../stores/documentsStore";
import { DocumentBody } from "./DocumentBody";
import { ImageSteps } from "./ImageSteps";
import { OpenWithSystemButton } from "./OpenWithSystemButton";

/** A document pane's header: the document's icon and name; its full path as tooltip. */
export function DocumentHeader({ panelId, Frame }: PaneHeaderProps<DocumentPanelParams>) {
  const { t } = useTranslation();
  const document = useShownDocument(sessionOfDocumentPanel(panelId))?.document;
  if (!document) return null;
  return (
    <Frame
      title={
        <span className="flex min-w-0 flex-1 items-center gap-1.5" title={document.path}>
          <FileIcon name={document.name} kind="file" />
          <span className="min-w-0 truncate">{document.name}</span>
          <span className="min-w-0 shrink-[9999] truncate text-[11px] font-normal text-muted-foreground">{t("documents.pane.readOnly")}</span>
        </span>
      }
      closeLabel={t("documents.pane.close", { name: document.name })}
    />
  );
}

/** A session's document, read only; it shows another one in place (the arrows, a click in the list). */
export function DocumentPane({ api, params }: IDockviewPanelProps<DocumentPanelParams>) {
  const { sessionId } = params;
  const shown = useShownDocument(sessionId);
  const bodyRef = useRef<HTMLDivElement>(null);
  const wantsFocus = useDocumentsStore((s) => s.paneWantsFocus === sessionId);
  useEffect(() => {
    if (!wantsFocus) return;
    // A text's own view scrolls with the keys; the rest scrolls as a whole.
    (bodyRef.current?.querySelector<HTMLElement>(".cm-content") ?? bodyRef.current)?.focus();
    useDocumentsStore.setState({ paneWantsFocus: null });
  }, [wantsFocus]);
  const name = shown?.document.name;
  // The pane (role "region") is named after the panel's title.
  useEffect(() => {
    if (name !== undefined) api.setTitle(name);
  }, [api, name]);

  if (!shown) return null;
  return <ShownDocumentView session={{ id: sessionId, root: shown.root }} document={shown.document} bodyRef={bodyRef} />;
}

function ShownDocumentView({ session, document, bodyRef }: {
  session: DocumentSession;
  document: SessionDocument;
  bodyRef: RefObject<HTMLDivElement | null>;
}) {
  const { t } = useTranslation();
  const imageLabels = useImageLabels();
  const documents = useSessionDocuments(session.id);
  const read = useDocumentContent(session.id, document);
  // Another picture starts fitted again.
  const [actualSize, setActualSize] = useState<string | null>(null);
  const position = document.kind === "image" ? imagePosition(documents, document.path) : null;
  // The picture before stays until the next one is read; anything else does not.
  const isStale = read !== null && read.path !== document.path;
  const current = isStale && !(read.content.kind === "image" && document.kind === "image") ? null : read;
  const content = current?.content ?? null;
  const picture = content?.kind === "image" ? pictureState(content.data) : null;
  const isActual = actualSize === document.path;

  const step = (to: SessionDocument | null | undefined) => {
    if (to) useDocumentsStore.getState().setShown(session.id, { document: to, root: session.root });
  };
  const onToggleSize = () => {
    setActualSize(isActual ? null : document.path);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const native = event.nativeEvent;
    const key = scopedShortcutFor("document", native);
    if (position !== null && (key === "document.previousImage" || key === "document.nextImage")) {
      step(key === "document.nextImage" ? position.next : position.previous);
    } else if (scopedShortcutFor("panel", native) === "terminal.focus") {
      escapeFromDocuments();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  };

  return (
    <div onKeyDown={onKeyDown} className="flex h-full min-h-0 w-full min-w-0 flex-col bg-background">
      <div className="flex shrink-0 flex-wrap items-center gap-1 border-b border-border px-2 py-0.5 text-xs text-muted-foreground">
        {position && <ImageSteps name={document.name} position={position} onStep={step} />}
        {document.missing && <span className="min-w-0 truncate px-1 text-warning">{t("documents.row.missing")}</span>}
        <span className="flex-1" />
        {picture === "drawable" && <ImageSizeButton isActual={isActual} onToggle={onToggleSize} labels={imageLabels} />}
        {/* What is not shown offers it in its place. */}
        {content?.kind !== "binary" && content?.kind !== "tooLarge" && picture !== "tooLarge" && (
          <OpenWithSystemButton sessionId={session.id} path={document.path} variant="ghost" />
        )}
      </div>
      <div
        ref={bodyRef}
        role="document"
        tabIndex={0}
        aria-label={t("documents.pane.label", { name: document.name })}
        aria-busy={read === null || isStale}
        className="flex min-h-0 flex-1 flex-col overflow-auto outline-none focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset"
      >
        <DocumentBody
          session={session}
          document={document}
          content={content}
          image={{ name: baseName(current?.path ?? document.path), isActual, onToggle: onToggleSize, labels: imageLabels }}
        />
      </div>
    </div>
  );
}
