/** English strings of the `workbench` feature (the pane grid), mounted under `workbench`. */
export const workbenchEn = {
  main: {
    empty: "No session open",
  },
  panes: {
    label: "Panes",
    empty: "Empty pane",
    emptyHint: "Pick a session in the sidebar or drag one here.",
    close: "Close pane",
    closeNamed: "Close the pane of {{name}}",
    maximize: "Maximize the pane",
    restore: "Restore the pane",
    drop: {
      center: "Show here",
      left: "Split left",
      right: "Split right",
      top: "Split up",
      bottom: "Split down",
    },
  },
} as const;
