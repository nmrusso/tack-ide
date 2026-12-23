import { commands } from "@/bindings";

/** Whether `url` is a web address the app may hand to the browser (http or https only). */
export function isWebUrl(url: string): boolean {
  try {
    const { protocol } = new URL(url);
    return protocol === "http:" || protocol === "https:";
  } catch {
    return false;
  }
}

/**
 * Opens a web address in the user's browser (the backend's `open_web_page`). Anything that is not http/https
 * (`file:`, `javascript:`, custom schemes) is refused. Resolves to whether it was opened.
 */
export async function openExternal(url: string): Promise<boolean> {
  if (!isWebUrl(url)) return false;
  try {
    return await commands.openWebPage(url);
  } catch (error) {
    console.warn("cannot open the link in the browser", error);
    return false;
  }
}
