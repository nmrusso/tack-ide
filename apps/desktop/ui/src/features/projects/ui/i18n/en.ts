/**
 * English strings of the `projects` feature, mounted under `projects`: the project list
 * and errors, `recent` (recent projects), `trust` (folder trust) and `worktrees` (TECHNICAL.md §3.5: worktree labels, the
 * context selector, project settings, the New session dialog's worktree fields).
 */
export const projectsEn = {
  openFolder: "Open folder…",
  opening: "Opening…",
  welcome: {
    title: "Welcome",
    body: "Open a folder to start. Each folder is a project, and its sessions start at its root.",
  },
  list: {
    label: "Open projects",
  },
  group: {
    expand: "Expand {{name}}",
    collapse: "Collapse {{name}}",
    close: "Close project {{name}}",
    noSessions: "No sessions yet",
  },
  menu: {
    label: "Project {{name}}",
    close: "Close project",
    settings: "Project settings…",
  },
  errors: {
    openTitle: "Could not open the folder",
    closeTitle: "Could not close the project",
    dismiss: "Dismiss",
    invalidInput: "That is not a valid folder path.",
    pathNotFound: "The folder does not exist.",
    notADirectory: "That path is not a folder.",
    inaccessible: "The folder cannot be read. Check its permissions.",
    notFound: "That project is no longer open.",
    notAGitRepository: "The folder is not a git repository, so it has no worktrees.",
    worktreeNameTaken: "A worktree or branch with that name exists already.",
    worktreesFolderLinked:
      "The project's .claude or .claude/worktrees is a link, so the worktree would be created somewhere else. Replace it with a real folder, or delete the link, and try again.",
    worktreeOutsideProject:
      "The worktree ended up outside the project. Nothing was deleted: find it with git worktree list and, if you don't need it, remove it with git worktree remove.",
    git: "Git could not do it. Check the repository and try again.",
    unexpected: "Something went wrong. Try again.",
    storageReadOnly: "Changes cannot be saved: the app's data is read-only on this run.",
    storage: "The change could not be saved. Try again.",
    internal: "Something went wrong. Try again.",
  },
  recent: {
    title: "Recent projects",
    open: "Open now",
    lastOpened: "Opened {{when}}",
  },
  trust: {
    offer: {
      action: "Trust the project…",
      noProject: "This folder is not in any project. Open it as a project to be able to trust it.",
    },
    confirm: {
      title: "Trust {{project}}?",
      body: "Language servers will be able to run the project's code, and the code assistant to load its settings and hooks, which can run commands. When the app reads changes, git will be able to run programs the project configures and download files it is missing.",
      scope: "This covers the project's folder and its worktrees, and you can take it back in Project settings. Agent sessions you start do not depend on it.",
      accept: "Trust the project",
      cancel: "Cancel",
    },
    settings: {
      trusted: "You trust this project",
      trustedHint: "Language servers can run its code, the code assistant can load its settings and hooks, and git can run programs it configures and download missing files when the app reads changes.",
      untrusted: "You have not trusted this project",
      untrustedHint: "Language servers that would run its code stay off, the code assistant does not load its settings or hooks, and git does not run programs it configures or download missing files, so the changes list may be inaccurate or fail to load. Everything else works the same.",
      scope: "This covers the project's folder and its worktrees. Agent sessions you start do not depend on it.",
      trust: "Trust the project…",
      revoke: "Stop trusting",
    },
  },
  worktrees: {
    context: {
      trigger: "Context: {{name}}",
      auto: "Auto",
      autoNow: "Auto ({{name}})",
      pinned: "Pinned: {{name}}",
      pinnedBadge: "Pinned",
      autoTooltip:
        "Auto: where the selected session or subagent works, now {{name}}. Pick another worktree to look at it.",
      pinnedTooltip: "Pinned to {{name}}: you are looking at another worktree. Selecting a session or subagent goes back to Auto.",
      lockedTooltip: "{{owner}} works in {{name}}: the panels show it. Select another row in the sidebar to switch.",
      active: "active",
      backTo: "Back to {{name}}",
      backToAuto: "Back to Auto",
      backTooltip: "Back to Auto: {{name}}",
      origin: {
        launched: "Where the session was launched",
        restored: "Restored location: where the session was launched",
        cd: "Moved by the session's agent: cd into {{name}}",
        enterWorktree: "Moved by the session's agent: entered {{name}}",
        exitWorktree: "Moved by the session's agent: left its worktree for {{name}}",
        tool: "Moved by the session's agent ({{tool}}) to {{name}}",
        agent: "Moved by the session's agent to {{name}}",
        process: "Moved by the session's process to {{name}}",
        at: "{{why}} · {{time}}",
      },
    },
    settings: {
      title: "Project settings",
      dialogDescription: "Settings of {{project}}.",
      pages: "Pages",
      sections: {
        worktrees: "Worktrees",
        artifacts: "Artifacts",
        run: "Run",
        trust: "Trust",
      },
      description: "How new sessions of {{project}} start.",
      mode: "Worktree for new sessions",
      modes: {
        off: "Off",
        create: "Always create one",
        ask: "Ask each time",
      },
      modeHints: {
        off: "Sessions start at the project root.",
        create: "Each new session gets its own worktree under .claude/worktrees/, on a new branch.",
        ask: "The New session dialog offers to create one.",
      },
      template: "Worktree name",
      templateHint: "Text plus {session} (the session's name) and {provider} (claude or codex).",
      invalidTemplate: "The name template can only have text, {session} and {provider} (letters, digits, -, _ and .).",
      save: "Save",
      saving: "Saving…",
      cancel: "Cancel",
    },
    dialog: {
      create: "Create a worktree",
      createHint: "Starts the session in a new worktree under .claude/worktrees/, on a new branch.",
      always: "This project creates a worktree for every new session.",
      name: "Worktree name",
      namePlaceholder: "From the session's name",
    },
    session: {
      worksIn: "Works in {{name}}",
      workedIn: "Worked in {{name}}",
    },
    agent: {
      worksIn: "Works in {{name}}",
    },
    moved: {
      keptUnsaved: "{{name}} has unsaved changes, so it stays open in {{folder}}.",
    },
  },
} as const;
