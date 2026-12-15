import { ChevronDown, ChevronRight, FileText } from "lucide-react";
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { ArtifactView_Serialize } from "@/bindings";
import { MarkdownContent, openFile } from "@/features/files";
import { baseName, joinPath } from "@/shared/lib/paths";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { useArtifactsStore, type OpenDocument } from "@/features/workflows/ui/stores/artifactsStore";
import { firstFiles, LIST_PART } from "../../domain/longLists";
import { useShownPart } from "../hooks/useShownPart";
import { ShowMoreButton } from "./ShowMoreButton";

interface DocumentListProps {
  /** The profile's `doc` artifacts. */
  artifacts: readonly ArtifactView_Serialize[];
}

/**
 * Every document of the profile; selecting one renders it as Markdown below it (one at a time), with
 * the Files viewer's renderer: relative links open the file in a pane. Only the first part of a long
 * list is drawn until the user asks for more.
 */
export function DocumentList({ artifacts }: DocumentListProps) {
  const { t } = useTranslation();
  const openDocument = useArtifactsStore((s) => s.openDocument);
  const toggleDocument = useArtifactsStore((s) => s.toggleDocument);
  const { limit, showMore } = useShownPart(LIST_PART);
  const { shown, hidden } = firstFiles(artifacts, limit);

  if (artifacts.length === 0) {
    return <PanelStatus state="empty">{t("workflows.docs.empty")}</PanelStatus>;
  }

  return (
    <>
      <ul aria-label={t("workflows.docs.title")} data-zebra="" className="flex flex-col">
        {shown.map((artifact) =>
          artifact.files.length === 0 ? (
            <li key={artifact.id} className="flex flex-col px-1 py-0.5 text-xs">
              <span className="font-medium">{artifact.label}</span>
              {artifact.missingVariable !== null && (
                <span className="text-muted-foreground">
                  {t("workflows.docs.needsVariable", { variable: artifact.missingVariable })}
                </span>
              )}
            </li>
          ) : (
            artifact.files.map((file) => {
              const isOpen = openDocument?.path === file.path;
              const Chevron = isOpen ? ChevronDown : ChevronRight;
              return (
                <li key={`${artifact.id}:${file.path}`} className="flex flex-col gap-1 py-px">
                  <button
                    type="button"
                    disabled={!file.exists}
                    aria-expanded={file.exists ? isOpen : undefined}
                    title={file.path}
                    onClick={() => void toggleDocument(file.path)}
                    className="flex items-center gap-1.5 rounded px-1 py-0.5 text-left text-xs hover:bg-accent disabled:cursor-default disabled:opacity-60 disabled:hover:bg-transparent"
                  >
                    {file.exists ? (
                      <Chevron aria-hidden className="size-3 shrink-0" />
                    ) : (
                      <FileText aria-hidden className="size-3 shrink-0" />
                    )}
                    <span className="font-medium">{artifact.label}</span>
                    <span className="truncate text-muted-foreground">{baseName(file.path)}</span>
                    {!file.exists && (
                      <span className="ml-auto shrink-0 text-muted-foreground">{t("workflows.docs.missing")}</span>
                    )}
                  </button>
                  {isOpen && <DocumentBody document={openDocument} />}
                </li>
              );
            })
          ),
        )}
      </ul>
      <ShowMoreButton what="files" hidden={hidden} onShowMore={showMore} />
    </>
  );
}

function DocumentBody({ document }: { document: OpenDocument }) {
  const { t } = useTranslation();
  const root = useArtifactsStore((s) => s.root);
  const onOpenFile = useCallback(
    (path: string) => {
      if (root !== null) void openFile(root, path, { focus: true });
    },
    [root],
  );
  return (
    <div className="rounded border border-border bg-background p-2">
      {document.error !== null && (
        <PanelStatus state="error">{t(`workflows.errors.${document.error.kind}`)}</PanelStatus>
      )}
      {document.content !== null && root !== null && (
        <div className="text-xs">
          <MarkdownContent
            source={document.content}
            documentPath={joinPath(root, document.path)}
            root={root}
            onOpenFile={onOpenFile}
          />
        </div>
      )}
      {document.status === "loading" && document.content === null && (
        <PanelStatus state="loading">{t("workflows.docs.loading")}</PanelStatus>
      )}
    </div>
  );
}
