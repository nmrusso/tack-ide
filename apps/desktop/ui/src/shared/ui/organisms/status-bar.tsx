import type { ReactNode } from "react";

export interface StatusBarProps {
  /** The bar's accessible name. */
  label: string;
  /** Controls on the left (a panel toggle). */
  start?: ReactNode;
  /** What fills the middle: the active session, or a sentence saying there is none. */
  session: ReactNode;
  /** A short note before the end controls (the backend's state); nothing takes its room without it. */
  status?: ReactNode;
  /** Controls on the right. */
  end?: ReactNode;
}

/** The window's bottom bar: start controls, the session, an optional status and end controls. */
export function StatusBar({ label, start, session, status, end }: StatusBarProps) {
  return (
    <footer
      aria-label={label}
      className="flex h-6 items-center gap-3 border-t border-border bg-sidebar px-3 text-xs text-muted-foreground"
    >
      {start}
      <span className="flex min-w-0 flex-1 items-center">{session}</span>
      {status ? <span className="shrink-0">{status}</span> : null}
      {end}
    </footer>
  );
}
