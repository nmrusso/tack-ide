import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun } from "@/features/agents/testing";
import { useAgentsStore } from "@/features/agents";
import type { RevisionContentView, SessionStatusView } from "@/bindings";
import { uncommittedDiff, useChangesStore, type ChangesSlots } from "@/features/changes";
import {
  DiffPane,
  DiffWindowReviewProvider,
  changeSet,
  fakeDiffEditors,
  fileChange,
  resetChangesApiFake,
} from "@/features/changes/testing";
import * as api from "@/features/reviews/adapters/reviewsApi";
import { resetReviewsApiFake } from "@/features/reviews/adapters/reviewsApi.fake";
import { reviewComment, ROOT } from "@/features/reviews/domain/reviews.fixtures";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { resetStores } from "@/shared/testing/resetStores";
import { i18n } from "@/shared/i18n";
import { ReviewBar } from "./ReviewBar";
import { ReviewedDiff } from "./ReviewedDiff";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());
vi.mock("@/features/reviews/adapters/reviewsApi", async (importOriginal) =>
  (await import("../../adapters/reviewsApi.fake")).mockReviewsApi(importOriginal),
);

/** The diff pane as the workbench fills it: the reviewed diff, the compact review bar under it. */
const SLOTS: ChangesSlots = { Diff: ReviewedDiff, Review: ReviewBar };

const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified"));
const text = (value: string): RevisionContentView => ({ kind: "text", text: value });

function addSession(status: SessionStatusView = { state: "idle" }) {
  useSessionsStore.getState().upsert(session("s-1", { cwd: ROOT, status }));
}

function showDiff() {
  useChangesStore.setState({
    diff: { source, status: "ready", left: text("a\nb\nc"), right: text("a\nB\nc\nd"), error: null },
  });
}

function renderPane() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <DiffPane slots={SLOTS} />
    </StrictMode>,
  );
  return user;
}

const editor = () => {
  const last = fakeDiffEditors.at(-1);
  if (!last) throw new Error("no diff editor");
  return last;
};
const block = (key: string) => {
  const node = editor().blocks.get(key);
  if (!node) throw new Error(`no block ${key}`);
  return within(node);
};

beforeEach(() => {
  resetStores();
  resetReviewsApiFake();
  resetChangesApiFake();
  fakeDiffEditors.length = 0;
});

