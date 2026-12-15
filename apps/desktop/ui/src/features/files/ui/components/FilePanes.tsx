import type { IDockviewPanelProps } from "dockview-react";
import { useTranslation } from "react-i18next";
import type { PaneHeaderProps } from "@/features/layout";
import { baseName } from "@/shared/lib/paths";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { pathOfFilePanel, type FilePanelParams } from "../../domain/filePanel";
import { escapeFromFilePane } from "@/features/files/ui/actions/filePanels";
import { FilePane } from "./FilePane";
import { FilePaneTitle } from "./FilePaneTitle";

/** A pane showing an open file (editor, or Markdown rendered); `Esc` with nothing pending leaves it. */
export function FilePanel({ params }: IDockviewPanelProps<FilePanelParams>) {
  return <FilePane root={params.root} path={params.path} onEscape={escapeFromFilePane} />;
}

/** A file pane's header: icon, name, unsaved dot; closing asks first when there are unsaved changes. */
export function FileHeader({ panelId, Frame }: PaneHeaderProps<FilePanelParams>) {
  const { t } = useTranslation();
  const path = pathOfFilePanel(panelId);
  return (
    <Frame
      title={
        <button
          type="button"
          onClick={() => {
            useEditorStore.getState().activate(path);
          }}
          className="flex min-w-0 flex-1 text-left"
        >
          <FilePaneTitle path={path} />
        </button>
      }
      closeLabel={t("files.editor.close", { name: baseName(path) })}
    />
  );
}
