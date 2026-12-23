import type { ColorScheme } from "@/shared/lib/colorScheme";

/** The OS's preference as the webview reports it. The app never sets the window's own theme, which would change it. */
const query = () => window.matchMedia("(prefers-color-scheme: dark)");

export function systemColorScheme(): ColorScheme {
  return query().matches ? "dark" : "light";
}

/** Calls `listener` when the OS changes between light and dark. Returns the function that stops. */
export function onSystemColorSchemeChange(listener: () => void): () => void {
  const list = query();
  const changed = () => {
    listener();
  };
  list.addEventListener("change", changed);
  return () => {
    list.removeEventListener("change", changed);
  };
}
