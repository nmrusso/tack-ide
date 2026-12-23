import { memo, useCallback, type ReactNode } from "react";
import { openExternal } from "@/shared/adapters/opener";
import { resolveLink, type MarkdownLink } from "@/shared/lib/markdownLinks";
import { isInside } from "@/shared/lib/paths";
import { Markdown } from "@/shared/ui/organisms/markdown";
import { useMarkdownLabels } from "../../hooks/useMarkdownLabels";

interface MarkdownContentProps {
  source: string;
  /** The document's own path: relative links and images resolve against its folder. */
  documentPath: string;
  /** Only links to files under it are followed; `null`: every file, and `onOpenFile` says which may open. */
  root: string | null;
  /** A relative link to such a file was followed. */
  onOpenFile: (path: string) => void;
  /** Actions shown under each fenced code block, given its code (the code assistant's answers). */
  codeBlockActions?: (code: string) => ReactNode;
}

/**
 * A document of the tree rendered as Markdown (the `Markdown` organism): relative links open the
 * file in the app when it is under `root`; http/https links open in the browser.
 */
export const MarkdownContent = memo(function MarkdownContent({
  source,
  documentPath,
  root,
  onOpenFile,
  codeBlockActions,
}: MarkdownContentProps) {
  const labels = useMarkdownLabels();
  const resolve = useCallback((href: string) => resolveLink(documentPath, href), [documentPath]);
  const open = useCallback(
    (link: MarkdownLink) => {
      if (link.kind === "file" && (root === null || isInside(root, link.path))) onOpenFile(link.path);
      else if (link.kind === "external") void openExternal(link.href);
    },
    [root, onOpenFile],
  );
  return (
    <Markdown source={source} resolveLink={resolve} onOpenLink={open} labels={labels} codeBlockActions={codeBlockActions} />
  );
});
