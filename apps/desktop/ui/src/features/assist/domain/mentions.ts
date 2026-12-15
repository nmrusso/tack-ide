/** An `@path` being typed: where its `@` is and what follows it up to the caret. */
export interface ActiveMention {
  start: number;
  query: string;
}

/** The `@` mention the caret is in (an `@` at the start or after a space), or `null`. */
export function activeMention(text: string, caret: number): ActiveMention | null {
  const before = text.slice(0, caret);
  const match = /(^|\s)@([^\s@]*)$/.exec(before);
  if (!match) return null;
  const query = match[2] ?? "";
  return { start: caret - query.length - 1, query };
}

/** `text` with the mention being typed replaced by `@path` and a space; the caret goes after it. */
export function completeMention(
  text: string,
  mention: ActiveMention,
  caret: number,
  path: string,
): { text: string; caret: number } {
  const after = text.slice(caret);
  const inserted = `@${path}`;
  const spaced = after.startsWith(" ") ? inserted : `${inserted} `;
  return { text: text.slice(0, mention.start) + spaced + after, caret: mention.start + inserted.length + 1 };
}

/** Every `@path` of an instruction, once each, in order (trailing punctuation is not part of it). */
export function mentionsIn(text: string): string[] {
  const found: string[] = [];
  for (const match of text.matchAll(/(?:^|\s)@([^\s@]+)/g)) {
    const path = (match[1] ?? "").replace(/[.,;:!?)\]]+$/, "");
    if (path && !found.includes(path)) found.push(path);
  }
  return found;
}
