import type { CSSProperties } from "react";

/** Characters of a row's name kept visible however narrow the row (badges give way first). */
const READABLE_NAME_CHARS = 16;

/**
 * The floor of a sidebar row's name (session or subagent), spread on the row's button: a name up to
 * {@link READABLE_NAME_CHARS} characters gets none (the button's own minimum is its whole name), a
 * longer one keeps about that many characters. The button's
 * `min-w-[calc(var(--name-chars)*0.95ch+…)]` class turns `--name-chars` into a width (0.95ch: about
 * a character of the UI font, a little narrower than a `0`), plus what sits beside the name; without
 * the variable the class does nothing. Badges shrink or fold before the name does.
 */
export function readableNameStyle(name: string): CSSProperties {
  return name.length > READABLE_NAME_CHARS ? ({ "--name-chars": READABLE_NAME_CHARS } as CSSProperties) : {};
}
