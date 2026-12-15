// Injected by the app into every preview webview (main frame only) before the page's own
// scripts. Two modes, started and stopped by the app (`__tackPicker.start("element" |
// "region")`, `.stop()`):
// - element: hovering outlines an element, a click marks it (the click never reaches the page);
// - region: dragging draws a rectangle, releasing marks it.
// Esc leaves either mode. A mark goes back through the one command previews may call
// (`plugin:preview|pick`); the app takes the screenshot itself, natively.
(() => {
  if (window.top !== window || window.__tackPicker) return;
  const send = (payload) =>
    window.__TAURI_INTERNALS__
      .invoke("plugin:preview|pick", { payload })
      .catch((error) => console.debug("pick refused", error));

  let mode = null;
  let box = null;
  let tag = null;
  let current = null;
  let dragFrom = null;

  const cssEscape = (s) => (window.CSS && CSS.escape ? CSS.escape(s) : s);
  const selectorOf = (el) => {
    const parts = [];
    for (let n = el; n && n.nodeType === 1 && parts.length < 5; n = n.parentElement) {
      if (n.id) {
        parts.unshift("#" + cssEscape(n.id));
        break;
      }
      let part = n.tagName.toLowerCase();
      const classes = [...n.classList].filter((c) => !c.startsWith("__tack")).slice(0, 2);
      if (classes.length) part += "." + classes.map(cssEscape).join(".");
      const parent = n.parentElement;
      if (parent) {
        const same = [...parent.children].filter((c) => c.tagName === n.tagName);
        if (same.length > 1) part += `:nth-of-type(${same.indexOf(n) + 1})`;
      }
      parts.unshift(part);
    }
    return parts.join(" > ");
  };

  // Best effort, dev builds only: data-* attributes of build plugins, Svelte, React 18, React 19.
  const sourceOf = (el) => {
    for (let n = el; n && n.nodeType === 1; n = n.parentElement) {
      const attr =
        n.getAttribute("data-insp-path") || // code-inspector-plugin: file:line:col
        n.getAttribute("data-v-inspector") || // vite-plugin-vue-inspector
        n.getAttribute("data-locator");
      if (attr) return { kind: "attr", value: attr };
      const svelte = n.__svelte_meta && n.__svelte_meta.loc;
      if (svelte) {
        return { kind: "svelte", value: `${svelte.file}:${svelte.line + 1}:${svelte.column + 1}` };
      }
      const key = Object.keys(n).find((k) => k.startsWith("__reactFiber$"));
      for (let f = key && n[key]; f; f = f.return) {
        if (f._debugSource) return { kind: "react18", value: f._debugSource };
        if (f._debugStack && f._debugStack.stack) {
          // React 19: the stack of the JSX call; frames point at the served (transformed) module.
          const frame = f._debugStack.stack
            .split("\n")
            .find(
              (l) =>
                /https?:\/\//.test(l) &&
                !/node_modules|react-dom|react\.development|jsx-dev-runtime/.test(l),
            );
          if (frame) return { kind: "react19-stack", value: frame.trim() };
        }
      }
    }
    return null;
  };

  const rectOf = (r) => ({ x: r.left, y: r.top, width: r.width, height: r.height });

  const describe = (el) => ({
    kind: "element",
    selector: selectorOf(el),
    tag: el.tagName.toLowerCase(),
    id: el.id || null,
    classes: [...el.classList],
    rect: rectOf(el.getBoundingClientRect()),
    text: (el.innerText || "").trim().slice(0, 200),
    url: location.href,
    source: sourceOf(el),
  });

  const ensureOverlay = () => {
    if (box && box.isConnected) return;
    box = document.createElement("div");
    box.className = "__tack-box";
    box.style.cssText =
      "position:fixed;pointer-events:none;z-index:2147483647;outline:2px solid #f43f5e;background:rgba(244,63,94,.15);display:none";
    tag = document.createElement("div");
    tag.className = "__tack-tag";
    tag.style.cssText =
      "position:fixed;pointer-events:none;z-index:2147483647;background:#111827;color:#fff;font:12px monospace;padding:2px 6px;border-radius:3px;display:none;white-space:nowrap";
    document.documentElement.append(box, tag);
  };

  const paint = (r, label) => {
    Object.assign(box.style, {
      display: "block",
      left: r.x + "px",
      top: r.y + "px",
      width: r.width + "px",
      height: r.height + "px",
    });
    tag.textContent = `${label}  ${Math.round(r.width)}×${Math.round(r.height)}`;
    Object.assign(tag.style, {
      display: "block",
      left: r.x + "px",
      top: Math.max(0, r.y - 20) + "px",
    });
  };

  const hideOverlay = () => {
    if (box) box.style.display = tag.style.display = "none";
  };

  // Two frames so the overlay is gone from the screen before the app's native capture.
  const sendClean = (payload) => {
    hideOverlay();
    requestAnimationFrame(() => requestAnimationFrame(() => send(payload)));
  };

  const dragRect = (e) => ({
    x: Math.min(dragFrom.x, e.clientX),
    y: Math.min(dragFrom.y, e.clientY),
    width: Math.abs(e.clientX - dragFrom.x),
    height: Math.abs(e.clientY - dragFrom.y),
  });

  const swallow = (e) => {
    if (!mode) return;
    e.preventDefault();
    e.stopPropagation();
    e.stopImmediatePropagation();
  };

  const onMove = (e) => {
    if (mode === "element") {
      const el = e.target;
      if (el === box || el === tag) return;
      current = el;
      const cls = el.classList.length ? "." + [...el.classList].join(".") : "";
      paint(rectOf(el.getBoundingClientRect()), `${el.tagName.toLowerCase()}${el.id ? "#" + el.id : ""}${cls}`);
    } else if (mode === "region" && dragFrom) {
      swallow(e);
      paint(dragRect(e), "");
    }
  };
  const onDown = (e) => {
    if (!mode) return;
    swallow(e);
    if (mode === "region" && e.button === 0) dragFrom = { x: e.clientX, y: e.clientY };
  };
  const onUp = (e) => {
    if (!mode) return;
    swallow(e);
    if (mode === "region" && dragFrom) {
      const rect = dragRect(e);
      dragFrom = null;
      if (rect.width < 4 || rect.height < 4) return hideOverlay();
      stop();
      sendClean({ kind: "region", rect, url: location.href });
    }
  };
  const onClick = (e) => {
    if (!mode) return;
    swallow(e);
    if (mode !== "element") return;
    const payload = describe(current || e.target);
    stop();
    sendClean(payload);
  };
  const onKey = (e) => {
    if (mode && e.key === "Escape") {
      swallow(e);
      stop();
      send({ kind: "cancel" });
    }
  };

  const start = (requested) => {
    ensureOverlay();
    mode = requested === "region" ? "region" : "element";
    dragFrom = null;
    document.documentElement.style.cursor = "crosshair";
  };
  const stop = () => {
    mode = null;
    dragFrom = null;
    current = null;
    hideOverlay();
    document.documentElement.style.cursor = "";
  };

  addEventListener("mousemove", onMove, true);
  addEventListener("mousedown", onDown, true);
  addEventListener("mouseup", onUp, true);
  for (const type of ["pointerdown", "pointerup", "dblclick", "contextmenu"]) {
    addEventListener(type, swallow, true);
  }
  addEventListener("click", onClick, true);
  addEventListener("keydown", onKey, true);

  // The page can neither replace it nor change what the app starts.
  Object.defineProperty(window, "__tackPicker", {
    value: Object.freeze({ start, stop, isActive: () => mode !== null }),
    writable: false,
    enumerable: false,
    configurable: false,
  });
})();
