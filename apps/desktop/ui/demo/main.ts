/**
 * Demo mode's entry (`demo.html`): installs the scripted fake backend, then starts the real app
 * exactly as `src/app/main.tsx` does. Nothing in the app knows it runs in a demo.
 *
 * URL parameters: `?restore=0` starts with nothing to restore (no previous sessions); `?scene=focus`
 * starts calmer (one project, three sessions); `?scene=live` is the page's hero loop (four sessions
 * that replay their last turn once `__demo.startLive()` is called).
 */
import { installBackend } from "./backend/ipc";
import { createWorld } from "./backend/world";

const params = new URLSearchParams(window.location.search);
const scene = params.get("scene");
const world = createWorld({ restorable: params.get("restore") !== "0", autoRestore: false, focus: scene === "focus", live: scene === "live" });

installBackend(world.handlers, (command) => {
  console.warn(`[demo] no fake for command ${command}`);
});

(window as unknown as { __demo: unknown }).__demo = world.controls;

await import("../src/app/main");
