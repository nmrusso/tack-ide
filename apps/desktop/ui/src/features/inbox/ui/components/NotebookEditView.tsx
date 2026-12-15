import type { TFunction } from "i18next";
import { Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { RequestDetail } from "@/features/inbox/domain/types";
import { toVisible } from "@/shared/lib/invisibleCharacters";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { Notice } from "@/shared/ui/molecules/notice";
import { FilePath } from "./FilePath";
import { SourcePreview } from "./SourcePreview";

type NotebookEdit = Extract<RequestDetail, { kind: "notebookEdit" }>;

/** What the edit does, to which cell. */
function editText(t: TFunction, { editMode, cellId }: NotebookEdit): string {
  if (editMode === null) return t("inbox.notebook.unknownMode");
  if (cellId === null) return t(`inbox.notebook.${editMode}Unnamed`);
  return t(`inbox.notebook.${editMode}`, { cell: cellId });
}

/** A `NotebookEdit` request: what it does to which cell, and the cell's new content. A deletion stands out. */
export function NotebookEditView({ detail }: { detail: NotebookEdit }) {
  const { t } = useTranslation();
  const { editMode, cellType, newSource, filePath } = detail;
  const text = <VisibleText>{editText(t, detail)}</VisibleText>;
  return (
    <div className="flex flex-col gap-1">
      <FilePath path={filePath} />
      {editMode === "delete" ? (
        <Notice role="note" icon={Trash2} className="border-destructive/50 bg-destructive/10 font-medium break-all text-destructive [&_svg]:text-destructive">
          {text}
        </Notice>
      ) : (
        <p className="text-xs break-words">{text}</p>
      )}
      {cellType !== null && (
        <p className="text-xs text-muted-foreground">
          <VisibleText>{t("inbox.notebook.cellType", { type: cellType })}</VisibleText>
        </p>
      )}
      {newSource !== "" ? (
        <SourcePreview label={t("inbox.notebook.newSource", { file: toVisible(filePath) })} content={newSource} />
      ) : (
        editMode !== "delete" && <p className="text-xs text-muted-foreground">{t("inbox.notebook.emptySource")}</p>
      )}
    </div>
  );
}
