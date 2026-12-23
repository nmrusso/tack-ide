import { Compartment, type Extension } from "@codemirror/state";
import { EditorView, ViewPlugin } from "@codemirror/view";
import { onColorSchemeChange, shownColorScheme, type ColorScheme } from "../colorScheme";

/**
 * An editor that follows the page's color scheme while it is open: CodeMirror's own light or dark
 * base styles, and what `extensionsOf` gives for each scheme. It is reconfigured, never made again, so
 * its text, undo history and scroll stay.
 */
export function followColorScheme(extensionsOf: (scheme: ColorScheme) => Extension = () => []): Extension {
  const compartment = new Compartment();
  const configured = (scheme: ColorScheme) => [EditorView.darkTheme.of(scheme === "dark"), extensionsOf(scheme)];
  const follower = ViewPlugin.define((view) => {
    let alive = true;
    const follow = () => {
      const scheme = shownColorScheme();
      if (!alive || view.state.facet(EditorView.darkTheme) === (scheme === "dark")) return;
      view.dispatch({ effects: compartment.reconfigure(configured(scheme)) });
    };
    const stop = onColorSchemeChange(follow);
    // The scheme may have changed since these extensions were made; a view being made takes no change.
    queueMicrotask(follow);
    return {
      destroy: () => {
        alive = false;
        stop();
      },
    };
  });
  return [compartment.of(configured(shownColorScheme())), follower];
}
