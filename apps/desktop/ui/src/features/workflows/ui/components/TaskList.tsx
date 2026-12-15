import { Ban, CheckCircle2, Circle, CircleDot, type LucideIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { TaskState, TaskView } from "@/bindings";
import { InlineMarkdown } from "@/features/files";
import { cn } from "@/shared/lib/utils";
import { LIST_PART } from "../../domain/longLists";
import { useShownPart } from "../hooks/useShownPart";
import { CutNote } from "./CutNote";
import { ShowMoreButton } from "./ShowMoreButton";

const STATE_ICONS: Record<TaskState, { icon: LucideIcon; className: string }> = {
  pending: { icon: Circle, className: "text-muted-foreground" },
  inProgress: { icon: CircleDot, className: "text-primary" },
  done: { icon: CheckCircle2, className: "text-success" },
  blocked: { icon: Ban, className: "text-destructive" },
};

interface TaskListProps {
  /** What the list is (the artifact's label, plus the file for a glob artifact). */
  label: string;
  tasks: readonly TaskView[];
  /** How many more tasks the file has, that the answer had no room for. */
  missing?: number;
}

/**
 * The tasks of a task list, each with its state (`[ ]`, `[>]`, `[x]`, `[!]`), nesting and label (inline Markdown).
 * Only the first part of a long one is drawn until the user asks for more.
 */
export function TaskList({ label, tasks, missing = 0 }: TaskListProps) {
  const { t } = useTranslation();
  const { limit, showMore } = useShownPart(LIST_PART);
  const cutNote = missing > 0 && <CutNote>{t("workflows.tasks.missingTasks", { label, count: missing })}</CutNote>;
  if (tasks.length === 0) {
    if (cutNote) return cutNote;
    return <p className="text-xs text-muted-foreground">{t("workflows.tasks.empty")}</p>;
  }

  return (
    <>
      {cutNote}
      <ul aria-label={t("workflows.tasks.listLabel", { label })} data-zebra="" className="flex flex-col text-xs">
        {tasks.slice(0, limit).map((task) => {
          const { icon: Icon, className } = STATE_ICONS[task.state];
          return (
            <li
              key={`${task.line}:${task.text}`}
              data-state={task.state}
              data-depth={task.depth}
              className={cn(
                "flex items-start gap-1.5 py-0.5 pr-1",
                task.state === "done" && "text-muted-foreground line-through",
                task.state === "inProgress" && "font-medium text-foreground",
              )}
              style={{ paddingInlineStart: `${0.25 + task.depth * 0.875}rem` }}
            >
              <Icon aria-hidden className={cn("mt-px size-3.5 shrink-0", className)} />
              <span className="sr-only">{t(`workflows.tasks.state.${task.state}`)}</span>
              <span className="min-w-0 break-words">
                <InlineMarkdown text={task.text} />
              </span>
            </li>
          );
        })}
      </ul>
      <ShowMoreButton what="tasks" hidden={Math.max(0, tasks.length - limit)} onShowMore={showMore} />
    </>
  );
}
