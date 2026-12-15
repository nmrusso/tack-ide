# m17-run-preview — feature notes

## T0 spike — embedded preview on Tauri 2 / Linux (WebKitGTK)

Ran a throwaway Tauri app with the workspace's exact lockfile (tauri 2.13.1, tauri-runtime-wry 2.14.0,
wry 0.58.2, webkit2gtk 3.1.0 / WebKitGTK 2.52). It ran under Xvfb with real X input (XTest), at scale 1
and at `GDK_SCALE=2`. The app shape matched ours: a `main` window from the config, React-like DOM, and
the same CSP and capability layout.

### Decision: a child webview in the main window

| Option | Result |
| --- | --- |
| **Child webview** (`Window::add_child` + `WebviewBuilder`) | **Chosen.** Placed at the DOM rect of a pane, it follows resizes, gets real focus and keyboard input, supports a native snapshot, an injected script, its own profile and native navigation. |
| Separate window (`WebviewWindowBuilder`) | Works, but it can't dock into dockview or follow the session's pane, and the WM controls stacking. Keep only as a "pop out" later. |
| iframe (+ proxy) | Loads once the CSP has `frame-src http://localhost:*`. But the page is cross-origin (`contentDocument` is `null`), so no picking or capture. A same-origin proxy breaks HMR websockets, absolute URLs, cookies and service workers. Rejected. |

### 1. Embedding

- **The `unstable` feature is required.** `Window::add_child`, `WebviewBuilder::new` (public) and
  `Manager::get_window` are all behind `tauri = { features = ["unstable"] }`.
- **Effect on the existing webview:** with `unstable`, the main webview is put into a `gtk::Fixed`
  container and auto-resized at 100% of the window. It renders, resizes and takes input exactly as
  before (01, 03).
- **Breaking change to handle:** `get_webview_window("main")` returns **`None` while a child webview
  exists**. It becomes `Some` again once the child closes. `focus_main_window`
  (`apps/desktop/src-tauri/src/lib.rs`) must switch to `get_window("main")`. Any other
  `WebviewWindow` lookup must use `get_window`/`get_webview` too.
- **Positioning:** the UI reports `getBoundingClientRect()` of the pane's slot (CSS px = logical px at
  zoom 1, also at `GDK_SCALE=2`). Rust calls `webview.set_bounds(Rect{LogicalPosition, LogicalSize})`.
  Use no `auto_resize`, because it scales by window ratio, not by layout. A `ResizeObserver` on the slot
  plus `window.resize` re-sent the rect after a window resize, and the child followed (03).
- **Focus and keyboard:** a click in the preview focuses it and typed text lands in the page. A click
  back in the app moves focus back (04). Because the preview is a separate GTK widget, **the app's
  shortcuts don't fire while the preview has focus**: `Ctrl+Shift+K` was not seen by the main DOM.
  - Fix that worked: `connect_key_press_event` on the preview's native widget sees the real key.
    The page can't synthesize these events. Forward only registry accelerators to the UI.
  - Caveat: the signal fires twice per press (WebKit re-emits unhandled keys), so dedupe by event time.
- **Overlays:** the native view sits **above all app DOM**. A dialog at `z-index: 100` was drawn under
  the preview (10). Menus, the palette, dialogs, toasts and dockview drop zones that overlap the pane
  must hide the child, or show a snapshot image in its place while they are open (10-hidden).
- **Several previews:** two children (one per worktree) at once worked. Show or hide them per context
  with `hide()`/`show()`; hidden ones keep their state.

### 2. Picker script and IPC back

