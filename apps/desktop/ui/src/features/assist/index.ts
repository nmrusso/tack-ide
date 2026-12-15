/**
 * The code assistant in the editor (TECHNICAL.md §3.5 Assistant), on the user's own Claude Code or
 * Codex CLI.
 *
 * - `useCodeAssist({ root, path, view })`: the editor's assistant as it plugs into the editor
 *   (`EditorContribution` of `@/files`) — its CodeMirror `extensions` (its widget under the selection
 *   or cursor, the marked lines, `Ctrl+K` / `Esc` / `Ctrl+Enter`) and the `panel` to render (prompt,
 *   progress, Edit diff or Ask answer, errors).
 */
export { useCodeAssist } from "./ui/hooks/useCodeAssist";
