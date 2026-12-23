import { Ellipsis } from "lucide-react";
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from "@/shared/ui/atoms/context-menu";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/shared/ui/atoms/dropdown-menu";
import { PathText } from "@/shared/ui/atoms/path-text";
import { folderLabel } from "../../domain/documentList";
import type { SessionDocument } from "../../domain/types";
import { openDocument } from "../actions/documentActions";
import { DocumentMenuItems } from "./DocumentMenuItems";
import { DocumentThumbnail } from "./DocumentThumbnail";

interface DocumentRowProps {
  sessionId: string;
  root: string;
  document: SessionDocument;
  home: string | null;
  now: number;
  /** The session's pane shows it. */
  isShown: boolean;
  /** The list's one row `Tab` stops at. */
  isTabStop: boolean;
  onFocus: (path: string) => void;
}

/** One document: its picture, name, folder and when; a click opens it, its menu has the rest. One that is gone says so. */
export const DocumentRow = memo(function DocumentRow({ sessionId, root, document, home, now, isShown, isTabStop, onFocus }: DocumentRowProps) {
  const { t, i18n } = useTranslation();
  const { path, name, folder, kind, lastAt, missing } = document;
  const tabIndex = isTabStop ? 0 : -1;
  return (
    <li
      onFocus={() => {
        onFocus(path);
      }}
    >
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <div
            className={cn(
              "group/document flex min-w-0 items-center gap-1 rounded-sm pr-1 hover:bg-accent",
              isShown && "bg-accent text-accent-foreground",
            )}
          >
            {/* `focus`, not `focus-visible`: WebKit does not count the arrows' moves as the keyboard's. */}
            <button
              type="button"
              data-document={path}
              tabIndex={tabIndex}
              aria-current={isShown ? "true" : undefined}
              aria-disabled={missing || undefined}
              onClick={() => {
                void openDocument({ id: sessionId, root }, document);
              }}
              className="flex min-w-0 flex-1 items-center gap-2 rounded-sm p-1 text-left outline-none focus:ring-1 focus:ring-ring aria-disabled:cursor-default"
            >
              <DocumentThumbnail sessionId={sessionId} document={document} />
              <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                {/* Short of room, when it was goes under the name. */}
                <span className="flex min-w-0 flex-wrap items-baseline gap-x-2">
                  <span
                    className={cn("min-w-0 flex-1 basis-[12ch] truncate text-xs font-medium", missing ? "text-muted-foreground line-through" : "text-foreground")}
                    title={path}
                  >
                    {name}
                  </span>
                  <span className="sr-only">{t(`documents.kinds.${kind}`)}</span>
                  {lastAt !== null && (
                    <span className="shrink-0 text-[11px] text-muted-foreground" title={formatDateTime(lastAt, i18n.language)}>
                      {formatRelativeTime(lastAt, now, i18n.language)}
                    </span>
                  )}
                </span>
                <span className="flex min-w-0 flex-wrap gap-x-1.5 text-[11px] text-muted-foreground">
                  {missing && <span className="shrink-0 text-warning">{t("documents.row.missing")}</span>}
                  <PathText path={folderLabel(folder, root, home)} title={path} className="flex-1 basis-[12ch]" />
                </span>
              </span>
            </button>
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  tabIndex={tabIndex}
                  aria-label={t("documents.row.actions", { name })}
                  className="shrink-0 opacity-0 group-focus-within/document:opacity-100 group-hover/document:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100"
                >
                  <Ellipsis aria-hidden />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DocumentMenuItems sessionId={sessionId} document={document} Item={DropdownMenuItem} />
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent>
          <DocumentMenuItems sessionId={sessionId} document={document} Item={ContextMenuItem} />
        </ContextMenuContent>
      </ContextMenu>
    </li>
  );
});
