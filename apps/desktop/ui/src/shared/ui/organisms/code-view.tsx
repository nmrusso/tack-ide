import { Compartment, EditorState, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { useEffect, useRef } from "react";
import { cn } from "@/shared/lib/utils";
import { baseExtensions, languageForFile } from "@/shared/lib/codemirror/setup";

const NO_EXTENSIONS: readonly Extension[] = [];

interface CodeViewProps {
  /** The document. Only read when the view starts or `docKey` changes (the view owns it in between). */
  doc: string;
  /** Change it to replace the document (a reload from disk): undo history starts over. */
  docKey: string | number;
  /** Picks the language (`main.rs`, `Dockerfile`). */
  fileName: string;
  onChange?: (doc: string) => void;
  readOnly?: boolean;
  /** More extensions (the LSP client plugs in here). Reconfigured when the array changes. */
  extensions?: readonly Extension[];
  /** Receives the view when it starts (and `null` when it ends): focus, tests, integrations. */
  onView?: (view: EditorView | null) => void;
  /** Accessible name of the editing area. */
  label: string;
  className?: string;
}

/**
 * One CodeMirror 6 editor on a plain string, with the app theme and the file's language (loaded on
 * demand). Keymaps, language intelligence and the rest come in through `extensions`.
 */
export function CodeView({
  doc,
  docKey,
  fileName,
  onChange,
  readOnly = false,
  extensions = NO_EXTENSIONS,
  onView,
  label,
  className,
}: CodeViewProps) {
  const hostRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<EditorView | null>(null);
  const compartments = useRef({
    language: new Compartment(),
    extra: new Compartment(),
    readOnly: new Compartment(),
  });
  const latest = useRef({ doc, onChange, extensions, readOnly, label, onView });
  useEffect(() => {
    latest.current = { doc, onChange, extensions, readOnly, label, onView };
  });

  // One view per mount; a new `docKey` gives it a fresh state with the new document.
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const { language, extra, readOnly: readOnlyCompartment } = compartments.current;
    const current = latest.current;
    const state = EditorState.create({
      doc: current.doc,
      extensions: [
        baseExtensions,
        language.of([]),
        extra.of([...current.extensions]),
        readOnlyCompartment.of([EditorState.readOnly.of(current.readOnly), EditorView.editable.of(!current.readOnly)]),
        EditorView.contentAttributes.of({ "aria-label": current.label }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) latest.current.onChange?.(update.state.doc.toString());
        }),
      ],
    });
    const view = new EditorView({ state, parent: host });
    viewRef.current = view;
    current.onView?.(view);

    let cancelled = false;
    const description = languageForFile(fileName);
    description?.load().then(
      (support) => {
        if (!cancelled) view.dispatch({ effects: language.reconfigure(support) });
      },
      (error: unknown) => {
        console.warn("cannot load the editor language", error);
      },
    );
    return () => {
      cancelled = true;
      view.destroy();
      viewRef.current = null;
      latest.current.onView?.(null);
    };
  }, [docKey, fileName]);

  useEffect(() => {
    viewRef.current?.dispatch({ effects: compartments.current.extra.reconfigure([...extensions]) });
  }, [extensions]);

  useEffect(() => {
    viewRef.current?.dispatch({
      effects: compartments.current.readOnly.reconfigure([
        EditorState.readOnly.of(readOnly),
        EditorView.editable.of(!readOnly),
      ]),
    });
  }, [readOnly]);

  return <div ref={hostRef} className={cn("min-h-0 overflow-hidden", className)} />;
}
