/**
 * The demo's seam: Tauri's own IPC mock (`@tauri-apps/api/mocks`) answers every `invoke` the app
 * makes through its generated bindings, so the real `App` runs unchanged in a plain browser tab.
 *
 * Handlers are written against the bindings' `commands` (camelCase name, positional arguments, typed
 * results); the router maps the snake_case command the bindings invoke back onto them. Channels
 * (terminal output, transcripts) are fed through the mock's callback registry, the same path the
 * real backend's messages take; events go through the mock's event plugin.
 */
import type { Channel } from "@tauri-apps/api/core";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { commands } from "../../src/bindings";
import { HOME } from "./content/project";

type Commands = typeof commands;
type Result<K extends keyof Commands> = Awaited<ReturnType<Commands[K]>>;

/** One fake per command: the command's own parameters, its own result (or a promise of it). */
export type AllHandlers = {
  [K in keyof Commands]: (...args: Parameters<Commands[K]>) => Result<K> | Promise<Result<K>>;
};

/** Some of the fakes (the demo's world puts them together into all of them). */
export type Handlers = Partial<AllHandlers>;

interface TauriInternals {
  runCallback: (id: number, data: unknown) => void;
}

function internals(): TauriInternals {
  return (window as unknown as { __TAURI_INTERNALS__: TauriInternals }).__TAURI_INTERNALS__;
}

const nextIndex = new WeakMap<object, number>();

/** Sends one message down a channel the app created (in order, as Tauri numbers them). */
export function sendToChannel<T>(channel: Channel<T>, message: T): void {
  const index = nextIndex.get(channel) ?? 0;
  nextIndex.set(channel, index + 1);
  internals().runCallback(channel.id, { index, message });
}

const encoder = new TextEncoder();

/** Sends text as a process's raw output (the bytes of a terminal or run channel). */
export function sendOutput(channel: Channel<ArrayBuffer>, text: string): void {
  sendToChannel(channel, encoder.encode(text).buffer);
}

function camel(command: string): string {
  return command.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

/** Plugin calls (window, webview, dialog…) the demo answers with "nothing happened". */
function pluginAnswer(command: string): unknown {
  if (command === "plugin:window|scale_factor") return window.devicePixelRatio;
  if (command === "plugin:window|is_maximized" || command === "plugin:window|is_fullscreen") return false;
  if (command === "plugin:window|is_focused" || command === "plugin:window|is_visible") return true;
  if (command === "plugin:window|theme") return "dark";
  // The home folder, the only one the app asks for.
  if (command === "plugin:path|resolve_directory") return HOME;
  if (command === "plugin:webview|get_all_webviews") return [];
  if (command === "plugin:window|get_all_windows") return ["main"];
  if (command === "plugin:window|inner_size" || command === "plugin:window|outer_size") {
    return { width: window.innerWidth * window.devicePixelRatio, height: window.innerHeight * window.devicePixelRatio };
  }
  if (command === "plugin:window|inner_position" || command === "plugin:window|outer_position") return { x: 0, y: 0 };
  return null;
}

/** Installs the fake backend: from here on every IPC call of the app goes to `handlers`. */
export function installBackend(handlers: Handlers, onUnknown: (command: string) => void): void {
  mockWindows("main");
  mockIPC(
    (command, args) => {
      if (command.startsWith("plugin:")) return pluginAnswer(command);
      const handler = handlers[camel(command) as keyof Commands] as ((...values: unknown[]) => unknown) | undefined;
      if (!handler) {
        onUnknown(command);
        return null;
      }
      const values: unknown[] = args && typeof args === "object" && !Array.isArray(args) ? Object.values(args) : [];
      return handler(...values);
    },
    { shouldMockEvents: true },
  );
}
