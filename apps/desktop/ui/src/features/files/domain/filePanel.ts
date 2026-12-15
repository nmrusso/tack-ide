/**
 * An open file's pane in the center grid (TECHNICAL.md §5, Layout): panel `file:<path>`, given the
 * folder it was opened under and its path.
 */
export const FILE_PANEL = "file";
const FILE_PREFIX = "file:";

/** What a file pane is given. */
export interface FilePanelParams {
  root: string;
  path: string;
}

export function filePanelId(path: string): string {
  return `${FILE_PREFIX}${path}`;
}

export function isFilePanelId(panelId: string): boolean {
  return panelId.startsWith(FILE_PREFIX);
}

/** The path of the file a file pane shows (its panel id is `file:<path>`). */
export function pathOfFilePanel(panelId: string): string {
  return panelId.slice(FILE_PREFIX.length);
}
