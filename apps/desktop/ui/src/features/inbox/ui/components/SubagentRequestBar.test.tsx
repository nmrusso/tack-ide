import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/inbox/adapters/inboxApi";
import { pendingRequest } from "@/features/inbox/domain/pendingRequests.fixtures";
import { keyOf, PAUSE_MS } from "@/features/inbox/domain/requests";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver, triggerResize } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { SubagentRequestBar } from "./SubagentRequestBar";

vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) =>
  (await import("@/features/inbox/adapters/inboxApi.fake")).mockInboxApi(importOriginal),
);

/** A request of the subagent `a1`, which writes coupon tests. */
const asked = (overrides: Partial<PendingRequest> & { id: string }) =>
  pendingRequest({ agentId: "a1", agentType: "general-purpose", agentDescription: "Write coupon tests", ...overrides });

const LONG = asked({
  id: "long",
  summary: "pnpm test",
  detail: { kind: "command", command: "pnpm test\nrm -rf dist", description: null, sandboxDisabled: false, runInBackground: false },
});

/** jsdom lays nothing out: how tall the bar's text is, and how much of it its pane leaves room for. */
let layout = { text: 40, room: 40 };

/** A browser's observer reports once as it starts; the fake one when told. */
function measured() {
  act(() => {
    triggerResize();
  });
}

/** The pane, the text or the font changed size. */
function resize(change: Partial<typeof layout>) {
  layout = { ...layout, ...change };
  measured();
}

function list(requests: PendingRequest[]) {
  act(() => {
    useInboxStore.setState({ bySession: { "s-1": requests } });
  });
  measured();
}

function renderBar(requests: PendingRequest[], { settled = true } = {}) {
  list(requests);
  render(
    <>
      <button type="button">terminal</button>
      <SubagentRequestBar sessionId="s-1" />
    </>,
  );
  measured();
  if (settled) wait(PAUSE_MS);
}

function wait(ms: number) {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
}

const bar = () => screen.getByRole("region");
const button = (name: string) => within(bar()).getByRole("button", { name });
const buttons = () => within(bar()).getAllByRole("button").map((b) => b.textContent);
const answers = () => vi.mocked(api.answerPendingRequest).mock.calls.map(([session, id, answer]) => [session, id, answer]);

