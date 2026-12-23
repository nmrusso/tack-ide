import { useTranslation } from "react-i18next";
import { ImageView } from "@/shared/ui/molecules/image-view";
import type { OpenFile } from "../../../domain/openFile";
import { useImageLabels } from "../../hooks/useImageLabels";
import { FilesErrorAlert } from "../FilesErrorAlert";
import { UnshownFileAction } from "./editorSlots";
import { UnshownFile } from "./UnshownFile";

/** What shows instead of the editor for a file that is not text, or not loaded yet. */
export function FileNotice({ file }: { file: OpenFile }) {
  const { t } = useTranslation();
  const imageLabels = useImageLabels();
  const { content } = file;
  switch (content.kind) {
    case "image":
      return <ImageView src={content.data} alt={file.name} labels={imageLabels} action={<UnshownFileAction path={file.path} />} />;
    case "error":
      return <FilesErrorAlert error={content.error} className="m-3" />;
    case "loading":
      return <p className="p-4 text-sm text-muted-foreground">{t("files.editor.loading")}</p>;
    case "binary":
    case "tooLarge":
      return <UnshownFile content={content} action={<UnshownFileAction path={file.path} />} />;
    case "text":
      return null;
  }
}
