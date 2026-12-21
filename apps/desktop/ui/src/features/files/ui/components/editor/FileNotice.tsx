import { useTranslation } from "react-i18next";
import type { OpenFile } from "../../../domain/openFile";
import { FilesErrorAlert } from "../FilesErrorAlert";
import { formatBytes } from "@/shared/lib/format";

/** The notice shown instead of a file that is not text, or not loaded yet. */
export function FileNotice({ file }: { file: OpenFile }) {
  const { t, i18n } = useTranslation();
  const size = (bytes: number) => formatBytes(bytes, i18n.language);
  const { content } = file;
  if (content.kind === "image") return (
    <div className="grid min-h-0 flex-1 place-items-center overflow-auto p-3">
      <img className="max-h-full max-w-full object-contain" src={content.data} alt={file.name} />
    </div>
  );
  if (content.kind === "error") return <FilesErrorAlert error={content.error} className="m-3" />;
  const text =
    content.kind === "loading"
      ? t("files.editor.loading")
      : content.kind === "binary"
        ? t("files.editor.binary", { size: size(content.size) })
        : content.kind === "tooLarge"
          ? t("files.editor.tooLarge", { size: size(content.size), limit: size(content.limit) })
          : null;
  return text ? <p className="p-4 text-sm text-muted-foreground">{text}</p> : null;
}
