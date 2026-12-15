/**
 * The shot list: stills of each feature and the flows recorded as GIF + MP4. Each one starts from a
 * fresh demo page (a fresh fake backend), so they do not depend on each other.
 */
import type { Driver, Point } from "./harness.ts";
import type { GifOptions } from "./encode.ts";

/** Page size in CSS pixels; smaller than the default makes the UI read larger at the same image width. */
export interface Viewport {
  width: number;
  height: number;
}

export interface Still {
  name: string;
  title: string;
  shows: string;
  /** Query string of the demo page (`?restore=0`…). */
  query?: string;
  /** Default 1600×1000 at 2× scale. */
  viewport?: Viewport;
  scale?: number;
  run: (d: Driver) => Promise<void>;
}

export interface Flow {
  name: string;
  title: string;
  shows: string;
  query?: string;
  /** Default 1600×1000 at 1× scale. */
  viewport?: Viewport;
  scale?: number;
  /** `null`: no GIF (the page plays the WebM/MP4). */
  gif: GifOptions | null;
  /** A loop for the page: fades in and out, and gets a WebP poster. */
  loop?: boolean;
  /** Done before recording starts. */
  setup: (d: Driver) => Promise<void>;
  run: (d: Driver) => Promise<void>;
}

const GIF: GifOptions = { width: 1200, fps: 12, colors: 128 };
/** The short extra flows: a smaller page (the UI reads larger) and a lighter GIF. */
const SMALL: Viewport = { width: 1280, height: 800 };
const SMALL_GIF: GifOptions = { width: 960, fps: 10, colors: 96 };

// ---------------------------------------------------------------------------------------------
// Steps the scenarios share
// ---------------------------------------------------------------------------------------------

const sidebar = (d: Driver) => d.page.getByRole("region", { name: "Sessions" });
const sessionRow = (d: Driver, name: string) => sidebar(d).getByText(name, { exact: true }).first();

/** Accepts the startup dialog: the previous run's sessions come back. */
async function restoreAll(d: Driver, pointer = false): Promise<void> {
  const button = d.page.getByRole("button", { name: "Restore selected" });
  if (pointer) await d.click(button);
  else await button.click();
  await d.wait(1800);
}

async function gridBox(d: Driver): Promise<{ x: number; y: number; width: number; height: number }> {
  const box = await d.page.getByRole("group", { name: "Panes" }).first().boundingBox();
  if (!box) throw new Error("no pane grid");
  return box;
}

/** Drags three more sessions onto the grid's edges: a 2×2 grid of agents. */
async function buildGrid(d: Driver, ms = 700): Promise<void> {
  let box = await gridBox(d);
  await d.drag(sessionRow(d, "cart rounding fix"), { x: box.x + box.width - 50, y: box.y + box.height / 2 }, ms);
  await d.wait(500);
  box = await gridBox(d);
  await d.drag(sessionRow(d, "product page a11y"), { x: box.x + box.width / 4, y: box.y + box.height - 40 }, ms);
  await d.wait(500);
  box = await gridBox(d);
  await d.drag(sessionRow(d, "release notes 2.4"), { x: box.x + (3 * box.width) / 4, y: box.y + box.height - 40 }, ms);
  await d.wait(900);
}

async function showTab(d: Driver, name: string, pointer = false): Promise<void> {
  const tab = d.page.getByRole("tab", { name });
  if (pointer) await d.click(tab);
  else await tab.click();
  await d.wait(700);
}

/** The "+" of a diff line on the new side (right editor of the side-by-side view). */
const addCommentOn = (d: Driver, line: number) => d.page.locator(`.cm-merge-b .cm-pick-add[data-line="${String(line)}"]`).first();

/** Opens the diff of `file` from the Changes tab. */
async function openDiff(d: Driver, file: string, pointer = false): Promise<void> {
  const row = d.page.getByText(file, { exact: true }).first();
  if (pointer) await d.click(row);
  else await row.click();
  await d.wait(1200);
}

