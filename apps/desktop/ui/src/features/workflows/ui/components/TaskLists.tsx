import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";
import { countThatFit, LIST_PART, TASK_LISTS_PART } from "../../domain/longLists";
import { missingTasks, taskListEntries, type TaskListEntry } from "../../domain/taskLists";
import { useShownPart } from "../hooks/useShownPart";
import { CutNote } from "./CutNote";
import { ShowMoreButton } from "./ShowMoreButton";
import { TaskList } from "./TaskList";

/** The rows an entry draws at first: its tasks (the first part of them), and its own line. */
function rowsOf({ list }: TaskListEntry): number {
  return 1 + Math.min(list?.tasks.length ?? 0, LIST_PART);
}

/**
 * Every task list of the place shown, in profile order. A file that could not be read says so in its
 * place, and what there was no room for is counted; only the first lists are drawn when together
 * they are long.
 */
export function TaskLists() {
  const { t } = useTranslation();
  const artifacts = useArtifactsStore((s) => s.artifacts);
  const isCut = useArtifactsStore((s) => s.isCut);
  const taskLists = useArtifactsStore((s) => s.taskLists);
  const taskListsCut = useArtifactsStore((s) => s.taskListsCut);
  const { limit, showMore } = useShownPart(TASK_LISTS_PART);
  const { entries, leftOut } = useMemo(
    () => taskListEntries({ artifacts, isCut, taskLists, taskListsCut }),
    [artifacts, isCut, taskLists, taskListsCut],
  );
  const shown = countThatFit(entries, rowsOf, limit);

  return (
    <>
      {leftOut > 0 && <CutNote>{t("workflows.tasks.leftOut", { count: leftOut })}</CutNote>}
      {entries.length === 0 && leftOut === 0 && (
        <PanelStatus state="empty">{t(isCut ? "workflows.cut.nothing" : "workflows.tasks.empty")}</PanelStatus>
      )}
      {entries.slice(0, shown).map(({ key, label, list }) =>
        list === null ? (
          <PanelStatus key={key} state="empty" className="break-words">
            {t("workflows.tasks.unreadable", { label })}
          </PanelStatus>
        ) : (
          <TaskList key={key} label={label} tasks={list.tasks} missing={missingTasks(list)} />
        ),
      )}
      <ShowMoreButton what="taskLists" hidden={entries.length - shown} onShowMore={showMore} />
    </>
  );
}
