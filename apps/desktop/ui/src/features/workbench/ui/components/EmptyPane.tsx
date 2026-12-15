import type { IDockviewPanelProps } from "dockview-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useSessionsStore } from "@/features/sessions";

/**
 * A pane that shows no session: a hint to fill it. When it is the focused pane it takes the keyboard
 * (no terminal has it then).
 */
export function EmptyPane({ api }: IDockviewPanelProps) {
  const { t } = useTranslation();
  const ref = useRef<HTMLDivElement>(null);
  const label = t("workbench.panes.empty");
  // The focus requests made while no session is active (`null` while one is): activating a session
  // re-renders no empty pane.
  const focusRequest = useSessionsStore((s) => (s.activeId === null ? s.focusRequest : null));

  useEffect(() => {
    api.setTitle(label);
  }, [api, label]);

  useEffect(() => {
    if (focusRequest !== null && api.group.api.isActive) ref.current?.focus();
  }, [focusRequest, api]);

  return (
    <div
      ref={ref}
      tabIndex={-1}
      data-empty-pane=""
      className="flex h-full w-full items-center justify-center bg-background p-4 text-center text-sm text-muted-foreground outline-none"
    >
      <p>{t("workbench.panes.emptyHint")}</p>
    </div>
  );
}
