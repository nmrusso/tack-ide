import { useCallback, useEffect, useState, type FocusEvent, type RefObject } from "react";

/**
 * The entries of a virtualized list that stay drawn wherever it scrolls, by key: the one holding the
 * keyboard (its focus would be lost with it), and those between the two ends of a text selection
 * inside the list (the selection would collapse). `null` when there is none.
 */
export interface KeptEntries {
  focused: string | null;
  selected: readonly [string, string] | null;
}

const NONE: KeptEntries = { focused: null, selected: null };

/** The key of the list entry (`[data-key]`) holding `node`, when it is one of `list`'s. */
function entryKeyOf(list: HTMLElement, node: Node | null): string | null {
  const element = node instanceof Element ? node : (node?.parentElement ?? null);
  const entry = element?.closest<HTMLElement>("[data-key]");
  return entry && list.contains(entry) ? (entry.dataset.key ?? null) : null;
}

/**
 * Follows which entries of `list` hold the keyboard or a text selection. Spread `onFocus` and
 * `onBlur` on the list; a selection with only one end in the list keeps that end's entry.
 */
export function useKeptEntries(list: RefObject<HTMLElement | null>) {
  const [kept, setKept] = useState<KeptEntries>(NONE);

  const onFocus = useCallback(
    (event: FocusEvent) => {
      const element = list.current;
      if (!element) return;
      const focused = entryKeyOf(element, event.target);
      setKept((now) => (now.focused === focused ? now : { ...now, focused }));
    },
    [list],
  );

  const onBlur = useCallback(
    (event: FocusEvent) => {
      const element = list.current;
      if (!element || (event.relatedTarget instanceof Node && element.contains(event.relatedTarget))) return;
      setKept((now) => (now.focused === null ? now : { ...now, focused: null }));
    },
    [list],
  );

  useEffect(() => {
    const onSelectionChange = () => {
      const element = list.current;
      const selection = document.getSelection();
      if (!element || !selection) return;
      const anchor = entryKeyOf(element, selection.anchorNode);
      const focus = entryKeyOf(element, selection.focusNode);
      const first = anchor ?? focus;
      const selected = selection.isCollapsed || first === null ? null : ([first, focus ?? first] as const);
      setKept((now) =>
        now.selected?.[0] === selected?.[0] && now.selected?.[1] === selected?.[1] ? now : { ...now, selected },
      );
    };
    document.addEventListener("selectionchange", onSelectionChange);
    return () => {
      document.removeEventListener("selectionchange", onSelectionChange);
    };
  }, [list]);

  return { kept, onFocus, onBlur };
}
