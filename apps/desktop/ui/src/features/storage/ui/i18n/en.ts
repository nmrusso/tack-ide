/** English strings of the `storage` feature, mounted under `storage`. */
export const storageEn = {
  failed: {
    title: "Your saved data could not be opened",
    body: "The app can still run, but nothing you do on this run will be saved: projects, sessions and settings start empty.",
    error: "What went wrong",
    database: "Data file",
    restoredBackup: "Your data was put back from the backup taken before the upgrade",
    logs: "Logs",
    continue: "Continue without saving",
  },
  banner: {
    label: "Saving is off",
    newerThanApp:
      "This data was saved by a newer version of the app. Everything works, but changes are not saved. Update the app to keep them.",
    failed: "Your saved data could not be opened. Everything works, but changes are not saved on this run.",
    versions: "Data version {{databaseVersion}}, app version {{appVersion}}",
  },
} as const;
