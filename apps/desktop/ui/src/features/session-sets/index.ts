/**
 * Public API of the session-sets module, for other modules.
 *
 * - `SavedSessions`, `SessionSetMenuItems`: what a project has saved, in the sidebar (its sessions saved for
 *   later, its sets), and its menu's set actions.
 * - `requestSaveForLater(sessionId)`: puts one session away (a session's menu, its pane's header).
 * - `SessionSetPaletteItems`, `SavedForLaterPaletteItems`: the palette's "Session sets" (save, restore) and
 *   "Saved for later" (save the active session, open one).
 * - For the composition root: `useSessionSets()` (its wiring, mount once) and `SessionSetDialogs` (save,
 *   restore, rename, delete; mounted once).
 */
export { SavedSessions } from "./ui/components/SavedSessions";
export { SavedForLaterPaletteItems } from "./ui/components/SavedForLaterPaletteItems";
export { requestSaveForLater } from "./ui/actions/savedSessionActions";
export { SessionSetMenuItems } from "./ui/components/SessionSetMenuItems";
export { SessionSetPaletteItems } from "./ui/components/SessionSetPaletteItems";
export { useSessionSets } from "./ui/hooks/useSessionSets";
export { SessionSetDialogs } from "./ui/components/SessionSetDialogs";
