import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { createElement, StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/agents/adapters/agentsApi";
import { MarkdownContent } from "@/features/files";
import type { AgentRun, TranscriptPage } from "@/features/agents/domain/types";
import { agentRun, transcriptPage } from "@/features/agents/domain/agentRuns.fixtures";
import { i18n } from "@/shared/i18n";
import { SubagentView } from "./SubagentView";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/agents/adapters/agentsApi");
// The real Markdown, counted: which documents each render draws.
vi.mock("@/features/files", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/files")>();
  return {
    ...actual,
    MarkdownContent: vi.fn((props: Parameters<typeof actual.MarkdownContent>[0]) => createElement(actual.MarkdownContent, props)),
  };
});

const MINUTE = 60_000;
let pushPage: ((page: TranscriptPage) => void) | undefined;

const explore = agentRun({
  id: "a",
  agentType: "Explore",
  description: "Find the listener",
  startedAt: 7 * MINUTE,
  toolCount: 4,
  currentTool: { name: "Bash", summary: "pnpm test", since: 10 * MINUTE - 12_000 },
});

const PAGE = transcriptPage([
  { kind: "userText", line: 10, text: "Find where **hooks** are read" },
  { kind: "assistantText", line: 11, text: "Looking at the `providers` crate." },
  { kind: "toolUse", line: 11, toolUseId: "t1", name: "Bash", summary: "git diff src/a.ts" },
  {
    kind: "toolResult",
    line: 12,
    toolUseId: "t1",
    text: "diff --git a/src/a.ts b/src/a.ts\n@@ -1 +1 @@\n-old()\n+next()\n",
    isError: false,
    truncated: false,
  },
  { kind: "toolUse", line: 13, toolUseId: "t2", name: "Edit", summary: "/work/src/a.ts" },
  { kind: "toolResult", line: 14, toolUseId: "t2", text: "permission denied", isError: true, truncated: false },
  { kind: "toolUse", line: 15, toolUseId: "t3", name: "Read", summary: "/work/src/b.ts" },
  { kind: "toolUse", line: 15, toolUseId: "t4", name: "WebFetch", summary: "https://example.com/docs" },
]);

interface Props {
  run?: AgentRun;
  onClose?: () => void;
}

function view({ run = explore, onClose = vi.fn() }: Props = {}) {
  return <SubagentView run={run} onClose={onClose} root="/work" onOpenFile={vi.fn()} />;
}

async function renderView(props: Props = {}) {
  const result = render(<StrictMode>{view(props)}</StrictMode>);
  await settle();
  return result;
}

const timeline = () => screen.getByRole("list", { name: /^Timeline of/ });
const items = () => within(timeline()).getAllByRole("listitem");
/** The timeline item at `index` among those of `kind` (all kinds without it). */
function item(index: number, kind?: string): HTMLElement {
  const found = items().filter((el) => kind === undefined || el.dataset.kind === kind)[index];
  if (!found) throw new Error(`no timeline item ${String(index)}`);
  return found;
}

/** Gives the scroller a size, so "at the bottom" means something in jsdom. */
function sizeScroller(scroller: HTMLElement, { scrollHeight, clientHeight }: { scrollHeight: number; clientHeight: number }) {
  Object.defineProperty(scroller, "scrollHeight", { configurable: true, get: () => scrollHeight });
  Object.defineProperty(scroller, "clientHeight", { configurable: true, get: () => clientHeight });
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date", "setInterval", "clearInterval"] });
  vi.setSystemTime(10 * MINUTE);
  pushPage = undefined;
  vi.mocked(api.readAgentTranscript).mockResolvedValue(PAGE);
  vi.mocked(api.watchAgentTranscript).mockImplementation((_session, _agent, _from, onPage) => {
    pushPage = onPage;
    return Promise.resolve();
  });
  vi.mocked(api.unwatchAgentTranscript).mockResolvedValue(undefined);
});

afterEach(async () => {
  vi.useRealTimers();
  await i18n.changeLanguage("en");
});