beforeEach(() => {
  vi.useFakeTimers();
  installFakeResizeObserver();
  layout = { text: 40, room: 40 };
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(() => layout.text);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockImplementation(() => Math.min(layout.text, layout.room));
  vi.mocked(api.answerPendingRequest).mockResolvedValue(undefined);
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("the bar over the terminal while a subagent waits for an answer", () => {
  it("says who asks, for what and where, with Review, Deny and Allow", () => {
    renderBar([asked({ id: "r1" })]);

    const text = within(bar()).getByRole("status");
    expect(text).toHaveTextContent("general-purpose · Write coupon tests asks for permission");
    expect(text).toHaveTextContent("pnpm test");
    expect(text).toHaveTextContent("/work/alpha");
    expect(buttons()).toEqual(["Review", "Deny", "Allow"]);
  });

  it("shows nothing for the main agent's requests, nor for one that only the terminal takes", () => {
    renderBar([pendingRequest({ id: "main" }), asked({ id: "late", kind: "openSession" })]);

    expect(screen.queryByRole("region")).not.toBeInTheDocument();
  });

  it("shows the oldest of several, and how many there are; the next comes once it is answered", () => {
    renderBar([pendingRequest({ id: "main" }), asked({ id: "r1" }), asked({ id: "r2", summary: "ls", detail: { kind: "file", filePath: "/work/b.ts" } })]);

    expect(bar()).toHaveTextContent("(1 of 2)");
    expect(bar()).toHaveTextContent("pnpm test");

    list([asked({ id: "r2", detail: { kind: "file", filePath: "/work/b.ts" } })]);
    expect(bar()).toHaveTextContent("/work/b.ts");
    expect(bar()).not.toHaveTextContent("(1 of");
    // A new one under the pointer: its own pause.
    expect(bar()).toHaveAttribute("data-settling");
  });

  it("allows and denies from the bar", async () => {
    renderBar([asked({ id: "r1" })]);
    fireEvent.click(button("Allow"));
    await settle();
    expect(answers()).toEqual([["s-1", "r1", { kind: "allow" }]]);

    list([asked({ id: "r2" })]);
    wait(PAUSE_MS);
    fireEvent.click(button("Deny"));
    await settle();
    expect(answers()[1]).toEqual(["s-1", "r2", { kind: "deny", message: "" }]);
  });

  it("Review opens the inbox on that request", () => {
    renderBar([asked({ id: "r1" }), asked({ id: "r2" })]);

    fireEvent.click(button("Review"));

    expect(useInboxStore.getState()).toMatchObject({ isOpen: true, current: keyOf(pendingRequest({ id: "r1" })) });
    expect(answers()).toEqual([]);
  });

  it("offers no Allow when a glance cannot show the whole request, and says there is more", () => {
    renderBar([LONG]);

    expect(buttons()).toEqual(["Review", "Deny"]);
    expect(bar()).toHaveTextContent("There is more to it than fits here");
  });

  it("names the common harmless fields an allow approves too", () => {
    renderBar([
      asked({ id: "r1", unshownFields: ["timeout"], toolInputJson: JSON.stringify({ command: "pnpm test", timeout: 120_000 }) }),
    ]);

    expect(bar()).toHaveTextContent("Time limit: 120 sec");
    expect(buttons()).toContain("Allow");
  });

  it("a question or a plan is only reviewed", () => {
    renderBar([asked({ id: "q", kind: "question", summary: "Which database?", detail: { kind: "questions", questions: [] } })]);
    expect(bar()).toHaveTextContent("has a question for you");
    expect(bar()).toHaveTextContent("Which database?");
    expect(buttons()).toEqual(["Review"]);

    list([asked({ id: "p", kind: "plan", summary: "", detail: { kind: "plan", plan: "# Plan", planFilePath: null } })]);
    expect(bar()).toHaveTextContent("wants you to approve its plan");
    expect(buttons()).toEqual(["Review"]);
  });
});

describe("a pane without room for the whole request", () => {
  it("offers no Allow and says why; Review and Deny stay", () => {
    layout = { text: 90, room: 60 };
    renderBar([asked({ id: "r1" })]);

    expect(buttons()).toEqual(["Review", "Deny"]);
    expect(bar()).toHaveTextContent("Too long to show here: review it.");
    fireEvent.click(button("Review"));
    expect(useInboxStore.getState().isOpen).toBe(true);
  });

  it("offers none before anything was measured", () => {
    act(() => {
      useInboxStore.setState({ bySession: { "s-1": [asked({ id: "r1" })] } });
    });
    render(<SubagentRequestBar sessionId="s-1" />);
    expect(buttons()).toEqual(["Review", "Deny"]);

    measured();
    expect(buttons()).toEqual(["Review", "Deny", "Allow"]);
  });

  it("takes Allow away as soon as part of it is cut: a smaller pane, a bigger font", () => {
    renderBar([asked({ id: "r1" })]);
    expect(buttons()).toContain("Allow");

    resize({ room: 30 });
    expect(buttons()).not.toContain("Allow");
    resize({ room: 60 });
    expect(buttons()).toContain("Allow");
    resize({ text: 80 });
    expect(buttons()).not.toContain("Allow");
  });

  it("Allow comes back with the pause of something new: it may come up under the pointer", async () => {
    layout = { text: 90, room: 60 };
    renderBar([asked({ id: "r1" })]);
    expect(bar()).not.toHaveAttribute("data-settling");

    resize({ room: 90 });
    expect(bar()).toHaveAttribute("data-settling");
    fireEvent.click(button("Allow"));
    await settle();
    expect(answers()).toEqual([]);

    wait(PAUSE_MS);
    fireEvent.click(button("Allow"));
    await settle();
    expect(answers()).toHaveLength(1);
  });

  it("a press measures again: a pane that shrank a moment ago allows nothing", async () => {
    renderBar([asked({ id: "r1" })]);

    layout = { text: 40, room: 20 };
    fireEvent.click(button("Allow"));
    await settle();

    expect(answers()).toEqual([]);
  });
});

describe("the bar's safety", () => {
  it("a press as it comes up answers nothing and starts its pause over", async () => {
    renderBar([asked({ id: "r1" })], { settled: false });
    wait(PAUSE_MS - 100);
    fireEvent.pointerDown(button("Allow"));
    fireEvent.click(button("Allow"));
    wait(200);
    fireEvent.click(button("Allow"));
    await settle();
    expect(answers()).toEqual([]);

    wait(PAUSE_MS);
    fireEvent.click(button("Allow"));
    await settle();
    expect(answers()).toHaveLength(1);
  });

  it("one press, one answer: its buttons are off while it is being sent", async () => {
    vi.mocked(api.answerPendingRequest).mockReturnValue(new Promise(() => undefined));
    renderBar([asked({ id: "r1" })]);

    fireEvent.click(button("Allow"));
    expect(button("Allow")).toBeDisabled();
    expect(button("Deny")).toBeDisabled();
    fireEvent.click(button("Allow"));
    await settle();

    expect(answers()).toHaveLength(1);
  });

  it("never takes the keyboard from the terminal: not as it comes up, nor with a press", () => {
    list([]);
    render(
      <>
        <button type="button">terminal</button>
        <SubagentRequestBar sessionId="s-1" />
      </>,
    );
    screen.getByRole("button", { name: "terminal" }).focus();
    list([asked({ id: "r1" })]);

    expect(screen.getByRole("button", { name: "terminal" })).toHaveFocus();
    // The browser moves the focus on the default action of a mouse press: there is none.
    expect(fireEvent.mouseDown(button("Allow"))).toBe(false);
  });

  it("a key still down presses nothing", () => {
    renderBar([asked({ id: "r1" })]);

    expect(fireEvent.keyDown(button("Allow"), { key: "Enter", repeat: true })).toBe(false);
  });

  it("answered from the keyboard, it gives the keyboard back to the terminal", async () => {
    renderBar([asked({ id: "r1" })]);
    useSessionsStore.setState({ sessions: [session("s-1")], activeId: "s-1" });
    const before = useSessionsStore.getState().focusRequest;
    button("Allow").focus();

    fireEvent.click(button("Allow"));
    await settle();

    expect(useSessionsStore.getState().focusRequest).not.toBe(before);
  });

  it("says why an answer was not taken", async () => {
    vi.mocked(api.answerPendingRequest).mockRejectedValue({ kind: "io", message: "x" });
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    renderBar([asked({ id: "r1" })]);

    fireEvent.click(button("Deny"));
    await settle();

    expect(within(bar()).getByRole("alert")).not.toBeEmptyDOMElement();
  });

  it("lies over the terminal and takes no room of its own, so the terminal keeps its size", () => {
    renderBar([asked({ id: "r1" })]);

    expect(bar()).toHaveClass("absolute");
  });
});

it("speaks Spanish", async () => {
  renderBar([asked({ id: "r1" })]);

  await act(() => i18n.changeLanguage("es"));

  expect(bar()).toHaveTextContent("general-purpose · Write coupon tests pide permiso");
  expect(buttons()).toEqual(["Revisar", "Rechazar", "Permitir"]);
});
