/** English strings of the `providers` module (`providers.*` in the catalog). */
export const providersEn = {
  /** Each provider's name (a session's fallback name, menus, the status bar). */
  names: {
    claude: "Claude",
    codex: "Codex",
  },
  /** The name of each provider's CLI, where the product itself is meant (code assistant). */
  cliNames: {
    claude: "Claude Code",
    codex: "Codex",
  },
  /** The list a model is chosen from (new session, code assistant). */
  models: {
    default: "Default",
    other: "Other…",
    otherLabel: "Other {{provider}} model",
    otherPlaceholder: "Model name",
  },
  cli: {
    untested: "Untested version (tested: {{range}})",
    indicator: "Untested CLI version",
    tooltip: "{{provider}} {{version}} has not been tested with this app (tested: {{range}})",
    body: "The app works, but some features may not. If something looks wrong, switch to a tested version.",
    item: "{{provider}} {{version}} (tested: {{range}})",
    dismiss: "Don't warn again",
    dismissNamed: "Don't warn again about {{provider}} {{version}}",
  },
} as const;
