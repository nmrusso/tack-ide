import type { LucideIcon } from "lucide-react";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";

/** The Select value of the unset option: control characters never appear in an option. */
const UNSET = "\u0000unset";

export interface LabeledSelectProps {
  /** Marks what is picked, before the select. */
  icon: LucideIcon;
  /** Accessible name of the select. */
  label: string;
  /** Tooltip of the select. */
  title?: string | undefined;
  /** The option picked; `null` while nothing is (the unset option shows). */
  value: string | null;
  /** Text of the unset option (what applies while nothing is picked). */
  unsetLabel: string;
  options: readonly string[];
  /** An option, or `null` for the unset option. */
  onValueChange: (value: string | null) => void;
}

/**
 * A compact select with an icon and a first "unset" option (a toolbar picker). A picked value that
 * is no longer among the options is listed first, so it still shows.
 */
export function LabeledSelect({ icon: Icon, label, title, value, unsetLabel, options, onValueChange }: LabeledSelectProps) {
  const names = value !== null && !options.includes(value) ? [value, ...options] : options;
  return (
    <div className="flex items-center gap-1.5 text-xs text-muted-foreground">
      <Icon aria-hidden className="size-3 shrink-0" />
      <Select
        value={value ?? UNSET}
        onValueChange={(next) => {
          onValueChange(next === UNSET ? null : next);
        }}
      >
        <SelectTrigger size="sm" className="h-7 w-auto max-w-64" aria-label={label} title={title}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={UNSET}>{unsetLabel}</SelectItem>
          {names.map((name) => (
            <SelectItem key={name} value={name}>
              {name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
