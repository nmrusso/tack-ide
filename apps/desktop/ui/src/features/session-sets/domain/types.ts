import type { SessionSetEntryRestoreView, SessionSetRestoreView, SessionSetView_Serialize } from "@/bindings";

/** A saved set (`kind: "group"`), or one session saved for later (`kind: "single"`), as the sidebar and the palette list it. */
export type SessionSetView = SessionSetView_Serialize;
/** One session of a saved set. */
export type SessionSetEntry = SessionSetView["entries"][number];
/** The sidebar's groups of what is saved in a project: single sessions, and sets. */
export type SavedGroup = "later" | "sets";
/** What restoring a set gave: one result per entry, and its saved pane arrangement. */
export type SessionSetRestore = SessionSetRestoreView;
/** What restoring one entry gave: `resume`, `fresh` or `failed`. */
export type SessionSetEntryRestore = SessionSetEntryRestoreView;
