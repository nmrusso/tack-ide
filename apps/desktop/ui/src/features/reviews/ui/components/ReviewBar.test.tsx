import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun } from "@/features/agents/testing";
import { useAgentsStore } from "@/features/agents";
import type { SessionStatusView } from "@/bindings";
import { changeSet, fileChange, resetChangesApiFake } from "@/features/changes/testing";
import { useChangesStore } from "@/features/changes";
import * as api from "@/features/reviews/adapters/reviewsApi";
import { resetReviewsApiFake } from "@/features/reviews/adapters/reviewsApi.fake";
import { reviewComment, reviewPreview, reviewSent, ROOT } from "@/features/reviews/domain/reviews.fixtures";
import type { ReviewComment } from "@/features/reviews/domain/types";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { resetStores } from "@/shared/testing/resetStores";
import { i18n } from "@/shared/i18n";
import { settle } from "@/shared/testing/settle";
import { useToastsStore } from "@/shared/state/toasts";
import { ReviewBar } from "./ReviewBar";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/reviews/adapters/reviewsApi", async (importOriginal) =>
  (await import("../../adapters/reviewsApi.fake")).mockReviewsApi(importOriginal),
);

function addSession(status: SessionStatusView = { state: "idle" }) {
  useSessionsStore.getState().upsert(session("s-1", { cwd: ROOT, status }));
}

const COMMENTS = [
  reviewComment({ id: "c-1", file: "src/app.ts", startLine: 2, endLine: 4, body: "Extract a function." }),
  reviewComment({ id: "c-2", file: "src/old.ts", side: "old", startLine: 7, endLine: 7, state: "outdated", body: "Keep this." }),
  reviewComment({ id: "c-3", state: "sent", sentAt: Date.now() - 60_000, body: "Done before." }),
];

/** The bar of the Changes tab, opened (one line until then) when there is a session to review. */
async function renderOpenBar() {
  const user = renderBar();
  await user.click(await screen.findByRole("button", { name: /^Review \(\d\)/ }));
  return user;
}

function renderBar() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <ReviewBar worktreePath={ROOT} />
    </StrictMode>,
  );
  return user;
}

const bar = () => screen.getByRole("region", { name: "Review" });
const dialog = () => screen.getByRole("dialog", { name: "Send the review" });

beforeEach(() => {
  resetStores();
  resetReviewsApiFake();
  resetChangesApiFake();
  vi.mocked(api.listReviewComments).mockResolvedValue(COMMENTS);
  vi.mocked(api.previewReview).mockResolvedValue(reviewPreview({ commentCount: 2 }));
});