async function writeComment(d: Driver, line: number, text: string, pointer: boolean): Promise<void> {
  const plus = addCommentOn(d, line);
  const at = await d.centerOf(plus);
  if (pointer) {
    await d.moveTo({ x: at.x + 40, y: at.y });
    await d.wait(200);
  }
  await plus.hover();
  if (pointer) await d.click(plus);
  else await plus.click();
  await d.wait(400);
  await d.type(text, pointer ? 28 : 0);
}

async function openPreviewOfA11y(d: Driver, pointer: boolean): Promise<void> {
  if (pointer) await d.click(sessionRow(d, "product page a11y"));
  else await sessionRow(d, "product page a11y").click();
  await d.wait(500);
  await d.press("F5", 1800);
  await d.press("Control+Shift+R", 1500);
  await closeRunPane(d);
}

/** Closes the run's output pane: the preview is what the shot is about (the run keeps going). */
async function closeRunPane(d: Driver): Promise<void> {
  const close = d.page.getByRole("button", { name: "Close the run pane" }).first();
  if (await close.isVisible().catch(() => false)) {
    await close.click();
    await d.wait(600);
  }
}

async function centerOfFrameElement(d: Driver, selector: string): Promise<Point> {
  const frame = await d.page.locator('iframe[title="preview"]').boundingBox();
  const inner = await d.page.frameLocator('iframe[title="preview"]').locator(selector).first().boundingBox();
  if (!frame || !inner) throw new Error(`no ${selector} in the preview`);
  // Frame-locator boxes are already in page coordinates.
  return { x: inner.x + inner.width / 2, y: inner.y + inner.height / 2 };
}

// ---------------------------------------------------------------------------------------------
// Stills
// ---------------------------------------------------------------------------------------------

