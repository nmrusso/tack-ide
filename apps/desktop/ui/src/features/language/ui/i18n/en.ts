/** English strings of the `language` module (`language.*` in the catalog). */
export const languageEn = {
  notice: {
    label: "Missing language server",
    title: "{{program}} is not installed",
    body: "Install it to get go to definition, references, hover, diagnostics and completion in this file. The app never installs anything by itself.",
    copy: "Copy install command",
    copied: "Copied",
    dismiss: "Dismiss",
  },
  untrusted: {
    title: "The language server is off",
    body: "{{program}} would run code from this folder, so it only starts in projects you trust. You can read and edit the file as usual.",
    dismiss: "Dismiss for this project",
    dismissFolder: "Dismiss for this folder",
  },
  shortcuts: {
    goToDefinition: "Go to definition",
    findReferences: "Find references",
    closeReferences: "Close the references list",
  },
  editor: {
    definitionFailed: "Could not find the definition",
    referencesFailed: "Could not find the references",
    referenceList: "References",
    close: "Close",
  },
} as const;
