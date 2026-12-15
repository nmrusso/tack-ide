import type { MarkdownLimits } from "@/shared/lib/markdownLimits";

/**
 * The limits of a language server's documentation, far below the Markdown view's: lsp-client's parser
 * (`marked`) takes time that grows with the square or the cube of the length for many constructs the
 * view's parser reads in step with it (TECHNICAL.md §3.5, Language).
 */
export const DOCUMENTATION_LIMITS: MarkdownLimits = {
  length: 20_000,
  blockLength: 3_000,
  nesting: 10,
  pieces: 2_000,
  squared: 40_000,
  repeated: 100_000,
};

/** The longest documentation whose code is highlighted: some grammars take 0.3 s for this much broken code. */
export const MAX_HIGHLIGHTED_DOCUMENTATION = 2_000;
