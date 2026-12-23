import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef } from "react";
import { useColorScheme } from "@/shared/hooks/useColorScheme";
import { APP_THEMES, terminalScheme } from "../../domain/terminalAppearance";
import type { TerminalAppearance } from "../../domain/types";
import { createXterm, type Xterm } from "../../adapters/xtermFactory";

interface TerminalPreviewProps {
  /** What to show it with; follows every change. */
  appearance: TerminalAppearance;
  /** The sample line (already translated). */
  sample: string;
  /** Accessible name of the preview. */
  label: string;
}

const RESET = "\x1b[0m";

/** A prompt, the sample line and the 16 ANSI colors as blocks (normal, then bright). */
function sampleText(sample: string): string {
  const blocks = (from: number) =>
    Array.from({ length: 8 }, (_, i) => `\x1b[48;5;${from + i}m    ${RESET}`).join(" ");
  const names = (from: number) =>
    Array.from({ length: 8 }, (_, i) => `\x1b[38;5;${from + i}m${String(from + i).padEnd(4)}${RESET}`).join(" ");
  return [
    `\x1b[32m~/code/app\x1b[0m \x1b[34mmain\x1b[0m $ echo "${sample}"`,
    sample,
    names(0),
    blocks(0),
    names(8),
    blocks(8),
    "\x1b[32m~/code/app\x1b[0m \x1b[34mmain\x1b[0m $ ",
  ].join("\r\n");
}

/**
 * A sample terminal (Settings → Terminal): its own xterm, never one of the pool's, showing a prompt
 * and the palette with `appearance` as it changes. Not connected to any process.
 */
export function TerminalPreview({ appearance, sample, label }: TerminalPreviewProps) {
  const scheme = useColorScheme();
  const hostRef = useRef<HTMLDivElement>(null);
  const xtermRef = useRef<Xterm | null>(null);
  const first = useRef(appearance);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const xterm = createXterm(first.current);
    xtermRef.current = xterm;
    xterm.open(host);
    xterm.fit();
    xterm.write(sampleText(sample));
    return () => {
      xtermRef.current = null;
      xterm.dispose();
    };
  }, [sample]);

  useEffect(() => {
    first.current = appearance;
    const xterm = xtermRef.current;
    if (!xterm) return;
    xterm.setAppearance(appearance);
    xterm.fit();
  }, [appearance]);

  const background = appearance.theme.background ?? APP_THEMES[terminalScheme(appearance.theme, scheme)].background;
  return (
    <div
      role="img"
      aria-label={label}
      data-testid="terminal-preview"
      style={{ background }}
      className="h-48 overflow-hidden rounded-md border border-border p-2"
    >
      <div ref={hostRef} className="h-full w-full" />
    </div>
  );
}
