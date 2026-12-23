import type { ColorScheme } from "@/shared/lib/colorScheme";

/** The OS's light or dark preference as the webview tells it (jsdom has no `matchMedia`). */
export interface FakeSystemColorScheme {
  /** The OS changes to `scheme` (and tells who listens). */
  change: (scheme: ColorScheme) => void;
  /** How many listen to its changes now. */
  listeners: () => number;
}

export function installFakeSystemColorScheme(initial: ColorScheme): FakeSystemColorScheme {
  let current = initial;
  const listeners = new Set<() => void>();
  const matchMedia = (query: string) => ({
    media: query,
    get matches() {
      return query === `(prefers-color-scheme: ${current})`;
    },
    addEventListener: (_type: string, listener: () => void) => listeners.add(listener),
    removeEventListener: (_type: string, listener: () => void) => listeners.delete(listener),
  });
  Object.defineProperty(window, "matchMedia", { configurable: true, value: matchMedia });
  return {
    change: (scheme) => {
      current = scheme;
      for (const listener of [...listeners]) listener();
    },
    listeners: () => listeners.size,
  };
}
