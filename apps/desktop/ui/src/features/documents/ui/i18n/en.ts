/** English strings of the `documents` feature (a session's documents and their pane), mounted under `documents`. */
export const documentsEn = {
  panel: {
    label: "Session documents",
    noSession: "Select a session to see its documents.",
    loading: "Loading documents…",
    listFailed: "The session's documents could not be read.",
    empty: {
      title: "No documents yet",
      body: "Images, Markdown, tables, PDF and other files this session gives you to read will appear here, wherever they are.",
      claude: "The files it writes and the ones its answers name by their path. An image a command creates appears when the answer names it.",
      codex: "The files that change in its folder while it works and the ones its answers name by their path.",
    },
  },
  /** On the tab, read after its name. */
  newCount_one: "{{count}} new",
  newCount_other: "{{count}} new",
  row: {
    /** The row of a file that is gone. */
    missing: "No longer there",
    actions: "Actions for {{name}}",
  },
  kinds: {
    image: "Image",
    markdown: "Markdown",
    table: "Table",
    text: "Text",
    system: "Opens with the system",
  },
  menu: {
    openWithSystem: "Open with the system",
    reveal: "Show in folder",
    copyPath: "Copy path",
  },
  pane: {
    label: "{{name}}, read only",
    close: "Close {{name}}",
    loading: "Opening…",
    readOnly: "Read only",
    previousImage: "Previous image",
    nextImage: "Next image",
    position: "{{position}} of {{count}}",
  },
  /** Before the system opens the file a link leads to; its real path is under `body`. */
  openRequest: {
    title: "Open with another program?",
    body: "The link leads to this file, which opens outside the app:",
    cancel: "Cancel",
    confirm: "Open",
  },
  /** A link in a document outside the project leads to a file the session does not have. */
  linkNotListed: "“{{name}}” is not one of this session's documents, so it was not opened.",
  /** `{{name}}` is the file, or the text clicked in the terminal. */
  errors: {
    invalidInput: "“{{name}}” is not the path of a file.",
    sessionNotFound: "The session is no longer open.",
    networkPath: "“{{name}}” is on another machine. Only files on this one can be opened.",
    notFound: "“{{name}}” is not there.",
    notAFile: "“{{name}}” is not a file that can be opened.",
    notRecorded: "“{{name}}” is not one of this session's documents.",
    executable: "The app opens only documents with other programs, so “{{name}}” was not opened. You can still show it in its folder.",
    unreadable: "“{{name}}” could not be read. Check its permissions.",
    openFailed: "The system could not open “{{name}}”.",
    revealFailed: "The file manager could not show “{{name}}”.",
    storageReadOnly: "Saving is off, so “{{name}}” could not be added to the session's documents.",
    storage: "“{{name}}” could not be saved among the session's documents.",
    internal: "Something went wrong with “{{name}}”. Try again.",
    clipboard: "The path could not be copied.",
    unexpected: "Something went wrong with “{{name}}”. Try again.",
  },
  shortcuts: {
    show: "Session documents (side panel)",
    previousImage: "Previous image",
    nextImage: "Next image",
  },
} as const;