describe("subagent view: header", () => {
  it("names the subagent by type and description, with its status, elapsed time and tool count", async () => {
    await renderView();

    const header = within(screen.getByRole("group", { name: "About Find the listener" }));
    expect(header.getByRole("heading", { name: "Explore" })).toBeInTheDocument();
    expect(header.getByText("Find the listener")).toBeInTheDocument();
    expect(header.getByText("Bash: pnpm test for 12s")).toBeInTheDocument();
    expect(header.getByText("Time: 3m 00s")).toBeInTheDocument();
    expect(header.getByText("Tools: 4")).toBeInTheDocument();
  });

  it("goes back to the list of subagents", async () => {
    const onClose = vi.fn();
    await renderView({ onClose });

    fireEvent.click(screen.getByRole("button", { name: "Back to subagents" }));

    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("warns when the subagent is stalled", async () => {
    await renderView({
      run: agentRun({ id: "st", agentType: "Stuck", status: { state: "stalled", tool: { name: "Bash", summary: "sleep 999" }, since: 4 * MINUTE } }),
    });

    expect(screen.getByRole("alert")).toHaveTextContent("Stalled for 6m 00s in Bash: sleep 999");
  });

  it("warns when the subagent has gone silent", async () => {
    await renderView({ run: agentRun({ id: "si", status: { state: "silent", since: 6 * MINUTE } }) });

    expect(screen.getByRole("alert")).toHaveTextContent("No activity for 4m 00s");
  });
});

describe("subagent view: timeline", () => {
  it("reads the last page and watches from where it ends", async () => {
    await renderView();

    expect(api.readAgentTranscript).toHaveBeenCalledWith("s-1", "a");
    expect(api.watchAgentTranscript).toHaveBeenCalledWith("s-1", "a", 16, expect.any(Function));
  });

  it("shows the prompt and the agent's messages as Markdown", async () => {
    await renderView();

    expect(item(0)).toHaveAttribute("data-kind", "prompt");
    expect(within(item(0)).getByText("hooks").tagName).toBe("STRONG");
    expect(item(1)).toHaveAttribute("data-kind", "message");
    expect(within(item(1)).getByText("providers").tagName).toBe("CODE");
  });

  it("shows each tool call compactly: the command of Bash, the path of Edit and Read, the URL of WebFetch", async () => {
    await renderView();

    const tools = items().filter((item) => item.dataset.kind === "tool");
    expect(tools.map((item) => item.dataset.tool)).toEqual(["shell", "edit", "read", "web"]);
    expect(tools[0]).toHaveTextContent("$ git diff src/a.ts");
    expect(tools[1]).toHaveTextContent("/work/src/a.ts");
    expect(tools[2]).toHaveTextContent("/work/src/b.ts");
    expect(tools[3]).toHaveTextContent("https://example.com/docs");
    // A call still running says so.
    expect(tools[2]).toHaveTextContent("Running…");
  });

  it("folds tool results until opened; errors show open; a diff shows as one", async () => {
    await renderView();
    const bash = item(0, "tool");
    const edit = item(1, "tool");

    const toggle = within(bash).getByRole("button", { name: "Output (4 lines)" });
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(within(bash).queryByText("+next()")).not.toBeInTheDocument();

    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(within(bash).getByText("+next()").closest("[data-diff]")).toHaveAttribute("data-diff", "added");
    expect(within(bash).getByText("-old()").closest("[data-diff]")).toHaveAttribute("data-diff", "removed");

    const error = within(edit).getByRole("button", { name: "Error (1 line)" });
    expect(error).toHaveAttribute("aria-expanded", "true");
    expect(edit).toHaveTextContent("permission denied");
  });

  it("appends new lines live, never twice, and pairs late results with their call", async () => {
    await renderView();

    act(() => {
      pushPage?.(
        transcriptPage([
          { kind: "toolResult", line: 16, toolUseId: "t3", text: "export const b = 1;", isError: false, truncated: true },
          { kind: "assistantText", line: 17, text: "Done reading." },
        ]),
      );
      pushPage?.(transcriptPage([{ kind: "assistantText", line: 17, text: "Done reading." }]));
    });

    const read = item(2, "tool");
    expect(read).not.toHaveTextContent("Running…");
    fireEvent.click(within(read).getByRole("button", { name: "Output (1 line)" }));
    expect(read).toHaveTextContent("(cut)");
    expect(items().filter((el) => el.textContent.includes("Done reading."))).toHaveLength(1);
  });

  it("highlights the final message once the subagent finishes (not repeated in the timeline)", async () => {
    vi.mocked(api.readAgentTranscript).mockResolvedValue(
      transcriptPage([
        { kind: "userText", line: 0, text: "Find it" },
        { kind: "assistantText", line: 1, text: "Found it in **activity.rs**" },
      ]),
    );
    await renderView({
      run: agentRun({ id: "d", status: { state: "done" }, finishedAt: 9 * MINUTE, lastMessage: "Found it in **activity.rs**" }),
    });

    const final = screen.getByRole("region", { name: "Final message" });
    expect(within(final).getByText("activity.rs").tagName).toBe("STRONG");
    expect(items().map((item) => item.dataset.kind)).toEqual(["prompt"]);
  });

  it("says when there is no transcript yet, or it cannot be read", async () => {
    const { unmount } = await renderView({ run: agentRun({ id: "n", hasTranscript: false }) });
    expect(screen.getByText("This subagent has no transcript yet")).toBeInTheDocument();
    expect(api.readAgentTranscript).not.toHaveBeenCalled();
    unmount();

    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.readAgentTranscript).mockRejectedValue({ kind: "transcript", message: "gone" });
    await renderView();
    expect(screen.getByRole("alert")).toHaveTextContent("Could not read the transcript");
  });

  it("stops watching when it goes", async () => {
    const { unmount } = await renderView();

    unmount();
    await settle();

    expect(api.unwatchAgentTranscript).toHaveBeenCalledWith("s-1", "a");
  });
});

describe("subagent view: autoscroll", () => {
  it("follows new lines while at the bottom; scrolling up stops it and offers a jump to the latest", async () => {
    await renderView();
    const scroller = screen.getByRole("log");
    sizeScroller(scroller, { scrollHeight: 1_000, clientHeight: 200 });

    act(() => {
      pushPage?.(transcriptPage([{ kind: "assistantText", line: 16, text: "More." }]));
    });
    expect(scroller.scrollTop).toBe(1_000);
    expect(screen.queryByRole("button", { name: "Jump to latest" })).not.toBeInTheDocument();

    // The user scrolls up: new lines no longer move the view.
    scroller.scrollTop = 300;
    fireEvent.scroll(scroller);
    sizeScroller(scroller, { scrollHeight: 1_400, clientHeight: 200 });
    act(() => {
      pushPage?.(transcriptPage([{ kind: "assistantText", line: 17, text: "Even more." }]));
    });
    expect(scroller.scrollTop).toBe(300);

    fireEvent.click(screen.getByRole("button", { name: "Jump to latest" }));
    expect(scroller.scrollTop).toBe(1_400);
    expect(screen.queryByRole("button", { name: "Jump to latest" })).not.toBeInTheDocument();
  });
});

describe("subagent view: rendering cost", () => {
  it("draws only the new entry when a transcript line is appended", async () => {
    await renderView();
    const drawn = vi.mocked(MarkdownContent);
    drawn.mockClear();

    act(() => {
      pushPage?.(transcriptPage([{ kind: "assistantText", line: 16, text: "More." }]));
    });

    expect(new Set(drawn.mock.calls.map(([props]) => props.source))).toEqual(new Set(["More."]));
  });
});

describe("subagent view: long transcripts", () => {
  const STEPS = 600;
  const LONG = transcriptPage([
    ...Array.from({ length: STEPS - 1 }, (_, line) => ({ kind: "assistantText" as const, line, text: `Step ${String(line)}` })),
    { kind: "toolUse", line: STEPS - 1, toolUseId: "last", name: "Bash", summary: "pnpm test" },
    { kind: "toolResult", line: STEPS, toolUseId: "last", text: "ok", isError: false, truncated: false },
  ]);
  const shown = (text: string) => items().some((el) => el.textContent.includes(text));

  beforeEach(() => {
    // A 400 px tall view whose entries are 40 px each, its end far below; jsdom lays nothing out.
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(400);
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(40);
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(10_000_000);
    vi.mocked(api.readAgentTranscript).mockResolvedValue(LONG);
  });

  /** The view as the browser leaves it once it scrolled to `top` (jsdom fires no scroll event itself). */
  function scrollTo(top: number) {
    const scroller = screen.getByRole("log");
    act(() => {
      scroller.scrollTop = top;
      fireEvent.scroll(scroller);
    });
  }

  it("draws only the entries in view, following the latest", async () => {
    await renderView();
    scrollTo(screen.getByRole("log").scrollTop);

    expect(items().length).toBeLessThan(60);
    expect(shown("$ pnpm test")).toBe(true);
    expect(shown("Step 0")).toBe(false);

    scrollTo(0);
    expect(shown("Step 0")).toBe(true);
    expect(shown("$ pnpm test")).toBe(false);
  });

  it("shows an output as it was left when its entry is drawn again", async () => {
    await renderView();
    const end = screen.getByRole("log").scrollTop;
    scrollTo(end);
    fireEvent.click(screen.getByRole("button", { name: "Output (1 line)" }));

    scrollTo(0);
    expect(shown("$ pnpm test")).toBe(false);
    scrollTo(end);

    expect(screen.getByRole("button", { name: "Output (1 line)" })).toHaveAttribute("aria-expanded", "true");
  });

  it("keeps the entry holding the keyboard while scrolling away from it", async () => {
    await renderView();
    scrollTo(screen.getByRole("log").scrollTop);
    const toggle = screen.getByRole("button", { name: "Output (1 line)" });
    toggle.focus();

    scrollTo(0);

    expect(toggle).toBeInTheDocument();
    expect(toggle).toHaveFocus();
    expect(shown("Step 0")).toBe(true);
  });

  it("keeps the entries a text selection spans while scrolling away from them", async () => {
    await renderView();
    scrollTo(screen.getByRole("log").scrollTop);
    const step = items().find((el) => el.textContent.includes("Step 597"));
    if (!step) throw new Error("Step 597 is not drawn");
    act(() => {
      document.getSelection()?.selectAllChildren(step);
      document.dispatchEvent(new Event("selectionchange"));
    });

    scrollTo(0);

    expect(step).toBeInTheDocument();
    expect(document.getSelection()?.toString()).toContain("Step 597");
  });
});

describe("subagent view in Spanish", () => {
  it("names its parts in the user's language", async () => {
    await act(async () => {
      await i18n.changeLanguage("es");
    });
    await renderView();

    expect(screen.getByRole("list", { name: "Cronología de Find the listener" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Volver a los subagentes" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Salida (4 líneas)" })).toBeInTheDocument();
  });
});
