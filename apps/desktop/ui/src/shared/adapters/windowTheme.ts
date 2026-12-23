import { commands } from "@/bindings";
import type { ColorScheme } from "@/shared/lib/colorScheme";

/**
 * Tells the app what this window's page shows, for what is seen without it: behind the page while the
 * window is resized, and before the first paint of the next start. The page colors itself.
 */
export async function setWindowTheme(scheme: ColorScheme): Promise<void> {
  await commands.setWindowTheme(scheme);
}