export const STILLS: Still[] = [
  {
    name: "hero",
    title: "Two agents, side by side",
    shows: "A calm view for the page's top: one project, two sessions in their own worktrees (one working, one asking for permission), each in its real terminal.",
    query: "?scene=focus",
    viewport: SMALL,
    scale: 2.5,
    run: async (d) => {
      await restoreAll(d);
      const box = await gridBox(d);
      await d.drag(sessionRow(d, "cart rounding fix"), { x: box.x + box.width - 40, y: box.y + box.height / 2 }, 200);
      await d.wait(700);
      await d.press("Control+Shift+H", 400);
      await sessionRow(d, "checkout coupons").click();
      await d.page.mouse.move(700, 790);
      await d.wait(900);
    },
  },
  {
    name: "overview",
    title: "Many agents side by side",
    shows: "Four sessions (Claude and Codex) in a 2×2 pane grid with their statuses, the sessions list with subagents, and the Changes tab of the active session.",
    run: async (d) => {
      await restoreAll(d);
      await buildGrid(d, 200);
      await sessionRow(d, "checkout coupons").click();
      // Off the row, so its hover controls don't cover the subagent and task counts.
      await d.page.mouse.move(1430, 900);
      await d.wait(800);
    },
  },
  {
    name: "new-session-dialog",
    title: "New session",
    shows: "The new-session dialog: provider (with detected CLI versions), name, project, opt-in worktree and launch options.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+T", 800);
      await d.type("product page polish");
    },
  },
  {
    name: "new-session-running",
    title: "A new session at work",
    shows: "A session just created: its terminal is focused (click = type), the first prompt was typed in it and the agent is working.",
    query: "?restore=0",
    run: async (d) => {
      await d.press("Control+Shift+T", 800);
      await d.type("product page polish");
      await d.press("Enter", 1600);
      await d.type("Add a breadcrumb and a stock badge to the product page");
      await d.press("Enter", 5500);
    },
  },
  {
    name: "subagents",
    viewport: SMALL,
    scale: 2.5,
    title: "Subagents",
    shows: "The Subagents tab: what each subagent of the session is doing (type, task, current tool, time), next to the session's terminal.",
    run: async (d) => {
      await restoreAll(d);
      await showTab(d, "Subagents");
    },
  },
  {
    name: "diff-comment",
    title: "Comment on a diff line",
    shows: "A side-by-side diff of an agent's change opened from the Changes tab, with a review comment being written on a line.",
    run: async (d) => {
      await restoreAll(d);
      await d.demo("finishTurn", "s-coupons");
      await d.press("Control+Shift+B", 400);
      await openDiff(d, "totals.ts");
      await writeComment(d, 34, "Add a test for a cart that drops below the free-shipping threshold after the coupon.", false);
    },
  },
  {
    name: "review-send",
    title: "Send the review",
    shows: "The review's comments collected into one message, about to be typed into the session's prompt.",
    run: async (d) => {
      await restoreAll(d);
      await d.demo("finishTurn", "s-coupons");
      await d.press("Control+Shift+B", 400);
      await openDiff(d, "totals.ts");
      await writeComment(d, 34, "Add a test for a cart that drops below the free-shipping threshold after the coupon.", false);
      await d.press("Control+Enter", 600);
      await d.page.getByRole("button", { name: /^Send/ }).first().click();
      await d.wait(800);
    },
  },
  {
    name: "review-sent",
    title: "The review lands in the agent's prompt",
    shows: "After sending, the review is typed into the session's terminal (not submitted) and the comment is marked as sent.",
    run: async (d) => {
      await restoreAll(d);
      await d.demo("finishTurn", "s-coupons");
      await d.press("Control+Shift+B", 400);
      await openDiff(d, "totals.ts");
      await writeComment(d, 34, "Add a test for a cart that drops below the free-shipping threshold after the coupon.", false);
      await d.press("Control+Enter", 600);
      await d.page.getByRole("button", { name: /^Send/ }).first().click();
      await d.wait(600);
      await d.page.getByRole("button", { name: "Send to the session" }).click();
      await d.wait(1200);
    },
  },
  {
    name: "restore-dialog",
    title: "Restore after a restart",
    shows: "On startup the app offers the sessions that were open when it closed, by project; each comes back in its own conversation.",
    run: async (d) => {
      await d.wait(600);
    },
  },
  {
    name: "save-set-dialog",
    title: "Save a session set",
    shows: "Saving the project's open sessions (and the pane layout) as a named set, closing them until it is restored.",
    run: async (d) => {
      await restoreAll(d);
      await buildGrid(d, 200);
      await sidebar(d).getByText("acme-shop", { exact: true }).first().click({ button: "right" });
      await d.wait(400);
      await d.page.getByRole("menuitem", { name: /Save sessions as/ }).click();
      await d.wait(400);
      await d.type("Checkout sprint");
    },
  },
  {
    name: "saved-sets",
    title: "Saved sets",
    shows: "The project's saved sets in the sidebar, each with its session count and when it was saved, ready to restore.",
    run: async (d) => {
      await restoreAll(d);
      await sidebar(d).getByText("acme-shop", { exact: true }).first().click({ button: "right" });
      await d.wait(400);
      await d.page.getByRole("menuitem", { name: /Save sessions as/ }).click();
      await d.wait(400);
      await d.type("Checkout sprint");
      await d.page.getByRole("button", { name: "Save", exact: true }).click();
      await d.wait(1000);
      await sidebar(d).getByText("Saved sets").first().click();
      await d.wait(600);
    },
  },
  {
    name: "inbox",
    viewport: SMALL,
    scale: 2.5,
    title: "Inbox",
    shows: "Every pending permission request and question from every session in one place, answered from the keyboard.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+A", 900);
    },
  },
  {
    name: "command-palette",
    viewport: SMALL,
    scale: 2.5,
    title: "Command palette",
    shows: "Jump to any session or subagent (waiting ones first), run an action or open a file.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+K", 900);
    },
  },
  {
    name: "all-worktrees",
    viewport: SMALL,
    scale: 2.5,
    title: "Changes across worktrees",
    shows: "The Changes tab across all of the project's worktrees, with the files two agents are both changing flagged as at risk.",
    run: async (d) => {
      await restoreAll(d);
      await d.page.getByRole("button", { name: "All worktrees" }).click();
      await d.wait(900);
    },
  },
  {
    name: "artifacts",
    viewport: SMALL,
    scale: 2.5,
    title: "Plan and artifacts",
    shows: "The Artifacts tab: the session's ticket, its plan's tasks with progress, and the spec documents, live as the agent edits them.",
    run: async (d) => {
      await restoreAll(d);
      await showTab(d, "Artifacts");
    },
  },
  {
    name: "plans-index",
    viewport: SMALL,
    scale: 2.5,
    title: "Plans index",
    shows: "Every plan in the repository and its worktrees with its progress; picking one jumps to the session working on it.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+L", 900);
    },
  },
  {
    name: "skills",
    viewport: SMALL,
    scale: 2.5,
    title: "Skills",
    shows: "The Skills tab: the project's and the user's skills, commands and agents, by source.",
    run: async (d) => {
      await restoreAll(d);
      await showTab(d, "Skills");
    },
  },
  {
    name: "preview-pick",
    title: "Run and preview",
    shows: "The project's dev server running from the session's Run control, its page in a Preview pane, and Element mode outlining what is under the pointer.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 300);
      await openPreviewOfA11y(d, false);
      await d.page.getByRole("button", { name: "Mark an element" }).click();
      await d.wait(300);
      const target = await centerOfFrameElement(d, ".add-to-cart");
      await d.page.mouse.move(target.x, target.y);
      await d.wait(500);
    },
  },
  {
    name: "preview-annotation",
    title: "Annotate the page for the agent",
    shows: "An element marked in the preview becomes an annotation (snapshot, selector, source location) with a note for the agent.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 300);
      await openPreviewOfA11y(d, false);
      await d.page.getByRole("button", { name: "Mark an element" }).click();
      await d.wait(300);
      const target = await centerOfFrameElement(d, ".add-to-cart");
      await d.page.mouse.click(target.x, target.y);
      await d.wait(900);
      await d.page.getByPlaceholder("What should change here?").first().click();
      await d.type("Make it full width on mobile and add a hover state.");
      await d.wait(300);
    },
  },
  {
    name: "resources",
    title: "Resources",
    shows: "CPU and memory per session (and the app itself), sampled while the popover is open.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+M", 2500);
    },
  },
  {
    name: "shortcuts",
    title: "Keyboard shortcuts",
    shows: "The shortcut sheet (F1), filtered to the pane shortcuts: every action and its binding, the same registry the menus, tooltips and palette read.",
    run: async (d) => {
      await restoreAll(d);
      await d.press("F1", 900);
      await d.type("pane");
      await d.wait(400);
    },
  },
  {
    name: "settings",
    title: "Settings",
    shows: "Settings → Terminal: font, cursor, scrollback and colors of the embedded terminals, with a live preview.",
    run: async (d) => {
      await restoreAll(d);
      await d.page.getByRole("button", { name: "Settings" }).first().click();
      await d.wait(700);
      await d.page.getByRole("dialog").getByText("Terminal", { exact: true }).first().click();
      await d.wait(700);
    },
  },
];

