/** Links in a Markdown document, resolved against the document's own path (the backend validates every path again). */
import { joinPath, parentOf } from "@/shared/lib/paths";

export type MarkdownLink =
  | { kind: "file"; path: string }
  | { kind: "external"; href: string }
  | { kind: "anchor"; id: string };

const SCHEME = /^[a-z][a-z0-9+.-]*:/i;

/** A link in a Markdown document: a file next to it, an external URL, or an anchor in the same page. */
export function resolveLink(documentPath: string, href: string): MarkdownLink {
  if (href.startsWith("#")) return { kind: "anchor", id: href.slice(1) };
  if (SCHEME.test(href)) return { kind: "external", href };
  const withoutFragment = href.replace(/[?#].*$/, "");
  let decoded = withoutFragment;
  try {
    decoded = decodeURIComponent(withoutFragment);
  } catch {
    // Not percent-encoded after all: use it as written.
  }
  return { kind: "file", path: joinPath(parentOf(documentPath), decoded) };
}
