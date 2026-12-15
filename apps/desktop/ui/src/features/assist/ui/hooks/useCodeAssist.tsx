import { useEffect, useMemo, useSyncExternalStore } from "react";
import { PartBoundary } from "@/features/layout";
import { createPortal } from "react-dom";
import { useAssistStore } from "@/features/assist/ui/stores/assistStore";
import { openFile, type EditedFile, type EditorContribution } from "@/features/files";
import { useAppSettingsStore } from "@/features/settings";
import { AssistPanel, type AssistPanelActions } from "../components/AssistPanel";
import { EditorAssist } from "./editorAssist";

/**
 * The code assistant of one editor (TECHNICAL.md §3.5 Assistant), as it plugs into the editor (the
 * workbench puts it in the editor's slots): its `extensions` (its widget, the marked lines and its
 * keys: `Ctrl+K` opens it, then `Esc` / `Ctrl+Enter`), its `panel` rendered into the widget. `root`
 * is the file's worktree root (where the agent runs), `view` the file's editor once it shows. Results
 * go through the editor's buffer — undoable, unsaved until saved — never to disk.
 */
export function useCodeAssist({ root, path, view }: Pick<EditedFile, "root" | "path" | "view">): EditorContribution {
  const assist = useMemo(() => new EditorAssist(root, path), [root, path]);
  const extensions = useMemo(() => [assist.extension], [assist]);
  const element = useSyncExternalStore(assist.host.subscribe, assist.host.current);
  const session = useAssistStore((s) => s.sessions[path] ?? null);
  const configuredProvider = useAppSettingsStore((s) => s.settings?.assistant.provider ?? "claude");

  // The editor follows the request live (a store subscription, never a render behind).
  useEffect(() => {
    if (!view) return;
    assist.sync(view);
    return useAssistStore.subscribe(() => {
      assist.sync(view);
    });
  }, [assist, view]);

  // Another file (or root), or the editor unmounting, ends the request.
  useEffect(
    () => () => {
      useAssistStore.getState().close(assist.path);
    },
    [assist],
  );

  const targetIsSelection = session?.target.kind === "selection";
  const actions = useMemo<AssistPanelActions | null>(() => {
    if (!view) return null;
    return {
      accept: () => {
        assist.accept(view);
      },
      dismiss: () => {
        assist.dismiss(view);
      },
      insert: (code) => {
        assist.insert(view, code);
      },
      replace: targetIsSelection
        ? (code) => {
            assist.replace(view, code);
          }
        : null,
      openFile: (file) => {
        void openFile(assist.root, file, { focus: true });
      },
    };
  }, [assist, view, targetIsSelection]);

  const panel =
    session && element && actions
      ? createPortal(
          // In the editor, which keeps its text and its place when an answer cannot be drawn.
          <PartBoundary part="panel" resetKeys={[session]}>
            <AssistPanel session={session} configuredProvider={configuredProvider} actions={actions} />
          </PartBoundary>,
          element,
          `assist-${session.key}`,
        )
      : null;
  return { extensions, panel };
}
