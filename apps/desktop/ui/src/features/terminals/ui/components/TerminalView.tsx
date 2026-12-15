import "@xterm/xterm/css/xterm.css";
import { useEffect, useLayoutEffect, useRef, type ReactNode } from "react";
import { terminalPanelId } from "../../domain/terminalIds";
import { attachTerminal, detachTerminal, fitTerminal, focusTerminal } from "../stores/terminalPool";

/** Container resizes settle for this long before the grid is refitted and the PTY told. */
const RESIZE_DEBOUNCE_MS = 50;

interface TerminalViewProps {
  /** The pool key of the terminal (a session id). */
  terminalKey: string;
  /** On screen: holds the pool's xterm (with WebGL). Off screen the xterm waits in the pool. */
  visible: boolean;
  /** Its session is the active one: it takes the keyboard on every focus request. */
  focused: boolean;
  /** Changes on every activation request, so the focused terminal takes the focus again. */
  focusRequest: number;
  /** Shown over the terminal (e.g. "exited, restart"). */
  overlay?: ReactNode;
}

/**
 * Shows the pool's xterm for `terminalKey` while visible: the same instance wherever it is shown
 * (a pane, another pane after a move), never a new one. Refits on every size change (debounced) and
 * takes the keyboard focus when its session is activated (click = type).
 */
export function TerminalView({ terminalKey, visible, focused, focusRequest, overlay }: TerminalViewProps) {
  const hostRef = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const host = hostRef.current;
    if (!host || !visible) return;
    attachTerminal(terminalKey, host);
    fitTerminal(terminalKey);
    return () => {
      detachTerminal(terminalKey, host);
    };
  }, [terminalKey, visible]);

  // Click = type: every activation (sidebar click, shortcut, new session, pane focus) focuses it.
  useEffect(() => {
    if (!visible || !focused) return;
    fitTerminal(terminalKey);
    focusTerminal(terminalKey);
  }, [visible, focused, focusRequest, terminalKey]);

  useEffect(() => {
    const host = hostRef.current;
    if (!visible || !host) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const observer = new ResizeObserver(() => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        fitTerminal(terminalKey);
      }, RESIZE_DEBOUNCE_MS);
    });
    observer.observe(host);
    return () => {
      observer.disconnect();
      clearTimeout(timer);
    };
  }, [visible, terminalKey]);

  return (
    <div id={terminalPanelId(terminalKey)} hidden={!visible} className="absolute inset-0">
      <div ref={hostRef} className="h-full w-full px-2 pt-1" />
      {overlay}
    </div>
  );
}
