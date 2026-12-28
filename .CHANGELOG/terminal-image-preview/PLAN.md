# Image preview over the terminal

Goal: resting the mouse on an image's path in a session's terminal shows the image, without a click.
Doc refs: TECHNICAL.md §3.5 (Documents), §5 (Paths printed as plain text are links; Documents; UI rules)

## Acceptance
- [x] P1 Given the path of a png, jpg, jpeg, gif or webp in a session's terminal (plain text, a hyperlink the program wrote, or cut over several rows), When the mouse rests on it for 300 ms, Then the image floats beside the mouse, whole and in proportion, inside the window.
- [x] P2 Given a relative, `~/` or absolute path, inside or outside the project, When the mouse rests on it, Then the same file a click would open is the one shown.
- [x] P3 Given an image shown, When the mouse leaves the path, a key is pressed, the wheel turns, a button goes down, the window loses the focus or the terminal is hidden, Then it goes away, and an answer that arrives later shows nothing.
- [x] P4 Given an image shown, When the CLI redraws the rows under the mouse and the same path is still there, Then it stays, without a flicker and without being read again.
- [x] P5 Given an image shown, When the user clicks the path or types, Then the click opens it as today and the keys reach the terminal: the preview takes neither the mouse nor the focus.
- [x] P6 Given a path that is no image by its extension, When the mouse rests on it, Then nothing is asked of the backend. Given one that is missing, is not an image inside, or is too large to read or draw, Then nothing shows and nothing is said.
- [x] P7 Given a path the mouse rested on and nobody clicked, When the session's documents are listed or that path is read as a document, Then it is not among them and it is refused, as before.
- [x] P8 Given a path of the network, of `/proc` or `/sys`, a folder, a pipe or a device, When its preview is asked for, Then the backend gives nothing and opens none of them; whatever is asked, only a picture's content ever comes back, never text.

## Tasks
- [x] T1 Read the image at a printed path — agent: rust-feature-builder
  - Scope: `crates/documents`: `PreviewPrintedImageQuery { session_id, path }` and its handler, `FileFinder`, `wiring`, `lib.rs`, the Tauri command `preview_printed_image`; its registration in `apps/desktop/src-tauri/src/bindings.rs`; the generated `bindings.ts`; TECHNICAL.md §3.5 Documents. P7, P8 and the backend of P2, P6
  - Contract produced: `previewPrintedImage({ sessionId, path }) -> string | null`, the image as a data URL. `null` when there is no picture to show (missing, not a regular file, refused path, not an image by the name it resolves to or by its first bytes, too large). An error only for a bad id, a session that is not there or a file that cannot be read
  - Reuse: the spellings, folders and refusals of a click (`FileFinder::clicked`; a network path is refused before the disk is asked) and `DocumentReader`. It records nothing, publishes nothing, and `DocumentRecords` is not used
  - Depends on: —
  - Done when: tests for its lines (`tests/application/preview_printed_image.rs`, one in `tests/infrastructure/real_modules.rs` with a text file named `.png` and a link named `.png` to a text file); gate green
- [x] T2 Say which path the mouse is on — agent: ui-feature-builder
  - Scope: ui feature `terminals`, `adapters/xtermFactory.ts` only. The terminal's half of P1, P4
  - Contract produced: two bubbling events on the terminal's element, for both kinds of link and never for a web address: `terminal-file-hover` with detail `{ uri }` (the text a click would send) and `terminal-file-leave`. `terminal-file` (the click) does not change
  - Depends on: — (parallel with T1)
  - Done when: tests with the real xterm (`adapters/xtermLinks.test.ts`): plain, OSC 8, cut over rows, web address; gate green
- [x] T3 Show the image — agent: ui-feature-builder
  - Scope: ui feature `documents` (adapter call and its fake, a component `PrintedImagePreview` exported by `index.ts`, `shrinkImage` with the box as a parameter), `sessions` (`SessionPane` mounts it over its terminal), the demo backend (`demo/backend/refusals.ts` or its documents content), TECHNICAL.md §5. P1–P6
  - Rules: drawn in the body, not in the pane (which clips it); `pointer-events: none`, never focused, `aria-hidden` (the path is already text). At most 480×320 on screen and never larger than the image, below the mouse or above it when it does not fit. A leave followed at once by a hover of the same path is a redraw of xterm's (`Linkifier` clears and asks again): it waits a moment before hiding. One read at a time, for the last path only. `shrinkImage` keeps the 50 megapixel limit and only the small copy stays; no cache: a file written again shows as it is now
  - Depends on: T1, T2
  - Done when: tests for its lines; TECHNICAL.md §5; gate green; checked in the real app in both themes (done with a stand-in CLI that redraws; with Claude Code itself it is still to be tried)
- [x] T4 Review of the diff, full gate — agent: arch-reviewer
  - Depends on: T1–T3