describe("comments in the diff", () => {
  it("lets both sides of the active session's diff take comments, and lists its comments on that worktree", async () => {
    addSession();
    showDiff();
    renderPane();

    expect(editor().options.annotations?.pickable).toEqual(["old", "new"]);
    await vi.waitFor(() => {
      expect(api.listReviewComments).toHaveBeenCalledWith({ sessionId: "s-1", worktreePath: ROOT });
    });
  });

  it("takes no comments without an active session (nobody to send them to)", () => {
    showDiff();
    renderPane();

    expect(editor().options.annotations?.pickable).toEqual([]);
  });

  it("shows each comment inline under its last line, outdated ones with their original lines", async () => {
    addSession();
    vi.mocked(api.listReviewComments).mockResolvedValue([
      reviewComment({ id: "c-1", startLine: 1, endLine: 2, body: "Explain this." }),
      reviewComment({ id: "c-2", side: "old", startLine: 3, endLine: 3, body: "Why removed?" }),
      reviewComment({ id: "c-3", startLine: 4, endLine: 4, state: "outdated", snippet: "let gone = 1;", body: "Typo." }),
      reviewComment({ id: "c-4", file: "src/other.ts", body: "Elsewhere." }),
    ]);
    showDiff();
    renderPane();

    await vi.waitFor(() => {
      expect(editor().setBlocks).toHaveBeenLastCalledWith([
        { key: "old:3", side: "old", line: 3, from: 3 },
        { key: "new:2", side: "new", line: 2, from: 1 },
        { key: "new:4", side: "new", line: 4, from: 4 },
      ]);
    });
    expect(await block("new:2").findByText("Explain this.")).toBeInTheDocument();
    expect(block("old:3").getByText("Why removed?")).toBeInTheDocument();
    expect(block("new:4").getByText("Outdated")).toBeInTheDocument();
    expect(block("new:4").getByText("let gone = 1;")).toBeInTheDocument();
    expect(screen.queryByText("Elsewhere.")).toBeNull();
  });

  it("opens a comment box under the picked lines, focused; Ctrl+Enter saves it for that worktree", async () => {
    addSession();
    showDiff();
    const user = renderPane();
    vi.mocked(api.addReviewComment).mockImplementation((c) =>
      Promise.resolve(reviewComment({ id: "c-new", ...c, state: "draft" })),
    );

    act(() => {
      editor().pick({ side: "new", startLine: 2, endLine: 3, snippet: "B\nc" });
    });

    const box = await block("new:3").findByRole("textbox", { name: "Comment on src/app.ts:2–3" });
    expect(box).toHaveFocus();
    await user.type(box, "Use a constant.");
    await user.keyboard("{Control>}{Enter}{/Control}");

    expect(api.addReviewComment).toHaveBeenCalledWith({
      sessionId: "s-1",
      worktreePath: ROOT,
      subagentId: null,
      file: "src/app.ts",
      side: "new",
      startLine: 2,
      endLine: 3,
      snippet: "B\nc",
      body: "Use a constant.",
    });
    expect(await block("new:3").findByText("Use a constant.")).toBeInTheDocument();
    expect(block("new:3").queryByRole("textbox")).toBeNull();
  });

  it("Esc closes the comment box and leaves the keyboard in the diff, not the terminal", async () => {
    addSession();
    showDiff();
    const user = renderPane();
    act(() => {
      editor().pick({ side: "old", startLine: 1, endLine: 1, snippet: "a" });
    });
    const box = await block("old:1").findByRole("textbox", { name: "Comment on src/app.ts:1 (before the change)" });
    const before = useSessionsStore.getState().focusRequest;
    const focused = editor().focus.mock.calls.length;

    await user.click(box);
    await user.keyboard("{Escape}");

    expect(useReviewsStore.getState().composer).toBeNull();
    expect(useSessionsStore.getState().focusRequest).toBe(before);
    expect(editor().focus.mock.calls.length).toBeGreaterThan(focused);
  });

  it("says why a comment was not saved", async () => {
    addSession();
    showDiff();
    const user = renderPane();
    vi.mocked(api.addReviewComment).mockRejectedValue({ kind: "bodyTooLong", message: "too long" });
    act(() => {
      editor().pick({ side: "new", startLine: 1, endLine: 1, snippet: "a" });
    });

    await user.type(await block("new:1").findByRole("textbox"), "x");
    await user.click(block("new:1").getByRole("button", { name: /^Comment/ }));

    expect(await block("new:1").findByRole("alert")).toHaveTextContent("The comment is too long");
  });

  it("comments the selected lines from the keyboard (Ctrl+M)", async () => {
    addSession();
    showDiff();
    renderPane();
    editor().pickAtCursor.mockReturnValue({ side: "new", startLine: 1, endLine: 2, snippet: "a\nB" });

    act(() => {
      editor().host.dispatchEvent(new KeyboardEvent("keydown", { key: "m", ctrlKey: true, bubbles: true }));
    });

    expect(await block("new:2").findByRole("textbox", { name: "Comment on src/app.ts:1–2" })).toHaveFocus();
  });

  it("writes comments for the selected subagent when its work is in this worktree", async () => {
    addSession();
    useAgentsStore.setState({
      runs: { "s-1": [agentRun({ id: "ag-1", agentType: "Explore", activeWorktree: ROOT })] },
      selected: { sessionId: "s-1", agentId: "ag-1" },
    });
    showDiff();
    const user = renderPane();
    vi.mocked(api.addReviewComment).mockResolvedValue(reviewComment({ id: "c-1", subagentId: "ag-1" }));
    act(() => {
      editor().pick({ side: "new", startLine: 1, endLine: 1, snippet: "a" });
    });

    await user.type(await block("new:1").findByRole("textbox"), "Check.");
    await user.keyboard("{Control>}{Enter}{/Control}");

    expect(api.addReviewComment).toHaveBeenCalledWith(expect.objectContaining({ subagentId: "ag-1" }));
  });

  it("edits and deletes a comment in its thread; a sent one is not editable", async () => {
    addSession();
    vi.mocked(api.listReviewComments).mockResolvedValue([
      reviewComment({ id: "c-1", endLine: 2, body: "Old text." }),
      reviewComment({ id: "c-2", endLine: 2, state: "sent", sentAt: 1_000, body: "Already sent." }),
    ]);
    vi.mocked(api.updateReviewComment).mockResolvedValue(reviewComment({ id: "c-1", endLine: 2, body: "New text." }));
    vi.mocked(api.deleteReviewComment).mockResolvedValue();
    showDiff();
    const user = renderPane();
    const thread = () => block("new:2");
    await vi.waitFor(() => thread().getByText("Old text."));

    expect(thread().getAllByRole("button", { name: /^Edit/ })).toHaveLength(1);
    await user.click(thread().getByRole("button", { name: "Edit the comment on src/app.ts:2" }));
    const box = thread().getByRole("textbox", { name: "Edit the comment on src/app.ts:2" });
    expect(box).toHaveFocus();
    await user.clear(box);
    await user.type(box, "New text.");
    await user.keyboard("{Control>}{Enter}{/Control}");
    expect(api.updateReviewComment).toHaveBeenCalledWith("c-1", "New text.");
    expect(await thread().findByText("New text.")).toBeInTheDocument();

    const [deleteFirst] = thread().getAllByRole("button", { name: "Delete the comment on src/app.ts:2" });
    if (!deleteFirst) throw new Error("no delete button");
    await user.click(deleteFirst);
    expect(api.deleteReviewComment).toHaveBeenCalledWith("c-1");
  });

  it("in the unified layout, says how many comments are on the old side and offers side by side", async () => {
    addSession();
    useChangesStore.setState({ diffMode: "unified" });
    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1", side: "old", endLine: 1 })]);
    showDiff();
    const user = renderPane();

    expect(editor().options.annotations?.pickable).toEqual(["new"]);
    expect(await screen.findByText("1 comment on the old side.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Show side by side" }));

    expect(useChangesStore.getState().diffMode).toBe("split");
  });

  it("moves to a comment's line when asked (the review bar's jump)", async () => {
    addSession();
    showDiff();
    renderPane();

    act(() => {
      useReviewsStore.getState().requestJump({ file: "src/app.ts", side: "new", line: 3 });
    });

    await vi.waitFor(() => {
      expect(editor().revealLine).toHaveBeenCalledWith("new", 3);
    });
  });

  it("a jump to a comment of the old side shows the diff side by side, then moves to its line", async () => {
    addSession();
    useChangesStore.setState({ diffMode: "unified" });
    showDiff();
    renderPane();

    act(() => {
      useReviewsStore.getState().requestJump({ file: "src/app.ts", side: "old", line: 2 });
    });

    expect(useChangesStore.getState().diffMode).toBe("split");
    await vi.waitFor(() => {
      expect(editor().revealLine).toHaveBeenCalledWith("old", 2);
    });
  });

  it("leaves the layout alone for a jump to the new side", () => {
    useChangesStore.setState({ diffMode: "unified" });

    useReviewsStore.getState().requestJump({ file: "src/app.ts", side: "new", line: 2 });

    expect(useChangesStore.getState().diffMode).toBe("unified");
  });

  it("takes comments for the main window's session inside the popped-out diff", async () => {
    showDiff();
    render(
      <StrictMode>
        <DiffWindowReviewProvider value={{ session: session("s-1", { cwd: ROOT }), subagent: null }}>
          <DiffPane slots={SLOTS} />
        </DiffWindowReviewProvider>
      </StrictMode>,
    );

    expect(editor().options.annotations?.pickable).toEqual(["old", "new"]);
    await vi.waitFor(() => {
      expect(api.listReviewComments).toHaveBeenCalledWith({ sessionId: "s-1", worktreePath: ROOT });
    });
  });

  it("shows a review bar for the diff's worktree with the count and Send", async () => {
    addSession();
    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1" })]);
    showDiff();
    renderPane();

    const bar = await screen.findByRole("region", { name: "Review" });
    expect(await within(bar).findByText("Review (1)")).toBeInTheDocument();
    expect(within(bar).getByRole("button", { name: "Send the review" })).toBeEnabled();
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    addSession();
    showDiff();
    renderPane();

    act(() => {
      editor().pick({ side: "new", startLine: 2, endLine: 2, snippet: "B" });
    });

    expect(await block("new:2").findByRole("textbox", { name: "Comentario sobre src/app.ts:2" })).toBeInTheDocument();
    expect(block("new:2").getByRole("button", { name: /^Comentar/ })).toBeInTheDocument();
  });
});
