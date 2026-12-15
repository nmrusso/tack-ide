import { commands } from "@/bindings";

/** Sends keystrokes or pasted text to a terminal's process. */
export async function writeTerminal(terminalId: string, data: string): Promise<void> {
  await commands.writeTerminal({ terminalId, data });
}

/** Gives a terminal's PTY its new grid size. */
export async function resizeTerminal(terminalId: string, cols: number, rows: number): Promise<void> {
  await commands.resizeTerminal({ terminalId, cols, rows });
}
