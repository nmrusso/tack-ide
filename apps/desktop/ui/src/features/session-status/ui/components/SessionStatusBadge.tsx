import { useTranslation } from "react-i18next";
import type { SessionStatusView } from "@/bindings";
import { cn } from "@/shared/lib/utils";
import { StatusDot, type StatusDotStyle } from "@/shared/ui/atoms/status-dot";
import {
  sessionStatusLabel,
  sessionStatusTone,
  type SessionStatusTone,
  type SubagentsActivity,
} from "../../domain/describeSessionStatus";

const DOT_STYLES: Readonly<Record<SessionStatusTone, StatusDotStyle>> = {
  pending: { tone: "faint" },
  working: { tone: "info", pulse: true },
  background: { tone: "info-outline", pulse: true },
  waiting: { tone: "warning", halo: true },
  idle: { tone: "success" },
  ended: { tone: "outline" },
  error: { tone: "danger" },
};

interface SessionStatusBadgeProps {
  status: SessionStatusView;
  /** What its subagents do (none by default): one that waits or works shows too. */
  subagents?: SubagentsActivity;
  /** `full`: dot + label (default). `dot`: the dot alone, its label as tooltip and accessible name. */
  variant?: "full" | "dot";
  className?: string;
}

/** A session's status (R10): a colored dot and, in the full variant, its label. */
export function SessionStatusBadge({ status, subagents = "none", variant = "full", className }: SessionStatusBadgeProps) {
  const { t } = useTranslation();
  const label = sessionStatusLabel(t, status, subagents);
  const tone = sessionStatusTone(status, subagents);
  const dot = <StatusDot size="md" {...DOT_STYLES[tone]} label={label} data-tone={tone} />;
  if (variant === "dot") return dot;
  return (
    <span className={cn("inline-flex min-w-0 items-center gap-1.5 text-xs", className)}>
      {dot}
      <span aria-hidden className="truncate">
        {label}
      </span>
    </span>
  );
}
