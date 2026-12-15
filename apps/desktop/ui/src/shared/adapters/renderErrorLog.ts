/**
 * The log of what could not be drawn (the options of the window's React root). An error's message may
 * quote the text that caused it, from a repository or an agent: only its kind and where it happened
 * are logged.
 */

/** `error`'s call sites, without its message (some engines repeat it at the top of the stack). */
function callSitesOf(error: unknown): string[] {
  if (!(error instanceof Error) || !error.stack) return [];
  const withoutMessage = error.message === "" ? error.stack : error.stack.replaceAll(error.message, "");
  return withoutMessage
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => /^(at .*|[^\s]*@.*):\d+:\d+\)?$/.test(line))
    .slice(0, 10);
}

/** The error's class, or what kind of value was thrown. */
const kindOf = (error: unknown) => (error instanceof Error ? error.constructor.name : typeof error);

function log(what: string) {
  return (error: unknown, info: { componentStack?: string | undefined }): void => {
    console.error(what, {
      kind: kindOf(error),
      at: callSitesOf(error),
      components: (info.componentStack ?? "").trim().split("\n").slice(0, 30).map((line) => line.trim()),
    });
  };
}

/** For `createRoot`: replaces React's own logging, which prints the whole error. */
export const renderErrorLog = {
  onCaughtError: log("a part of the window could not be drawn"),
  onUncaughtError: log("the window could not be drawn"),
  onRecoverableError: log("a part of the window was drawn again after an error"),
};
