import { PanelLeftOpen, PanelRightOpen } from "lucide-react";
import { cn } from "@/shared/lib/utils";
import type { PanelSide } from "../../domain/panelLayout";
import { PANEL_ID } from "../../domain/panelToggle";
import { usePanelToggleLabel } from "../hooks/usePanelToggleLabel";

/** What a hidden side panel leaves: a thin full-height strip that shows it again when clicked. */
export function PanelRail({ side, onExpand }: { side: PanelSide; onExpand: () => void }) {
  const { name, title } = usePanelToggleLabel(side, true);
  const Icon = side === "left" ? PanelLeftOpen : PanelRightOpen;
  return (
    <button
      type="button"
      aria-label={name}
      title={title}
      aria-controls={PANEL_ID[side]}
      aria-expanded={false}
      onClick={onExpand}
      className={cn(
        "flex h-full w-full flex-col items-center border-border bg-sidebar pt-3 text-muted-foreground outline-none",
        "hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground",
        side === "left" ? "border-r" : "border-l",
      )}
    >
      <Icon aria-hidden className="size-4" />
    </button>
  );
}