- `WebviewBuilder::initialization_script(PICKER)` runs in the main frame before the page's scripts.
  - Hover draws a fixed overlay with `tag#id.classes  W×H` (05).
  - A click is swallowed in the capture phase (the page's handler did not run).
  - `Esc` leaves the mode. The payload carries selector, tag, id, classes, rect, text, URL, `dpr` and
    source (when known).
  - The overlay is hidden for two animation frames before the pick is sent, so the native capture is
    clean (06-pick).
- **IPC from a remote origin:** Tauri injects `__TAURI_INTERNALS__` into the preview too. Any call from
  a non-local origin goes through the ACL. The minimal channel that worked:
  - an **inlined plugin** `preview` with one command `pick`, declared in `build.rs` with
    `InlinedPlugin::new().commands(&["pick"])`, which generates `preview:allow-pick`;
  - a capability scoped to the preview webview labels and to loopback origins.

  This leaves the app's own commands untouched. An app ACL manifest would force a permission entry
  for every app command.

  ```rust
  // build.rs
  tauri_build::try_build(tauri_build::Attributes::new()
      .plugin("preview", tauri_build::InlinedPlugin::new().commands(&["pick"]))).expect("tauri build");
  ```
  ```json
  { "identifier": "preview", "webviews": ["preview-*"],
    "remote": { "urls": ["http://localhost:*", "http://127.0.0.1:*"] },
    "permissions": ["preview:allow-pick"] }
  ```
  ```rust
  #[tauri::command]
  fn pick<R: Runtime>(app: AppHandle<R>, webview: Webview<R>, payload: serde_json::Value) { /* … */ }
  // registered as: plugin::Builder::new("preview").invoke_handler(generate_handler![pick]).build()
  // the label of `webview` tells which preview (worktree) sent it
  ```
- **Checked from the preview page** (all denied, 06-log):
  - app commands (`set_preview_bounds`, `trace`): "not allowed";
  - `plugin:event|emit` and `plugin:event|listen`: denied for the remote URL;
  - `plugin:window|close`: denied.

  So the page can't call our commands, can't listen to app events (terminal output and so on), and
  can't spoof events.
- **Security:**
  - Every script in the previewed app can call `preview|pick` with any payload. Treat the payload as
    untrusted text: validate it, cap its size, never take paths or images from it. The screenshot is
    taken natively by Rust.
  - Keep navigation on loopback. `on_navigation` returned `false` for `https://example.com/` and the
    preview stayed put. Send external links to the system browser.
  - **Dev-build caveat:** Tauri treats the `devUrl` origin (`http://localhost:1420`) as *local*. A
    preview of `:1420` inside a dev build would get `default.json` (it targets window `main`, and the
    child lives in `main`) plus every app command. Mitigations:
    - refuse to embed the app's own origin;
    - change `default.json` from `"windows": ["main"]` to `"webviews": ["main"]`.

    Release builds serve `tauri://localhost`, so they are not affected.
  - Shortcuts are forwarded from native GTK key events, not from page JS, so the page can't trigger
    app actions.

### 3. Native snapshot

- `with_webview` runs `webkit2gtk::WebViewExt::snapshot(SnapshotRegion::Visible | FullDocument, …)` on
  the GTK main thread. The callback converts the result to a cairo `ImageSurface`, then
  `gdk::pixbuf_get_from_surface(x, y, w, h)` crops it and `Pixbuf::save_to_bufferv("png")` encodes it.
  The result goes back over a channel. Results:
  - visible area, full document and region all work (07-*);
  - it also works **while the preview is hidden** (07-while-hidden);
  - an element capture is about 1–2 ms after the pick (06-pick).
- Surface pixels are **device pixels** (`GDK_SCALE=2`: 2008×1488 for a 1004×744 view, device_scale 1).
  Crop with `rect × devicePixelRatio`. This was verified sharp at 2× (scale2/06-pick).
- It must not block the main thread. Callers wait off-thread; in the real code, use an async command
  with a oneshot.

  ```rust
  fn snapshot<R: Runtime>(wv: &Webview<R>, region: Option<(i32, i32, i32, i32)>, full: bool) -> Result<Vec<u8>, String> {
      let (tx, rx) = std::sync::mpsc::channel();
      wv.with_webview(move |pv| {
          use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};
          let what = if full { SnapshotRegion::FullDocument } else { SnapshotRegion::Visible };
          pv.inner().snapshot(what, SnapshotOptions::NONE, None::<&webkit2gtk::gio::Cancellable>, move |res| {
              let out = res.map_err(|e| e.to_string()).and_then(|s| {
                  let img = cairo::ImageSurface::try_from(s).map_err(|_| "not an image surface".to_string())?;
                  let (x, y, w, h) = region.unwrap_or((0, 0, img.width(), img.height()));
                  let (w, h) = (w.min(img.width() - x), h.min(img.height() - y));
                  let pb = gdk::pixbuf_get_from_surface(&img, x, y, w, h).ok_or("no pixbuf")?;
                  pb.save_to_bufferv("png", &[]).map_err(|e| e.to_string())
              });
              let _ = tx.send(out);
          });
      }).map_err(|e| e.to_string())?;
      rx.recv_timeout(std::time::Duration::from_secs(10)).map_err(|e| e.to_string())?
  }
  ```

### 4. Navigation and isolation

- **Navigation:**
  - Tauri gives `url()`, `navigate()` and `reload()`. Back and forward come from webkit `go_back()` and
    `go_forward()` (`can_go_back()` also works) via `with_webview`, or from `eval("history.back()")`.
    All of them worked (08).
  - `url()` reflects `pushState`, but no Tauri callback fires for it. Keep the URL bar in sync with
    webkit `connect_uri_notify`: it fired for links, `pushState`, back and forward.
  - `notify::uri` briefly reports a URL that `on_navigation` then blocks, so re-read it on
    `on_page_load(Finished)`.
  - Use `on_document_title_changed` for the tab title, and `on_new_window` to deny new windows or send
    them to the browser.
- **Isolation:**
  - `WebviewBuilder::data_directory(<app data>/preview/<worktree-id>)` gives each worktree its own
    cookies, localStorage and cache on disk (`cookies`, `localstorage`, `WebKitCache`…). The app's
    profile is not touched.
  - Preview B (own profile) saw `cookie=` empty. Preview C on B's port but with A's profile saw
    `who=a`, because **cookies are not port-scoped**. Without a profile per worktree, two worktrees on
    `:5173` and `:5174` would share login sessions.
  - `incognito(true)` is the no-disk alternative, but logins would not survive a restart.

### 5. React source location (research + one probe)

- **React ≤ 18:** `fiber._debugSource {fileName, lineNumber, columnNumber}` (from the Babel
  `jsx-source` transform in dev).
- **React 19:** `_debugSource` is gone (0 occurrences in react-dom 19.3.1). `jsxDEV` ignores `source`.
  Fibers carry `_debugStack` (an `Error`), `_debugOwner` and `_debugTask`.
  - Probe on our own UI (Vite dev, React 19.3) in the preview: the picker got
    `App@http://127.0.0.1:<port>/src/App.tsx:31:37` (14).
  - That is the **transformed** module position at the owner's JSX call site, not the source line.
    Map it through the module's inline source map (Vite serves it in dev). The granularity is the
    nearest element with a debug stack.
- **Other frameworks:**
  - **Build-plugin `data-*` attributes** (`code-inspector-plugin` → `data-insp-path="file:line:col"`,
    `vite-plugin-vue-inspector` → `data-v-inspector`) are exact, but they need the user's build
    config.
  - **Svelte dev:** `el.__svelte_meta.loc`.
  - **Vue:** `__vueParentComponent.type.__file` (file only).
- **Recommended order in the picker:**
  1. `data-*` attributes;
  2. Svelte meta;
  3. React 18 `_debugSource`;
  4. React 19 `_debugStack` + source map;
  5. selector only.

  The spike's picker already does steps 1–4 without the source-map step.
- Our own UI renders in the preview with "Backend unavailable": its `invoke` calls are denied, as
  intended.

### What T1/T2 take from this

- `tauri` gets `features = ["unstable"]`. On Linux targets only, add direct deps for the snapshot:
  `webkit2gtk = "=3.1"` (`v2_40`), `gdk = "0.19"`, `gdk-pixbuf = "0.22"`, `cairo-rs = "0.22"`, and
  `gtk = "0.19"` for the key-press hook. All are already in `Cargo.lock` transitively; none is new to
  the tree.
- The preview webview is Tauri-bound: create, bounds, show/hide, navigate, snapshot and key forwarding
  live in the runs module's presentation gateway or the composition root. Application sees a port for
  "capture PNG of preview X (region)".
- UI contract:
  - `set_preview_bounds(label, rect)` on every `ResizeObserver` and pane change;
  - `hide` while overlays or drag are active;
  - an event per pick (`from` = preview label → worktree);
  - an event per URL/title change;
  - Escape and shortcut forwarding from the native key hook.
- `get_webview_window("main")` → `get_window("main")`. Scope `default.json` to `"webviews": ["main"]`.

### Risks

- `unstable` API: it can change in minor Tauri releases. Pin `tauri` and re-run this spike on upgrades.
- Only tested on X11 (Xvfb, software GL). Wayland (CSD offsets in the `gtk::Fixed`) and real GPU
  compositing are untested: verify on the user's session.
- Overlays: every popover, dialog or drag over the preview pane needs the hide (or snapshot
  placeholder) dance. Easy to miss, and it's a UX bug when missed.
- Focus: app shortcuts and `Esc` depend on the native key hook (it fires twice per press). When the
  app pane has focus, `Esc` for picking must go through the app's registry and then `eval` the stop.
- Dev-build only: previewing the app's own `devUrl` origin grants it app commands unless it is
  refused or `default.json` is scoped to the `main` webview.
- Memory (not measured): each preview is likely its own WebKit web process. Close previews of
  inactive runs.
- React 19 source location is only best effort (transformed positions plus a source map).

### Evidence

Screenshots taken during the spike, not kept in the repository:

- `01-app-only`, `02-child-webview`, `03-resized`: embedding and resize.
- `04-focus-keyboard`: focus moves between preview and app.
- `05-picker-hover`, `06-pick-element-snapshot`, `06-picked-app-log`: picking, pick capture, ACL
  results.
- `07-snapshot-{visible,fulldoc,region,while-hidden}`: native captures.
- `08-navigation`: navigation controls.
- `09-isolation-b`: separate profile per worktree.
- `10-dialog-under-child`, `10-dialog-child-hidden`: the overlay problem and the hide fix.
- `11-iframe`: the iframe alternative.
- `12-child-closed`: after closing the child.
- `13-separate-window`: the separate-window alternative.
- `14-react19-app`: our own UI inside the preview.

The spike's source (a small Tauri app, its injected picker script and a run script) was not kept either.
