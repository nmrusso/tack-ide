import { isDirty } from "../../domain/openFile";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { baseName } from "@/shared/lib/paths";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import { useTranslation } from "react-i18next";
import { FileIcon } from "./icons/FileIcon";

/** A file pane's header label: its icon, its name (full path as tooltip) and a dot while unsaved. */
export function FilePaneTitle({ path }: { path: string }) {
  const { t } = useTranslation();
  const dirty = useEditorStore((s) => {
    const file = s.files.find((f) => f.path === path);
    return file ? isDirty(file) : false;
  });
  return (
    <span className="flex min-w-0 flex-1 items-center gap-1.5" title={path}>
      <FileIcon name={baseName(path)} kind="file" />
      <span className="min-w-0 truncate">{baseName(path)}</span>
      {dirty && (
        <StatusDot size="md" tone="foreground" label={t("files.editor.unsaved")} />
      )}
    </span>
  );
}