describe("review bar", () => {
  it("asks for a session when none is active", () => {
    renderBar();

    expect(screen.getByText("Select a session to review its work.")).toBeInTheDocument();
    expect(api.listReviewComments).not.toHaveBeenCalled();
  });

  it("explains how to start when there is no comment yet", async () => {
    vi.mocked(api.listReviewComments).mockResolvedValue([]);
    addSession();
    await renderOpenBar();

    expect(await screen.findByText(/Click the \+ beside a line of a diff/)).toBeInTheDocument();
  });

  it("is one line until it is opened: how many comments, who they go to and Send", async () => {
    addSession();
    const user = renderBar();

    const title = await within(bar()).findByRole("button", { name: "Review (2)", expanded: false });
    expect(within(bar()).getByText("To Claude 1")).toBeInTheDocument();
    expect(within(bar()).getByRole("button", { name: "Send the review" })).toBeEnabled();
    expect(within(bar()).queryByText("Extract a function.")).not.toBeInTheDocument();

    await user.click(title);
    expect(within(bar()).getByText("Extract a function.")).toBeInTheDocument();
    await user.click(within(bar()).getByRole("button", { name: "Review (2)", expanded: true }));
    expect(within(bar()).queryByText("Extract a function.")).not.toBeInTheDocument();
  });

  it("says the comments could not be read without being opened", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listReviewComments).mockRejectedValueOnce(new Error("ipc closed"));
    addSession();
    const user = renderBar();

    expect(await within(bar()).findByRole("alert")).toHaveTextContent("The comments could not be read.");
    await user.click(within(bar()).getByRole("button", { name: "Try again" }));
    expect(await within(bar()).findByText("Review (2)")).toBeInTheDocument();
  });

  it("counts and lists the unsent comments, and keeps the sent ones in a history", async () => {
    addSession();
    const user = await renderOpenBar();

    expect(await within(bar()).findByText("Review (2)")).toBeInTheDocument();
    expect(within(bar()).getByText("To Claude 1")).toBeInTheDocument();
    expect(within(bar()).getByRole("button", { name: "Show src/app.ts:2–4 in the diff" })).toBeInTheDocument();
    expect(within(bar()).getByText("Extract a function.")).toBeInTheDocument();
    expect(within(bar()).getByText("Outdated")).toBeInTheDocument();
    expect(within(bar()).getByText("src/old.ts:7 (before the change)")).toBeInTheDocument();
    expect(within(bar()).queryByText("Done before.")).toBeNull();

    await user.click(within(bar()).getByRole("button", { name: "Sent (1)" }));
    expect(within(bar()).getByText("Done before.")).toBeInTheDocument();
    expect(within(bar()).getByText(/1 comment$/)).toBeInTheDocument();
  });

  it("jumps to a comment: opens its file's diff and asks for its line", async () => {
    addSession();
    useChangesStore.setState({
      changes: changeSet({ uncommitted: [fileChange("src/app.ts")] }),
      changesStatus: "ready",
    });
    const user = await renderOpenBar();

    await user.click(await within(bar()).findByRole("button", { name: "Show src/app.ts:2–4 in the diff" }));

    expect(useChangesStore.getState().diff?.source).toMatchObject({ group: "uncommitted", file: { path: "src/app.ts" } });
    expect(useReviewsStore.getState().jump).toMatchObject({ file: "src/app.ts", side: "new", line: 2 });
    // A file no longer in the changes has nothing to open.
    expect(within(bar()).getByRole("button", { name: "Show src/old.ts:7 (before the change) in the diff" })).toBeDisabled();
  });

  it("edits and deletes comments from the list", async () => {
    addSession();
    vi.mocked(api.updateReviewComment).mockResolvedValue({ ...COMMENTS[0], body: "Two functions." } as ReviewComment);
    vi.mocked(api.deleteReviewComment).mockResolvedValue();
    const user = await renderOpenBar();

    await user.click(await within(bar()).findByRole("button", { name: "Edit the comment on src/app.ts:2–4" }));
    const box = within(bar()).getByRole("textbox", { name: "Edit the comment on src/app.ts:2–4" });
    expect(box).toHaveFocus();
    expect(useReviewsStore.getState().editing).toEqual(["c-1"]);
    await user.clear(box);
    await user.type(box, "Two functions.");
    await user.click(within(bar()).getByRole("button", { name: /^Save/ }));
    expect(api.updateReviewComment).toHaveBeenCalledWith("c-1", "Two functions.");
    expect(await within(bar()).findByText("Two functions.")).toBeInTheDocument();
    expect(useReviewsStore.getState().editing).toEqual([]);

    await user.click(within(bar()).getByRole("button", { name: "Delete the comment on src/old.ts:7 (before the change)" }));
    expect(api.deleteReviewComment).toHaveBeenCalledWith("c-2");
  });

  it("previews the message with the note and sends it; the session's terminal takes the keyboard", async () => {
    addSession();
    vi.mocked(api.sendReview).mockResolvedValue(reviewSent({ delivery: "delivered" }));
    const user = renderBar();

    await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
    expect(await within(dialog()).findByText(/Review of your work/)).toBeInTheDocument();
    expect(within(dialog()).getByText("To Claude 1")).toBeInTheDocument();
    expect(api.previewReview).toHaveBeenCalledWith({ sessionId: "s-1", worktreePath: ROOT, subagentId: null, note: null });

    await user.type(within(dialog()).getByRole("textbox", { name: "Overall note (optional)" }), "Thanks!");
    await vi.waitFor(() => {
      expect(api.previewReview).toHaveBeenLastCalledWith({ sessionId: "s-1", worktreePath: ROOT, subagentId: null, note: "Thanks!" });
    });
    const before = useSessionsStore.getState().focusRequest;
    await user.click(within(dialog()).getByRole("button", { name: "Send to the session" }));

    expect(api.sendReview).toHaveBeenCalledWith({
      sessionId: "s-1",
      worktreePath: ROOT,
      subagentId: null,
      note: "Thanks!",
      previewedMessage: reviewPreview().message,
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual(["Review sent to Claude 1."]);
    expect(useSessionsStore.getState().focusRequest).toBe(before + 1);
  });

  it("addresses a subagent's work through its session", async () => {
    addSession();
    useAgentsStore.setState({
      runs: { "s-1": [agentRun({ id: "ag-1", agentType: "Explore", description: "Map auth", activeWorktree: ROOT })] },
      selected: { sessionId: "s-1", agentId: "ag-1" },
    });
    vi.mocked(api.previewReview).mockResolvedValue(
      reviewPreview({ target: { kind: "subagent", agentId: "ag-1", agentType: "Explore", description: "Map auth" } }),
    );
    const user = renderBar();

    expect(await within(bar()).findByText("About subagent Explore “Map auth”, via Claude 1")).toBeInTheDocument();
    await user.click(within(bar()).getByRole("button", { name: "Send the review" }));

    await vi.waitFor(() => {
      expect(api.previewReview).toHaveBeenCalledWith(expect.objectContaining({ subagentId: "ag-1" }));
    });
    expect(within(dialog()).getByText("About subagent Explore “Map auth”, via Claude 1")).toBeInTheDocument();
  });

  it("says a working agent gets the review queued", async () => {
    addSession({ state: "working" });
    vi.mocked(api.sendReview).mockResolvedValue(reviewSent({ delivery: "queued" }));
    const user = renderBar();

    await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
    expect(within(dialog()).getByText(/the review waits in its queue/)).toBeInTheDocument();
    await user.click(within(dialog()).getByRole("button", { name: "Send to the session" }));

    expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual([
      "Review queued: Claude 1 gets it when its turn ends.",
    ]);
  });

  it.each([
    [{ state: "exited", code: 0 }, "The session's CLI has exited."],
    [{ state: "waiting", reason: "permission" }, "The session waits for your answer to its own prompt. Answer it first."],
    [{ state: "starting" }, "The session is still starting."],
  ] as const)("cannot send while the session is %j, and says why", async (status, reason) => {
    addSession(status);
    renderBar();

    const send = await within(bar()).findByRole("button", { name: "Send the review" });
    expect(send).toBeDisabled();
    expect(send.closest("[title]")).toHaveAttribute("title", reason);
  });

  it("keeps the dialog open and says why when the send is refused", async () => {
    addSession();
    vi.mocked(api.sendReview).mockRejectedValue({ kind: "sessionUnavailable", message: "its CLI exited" });
    const user = renderBar();

    await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
    await user.click(within(dialog()).getByRole("button", { name: "Send to the session" }));

    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("The session cannot take the review now.");
  });

  describe("what was previewed is what is sent", () => {
    const send = () => within(dialog()).getByRole("button", { name: "Send to the session" });
    const readAgain = () => within(dialog()).getByRole("button", { name: "I read it again" });

    it("asks to read the new message when the comments change while it is open", async () => {
      addSession();
      vi.mocked(api.sendReview).mockResolvedValue(reviewSent());
      const user = renderBar();
      await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
      await within(dialog()).findByText(/Review of your work/);
      expect(within(dialog()).queryByRole("button", { name: "I read it again" })).toBeNull();

      vi.mocked(api.previewReview).mockResolvedValue(reviewPreview({ message: "Another message" }));
      vi.mocked(api.listReviewComments).mockResolvedValue([{ ...COMMENTS[0], body: "Another." } as ReviewComment]);
      act(() => {
        useReviewsStore.getState().handleChanged({ sessionId: "s-1", worktreePath: ROOT });
      });

      expect(await within(dialog()).findByText("Another message")).toBeInTheDocument();
      expect(within(dialog()).getByRole("status")).toHaveTextContent(
        "The review changed while this was open. Read the message again before you send it.",
      );
      expect(send()).toBeDisabled();

      await user.click(readAgain());
      expect(within(dialog()).getByRole("status")).toBeEmptyDOMElement();
      await user.click(send());
      expect(api.sendReview).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ previewedMessage: "Another message" }));
    });

    it("asks too when the review is now about a subagent", async () => {
      addSession();
      const user = renderBar();
      await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
      await within(dialog()).findByText(/Review of your work/);

      act(() => {
        useAgentsStore.setState({
          runs: { "s-1": [agentRun({ id: "ag-1", activeWorktree: ROOT })] },
          selected: { sessionId: "s-1", agentId: "ag-1" },
        });
      });

      expect(readAgain()).toBeInTheDocument();
      expect(send()).toBeDisabled();
    });

    it("lists the same comments again without asking anything", async () => {
      addSession();
      const user = renderBar();
      await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
      await within(dialog()).findByText(/Review of your work/);

      vi.mocked(api.listReviewComments).mockResolvedValue(COMMENTS.map((comment) => ({ ...comment })));
      act(() => {
        useReviewsStore.getState().handleChanged({ sessionId: "s-1", worktreePath: ROOT });
      });
      await settle();

      expect(send()).toBeEnabled();
      expect(api.previewReview).toHaveBeenCalledTimes(1);
    });

    it("fetches the message again when the one previewed is outdated, and sends nothing until it is read", async () => {
      addSession();
      vi.mocked(api.sendReview).mockRejectedValueOnce({ kind: "previewOutdated", message: "outdated" }).mockResolvedValue(reviewSent());
      const user = renderBar();
      await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));
      await within(dialog()).findByText(/Review of your work/);

      vi.mocked(api.previewReview).mockResolvedValue(reviewPreview({ message: "The message now" }));
      await user.click(send());

      expect(await within(dialog()).findByText("The message now")).toBeInTheDocument();
      expect(within(dialog()).getByRole("status")).toHaveTextContent("Nothing was sent: check the message again.");
      expect(send()).toBeDisabled();

      await user.click(readAgain());
      await user.click(send());
      expect(api.sendReview).toHaveBeenLastCalledWith(expect.objectContaining({ previewedMessage: "The message now" }));
      expect(screen.queryByRole("dialog")).toBeNull();
    });
  });

  it("tells what the quoted text holds, marks what does not show, and still sends", async () => {
    addSession();
    const pathReferences = Array.from({ length: 10 }, (_, index) => `@/lib/${index}`);
    vi.mocked(api.previewReview).mockResolvedValue(
      reviewPreview({ message: "a\u202Eb", warnings: { pathReferences, invisibleCharacters: ["U+202E"] } }),
    );
    const user = renderBar();
    await user.click(await within(bar()).findByRole("button", { name: "Send the review" }));

    const paths = await within(dialog()).findByRole("note", { name: "Text with an @" });
    expect(paths).toHaveTextContent("The agent may read these as files to open. If they are imports or names in the code, that is fine.");
    expect(within(paths).getByText("@/lib/7")).toBeInTheDocument();
    expect(within(paths).queryByText("@/lib/8")).toBeNull();
    expect(within(paths).getByText("and 2 more")).toBeInTheDocument();
    expect(within(dialog()).getByRole("note", { name: "Characters that do not show" })).toHaveTextContent("U+202E");
    expect(within(dialog()).getByRole("region", { name: "Message" })).toHaveTextContent("aU+202Eb");
    expect(within(dialog()).getByRole("button", { name: "Send to the session" })).toBeEnabled();
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    addSession();
    renderBar();

    expect(await screen.findByText("Revisión (2)")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Enviar la revisión" })).toBeInTheDocument();
  });
});
