/** English words every feature uses, mounted under `common`. */
export const commonEn = {
  retry: "Try again",
  /** Read before a diff's added or removed line. */
  diff: {
    added: "Added",
    removed: "Removed",
  },
  /** Next to a Markdown text shown as it was written. */
  plainText: {
    overLimit: "Shown as plain text: it is too long or too nested to format.",
    failed: "Shown as plain text: it could not be formatted.",
    mark: "(plain text)",
  },
} as const;
