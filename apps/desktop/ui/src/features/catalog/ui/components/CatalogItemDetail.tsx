import { ArrowLeft, FileCode, TextCursorInput } from "lucide-react";
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { FrontmatterEntryView } from "@/bindings";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { catalogOf, useCatalogStore } from "@/features/catalog/ui/stores/catalogStore";
import { MarkdownContent, openFile } from "@/features/files";
import { isInside, parentOf } from "@/shared/lib/paths";
import { Button } from "@/shared/ui/atoms/button";
import { CatalogKindIcon } from "./CatalogKindIcon";
import { blockerText, shadowedText, sourceLabel } from "./describeCatalog";
import { typeItemIntoSession } from "../actions/inSession";
import { useItemBlocker } from "../hooks/useItemBlocker";

interface CatalogItemDetailProps {
  /** The working tree listed (a project item's file opens in the editor under it). */
  root: string | null;
  /** The work context's session, which "Use in session" types into. */
  sessionId: string | null;
}

/**
 * The open item: what it is and where it comes from, "Use in session", its frontmatter as a small table
 * and its body rendered as Markdown. Only the project's own files open in the editor; the user's,
 * plugins' and Codex's are outside the project and shown read-only.
 */
export function CatalogItemDetail({ root, sessionId }: CatalogItemDetailProps) {
  const { t } = useTranslation();
  const openItem = useCatalogStore((s) => s.openItem);
  const item = useCatalogStore((s) => catalogOf(s, root).items.find((i) => i.path === s.openItem?.path));
  const hideItem = useCatalogStore((s) => s.hideItem);
  if (openItem === null) return null;
  const frontmatter = openItem.document?.frontmatter ?? item?.frontmatter ?? [];

  return (
    <article aria-label={item?.qualifiedName ?? openItem.path} className="flex min-h-0 flex-col gap-2">
      <Button variant="ghost" size="xs" className="self-start" onClick={hideItem}>
        <ArrowLeft aria-hidden />
        {t("catalog.detail.back")}
      </Button>
      {item && <ItemHeader item={item} root={root} sessionId={sessionId} />}
      {openItem.error !== null && (
        <p role="alert" className="text-xs text-destructive">
          {t(`catalog.errors.${openItem.error.kind}`)}
        </p>
      )}
      {openItem.status === "loading" && openItem.document === null && (
        <p className="text-xs text-muted-foreground">{t("catalog.detail.loading")}</p>
      )}
      {frontmatter.length > 0 && <FrontmatterTable entries={frontmatter} />}
      {openItem.document !== null && (
        <ItemBody path={openItem.path} body={openItem.document.body} root={item?.source.kind === "project" ? root : null} />
      )}
    </article>
  );
}

function ItemHeader({ item, root, sessionId }: { item: CatalogItem; root: string | null; sessionId: string | null }) {
  const { t } = useTranslation();
  const showItem = useCatalogStore((s) => s.showItem);
  const blocker = useItemBlocker(item, sessionId);
  const shadowed = item.shadowedBy ?? null;
  const editable = item.source.kind === "project" && root !== null && isInside(root, item.path);

  return (
    <header className="flex flex-col gap-1.5">
      <div className="flex items-center gap-1.5">
        <CatalogKindIcon kind={item.kind} />
        <h3 className="min-w-0 truncate font-mono text-sm font-semibold text-foreground">{item.qualifiedName}</h3>
      </div>
      <p className="text-xs text-muted-foreground">
        {t("catalog.detail.kindFrom", { kind: t(`catalog.kind.${item.kind}`), source: sourceLabel(t, item.source) })}
      </p>
      {item.description && <p className="text-xs text-foreground">{item.description}</p>}
      {shadowed && (
        <p className="flex flex-wrap items-center gap-x-2 text-xs text-warning">
          {shadowedText(t, shadowed)}
          <Button variant="link" size="xs" className="h-auto px-0" onClick={() => void showItem(shadowed.path)}>
            {t("catalog.detail.showWinner")}
          </Button>
        </p>
      )}
      <div className="flex flex-wrap items-center gap-1.5">
        {blocker?.reason !== "instructions" && blocker?.reason !== "notInvocable" && (
          <Button size="xs" disabled={blocker !== null} onClick={() => void typeItemIntoSession(item, sessionId)}>
            <TextCursorInput aria-hidden />
            {t("catalog.use.button")}
          </Button>
        )}
        {editable && (
          <Button
            variant="outline"
            size="xs"
            onClick={() => {
              void openFile(root, item.path, { focus: true });
            }}
          >
            <FileCode aria-hidden />
            {t("catalog.detail.openInEditor")}
          </Button>
        )}
      </div>
      {blocker !== null && <p className="text-xs text-muted-foreground">{blockerText(t, blocker)}</p>}
      {!editable && <p className="text-xs text-muted-foreground">{t("catalog.detail.readOnly")}</p>}
    </header>
  );
}

function FrontmatterTable({ entries }: { entries: readonly FrontmatterEntryView[] }) {
  const { t } = useTranslation();
  return (
    <table aria-label={t("catalog.detail.frontmatter")} className="w-full table-fixed border-collapse text-xs">
      <thead className="sr-only">
        <tr>
          <th scope="col">{t("catalog.detail.key")}</th>
          <th scope="col">{t("catalog.detail.value")}</th>
        </tr>
      </thead>
      <tbody>
        {entries.map((entry, index) => (
          <tr key={`${entry.key}:${index}`} className="border-b border-border last:border-b-0">
            <th scope="row" className="w-1/3 py-0.5 pr-2 text-left align-top font-mono font-normal text-muted-foreground">
              {entry.key}
            </th>
            <td className="py-0.5 align-top break-words whitespace-pre-wrap text-foreground">{entry.value}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/**
 * The body rendered with the Files viewer's renderer. A project item's relative links open the file in
 * a pane; any other item's files are outside the project and stay read-only (links to files do nothing).
 */
function ItemBody({ path, body, root }: { path: string; body: string; root: string | null }) {
  const onOpenFile = useCallback(
    (file: string) => {
      if (root !== null) void openFile(root, file, { focus: true });
    },
    [root],
  );
  return (
    <div className="rounded border border-border bg-background p-2 text-xs">
      <MarkdownContent source={body} documentPath={path} root={root ?? parentOf(path)} onOpenFile={onOpenFile} />
    </div>
  );
}
