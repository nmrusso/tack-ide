# Tests

## Test Scenarios
- S1 / P1 (UI, real xterm) a plain, an OSC 8 and a cut path say their hover and leave with the whole text; a web address does not. (UI) after 300 ms the image shows; it stays inside the window at its edges
- S2 / P2 (Rust application) relative to the session's folders, `~/`, absolute and `:line` spellings resolve to the file `record_printed_path` gives
- S3 / P3 (UI) each way out hides it; leaving before 300 ms reads nothing; an answer after leaving, or for the path before, shows nothing
- S4 / P4 (UI) leave and hover of the same path at once: still there, one read. (UI, real xterm) a redraw of the row gives that pair
- S5 / P5 (UI) the preview takes no pointer events nor the focus; a click still calls `openPrintedPath`
- S6 / P6 (UI) no call for `a.rs` or `a.pdf`; nothing shown nor said for `null`, an error or a picture over 50 megapixels. (Rust application) `null` for a missing file and one too large
- S7 / P7 (Rust application) after a preview the list is the same, no event is published and `read_document` answers `NotRecorded`
- S8 / P8 (Rust application) network, `/proc`, folder and pipe give `null`, the network one without asking the disk; (Rust infrastructure) a text file named `.png` and a link `.png` to a text file give `null`

## Test Files
Rust in `crates/documents/tests/`, UI in `apps/desktop/ui/src/features/`.
- S1: `terminals/adapters/xtermLinks.test.ts` (the events); `documents/ui/components/PrintedImagePreview.test.tsx` (the wait, the
  window's edges); `documents/domain/printedImage.test.ts` (its place); `documents/adapters/thumbnail.test.ts` (the copy's size);
  `PrintedImagePreview.test.tsx` (a native preview under it hides)
- S2: `application/preview_printed_image.rs`; `PrintedImagePreview.test.tsx` and `SessionPane.test.tsx` (a session in a worktree)
- S3: `PrintedImagePreview.test.tsx`; `sessions/ui/components/SessionPane.test.tsx` (the session's project hidden)
- S4: `PrintedImagePreview.test.tsx`; `xtermLinks.test.ts` (the real pair)
- S5: `PrintedImagePreview.test.tsx`; `SessionPane.test.tsx` (the click)
- S6: `PrintedImagePreview.test.tsx`; `printedImage.test.ts` (the extensions, compared with `DocumentKind`); `thumbnail.test.ts`
  (50 megapixels); `application/preview_printed_image.rs`
- S7: `application/preview_printed_image.rs`
- S8: `application/preview_printed_image.rs`; `infrastructure/real_modules.rs`

## Coverage Notes
- jsdom draws nothing: `shrinkImage` is faked in component tests and has its own (`adapters/thumbnail.test.ts`).
- That it does not flicker while Claude Code works is checked by hand in the real app (T3).