// ---------------------------------------------------------------------------------------------
// Flows
// ---------------------------------------------------------------------------------------------

export const FLOWS: Flow[] = [
  {
    name: "hero-loop",
    viewport: SMALL,
    scale: 1.5,
    title: "Agents at work (the page's hero)",
    shows:
      "Four sessions of one project in a grid, all working at once: one finishes, one asks a question, one needs permission to run the tests and one keeps waiting for its subagents, while the sidebar's status dots and the Inbox count follow.",
    query: "?scene=live",
    gif: null,
    loop: true,
    setup: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 500);
      await buildGrid(d, 200);
      await d.page.getByRole("group", { name: "Panes" }).getByText("checkout coupons", { exact: true }).first().click();
      await d.page.mouse.move(1270, 790);
      await d.hidePointer();
      await d.wait(800);
    },
    run: async (d) => {
      await d.wait(400);
      await d.demo("startLive");
      await d.wait(9000);
    },
  },
  {
    name: "flow-new-session",
    title: "Create a session",
    shows: "Ctrl+Shift+T → pick the agent and a name → the session starts in a pane with its terminal focused; the first prompt is typed straight in.",
    query: "?restore=0",
    gif: GIF,
    setup: async (d) => {
      await d.wait(800);
    },
    run: async (d) => {
      await d.wait(600);
      await d.click(sidebar(d).getByRole("button", { name: /New session/ }).first());
      await d.wait(900);
      await d.click(d.page.getByPlaceholder(/Optional/));
      await d.type("product page polish", 60);
      await d.wait(400);
      await d.click(d.page.getByRole("button", { name: "Create" }));
      await d.wait(1800);
      await d.type("Add a breadcrumb and a stock badge to the product page", 40);
      await d.wait(300);
      await d.press("Enter", 6500);
    },
  },
  {
    name: "flow-multi-agent",
    title: "Many agents side by side",
    shows: "Sessions dragged from the list onto the pane grid's edges; the Inbox shows what is waiting; clicking a pane types into its agent, which is allowed to go on with a key.",
    gif: GIF,
    setup: async (d) => {
      await restoreAll(d);
    },
    run: async (d) => {
      await buildGrid(d, 800);
      await d.wait(600);
      await d.press("Control+Shift+A", 1600);
      await d.press("Escape", 600);
      // Click = type: the pane's terminal takes the key the agent asks for.
      await d.click(d.page.getByRole("group", { name: "Panes" }).getByText("cart rounding fix", { exact: true }).first());
      await d.wait(500);
      await d.press("y", 3500);
    },
  },
  {
    name: "flow-diff-review",
    title: "Review the diff and send it to the agent",
    shows: "Changes → open a file's diff → click + beside a line and write a comment → send the review: it is typed into the agent's prompt.",
    gif: GIF,
    setup: async (d) => {
      await restoreAll(d);
      await d.demo("finishTurn", "s-coupons");
      await d.press("Control+Shift+B", 600);
    },
    run: async (d) => {
      await d.wait(500);
      await openDiff(d, "totals.ts", true);
      await d.wait(600);
      await writeComment(d, 34, "Add a test for a cart that drops below the free-shipping threshold after the coupon.", true);
      await d.wait(400);
      await d.click(d.page.getByRole("button", { name: "Comment" }).first());
      await d.wait(900);
      await d.click(d.page.getByRole("button", { name: /^Send/ }).first());
      await d.wait(1600);
      await d.click(d.page.getByRole("button", { name: "Send to the session" }));
      await d.wait(2500);
    },
  },
  {
    name: "flow-session-sets",
    title: "Save and restore a session set",
    shows: "The project's sessions and pane layout saved as a named set (they close), then brought back from Saved sets with the same arrangement.",
    gif: GIF,
    setup: async (d) => {
      await restoreAll(d);
      await buildGrid(d, 200);
      await sessionRow(d, "checkout coupons").click();
      await d.wait(600);
    },
    run: async (d) => {
      await d.wait(500);
      await d.click(sidebar(d).getByText("acme-shop", { exact: true }).first(), { button: "right" });
      await d.wait(700);
      await d.click(d.page.getByRole("menuitem", { name: /Save sessions as/ }));
      await d.wait(700);
      await d.type("Checkout sprint", 60);
      await d.wait(400);
      await d.click(d.page.getByRole("button", { name: "Save", exact: true }));
      await d.wait(1600);
      await d.click(sidebar(d).getByText("Saved sets").first());
      await d.wait(900);
      await d.click(sidebar(d).getByText("Checkout sprint", { exact: true }).first());
      await d.wait(900);
      const restore = d.page.getByRole("button", { name: /^Restore/ }).first();
      if (await restore.isVisible().catch(() => false)) await d.click(restore);
      await d.wait(1200);
      // Out of the sidebar, so no row's hover controls or tooltip linger in the last frame.
      await d.moveTo({ x: 1430, y: 760 }, 600);
      await d.wait(2200);
    },
  },
  {
    name: "flow-restore",
    title: "Restore after a restart",
    shows: "The app starts again and offers the sessions that were open; restoring brings each back in its conversation.",
    gif: GIF,
    setup: async (d) => {
      await d.wait(300);
    },
    run: async (d) => {
      await d.wait(1200);
      await d.click(d.page.getByRole("checkbox").nth(3));
      await d.wait(600);
      await d.click(d.page.getByRole("button", { name: "Restore selected" }));
      await d.wait(2500);
      await d.click(sessionRow(d, "cart rounding fix"));
      await d.wait(1500);
    },
  },
  {
    name: "flow-preview-annotate",
    title: "Point at the page, tell the agent",
    shows: "The dev server runs from the session (F5) and its page opens in a Preview pane; Element mode marks a button, a note is added and the annotation is sent to the session's prompt.",
    gif: GIF,
    setup: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 400);
      await sessionRow(d, "product page a11y").click();
      await d.wait(600);
    },
    run: async (d) => {
      await d.wait(400);
      await d.press("F5", 1800);
      await d.press("Control+Shift+R", 1800);
      await closeRunPane(d);
      await d.click(d.page.getByRole("button", { name: "Mark an element" }));
      await d.wait(400);
      for (const selector of [".price", ".swatches", ".qty", ".add-to-cart"]) {
        await d.moveTo(await centerOfFrameElement(d, selector), 500);
        await d.wait(350);
      }
      await d.click(await centerOfFrameElement(d, ".add-to-cart"));
      await d.wait(1200);
      await d.click(d.page.getByPlaceholder("What should change here?").first());
      await d.type("Make it full width on mobile and add a hover state.", 35);
      await d.wait(500);
      await d.click(d.page.getByRole("button", { name: "Send to session" }));
      await d.wait(2500);
    },
  },
  {
    name: "flow-inbox",
    title: "Answer an agent from the inbox",
    shows: "An agent stops with a question; the Inbox (Ctrl+Shift+A) gathers it with everything else waiting, it is answered there and the agent goes on.",
    viewport: SMALL,
    gif: SMALL_GIF,
    setup: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 300);
      await sessionRow(d, "release notes 2.4").click();
      await d.wait(600);
    },
    run: async (d) => {
      await d.wait(900);
      await d.press("Control+Shift+A", 1200);
      await d.click(d.page.getByRole("dialog").getByText("Customers", { exact: true }).first());
      await d.wait(600);
      await d.click(d.page.getByRole("button", { name: "Send answers" }));
      await d.wait(900);
      await d.press("Escape", 3800);
    },
  },
  {
    name: "flow-palette",
    title: "Jump anywhere with the palette",
    shows: "Ctrl+Shift+K: type a few letters of a session, subagent, action or skill and press Enter; the session opens with its terminal focused, in any open project.",
    viewport: SMALL,
    gif: SMALL_GIF,
    setup: async (d) => {
      await restoreAll(d);
      await d.press("Control+Shift+H", 300);
    },
    run: async (d) => {
      await d.wait(800);
      await d.press("Control+Shift+K", 1000);
      await d.type("notes", 90);
      await d.wait(700);
      await d.press("Enter", 1400);
      await d.press("Control+Shift+K", 900);
      await d.type("rate", 90);
      await d.wait(800);
      await d.press("Enter", 2600);
    },
  },
  {
    name: "flow-worktree-session",
    title: "A session in its own worktree",
    shows: "New session with Create a worktree checked: the agent starts in `.claude/worktrees/<name>` on a new branch, so it never touches the main checkout; Files, Changes and the status bar follow it.",
    query: "?restore=0",
    viewport: SMALL,
    gif: SMALL_GIF,
    setup: async (d) => {
      await d.wait(600);
    },
    run: async (d) => {
      await d.wait(600);
      await d.click(sidebar(d).getByRole("button", { name: /New session/ }).first());
      await d.wait(800);
      await d.click(d.page.getByPlaceholder(/Optional/));
      await d.type("product badges", 70);
      await d.wait(300);
      await d.click(d.page.getByRole("dialog").getByRole("checkbox").first());
      await d.wait(900);
      await d.click(d.page.getByRole("button", { name: "Create" }));
      await d.wait(1600);
      await d.type("Add a breadcrumb and a stock badge to the product page", 40);
      await d.wait(300);
      await d.press("Enter", 4500);
    },
  },
];
