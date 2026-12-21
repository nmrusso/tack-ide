import { useTranslation } from "react-i18next";
import { isInside, relativeTo } from "@/shared/lib/paths";
import { useRecent } from "../hooks/useSessionFiles";
import { openFile } from "../stores/editorStore";
import { RevealFile } from "./RevealFile";

export function SessionFiles({ id, root }: { id: string; root: string }) {
  const { t } = useTranslation();
  const recent = useRecent(s => s[id]);
  const paths = recent?.filter(p => isInside(root, p));
  if (!paths?.length) return null;
  return (
    <section className="flex min-w-0 flex-col gap-1">
      <h3 className="text-xs font-medium text-muted-foreground">{t("files.editor.recent")}</h3>
      <ul className="max-h-64 overflow-auto">
        {paths.map(path => (
          <li key={path} className="flex items-center gap-1 text-xs">
            <button className="min-w-0 flex-1 truncate text-left hover:underline" title={path}
              onClick={() => void openFile(root, path, { focus: true })}>{relativeTo(root, path)}</button>
            <RevealFile root={root} path={path} />
          </li>
        ))}
      </ul>
    </section>
  );
}
