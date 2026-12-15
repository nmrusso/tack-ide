/** Session status texts: badge labels and OS notification bodies. Mounted at `sessionStatus`. */
export const sessionStatusEn = {
  state: {
    starting: "Starting",
    running: "Running",
    working: "Working",
    background: "Working in the background",
    idle: "Idle",
    exited: "Exited (code {{code}})",
    failed: "Failed: {{reason}}",
    interrupted: "Interrupted (the app closed)",
    waiting: {
      permission: "Waiting for your permission",
      question: "Waiting for your answer",
      planApproval: "Waiting for plan approval",
      unknown: "Waiting for you",
      subagent: "A subagent waits for you",
    },
  },
  // Why a session's CLI could not start (completes "Failed: …").
  failure: {
    cwdMissing: "the folder {{path}} no longer exists",
    providerNotInstalled: "{{provider}} is not installed",
    spawnFailed: "its CLI could not be started",
  },
  // OS notification bodies; the title is the session's name.
  notification: {
    permission: "Needs your permission to use a tool",
    question: "Has a question for you",
    planApproval: "Wants you to approve its plan",
    waiting: "Is waiting for you",
    finished: "Finished its turn",
  },
} as const;
