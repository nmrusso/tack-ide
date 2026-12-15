import { useTranslation } from "react-i18next";
import { ProviderIcon } from "@/features/providers";
import {
  useSessionDragStore,
  useSessionLabel,
  useSessionsStore,
  type SessionDropTarget,
  type SessionView,
} from "@/features/sessions";

type PaneTarget = Extract<SessionDropTarget, { kind: "pane" }>;

/** The part of the pane the drop would take: all of it (replace) or the half on that edge (split). */
function zoneBox({ rect, zone }: PaneTarget) {
  const half = { width: rect.width / 2, height: rect.height / 2 };
  switch (zone) {
    case "left":
      return { left: rect.left, top: rect.top, width: half.width, height: rect.height };
    case "right":
      return { left: rect.left + half.width, top: rect.top, width: half.width, height: rect.height };
    case "top":
      return { left: rect.left, top: rect.top, width: rect.width, height: half.height };
    case "bottom":
      return { left: rect.left, top: rect.top + half.height, width: rect.width, height: half.height };
    case "center":
      return rect;
  }
}

function DragChip({ session, x, y }: { session: SessionView; x: number; y: number }) {
  const label = useSessionLabel(session);
  return (
    <div
      aria-hidden
      className="pointer-events-none fixed z-50 flex items-center gap-1.5 rounded-md border border-border bg-card px-2 py-1 text-xs text-card-foreground shadow-lg"
      style={{ left: x + 12, top: y + 12 }}
    >
      <ProviderIcon provider={session.provider} />
      {label}
    </div>
  );
}

/** While a session is dragged from the sidebar: the highlighted drop zone, and a chip at the pointer. */
export function SessionDropOverlay() {
  const { t } = useTranslation();
  const drag = useSessionDragStore((s) => s.drag);
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === drag?.sessionId));
  if (!drag || !session) return null;
  const target = drag.target?.kind === "pane" ? drag.target : null;

  return (
    <>
      {target && (
        <div
          data-drop-zone={target.zone}
          className="pointer-events-none fixed z-40 flex items-center justify-center rounded-sm border-2 border-primary bg-primary/20 text-xs font-medium text-foreground transition-all duration-75"
          style={zoneBox(target)}
        >
          {t(`workbench.panes.drop.${target.zone}`)}
        </div>
      )}
      <DragChip session={session} x={drag.x} y={drag.y} />
    </>
  );
}
