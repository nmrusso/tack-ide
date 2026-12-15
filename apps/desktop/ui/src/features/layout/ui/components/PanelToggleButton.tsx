import { PanelLeftClose, PanelLeftOpen, PanelRightClose, PanelRightOpen } from "lucide-react";
import { Button } from "@/shared/ui/atoms/button";
import type { PanelSide } from "../../domain/panelLayout";
import { usePanelLayoutStore } from "../stores/panelLayoutStore";
import { PANEL_ID } from "../../domain/panelToggle";
import { usePanelToggleLabel } from "../hooks/usePanelToggleLabel";

const ICONS = {
  left: { open: PanelLeftOpen, close: PanelLeftClose },
  right: { open: PanelRightOpen, close: PanelRightClose },
} as const;

/** Hides (or shows) a side panel; a panel puts it in its own header. */
export function PanelToggleButton({ side, className }: { side: PanelSide; className?: string }) {
  const collapsed = usePanelLayoutStore((s) => s[side].collapsed);
  const toggle = usePanelLayoutStore((s) => s.toggle);
  const { name, title } = usePanelToggleLabel(side, collapsed);
  const Icon = collapsed ? ICONS[side].open : ICONS[side].close;
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      aria-label={name}
      title={title}
      aria-controls={PANEL_ID[side]}
      aria-expanded={!collapsed}
      className={className}
      onClick={() => {
        toggle(side);
      }}
    >
      <Icon aria-hidden />
    </Button>
  );
}
