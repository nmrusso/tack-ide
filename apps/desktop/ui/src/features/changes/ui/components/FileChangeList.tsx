import { ChevronDown, ChevronRight, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { FileChangeView_Serialize } from "@/bindings";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import type { DiffSource } from "@/features/changes/domain/diffSources";
import { cn } from "@/shared/lib/utils";
import { PathText } from "@/shared/ui/atoms/path-text";
import { SectionHeading, type SectionTone } from "@/shared/ui/atoms/section-heading";
import { GROUP_BY_FOLDER_ABOVE, groupByFolder, splitPath } from "../../domain/filePaths";
import { StatusLetter } from "./StatusLetter";

interface FileChangeListProps {
  title: string;
  /** The color its heading is tinted with: uncommitted work amber, commits blue. */
  tone: SectionTone;
  files: readonly FileChangeView_Serialize[];
  /** How to diff a file of this list. */
  sourceOf: (file: FileChangeView_Serialize) => DiffSource;
  /** Paths changed in more than one worktree: flagged. */
  atRisk?: ReadonlySet<string>;
}

function isAtRisk(file: FileChangeView_Serialize, atRisk: ReadonlySet<string> | undefined): boolean {
  if (!atRisk) return false;
  return atRisk.has(file.path) || (file.previousPath !== null && atRisk.has(file.previousPath));
}

function FileChangeRow({
  file,
  source,
  flagged,
  showFolder,
}: {
  file: FileChangeView_Serialize;
  source: DiffSource;
  flagged: boolean;
  /** Off inside a folder group (its header names the folder). */
  showFolder: boolean;
}) {
  const { t } = useTranslation();
  const { folder, name } = splitPath(file.path);
  const selected = useChangesStore((s) => s.diff?.source.key === source.key);
  const { additions, deletions } = file;

  return (
    <li>
      <button
        type="button"
        aria-label={t("changes.file.open", { path: file.path })}
        aria-current={selected ? "true" : undefined}
        title={file.path}
        onClick={() => void useChangesStore.getState().openDiff(source)}
        className={cn(
          "flex w-full min-w-0 items-center gap-2 rounded px-1.5 py-0.5 text-left text-xs hover:bg-accent",
          selected && "bg-accent text-accent-foreground",
        )}
      >
        <StatusLetter status={file.status} />
        <span className="flex min-w-0 flex-1 flex-col">
          {/* The name never truncates; the folder after it (dimmed) truncates, on its own line when short of room. */}
          <span className="flex min-w-0 flex-wrap items-baseline gap-x-1.5">
            <span className="max-w-full shrink-0 font-mono break-all">{name}</span>
            {showFolder && folder !== "" && (
              // Cut in the middle: its first and last folders stay readable.
              <PathText path={folder} className="max-w-full min-w-24 flex-1 font-mono text-[11px] text-muted-foreground dark:text-muted-foreground/70" />
            )}
          </span>
          {file.previousPath !== null && (
            <span className="truncate font-mono text-muted-foreground">
              {t("changes.file.renamedFrom", { path: file.previousPath })}
            </span>
          )}
        </span>
        {flagged && (
          <TriangleAlert
            role="img"
            aria-label={t("changes.file.atRisk")}
            className="size-3.5 shrink-0 text-warning"
          />
        )}
        <span className="shrink-0 font-mono text-muted-foreground">
          {additions === null || deletions === null
            ? t("changes.file.uncounted")
            : t("changes.file.counts", { additions, deletions })}
        </span>
      </button>
    </li>
  );
}

interface RowsProps {
  files: readonly FileChangeView_Serialize[];
  sourceOf: (file: FileChangeView_Serialize) => DiffSource;
  atRisk: ReadonlySet<string> | undefined;
  showFolder: boolean;
}

function FileRows({ files, sourceOf, atRisk, showFolder }: RowsProps) {
  return files.map((file) => {
    const source = sourceOf(file);
    return (
      <FileChangeRow
        key={source.key}
        file={file}
        source={source}
        flagged={isAtRisk(file, atRisk)}
        showFolder={showFolder}
      />
    );
  });
}

/** A folder of a long list: its header (folder, count) collapses its files. */
function FolderGroup({ folder, ...rows }: { folder: string } & Omit<RowsProps, "showFolder">) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(true);
  const shown = folder === "" ? t("changes.groups.rootFolder") : folder;
  return (
    <li className="flex flex-col">
      <button
        type="button"
        aria-expanded={open}
        aria-label={t("changes.groups.folder", { folder: shown, count: rows.files.length })}
        title={shown}
        onClick={() => {
          setOpen((value) => !value);
        }}
        className="flex w-full min-w-0 items-center gap-1 rounded px-0.5 py-0.5 text-left text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
      >
        {open ? <ChevronDown aria-hidden className="size-3 shrink-0" /> : <ChevronRight aria-hidden className="size-3 shrink-0" />}
        <span className="min-w-0 flex-1 truncate font-mono">{shown}</span>
        <span className="shrink-0 font-mono">{rows.files.length}</span>
      </button>
      {open && (
        <ul aria-label={shown} data-zebra="" className="flex flex-col pl-3">
          <FileRows {...rows} showFolder={false} />
        </ul>
      )}
    </li>
  );
}

/**
 * One group of changed files (status letter, name then its folder dimmed, `+n −m`; the full path as
 * tooltip); selecting one opens its diff. A long list is grouped by folder, each collapsible.
 */
export function FileChangeList({ title, tone, files, sourceOf, atRisk }: FileChangeListProps) {
  const { t } = useTranslation();
  const grouped = files.length > GROUP_BY_FOLDER_ABOVE;
  return (
    <section className="flex flex-col gap-1">
      <SectionHeading tone={tone} count={files.length}>
        {title}
      </SectionHeading>
      <ul aria-label={title} data-zebra="" className="flex flex-col">
        {files.length === 0 ? (
          <li className="px-1.5 text-xs text-muted-foreground">{t("changes.groups.empty")}</li>
        ) : grouped ? (
          groupByFolder(files, (file) => file.path).map((group) => (
            <FolderGroup key={group.folder} folder={group.folder} files={group.items} sourceOf={sourceOf} atRisk={atRisk} />
          ))
        ) : (
          <FileRows files={files} sourceOf={sourceOf} atRisk={atRisk} showFolder />
        )}
      </ul>
    </section>
  );
}
