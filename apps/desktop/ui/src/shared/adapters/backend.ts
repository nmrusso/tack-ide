import { commands } from "@/bindings";

/** Round-trips the IPC bridge; resolves to the backend's reply (`"pong"`). */
export function pingBackend(): Promise<string> {
  return commands.ping();
}
