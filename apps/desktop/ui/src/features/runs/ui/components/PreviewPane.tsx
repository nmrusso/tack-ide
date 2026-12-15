import type { IDockviewPanelProps } from "dockview-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { usePaneFocus } from "@/features/layout";
import type { PreviewPanelParams } from "../actions/runPanels";
import { usePaneContext, usePreviewTitle } from "../hooks/usePreviewTitle";
import { ContextPreview } from "./ContextPreview";

/**
 * The preview pane of a project's grid (TECHNICAL.md §3.5 Preview): it follows the context's run
 * — switching to a subagent shows its worktree's run, or offers to start one there. Its toolbar
 * navigates the page, sets its width, marks elements or regions (each an annotation) and sends the
 * annotations to the session; the annotations show in a resizable area below the page. At a device
 * width its pane cannot be made narrower than the page.
 */
export function PreviewPane({ api, params }: IDockviewPanelProps<PreviewPanelParams>) {
  const { t } = useTranslation();
  const context = usePaneContext(params.projectId);
  const title = usePreviewTitle(params.projectId);
  useEffect(() => {
    api.setTitle(title);
  }, [api, title]);
  // Focusing the pane puts the keyboard in its address bar.
  const addressRef = useRef<HTMLInputElement>(null);
  usePaneFocus(api, () => {
    addressRef.current?.focus();
  });

  return (
    <div data-preview-pane={params.projectId} className="h-full w-full bg-background">
      {context ? (
        <ContextPreview projectId={params.projectId} panelId={api.id} context={context} addressRef={addressRef} />
      ) : (
        <p className="flex h-full items-center justify-center p-4 text-center text-sm text-muted-foreground">
          {t("runs.preview.noSession")}
        </p>
      )}
    </div>
  );
}
