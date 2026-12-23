import { Bot, FolderGit2, FolderOpen, GitBranch, TerminalSquare, Zap } from "lucide-react";
import { Fragment } from "react";
import { useTranslation } from "react-i18next";
import { AgentStatusMark, agentLabel, showSession, showSubagent } from "@/features/agents";
import { CatalogKindIcon, sourceLabel, typeItemIntoSession } from "@/features/catalog";
import { FileIcon, openFile } from "@/features/files";
import { worktreeName } from "@/features/projects";
import { focusActiveSession, sessionLabel, showProject } from "@/features/sessions";
import { baseName } from "@/shared/lib/paths";
import { KeyHint, runShortcut, shortcutLabel, type ShortcutId } from "@/shared/shortcuts";
import { CommandGroup, CommandItem } from "@/shared/ui/atoms/command-item";
import { showWorktree } from "../../actions/workContextActions";
import type { PaletteSections } from "../../hooks/usePaletteSections";

/**
 * Runs what an entry does once the palette has closed. What was chosen takes the keyboard, unless it
 * `leavesFocus`: then the keyboard goes back to where it was.
 */
export type ChoosePaletteEntry = (run: () => void, options?: { leavesFocus?: boolean }) => void;

/** The actions that show nothing to type in: after them the user goes on where they were. */
const LEAVES_FOCUS: ReadonlySet<ShortcutId> = new Set<ShortcutId>(["view.zoomIn", "view.zoomOut", "view.zoomReset"]);

interface SectionProps<K extends keyof PaletteSections> {
  readonly items: PaletteSections[K];
  readonly choose: ChoosePaletteEntry;
}

/**
 * Sessions (waiting ones first, marked), each with its subagents under it: a session's terminal takes
 * the keyboard; a subagent is selected, as from the sidebar.
 */
export function PaletteSessions({ items, choose }: SectionProps<"sessions">) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.sessions")}>
      {items.map(({ session, projectName, waiting, runs }) => {
        const label = sessionLabel(t, session);
        return (
          <Fragment key={session.id}>
            <CommandItem
              value={`session:${session.id}`}
              keywords={[label, projectName]}
              icon={<TerminalSquare className="size-4" />}
              onRun={() => {
                choose(() => {
                  showSession(session.id);
                });
              }}
              end={
                waiting ? (
                  <span className="rounded bg-warning/15 px-1.5 text-[0.65rem] font-medium text-warning">
                    {t("shortcuts.palette.waiting")}
                  </span>
                ) : undefined
              }
            >
              <span className="truncate">{label}</span>
              <span className="truncate text-xs text-muted-foreground">{projectName}</span>
            </CommandItem>
            {runs.map((run) => {
              const name = agentLabel(t, run);
              return (
                <CommandItem
                  key={run.id}
                  value={`subagent:${session.id}:${run.id}`}
                  keywords={[name, run.agentType ?? "", label]}
                  icon={<Bot className="size-4" />}
                  onRun={() => {
                    choose(() => {
                      showSubagent(session.id, run.id);
                    });
                  }}
                >
                  <AgentStatusMark state={run.status.state} className="ml-3" />
                  <span className="truncate">{name}</span>
                  <span className="truncate text-xs text-muted-foreground">{label}</span>
                </CommandItem>
              );
            })}
          </Fragment>
        );
      })}
    </CommandGroup>
  );
}

/** The global actions with their keys. */
export function PaletteActions({ items, choose }: SectionProps<"actions">) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.actions")}>
      {items.map((shortcut) => {
        const label = shortcutLabel(t, shortcut);
        return (
          <CommandItem
            key={shortcut.id}
            value={`action:${shortcut.id}`}
            keywords={[label]}
            icon={<Zap className="size-4" />}
            end={<KeyHint shortcut={shortcut.id} />}
            onRun={() => {
              choose(
                () => {
                  runShortcut(shortcut.id);
                },
                { leavesFocus: LEAVES_FOCUS.has(shortcut.id) },
              );
            }}
          >
            <span className="truncate">{label}</span>
          </CommandItem>
        );
      })}
    </CommandGroup>
  );
}

/** Skills and commands: `Enter` types one into the active session. */
export function PaletteCatalog({
  items,
  sessionId,
  choose,
}: SectionProps<"catalog"> & { readonly sessionId: string | null }) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.catalog")}>
      {items.map((item) => (
        <CommandItem
          key={item.path}
          value={`catalog:${item.path}`}
          keywords={[item.invocation ?? "", item.qualifiedName, item.description]}
          icon={<CatalogKindIcon kind={item.kind} />}
          end={<span className="shrink-0 text-xs text-muted-foreground">{sourceLabel(t, item.source)}</span>}
          onRun={() => {
            choose(() => {
              // Typed: the session's terminal takes the keyboard; refused (a toast says why): back to it.
              void typeItemIntoSession(item, sessionId).then((typed) => {
                if (!typed) focusActiveSession();
              });
            });
          }}
        >
          <span className="truncate font-mono">{(item.invocation ?? item.qualifiedName).trim()}</span>
          <span className="truncate text-xs text-muted-foreground">{item.description}</span>
        </CommandItem>
      ))}
    </CommandGroup>
  );
}

/** The open projects: the first session of one takes the keyboard. */
export function PaletteProjects({ items, choose }: SectionProps<"projects">) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.projects")}>
      {items.map((project) => (
        <CommandItem
          key={project.id}
          value={`project:${project.id}`}
          keywords={[project.name, project.root]}
          icon={<FolderOpen className="size-4" />}
          onRun={() => {
            choose(() => {
              showProject(project.id);
            });
          }}
        >
          <span className="truncate">{project.name}</span>
          <span className="truncate font-mono text-xs text-muted-foreground">{project.root}</span>
        </CommandItem>
      ))}
    </CommandGroup>
  );
}

/** The worktrees of the projects that have more than one: Files, Changes and Artifacts look there. */
export function PaletteWorktrees({ items, choose }: SectionProps<"worktrees">) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.worktrees")}>
      {items.map(({ project, worktree }) => {
        const name = worktreeName(worktree);
        const Icon = worktree.isMain ? FolderGit2 : GitBranch;
        return (
          <CommandItem
            key={worktree.path}
            value={`worktree:${worktree.path}`}
            keywords={[name, project.name, worktree.path]}
            icon={<Icon className="size-4" />}
            onRun={() => {
              choose(() => {
                showWorktree(project.id, worktree.path);
              });
            }}
          >
            <span className="truncate font-mono">{name}</span>
            <span className="truncate text-xs text-muted-foreground">{project.name}</span>
          </CommandItem>
        );
      })}
    </CommandGroup>
  );
}

/** The open files, the one shown last first: it opens focused. */
export function PaletteRecentFiles({ items, choose }: SectionProps<"recentFiles">) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <CommandGroup heading={t("shortcuts.palette.groups.files")}>
      {items.map((file) => (
        <CommandItem
          key={file.path}
          value={`file:${file.path}`}
          keywords={[file.name, file.path]}
          icon={<FileIcon name={file.name} kind="file" />}
          onRun={() => {
            choose(() => {
              void openFile(file.root, file.path, { focus: true });
            });
          }}
        >
          <span className="truncate">{file.name}</span>
          <span className="truncate font-mono text-xs text-muted-foreground">{baseName(file.root)}</span>
        </CommandItem>
      ))}
    </CommandGroup>
  );
}
