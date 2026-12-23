import { EditorView } from "@codemirror/view";
import { useCallback, useLayoutEffect, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { CsvTable, MarkdownContent, UnshownFile } from "@/features/files";
import { ImageStage, type ImageViewLabels } from "@/shared/ui/molecules/image-view";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { CodeView } from "@/shared/ui/organisms/code-view";
import type { FileVersionView } from "@/bindings";
import type { DocumentSession, SessionDocument } from "../../domain/types";
import { openLinkedDocument } from "../actions/documentActions";
import type { DocumentContent } from "../hooks/useDocumentContent";
import { OpenWithSystemButton } from "./OpenWithSystemButton";

interface DocumentBodyProps {
  session: DocumentSession;
  document: SessionDocument;
  /** `null` while it is read. */
  content: DocumentContent | null;
  image: { name: string; isActual: boolean; onToggle: () => void; labels: ImageViewLabels };
}

/** A document's content in the viewer of its kind, read only; or why there is none, and what to do instead. */
export function DocumentBody({ session, document, content, image }: DocumentBodyProps) {
  const { t } = useTranslation();
  const openWithSystem = <OpenWithSystemButton sessionId={session.id} path={document.path} variant="outline" />;
  switch (content?.kind) {
    case undefined:
      return (
        <PanelStatus state="loading" className="p-4">
          {t("documents.pane.loading")}
        </PanelStatus>
      );
    case "failed":
      return (
        <PanelStatus state="error" className="p-4">
          {t(`documents.errors.${content.failure}`, { name: document.name })}
        </PanelStatus>
      );
    case "binary":
    case "tooLarge":
      return <UnshownFile content={content} action={openWithSystem} />;
    case "image":
      return <ImageStage src={content.data} alt={image.name} isActual={image.isActual} onToggle={image.onToggle} labels={image.labels} action={openWithSystem} />;
    case "text":
      return <TextBody session={session} document={document} text={content.content} version={content.version} />;
  }
}

/** The text can be reached and scrolled with the keyboard, though it cannot be edited. */
const FOCUSABLE = [EditorView.contentAttributes.of({ tabindex: "0" })];

function TextBody({ session, document, text, version }: { session: DocumentSession; document: SessionDocument; text: string; version: FileVersionView }) {
  const { t } = useTranslation();
  const { id, root } = session;
  const { path, name, kind } = document;
  const target = useMemo(() => ({ id, root }), [id, root]);
  const onOpenFile = useCallback(
    (linked: string) => {
      void openLinkedDocument(target, linked);
    },
    [target],
  );
  // The keyboard goes to the text: from the pane's body, which took it before there was one, and from
  // the view a newer text replaces.
  const current = useRef<EditorView | null>(null);
  const hadFocus = useRef(false);
  const docKey = `${path}\n${JSON.stringify(version)}`;
  // Before the view goes, which drops the keyboard.
  useLayoutEffect(
    () => () => {
      hadFocus.current = current.current?.hasFocus ?? false;
    },
    [docKey],
  );
  const onView = useCallback((view: EditorView | null) => {
    current.current = view;
    if (view === null) return;
    if (hadFocus.current || view.dom.closest("[role=document]") === globalThis.document.activeElement) view.focus();
    hadFocus.current = false;
  }, []);

  if (kind === "markdown") {
    return (
      <div className="px-6 py-4">
        {/* No folder of the session to keep its links in: `openLinkedDocument` says which may open. */}
        <MarkdownContent source={text} documentPath={path} root={null} onOpenFile={onOpenFile} />
      </div>
    );
  }
  if (kind === "table") {
    return (
      <div className="px-6 py-4">
        <CsvTable source={text} />
      </div>
    );
  }
  return (
    <CodeView
      doc={text}
      docKey={docKey}
      fileName={name}
      readOnly
      extensions={FOCUSABLE}
      onView={onView}
      label={t("documents.pane.label", { name })}
      className="flex-1"
    />
  );
}
