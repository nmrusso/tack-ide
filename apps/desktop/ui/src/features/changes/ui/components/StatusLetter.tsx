import { useTranslation } from "react-i18next";
import type { ChangeStatusView } from "@/bindings";
import { cn } from "@/shared/lib/utils";

const COLORS: Record<ChangeStatusView, string> = {
  added: "text-success",
  modified: "text-warning",
  deleted: "text-destructive",
  renamed: "text-sky-400",
};

/** A file's git status as its letter (A/M/D/R), with the full word for screen readers and tooltips. */
export function StatusLetter({ status, className }: { status: ChangeStatusView; className?: string }) {
  const { t } = useTranslation();
  const label = t(`changes.status.${status}.label`);
  return (
    <abbr
      title={label}
      aria-label={label}
      className={cn("w-3 shrink-0 text-center font-mono text-xs font-semibold no-underline", COLORS[status], className)}
    >
      {t(`changes.status.${status}.letter`)}
    </abbr>
  );
}
