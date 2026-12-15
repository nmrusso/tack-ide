# M6 — LSP bridge

## Context
R16 asks for basic language intelligence in the editor (definition, references, hover, diagnostics,
completion) from open-source language servers that start on their own. The editor runs
`@codemirror/lsp-client`; Rust runs the servers and bridges their stdio JSON-RPC to it.

## Behavior
- Opening a file registers it with the backend (`openLanguageDocument`), which starts the server for its
  language in the session's root if none runs. One server runs per (root, server program): `.ts` and
  `.tsx` share `typescript-language-server`; each worktree gets its own.
- The editor connects one client per server (`connectLanguageServer`) with a Tauri `Channel`; the
  server's messages arrive there in order, ending with its exit. Messages go back with
  `sendToLanguageServer`. The bridge only adds/removes the `Content-Length` framing.
- Closing a file unregisters it (`closeLanguageDocument`). A server with open documents never stops for
  inactivity; after its last document closes it stops when a grace period (default 30 s) passes without
  a document being opened again.
- A webview reload makes every registered document provisional: the reloaded editor opens its documents
  again, and those it does not reopen within the grace are dropped (then the server follows the rule
  above).
- At most 6 servers (configurable) run at once; the least recently used (last document open/close,
  connection or message) stops first, even with documents open. Closing the app ends every server and
  the helpers it started.
- A missing server is reported with its program and install command; the app never installs it.
- The language → server map is configurable; defaults are TECHNICAL.md §3.5.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- Open documents are the source of truth for a server's lifetime, and they come from explicit commands:
  the bridge never reads `didOpen`/`didClose`.
- Opening a document and connecting a client are separate commands: the editor learns which server
  serves a document (ts/tsx share one) before creating its single client for that server.
- A webview reload is detected by the composition root's page-load hook (`ExpireLanguageDocuments`), so
  the UI only has to open its documents again; no call order is required.
- A document dropped after a reload counts as closed at the end of its grace; a server whose documents
  all lapse therefore stops one grace later.
- The bridge observes only the lifecycle: it remembers the `initialize` result so a reconnecting editor
  gets no second handshake, and it stops a server with `shutdown` + `exit`, closing stdin, then
  `SIGKILL` to its process group after 1 s. Servers run in their own process group; when a server exits,
  the helpers left in its group are killed too.
- What a server says before any client connects is dropped (servers speak after `initialize`, which
  the client sends once connected).
- The catalog, limits and check period come from `LanguageConfig` in `wiring`; Settings will feed it
  when that module exists.
