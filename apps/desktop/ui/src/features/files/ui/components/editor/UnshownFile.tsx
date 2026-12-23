import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { FileContentView } from "@/bindings";
import { formatBytes } from "@/shared/lib/format";

/** Why a file's content is not shown: it is not text, or it is too large; `action` is what can be done instead. */
export function UnshownFile({ content, action }: {
  content: Extract<FileContentView, { kind: "binary" | "tooLarge" }>;
  action?: ReactNode;
}) {
  const { t, i18n } = useTranslation();
  const size = (bytes: number) => formatBytes(bytes, i18n.language);
  return (
    <div className="flex flex-col items-start gap-3 p-4 text-sm text-muted-foreground">
      <p>
        {content.kind === "binary"
          ? t("files.editor.binary", { size: size(content.size) })
          : t("files.editor.tooLarge", { size: size(content.size), limit: size(content.limit) })}
      </p>
      {action}
    </div>
  );
}
