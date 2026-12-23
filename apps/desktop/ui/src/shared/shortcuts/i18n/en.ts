/** English strings of `shared/shortcuts` (action labels, sheet, palette), mounted under `shortcuts`. */
export const shortcutsEn = {
  project: {
    open: "Open project",
  },
  session: {
    new: "New session",
    close: "Close session",
    goTo: "Go to session {{index}}",
    next: "Next session",
    previous: "Previous session",
    nextWaiting: "Next waiting session",
    rename: "Rename session",
  },
  pane: {
    splitRight: "Split pane right",
    splitDown: "Split pane down",
    focusLeft: "Focus the pane on the left",
    focusRight: "Focus the pane on the right",
    focusUp: "Focus the pane above",
    focusDown: "Focus the pane below",
    close: "Close pane",
    maximize: "Maximize or restore the pane",
  },
  palette: {
    open: "Palette / find session",
    title: "Command palette",
    placeholder: "Run an action, jump to a session, project, worktree or file…",
    noResults: "Nothing matches.",
    groups: {
      actions: "Actions",
      sessions: "Sessions",
      projects: "Projects",
      worktrees: "Worktrees",
      files: "Recent files",
      catalog: "Skills & commands",
    },
    waiting: "Waiting",
  },
  files: {
    toggle: "Show/hide the sidebar (files and sessions)",
    findByName: "Find file by name",
  },
  panel: {
    toggleRight: "Show/hide the side panel (changes, subagents, artifacts, documents, skills)",
  },
  plans: {
    index: "Plans index",
  },
  editor: {
    save: "Save file",
  },
  terminal: {
    focus: "Back to the terminal",
    copy: "Copy the terminal's selection",
  },
  sheet: {
    open: "Shortcut sheet",
    title: "Keyboard shortcuts",
    description: "Every shortcut with the keys it answers to now. Change them in Settings → Keyboard.",
    search: "Search shortcuts",
    noResults: "No shortcut matches.",
    close: "Close the shortcut sheet",
  },
  settings: {
    open: "Settings",
  },
  view: {
    zoomIn: "Zoom in (bigger interface)",
    zoomOut: "Zoom out (smaller interface)",
    zoomReset: "Reset zoom (interface at 100%)",
  },
  scopes: {
    global: "Anywhere (also in the terminal)",
    panel: "Files panel and editor",
    editor: "Editor",
    tree: "File tree",
    diff: "Diff view",
    inbox: "Inbox",
    assist: "Code assistant (prompt and result)",
    preview: "Preview (its toolbar has the focus)",
    document: "Document (its pane has the focus)",
  },
  unbound: "Unbound",
  /** A tooltip: an action's label and its keys. */
  withKeys: "{{label}} ({{keys}})",
} as const;
