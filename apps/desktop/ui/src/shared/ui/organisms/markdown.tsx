import { ImageIcon } from "lucide-react";
import { memo, useMemo, type MouseEvent, type ReactNode } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import rehypeSanitize from "rehype-sanitize";
import remarkGfm from "remark-gfm";
import { isMarkdownWithinLimits } from "@/shared/lib/markdownLimits";
import type { MarkdownLink } from "@/shared/lib/markdownLinks";
import { PlainText } from "@/shared/ui/atoms/plain-text";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { HighlightedCode } from "@/shared/ui/molecules/highlighted-code";
import { Notice } from "@/shared/ui/molecules/notice";
import "./markdown.css";

/** The texts the view shows by itself, translated by the caller. */
export interface MarkdownLabels {
  /** Title of a link that opens outside the app (`Opens in the browser: …`). */
  externalLink: (href: string) => string;
  /** Accessible name of an image placeholder, given its alt text. */
  image: (alt: string) => string;
  /** Title of an image placeholder, given where the image is. */
  imageUnavailable: (src: string) => string;
  /** Why the source shows as plain text: above the limits (`markdownLimits`). */
  overLimit: string;
  /** Why the source shows as plain text: it could not be drawn. */
  failed: string;
}

interface MarkdownProps {
  source: string;
  /** What a link's `href` (or an image's `src`) points at: a file, an external URL or an anchor. */
  resolveLink: (href: string) => MarkdownLink;
  /** A link was clicked (the browser never follows it): the caller decides what opening means. */
  onOpenLink: (link: MarkdownLink) => void;
  labels: MarkdownLabels;
  /** Actions shown under each fenced code block, given its code (the code assistant's answers). */
  codeBlockActions?: ((code: string) => ReactNode) | undefined;
}

/** The text of a hast node (a code block's `<code>`), whatever its highlighting spans. */
function textOf(node: unknown): string {
  if (typeof node !== "object" || node === null) return "";
  if ("value" in node && typeof node.value === "string") return node.value;
  if ("children" in node && Array.isArray(node.children)) return node.children.map(textOf).join("");
  return "";
}

const REMARK_PLUGINS = [remarkGfm];
const REHYPE_PLUGINS = [rehypeSanitize];

/** The source as it was written, and why. */
function PlainSource({ source, note }: { source: string; note: string }) {
  return (
    <div className="flex flex-col gap-2">
      <Notice role="note" layout="inline">
        {note}
      </Notice>
      <PlainText text={source} />
    </div>
  );
}

/**
 * GFM rendered without raw HTML (sanitized), code blocks highlighted like the editor. Links never
 * navigate the app's window: a click resolves the link and hands it to `onOpenLink`. Images show a
 * placeholder. A source above the limits (`markdownLimits`), or that cannot be drawn, shows as plain
 * text with a short notice. `codeBlockActions` adds buttons under each code block. Keep the function props stable
 * between renders: the renderers are rebuilt when they change.
 */
export const Markdown = memo(function Markdown({
  source,
  resolveLink,
  onOpenLink,
  labels,
  codeBlockActions,
}: MarkdownProps) {
  const components = useMemo<Components>(
    () => ({
      a: ({ href, children }) => {
        const link = href ? resolveLink(href) : null;
        const onClick = (event: MouseEvent<HTMLAnchorElement>) => {
          event.preventDefault();
          if (link) onOpenLink(link);
        };
        const title = link?.kind === "external" ? labels.externalLink(link.href) : undefined;
        return (
          <a href={href} title={title} onClick={onClick}>
            {children}
          </a>
        );
      },
      img: ({ src, alt }) => {
        const where = typeof src === "string" ? src : "";
        const resolved = resolveLink(where);
        if (where && resolved.kind === "file") {
          return (
            <button type="button" title={resolved.path} className="markdown-image hover:underline"
              onClick={(event) => {
                event.preventDefault();
                event.stopPropagation();
                onOpenLink(resolved);
              }}>
              <span role="img" aria-label={labels.image(alt ?? "")} data-src={resolved.path}>
                <ImageIcon aria-hidden className="inline size-3.5" /> {alt === "" ? where : alt ?? where}
              </span>
            </button>
          );
        }
        const shown = resolved.kind === "file" ? resolved.path : where;
        return (
          <span
            role="img"
            aria-label={labels.image(alt ?? "")}
            title={labels.imageUnavailable(shown)}
            data-src={shown}
            className="markdown-image"
          >
            <ImageIcon aria-hidden className="size-3.5" />
            {alt}
          </span>
        );
      },
      code: ({ className, children }) => {
        const language = /\blanguage-([\w+#.-]+)/.exec(className ?? "")?.[1];
        const code = typeof children === "string" ? children.replace(/\n$/, "") : null;
        if (!language || code === null) return <code className={className}>{children}</code>;
        return <HighlightedCode code={code} language={language} />;
      },
      ...(codeBlockActions
        ? {
            pre: ({ node, children }) => (
              <div className="markdown-code-block">
                <pre>{children}</pre>
                <div className="markdown-code-actions">{codeBlockActions(textOf(node).replace(/\n$/, ""))}</div>
              </div>
            ),
          }
        : {}),
    }),
    [resolveLink, onOpenLink, labels, codeBlockActions],
  );

  const withinLimits = useMemo(() => isMarkdownWithinLimits(source), [source]);

  if (!withinLimits) return <PlainSource source={source} note={labels.overLimit} />;
  return (
    <RenderBoundary resetKeys={[source]} fallback={() => <PlainSource source={source} note={labels.failed} />}>
      <div className="markdown-body">
        <ReactMarkdown remarkPlugins={REMARK_PLUGINS} rehypePlugins={REHYPE_PLUGINS} components={components}>
          {source}
        </ReactMarkdown>
      </div>
    </RenderBoundary>
  );
});
