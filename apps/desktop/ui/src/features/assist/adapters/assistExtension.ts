import { Prec, StateEffect, StateField, type EditorState, type Extension, type Range } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";

/** Where the assistant's widget sits in a document: the range a result replaces (empty: the cursor). */
export interface AssistAnchor {
  /** The store session it shows (a new session gets a new widget). */
  key: number;
  from: number;
  to: number;
  /** Mark the range as removed (an Edit result is shown); else as the target. */
  removed: boolean;
}

/** The element the assistant's React content renders into, while its widget is in the editor. */
export class AssistHost {
  private element: HTMLElement | null = null;
  private readonly listeners = new Set<() => void>();

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  readonly current = (): HTMLElement | null => this.element;

  mount(element: HTMLElement): void {
    this.element = element;
    this.notify();
  }

  release(element: HTMLElement): void {
    if (this.element !== element) return;
    this.element = null;
    this.notify();
  }

  private notify(): void {
    for (const listener of this.listeners) listener();
  }
}

/** Shows the widget on a range (replacing any). */
export const showAssist = StateEffect.define<Omit<AssistAnchor, "removed">>();
/** Marks the range removed (an Edit result) or back to the target. */
export const markAssistRemoved = StateEffect.define<boolean>();
/** Removes the widget. */
export const hideAssist = StateEffect.define();

const resizeObservers = new WeakMap<HTMLElement, ResizeObserver>();

class AssistWidget extends WidgetType {
  constructor(
    readonly key: number,
    readonly host: AssistHost,
  ) {
    super();
  }

  override eq(other: AssistWidget): boolean {
    return other.key === this.key && other.host === this.host;
  }

  toDOM(view: EditorView): HTMLElement {
    const element = document.createElement("div");
    element.className = "cm-assist-widget";
    // As wide as the visible code (not the longest line), and in view when scrolled sideways.
    const fit = () => {
      view.requestMeasure({
        read: () => {
          const gutters = view.dom.querySelector<HTMLElement>(".cm-gutters")?.offsetWidth ?? 0;
          return { left: gutters, width: view.scrollDOM.clientWidth - gutters };
        },
        write: ({ left, width }) => {
          if (width <= 0) return;
          element.style.left = `${left}px`;
          element.style.width = `${width}px`;
        },
      });
    };
    fit();
    // Its content changes size after the editor measured it; the editor changes width with its pane.
    if (typeof ResizeObserver !== "undefined") {
      const observer = new ResizeObserver(() => {
        view.requestMeasure();
        fit();
      });
      observer.observe(element);
      observer.observe(view.scrollDOM);
      resizeObservers.set(element, observer);
    }
    this.host.mount(element);
    return element;
  }

  override destroy(element: HTMLElement): void {
    resizeObservers.get(element)?.disconnect();
    resizeObservers.delete(element);
    this.host.release(element);
  }

  /** A form: it handles its own events; the editor stays out of them. */
  override ignoreEvent(): boolean {
    return true;
  }

  override get estimatedHeight(): number {
    return 96;
  }
}

const targetLine = Decoration.line({ class: "cm-assist-target" });
const removedLine = Decoration.line({ class: "cm-assist-removed" });

function decorationsOf(state: EditorState, anchor: AssistAnchor, host: AssistHost): DecorationSet {
  const { doc } = state;
  const ranges: Range<Decoration>[] = [];
  const last = doc.lineAt(anchor.to);
  if (anchor.from < anchor.to) {
    const mark = anchor.removed ? removedLine : targetLine;
    for (let n = doc.lineAt(anchor.from).number; n <= last.number; n += 1) ranges.push(mark.range(doc.line(n).from));
  }
  ranges.push(Decoration.widget({ widget: new AssistWidget(anchor.key, host), block: true, side: 1 }).range(last.to));
  return Decoration.set(ranges, true);
}

const assistTheme = EditorView.baseTheme({
  // Over the active line's background.
  ".cm-line.cm-assist-target": { backgroundColor: "color-mix(in oklch, var(--ring) 14%, transparent)" },
  ".cm-line.cm-assist-removed": {
    backgroundColor: "color-mix(in oklch, var(--git-deleted) 20%, transparent)",
    textDecoration: "line-through",
    textDecorationColor: "color-mix(in oklch, var(--git-deleted) 70%, transparent)",
  },
  ".cm-assist-widget": { position: "sticky", boxSizing: "border-box", padding: "4px 8px 6px", cursor: "auto" },
});

/** One field per editor: the anchor, mapped through edits, and its decorations. */
function anchorField(host: AssistHost) {
  return StateField.define<{ anchor: AssistAnchor | null; decorations: DecorationSet }>({
    create: () => ({ anchor: null, decorations: Decoration.none }),
    update(value, tr) {
      let anchor = value.anchor;
      if (anchor && tr.docChanged) {
        const from = tr.changes.mapPos(anchor.from, anchor.from === anchor.to ? -1 : 1);
        anchor = { ...anchor, from, to: Math.max(from, tr.changes.mapPos(anchor.to, -1)) };
      }
      for (const effect of tr.effects) {
        if (effect.is(showAssist)) anchor = { ...effect.value, removed: false };
        else if (effect.is(markAssistRemoved) && anchor) anchor = { ...anchor, removed: effect.value };
        else if (effect.is(hideAssist)) anchor = null;
      }
      if (anchor === value.anchor) return value;
      return { anchor, decorations: anchor ? decorationsOf(tr.state, anchor, host) : Decoration.none };
    },
    provide: (field) => EditorView.decorations.from(field, (value) => value.decorations),
  });
}

type AnchorField = ReturnType<typeof anchorField>;
const fields = new WeakMap<AssistHost, AnchorField>();

/** The widget's anchor in `state` (mapped through every edit since), or `null`. */
export function assistAnchor(state: EditorState, host: AssistHost): AssistAnchor | null {
  const field = fields.get(host);
  return field ? (state.field(field, false)?.anchor ?? null) : null;
}

/**
 * The assistant in one editor: its widget (a block under the target's last line, where `host`'s
 * content renders), the target or removed lines marked, and its keys — `onKey` runs before
 * CodeMirror's own keymap and returns whether it handled the key.
 */
export function assistExtension(host: AssistHost, onKey: (event: KeyboardEvent, view: EditorView) => boolean): Extension {
  // One field per host, even when this runs twice for it (StrictMode initializers).
  const field = fields.get(host) ?? anchorField(host);
  fields.set(host, field);
  return [
    field,
    assistTheme,
    Prec.highest(
      EditorView.domEventHandlers({
        keydown: (event, view) => {
          if (event.defaultPrevented || event.isComposing) return false;
          if (!onKey(event, view)) return false;
          event.preventDefault();
          return true;
        },
      }),
    ),
  ];
}
