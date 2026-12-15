# M6 — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | domain | LanguageId trimmed/lowercased, invalid ids rejected; ServerRoot and DocumentPath absolute only | `crates/language/src/domain/model/{language_id,server_root,document_path}.rs` |
| S2 | domain | Catalog defaults cover §3.5 with install commands; an added server takes over its languages | `crates/language/src/domain/model/language_server_catalog.rs` |
| S3 | domain | Never unused with a document open; unused a grace after the last close; reopening cancels; after a reload, documents not reopened are dropped at their deadline and count as closed then; LRU picks the least recently used; limits default 30 s / 6 | `crates/language/src/domain/model/{language_server,language_server_limits}.rs` |
| S4 | domain | Handshake: first `initialize` forwarded and its result remembered; a repeated one answered locally with its own id, its `initialized` dropped | `crates/language/src/domain/model/handshake.rs` |
| S5 | application | Open: installed → started once per (root, server) with the document registered; ts/tsx share it; same document once; missing → notInstalled with install command; unknown language → unsupported; bad input rejected; failed start not kept; LRU stop at the limit (open, close and send count as use) | `crates/language/tests/application/open_language_document.rs` |
| S6 | application | Close: one of several keeps the server; the last one stops it after the grace; reopening within the grace cancels; unknown document/server is a no-op; bad input rejected | `crates/language/tests/application/close_language_document.rs` |
| S7 | application | Job: a server with open documents never stops for inactivity; only servers whose grace ran out stop | `crates/language/tests/application/stop_unused_language_servers.rs` |
| S8 | application | Reload: reopened documents stay, the others are dropped after the grace; a server with none reopened stops one grace later; a reload alone stops nothing | `crates/language/tests/application/expire_language_documents.rs` |
| S9 | application | Connect: the client gets the server's messages; messages before any client are dropped; reconnecting moves the server; unknown/malformed id rejected | `crates/language/tests/application/connect_language_server.rs` |
| S10 | application | Send: forwarded unchanged and in order; reconnect answered without a second handshake; sending counts as use; unknown/malformed id rejected | `crates/language/tests/application/send_to_language_server.rs` |
| S11 | application | Stop / stop all / exit: `shutdown` + `exit` then process end (also with open documents); the editor sees only the exit; a server that exits by itself is reported and forgotten; list shows live servers with their documents | `crates/language/tests/application/{stop_language_server,stop_all_language_servers,server_exit,list_language_servers}.rs` |
| S12 | infra | Fake server: initialize round-trip, runs in the root with its args, framing (burst, split, `Content-Type`, UTF-8 byte lengths), reconnect without second handshake, crash reported, missing program → notInstalled | `crates/language/tests/infrastructure/real_server.rs` |
| S13 | infra | Fake server: stop is polite (`shutdown`, `exit`); closing the last document stops it after the grace (job); an open document keeps it alive across many job runs; stop all kills a server that ignores exit and its helpers; a server's helpers die with it | `crates/language/tests/infrastructure/lifecycle.rs` |
| S14 | integration | Commands reachable through the invoke handler (open, connect with a `Channel`, send, close, stop, list); missing server reported; errors typed | `apps/desktop/src-tauri/tests/language_commands.rs` |
| S15 | integration | Closing the app stops every language server and its helpers | `apps/desktop/src-tauri/tests/language_shutdown.rs` |
| S17 | ui | Path → LSP language id for every §3.5 language (ts/tsx/js/jsx, rust, php, python, sql, json/jsonc, css/scss, html, yaml, shellscript, markdown); case-insensitive; `null` for unknown files | `apps/desktop/ui/src/language/components/languageIds.test.ts` |
| S18 | ui | Api: open/close with the same path, connect forwards the channel, send, typed errors; transport passes sends out and server messages in, in order | `apps/desktop/ui/src/language/api/languageApi.test.ts` |
| S19 | ui | Editor (fake backend): `initialize` → `initialized` → `didOpen` with the root URI; hover tooltip; diagnostics rendered; `F12` (registry) jumps to the definition; completion while typing; phrases translated; no language / not installed → `[]` + notice | `apps/desktop/ui/src/language/components/languageExtensions.test.ts` |
| S20 | ui | Connections (fake backend): ts/tsx share one client, one handshake, one connect; each root its own; webview reload reattaches to the running server; after an exit the next use opens the documents again, redoes the handshake, reopens every document and replays the pending request; nothing restarts without use or when the last editor closes; closing an editor closes its document; notice recorded / cleared / unsupported; backend rejection → no plugin | `apps/desktop/ui/src/language/store/languageConnections.test.ts` |
| S21 | ui | Missing-server notice: program + install command, copy button (clipboard, never runs it), dismiss sticks, nothing for other languages/roots/unsupported, Spanish | `apps/desktop/ui/src/language/components/MissingLanguageServerNotice.test.tsx` |
| S22 | ui | Definition / references / close-references keys live in the shortcut registry (editor scope) with en/es labels | `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.ts` |
| S16 | gate | `arch-check` green | — |

## Coverage Notes
No real language server is ever started by tests: `crates/language/tests/infrastructure/fixtures/fake_lsp.py`
(python3) stands in for them. The page-load hook that runs `ExpireLanguageDocuments` is a one-line
dispatch in the composition root; the use case itself is covered by S3/S8 (the mock runtime fires no
page loads).

UI tests drive `@codemirror/lsp-client` through `FakeLanguageBackend` (`src/language/store/languageBackend.fake.ts`),
an in-memory bridge with scripted servers; jsdom has no layout, so `stubTextLayout()` stubs `Range` geometry and the
hover test stubs the view's coordinates.
