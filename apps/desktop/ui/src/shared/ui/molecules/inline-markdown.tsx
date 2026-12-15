import { memo, useMemo, type MouseEvent } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import rehypeSanitize from "rehype-sanitize";
import remarkGfm from "remark-gfm";
import { isInlineMarkdownWithinLimits } from "@/shared/lib/markdownLimits";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";

/** The parser's constructs that make blocks, by their names in micromark and its GFM extension. */
const BLOCK_CONSTRUCTS = [
  "blockQuote",
  "codeFenced",
  "codeIndented",
  "definition",
  "gfmFootnoteDefinition",
  "headingAtx",
  "htmlFlow",
  "list",
  "setextUnderline",
  "table",
  "thematicBreak",
];

/**
 * Turns the block constructs off, so the parser never builds one: removing them from the tree
 * afterwards copies each one's children up, again for every level of nesting.
 */
function remarkInlineOnly(this: { data: () => object }): void {
  const data: { micromarkExtensions?: object[] } = this.data();
  data.micromarkExtensions = [...(data.micromarkExtensions ?? []), { disable: { null: BLOCK_CONSTRUCTS } }];
}

const REMARK_PLUGINS = [remarkGfm, remarkInlineOnly];
const REHYPE_PLUGINS = [rehypeSanitize];
/** What a one-line text keeps: emphasis, code, strikethrough and links (anything else shows as its text). */
const INLINE_ELEMENTS = ["p", "strong", "em", "code", "del", "a"];

const isWebLink = (href: string | undefined): href is string => href !== undefined && /^https?:\/\//i.test(href);

interface InlineMarkdownProps {
  text: string;
  /** An http/https link was clicked (the window never follows it). */
  onOpenLink: (href: string) => void;
  /** The title of an http/https link, translated by the caller. */
  linkTitle?: ((href: string) => string) | undefined;
  /** Follows a text shown as it was written, translated by the caller ("(plain text)"). */
  plainMark: string;
}

/**
 * One line of Markdown rendered inline (a task's label, the current task): **bold**, *italic*,
 * `code`, ~~struck~~ and links; the marks of blocks stay as written, images and raw HTML show as plain
 * text. http/https links go to `onOpenLink`; other links stay text. A text above the limits
 * (`markdownLimits`), or that cannot be drawn, shows as it was written.
 */
export const InlineMarkdown = memo(function InlineMarkdown({ text, onOpenLink, linkTitle, plainMark }: InlineMarkdownProps) {
  const components = useMemo<Components>(
    () => ({
      p: ({ children }) => <>{children}</>,
      code: ({ children }) => <code className="rounded bg-muted px-1 font-mono text-[0.9em]">{children}</code>,
      a: ({ href, children }) => {
        if (!isWebLink(href)) return <>{children}</>;
        const onClick = (event: MouseEvent<HTMLAnchorElement>) => {
          event.preventDefault();
          onOpenLink(href);
        };
        return (
          <a href={href} title={linkTitle?.(href)} onClick={onClick} className="text-primary underline-offset-2 hover:underline">
            {children}
          </a>
        );
      },
    }),
    [onOpenLink, linkTitle],
  );
  const plain = () => (
    <>
      {text} <span className="text-muted-foreground">{plainMark}</span>
    </>
  );
  const withinLimits = useMemo(() => isInlineMarkdownWithinLimits(text), [text]);

  if (!withinLimits) return plain();
  return (
    <RenderBoundary resetKeys={[text]} fallback={plain}>
      <ReactMarkdown
        remarkPlugins={REMARK_PLUGINS}
        rehypePlugins={REHYPE_PLUGINS}
        allowedElements={INLINE_ELEMENTS}
        unwrapDisallowed
        components={components}
      >
        {text}
      </ReactMarkdown>
    </RenderBoundary>
  );
});
