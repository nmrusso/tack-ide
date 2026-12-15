/**
 * Language intelligence for the editor (TECHNICAL.md §3.5 Language): CodeMirror extensions backed by
 * the language servers the backend runs, and the notices for a missing one and for an untrusted folder.
 */
export { languageIdForPath } from "./domain/languageIds";
export { setLanguageFileOpener, type LanguageFile } from "./ui/actions/languageExtensions";
export { MissingLanguageServerNotice } from "./ui/components/MissingLanguageServerNotice";
export { UntrustedFolderNotice } from "./ui/components/UntrustedFolderNotice";
export { useLanguageExtensions } from "./ui/hooks/useLanguageExtensions";
export type { LanguageFileOpener, LanguageServerNotice } from "./domain/types";
export { useLanguageNoticeStore } from "./ui/stores/languageNoticeStore";
