import { IMAGE_EXTENSIONS } from "./printedImage";

/**
 * The extensions of a document, the only files the backend hands to the system's program
 * (`crates/documents`, `DocumentKind::of`; a test keeps both lists the same).
 */
export const DOCUMENT_EXTENSIONS: ReadonlySet<string> = new Set([
  ...IMAGE_EXTENSIONS,
  ...["md", "mdx", "markdown", "csv", "tsv", "txt", "text", "rst", "adoc", "org"],
  ...["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "rtf", "epub", "html", "htm", "zip"],
  ...["svg", "bmp", "tif", "tiff", "avif", "heic", "mp4", "webm", "mov", "mp3", "wav"],
]);

/** Whether the system's program may open the file: "Open with the system" is offered for no other. */
export function opensWithSystem(path: string): boolean {
  const [, extension] = /[^\\/]\.([^.\\/]+)$/.exec(path) ?? [];
  return extension !== undefined && DOCUMENT_EXTENSIONS.has(extension.toLowerCase());
}
