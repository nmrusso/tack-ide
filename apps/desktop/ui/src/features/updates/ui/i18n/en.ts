/** English strings of the `updates` module (`updates.*` in the catalog). */
export const updatesEn = {
  notice: {
    label: "Update available",
    title: "Version {{version}} is ready to install",
    titleInstalled: "Version {{version}} is installed",
    current: "You have {{currentVersion}}.",
    notes: "What's new",
    install: "Install",
    installing: "Installing…",
    later: "Later",
    downloading: "Downloading the update",
    progress: "{{downloaded}} of {{total}}",
    installed:
      "The update is installed. Restart to use it: your open sessions come back when the app starts again. If you wait, it applies the next time you open the app.",
    restart: "Restart to update",
    restarting: "Restarting…",
  },
  notes: {
    externalLink: "Opens in the browser: {{href}}",
    image: "Image: {{alt}}",
    imageUnavailable: "Images are not shown yet ({{src}})",
  },
  errors: {
    disabled: "In-app updates are off for this copy of the app.",
    noUpdate: "There is no newer version to install anymore.",
    busy: "The update is already being installed.",
    failed: "The update could not be installed. Check your connection and try again.",
    restartFailed: "The app could not restart. Close it and open it again to finish the update.",
  },
} as const;
