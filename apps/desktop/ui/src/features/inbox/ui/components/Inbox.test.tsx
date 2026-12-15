import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useEffect, useRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsStore } from "@/features/agents";
import * as api from "@/features/inbox/adapters/inboxApi";
import type { PendingRequest, PendingRequestsChange } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { pendingRequest } from "@/features/inbox/domain/pendingRequests.fixtures";
import { useProjectsStore } from "@/features/projects";
import { useSessionsStore, type SessionView } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { attachShortcutDispatcher, resetShortcutHandlers, resetShortcutOverrides } from "@/shared/shortcuts";
import { InboxButton } from "./InboxButton";
import { InboxDialog } from "./InboxDialog";
import { SessionInboxBadge } from "./SessionInboxBadge";
import { useInbox } from "../hooks/useInbox";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isInboxCommandError: actual.isInboxCommandError,
    listPendingRequests: vi.fn(),
    answerPendingRequest: vi.fn(),
    onPendingRequestsChanged: vi.fn(),
  };
});
vi.mock("@/features/session-status/adapters/sessionStatusApi", async (importOriginal) => vi.mockObject(await importOriginal()));

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const statusApi = await vi.importMock<typeof import("@/features/session-status/adapters/sessionStatusApi")>(
  "@/features/session-status/adapters/sessionStatusApi",
);

let changed: ((change: PendingRequestsChange) => void) | undefined;
let notificationClicked: ((sessionId: string) => void) | undefined;
let detach: () => void = () => undefined;

function session(id: string, name: string, overrides: Partial<SessionView> = {}): SessionView {
  return {
    id,
    projectId: "p-1",
    provider: "claude",
    name,
    cwd: "/work/alpha",
    providerSessionId: null,
    status: { state: "waiting", reason: "permission" },
    tabOrder: 0,
    terminalId: `t-${id}`,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    ...overrides,
  };
}

/**
 * A session's terminal as the panes mount it: after a render, it takes the keyboard on each focus
 * request while its session is the active one (not on mount: the tests start with nothing focused).
 */
function FakeTerminal({ sessionId }: { sessionId: string }) {
  const ref = useRef<HTMLButtonElement>(null);
  const request = useSessionsStore((s) => (s.activeId === sessionId ? s.focusRequest : null));
  const seen = useRef(request);
  useEffect(() => {
    if (request === seen.current) return;
    seen.current = request;
    if (request !== null) ref.current?.focus();
  }, [request]);
  return (
    <button ref={ref} type="button">
      {`terminal ${sessionId}`}
    </button>
  );
}

/** The inbox as the app mounts it: the wiring, the status-bar counter, the panel and a sidebar badge. */
function Harness() {
  useInbox();
  return (
    <>
      <FakeTerminal sessionId="s-1" />
      <FakeTerminal sessionId="s-2" />
      <SessionInboxBadge sessionId="s-2" />
      <InboxButton />
      <InboxDialog />
    </>
  );
}

async function renderInbox(requests: PendingRequest[]) {
  vi.mocked(api.listPendingRequests).mockResolvedValue(requests);
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Harness />
    </StrictMode>,
  );
  await settle();
  return user;
}

/** Opens the inbox with its keys; the pause it opens with is taken as over (its own tests wait for it). */
async function openWithKeys(user: ReturnType<typeof userEvent.setup>) {
  await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
  act(() => {
    if (useInboxStore.getState().isOpen) useInboxStore.setState({ settling: false, currentOrigin: "chosen" });
  });
  return screen.getByRole("dialog", { name: "Inbox" });
}

const terminal = (sessionId: string) => screen.getByRole("button", { name: `terminal ${sessionId}` });

const list = () => screen.getByRole("group", { name: /Pending requests|Pedidos pendientes/ });
const requests = () => within(list()).queryAllByRole("listitem");
const item = (name: string | RegExp) => within(list()).getByRole("listitem", { name });
/** Waits until the list, which just changed, takes answers again. */
const pauseEnds = () =>
  waitFor(() => {
    expect(list()).not.toHaveAttribute("data-settling");
  });
const answered = () => vi.mocked(api.answerPendingRequest).mock.calls.map(([, id, answer]) => [id, answer.kind]);
const current = () => requests().find((li) => li.getAttribute("aria-current") === "true");

beforeEach(() => {
  resetShortcutHandlers();
  detach = attachShortcutDispatcher();
  changed = undefined;
  notificationClicked = undefined;
  vi.mocked(api.onPendingRequestsChanged).mockImplementation((listener) => {
    changed = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(api.answerPendingRequest).mockResolvedValue(undefined);
  vi.mocked(statusApi.onFocusSession).mockImplementation((listener) => {
    notificationClicked = listener;
    return Promise.resolve(() => undefined);
  });
  useProjectsStore.setState({
    projects: [{ id: "p-1", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true }],
    activeProjectId: "p-1",
    loaded: true,
  });
  useSessionsStore.setState({
    sessions: [session("s-1", "build", { tabOrder: 0 }), session("s-2", "api", { tabOrder: 1 })],
    activeId: "s-1",
  });
});

afterEach(() => {
  detach();
  resetShortcutOverrides();
});

describe("inbox: counter and panel", () => {
  it("counts every waiting request in the status bar and opens with Ctrl+Shift+A, grouped by session with the subagent", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "r1", sessionId: "s-1", receivedAt: 1 }),
      pendingRequest({
        id: "r2",
        sessionId: "s-2",
        receivedAt: 2,
        agentId: "a-7",
        agentType: "Explore",
        agentDescription: "Map the order queries",
        toolName: "Read",
        summary: "/work/alpha/src/orders.ts",
        detail: { kind: "file", filePath: "/work/alpha/src/orders.ts" },
      }),
    ]);

    const counter = screen.getByRole("button", { name: "Inbox: 2 requests waiting" });
    expect(counter).toHaveAttribute("title", "Inbox: 2 requests waiting (Ctrl+Shift+A)");

    const inbox = await openWithKeys(user);
    const groups = within(inbox).getAllByRole("region");
    expect(groups.map((g) => g.getAttribute("aria-label"))).toEqual(["build", "api"]);
    expect(within(within(inbox).getByRole("region", { name: "api" })).getByRole("listitem", { name: "Read: /work/alpha/src/orders.ts" })).toHaveTextContent(
      "Explore · Map the order queries",
    );
    expect(current()).toHaveAccessibleName("Bash: pnpm test");
  });

  it("says when nothing waits, and Ctrl+Shift+A closes it to the active session's terminal", async () => {
    const user = await renderInbox([]);
    expect(screen.getByRole("button", { name: "Inbox: nothing waiting" })).toBeInTheDocument();
    terminal("s-2").focus();

    const inbox = await openWithKeys(user);
    expect(within(inbox).getByText("Nothing is waiting for you.")).toBeInTheDocument();

    await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
    await settle();
    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(terminal("s-1")).toHaveFocus();
  });

  it("follows pending-requests-changed live: answered in the terminal, the item leaves", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" }), pendingRequest({ id: "r2", summary: "pnpm lint" })]);
    await openWithKeys(user);

    act(() => {
      changed?.({ sessionId: "s-1", requests: [pendingRequest({ id: "r2", summary: "pnpm lint" })] });
    });

    expect(requests()).toHaveLength(1);
    // The counter is behind the open panel (hidden from the accessibility tree meanwhile).
    expect(screen.getByRole("button", { name: "Inbox: 1 request waiting", hidden: true })).toBeInTheDocument();
  });
});

describe("inbox: answering a permission", () => {
  it("allows once", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    await openWithKeys(user);

    await user.click(within(item("Bash: pnpm test")).getByRole("button", { name: "Allow" }));

    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "r1", { kind: "allow" });
    expect(requests()).toHaveLength(0);
  });

  it("allows always with the rule Claude suggests, saying where it is kept", async () => {
    const user = await renderInbox([
      pendingRequest({
        id: "r1",
        suggestions: [
          {
            kind: "addRules",
            behavior: "allow",
            destination: "localSettings",
            rules: [{ toolName: "Bash", ruleContent: "pnpm test:*" }],
            mode: null,
            directories: [],
          },
        ],
      }),
    ]);
    await openWithKeys(user);

    const always = within(item("Bash: pnpm test")).getByRole("button", { name: "Always allow Bash(pnpm test:*)" });
    expect(always).toHaveAccessibleDescription(/\.claude\/settings\.local\.json/);
    await user.click(always);

    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "r1", { kind: "allowAlways", suggestion: 0 });
  });

  it("denies with a message for the agent", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    await openWithKeys(user);

    const request = item("Bash: pnpm test");
    await user.type(within(request).getByRole("textbox", { name: "Why it is denied" }), "use the e2e script");
    await user.click(within(request).getByRole("button", { name: "Deny" }));

    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "r1", { kind: "deny", message: "use the e2e script" });
  });

  it("drops an item answered elsewhere without an error, and shows why a refused answer failed", async () => {
    vi.mocked(api.answerPendingRequest)
      .mockRejectedValueOnce({ kind: "gone", message: "answered in the terminal" })
      .mockRejectedValueOnce({ kind: "invalidAnswer", message: "no such suggestion" });
    const user = await renderInbox([pendingRequest({ id: "r1" }), pendingRequest({ id: "r2", summary: "pnpm lint" })]);
    await openWithKeys(user);

    await user.click(within(item("Bash: pnpm test")).getByRole("button", { name: "Allow" }));
    expect(screen.queryByRole("listitem", { name: "Bash: pnpm test" })).not.toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();

    await pauseEnds();
    await user.click(within(item("Bash: pnpm lint")).getByRole("button", { name: "Allow" }));
    expect(within(item("Bash: pnpm lint")).getByRole("alert")).toHaveTextContent("That answer does not fit this request.");
  });
});

describe("inbox: keyboard first", () => {
  it("moves with ↑↓, allows with A, denies with D", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "r1", receivedAt: 1 }),
      pendingRequest({ id: "r2", receivedAt: 2, summary: "pnpm lint" }),
      pendingRequest({ id: "r3", receivedAt: 3, summary: "rm -rf dist" }),
    ]);
    await openWithKeys(user);

    await user.keyboard("{ArrowDown}");
    expect(current()).toHaveAccessibleName("Bash: pnpm lint");
    await user.keyboard("a");
    expect(api.answerPendingRequest).toHaveBeenLastCalledWith("s-1", "r2", { kind: "allow" });
    expect(current()).toHaveAccessibleName("Bash: rm -rf dist");

    await user.keyboard("{ArrowUp}");
    expect(current()).toHaveAccessibleName("Bash: pnpm test");
    await user.keyboard("d");
    expect(api.answerPendingRequest).toHaveBeenLastCalledWith("s-1", "r1", { kind: "deny", message: "" });
  });

  it("never takes a letter typed in a field as a key", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    await openWithKeys(user);

    await user.type(within(item("Bash: pnpm test")).getByRole("textbox", { name: "Why it is denied" }), "a d");

    expect(api.answerPendingRequest).not.toHaveBeenCalled();
  });

  it("Enter goes to the request's session: its terminal takes the keyboard and the subagent is selected", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "r1", sessionId: "s-2", agentId: "a-7", agentType: "Explore", agentDescription: "Map" }),
    ]);
    const before = useSessionsStore.getState().focusRequest;
    await openWithKeys(user);

    await user.keyboard("{Enter}");

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(before);
    expect(useAgentsStore.getState().selected).toEqual({ sessionId: "s-2", agentId: "a-7" });
  });

  it("a click on an item's header goes to its session", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1", sessionId: "s-2" })]);
    await openWithKeys(user);

    await user.click(within(item("Bash: pnpm test")).getByRole("button", { name: "Go to the session api" }));

    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(useAgentsStore.getState().selected).toBeNull();
    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
  });

  it("going to a session leaves the keyboard to its terminal, not to the active one's", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1", sessionId: "s-2" })]);
    terminal("s-1").focus();
    await openWithKeys(user);

    await user.keyboard("{Enter}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(terminal("s-2")).toHaveFocus();
  });

  it("opened from the status bar's counter, Esc gives the keyboard to the active session's terminal, not the counter", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    const counter = screen.getByRole("button", { name: "Inbox: 1 request waiting" });

    await user.click(counter);
    expect(screen.getByRole("dialog", { name: "Inbox" })).toBeInTheDocument();
    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(terminal("s-1")).toHaveFocus();
    expect(counter).not.toHaveFocus();
  });

  it("opened from a sidebar badge, its close button gives the keyboard to the active session's terminal, not the badge", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1", sessionId: "s-2" })]);
    const badge = screen.getByRole("button", { name: "1 request waiting: open the inbox" });

    await user.click(badge);
    await user.click(within(screen.getByRole("dialog", { name: "Inbox" })).getByRole("button", { name: "Close the inbox" }));
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(useSessionsStore.getState().activeId).toBe("s-1");
    expect(terminal("s-1")).toHaveFocus();
    expect(badge).not.toHaveFocus();
  });

  it("opened with Ctrl+Shift+A, a click outside gives the keyboard to the active session's terminal", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    screen.getByRole("button", { name: "Inbox: 1 request waiting" }).focus();
    await openWithKeys(user);
    await settle();

    // The overlay covers everything around the inbox.
    const outside = document.querySelector<HTMLElement>("[data-slot='dialog-overlay']");
    if (!outside) throw new Error("no overlay");
    fireEvent.pointerDown(outside, { button: 0 });
    fireEvent.click(outside, { button: 0 });

    // The click closes it a microtask later, and the focus moves a task after the close.
    await waitFor(() => {
      expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    });
    await waitFor(() => {
      expect(terminal("s-1")).toHaveFocus();
    });
  });

  it("opened with nothing focused, closing gives the keyboard to the active session's terminal", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    act(() => {
      useInboxStore.getState().open();
    });
    const before = useSessionsStore.getState().focusRequest;

    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(before);
    expect(terminal("s-1")).toHaveFocus();
  });

  it("with no active session, closing asks no terminal for the keyboard", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    act(() => {
      useSessionsStore.setState({ activeId: null });
    });
    const counter = screen.getByRole("button", { name: "Inbox: 1 request waiting" });
    await user.click(counter);
    const before = useSessionsStore.getState().focusRequest;

    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(useSessionsStore.getState().focusRequest).toBe(before);
    expect(terminal("s-1")).not.toHaveFocus();
    expect(terminal("s-2")).not.toHaveFocus();
  });
});

describe("inbox: one press answers one request the user chose", () => {
  const r1 = pendingRequest({ id: "r1", receivedAt: 1 });
  const r2 = pendingRequest({ id: "r2", sessionId: "s-2", receivedAt: 2, summary: "pnpm lint" });
  const r3 = pendingRequest({ id: "r3", sessionId: "s-2", receivedAt: 3, summary: "rm -rf dist" });
  /** `r1` leaves without an answer from here (answered in its terminal). */
  const r1Leaves = () => {
    act(() => {
      changed?.({ sessionId: "s-1", requests: [] });
    });
  };
  /** One more keydown of a key that is still down; the webview may or may not flag it as repeated. */
  const stillDown = async (key: string, code: string, repeat: boolean) => {
    fireEvent.keyDown(document.activeElement ?? document.body, { key, code, repeat });
    await settle();
  };
  const allowOf = (name: string) => within(item(name)).getByRole("button", { name: "Allow" });

  it.each([
    ["a", "allow"],
    ["d", "deny"],
  ])("a held %s answers only the current request, with or without the repeat flag", async (key, kind) => {
    const user = await renderInbox([r1, r2, r3]);
    await openWithKeys(user);

    await user.keyboard(`{${key}>4}`);
    await pauseEnds();
    await stillDown(key, `Key${key.toUpperCase()}`, false);
    await stillDown(key, `Key${key.toUpperCase()}`, true);

    expect(answered()).toEqual([["r1", kind]]);

    await user.keyboard(`{/${key}}${key}`);
    expect(answered()).toEqual([
      ["r1", kind],
      ["r2", kind],
    ]);
  });

  it("a repeated key alone answers nothing", async () => {
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);

    await stillDown("a", "KeyA", true);

    expect(answered()).toEqual([]);
  });

  it.each([true, false])("the A of the opening chord, still down after Ctrl and Shift, allows nothing (repeat flag: %s)", async (repeat) => {
    const user = await renderInbox([r1, r2]);

    await user.keyboard("{Control>}{Shift>}{A>}{/Shift}{/Control}");
    await stillDown("a", "KeyA", repeat);
    expect(answered()).toEqual([]);

    await user.keyboard("{/A}");
    await pauseEnds();
    await user.keyboard("a");
    expect(answered()).toEqual([["r1", "allow"]]);
  });

  it("opening it starts the pause: the second click of a double click, or a key pressed unseen, answers nothing", async () => {
    const user = await renderInbox([r1, r2]);
    await user.click(screen.getByRole("button", { name: "1 request waiting: open the inbox" }));

    await expect(user.click(allowOf("Bash: pnpm lint"))).rejects.toThrow(/pointer-events/);
    await user.keyboard("a");
    expect(answered()).toEqual([]);

    await pauseEnds();
    await user.keyboard("a");
    expect(answered()).toEqual([["r2", "allow"]]);
  });

  it("a held Enter presses Allow once, and does not go to the next request's session", async () => {
    const user = await renderInbox([r1, r2, r3]);
    await openWithKeys(user);
    act(() => {
      allowOf("Bash: pnpm test").focus();
    });

    await user.keyboard("{Enter>5}");
    await pauseEnds();
    await stillDown("Enter", "Enter", false);
    await stillDown("Enter", "Enter", true);

    expect(answered()).toEqual([["r1", "allow"]]);
    expect(screen.getByRole("dialog", { name: "Inbox" })).toBeInTheDocument();
  });

  it("a held Enter in the deny field denies once, also when the answer is refused", async () => {
    vi.mocked(api.answerPendingRequest).mockRejectedValue({ kind: "internal", message: "down" });
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);
    await user.click(within(item("Bash: pnpm test")).getByRole("textbox", { name: "Why it is denied" }));

    await user.keyboard("no{Enter>5/}");

    expect(answered()).toEqual([["r1", "deny"]]);
  });

  it("when the current request leaves by itself, no key acts on its neighbour until the user chooses it", async () => {
    const user = await renderInbox([r1, r2, r3]);
    await openWithKeys(user);
    r1Leaves();
    expect(current()).toHaveAccessibleName("Bash: pnpm lint");

    await user.keyboard("a");
    await pauseEnds();
    await user.keyboard("ad{Enter}");
    expect(answered()).toEqual([]);
    expect(screen.getByRole("dialog", { name: "Inbox" })).toBeInTheDocument();
    expect(screen.getByRole("status")).toHaveTextContent("The selection moved by itself: press ↑ or ↓, or click a request, to choose it.");

    // The arrow chooses the one shown, it does not skip it.
    await user.keyboard("{ArrowDown}");
    expect(current()).toHaveAccessibleName("Bash: pnpm lint");
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
    await user.keyboard("a");
    expect(answered()).toEqual([["r2", "allow"]]);
  });

  it("what the user was typing in a request that leaves does not answer the next one", async () => {
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);
    await user.type(within(item("Bash: pnpm test")).getByRole("textbox", { name: "Why it is denied" }), "use ");
    r1Leaves();
    await settle();

    await user.keyboard("a different command{Enter}");
    await pauseEnds();
    await user.keyboard("and add tests{Enter}");

    expect(answered()).toEqual([]);
    expect(screen.getByRole("dialog", { name: "Inbox" })).toBeInTheDocument();
  });

  it("a request that arrives in an empty inbox is not chosen by itself", async () => {
    const user = await renderInbox([]);
    await openWithKeys(user);
    act(() => {
      changed?.({ sessionId: "s-1", requests: [r1] });
    });
    await pauseEnds();

    await user.keyboard("a");
    expect(answered()).toEqual([]);

    await user.click(item("Bash: pnpm test"));
    await user.keyboard("a");
    expect(answered()).toEqual([["r1", "allow"]]);
  });

  it("separate presses answer one request each; one right after an answer waits for the pause", async () => {
    const user = await renderInbox([r1, r2, r3]);
    await openWithKeys(user);

    // The second press was aimed at r1, or at nothing the user has looked at.
    await user.keyboard("aa");
    expect(answered()).toEqual([["r1", "allow"]]);

    await pauseEnds();
    await user.keyboard("a");
    await pauseEnds();
    await user.keyboard("d");
    expect(answered()).toEqual([
      ["r1", "allow"],
      ["r2", "allow"],
      ["r3", "deny"],
    ]);
  });

  it("the event that removes an answered request may come before the answer resolves: still the user's", async () => {
    let resolve: () => void = () => undefined;
    vi.mocked(api.answerPendingRequest).mockReturnValueOnce(
      new Promise<void>((r) => {
        resolve = r;
      }),
    );
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);
    await user.keyboard("a");
    r1Leaves();
    resolve();
    await settle();
    await pauseEnds();

    await user.keyboard("a");

    expect(answered()).toEqual([
      ["r1", "allow"],
      ["r2", "allow"],
    ]);
  });

  it("an arrival elsewhere does not block the keys on the request the user chose", async () => {
    const user = await renderInbox([r1]);
    await openWithKeys(user);
    act(() => {
      changed?.({ sessionId: "s-2", requests: [r2] });
    });

    await user.keyboard("a");

    expect(answered()).toEqual([["r1", "allow"]]);
  });

  it.each([
    ["leaves", () => { changed?.({ sessionId: "s-1", requests: [] }); }],
    ["arrives above", () => { changed?.({ sessionId: "s-1", requests: [r1, pendingRequest({ id: "r0", receivedAt: 0, summary: "ls" })] }); }],
  ])("when a request %s, the pointer presses nothing in the shifted list until the pause ends", async (_, change) => {
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);
    act(change);

    // As a browser does, user-event refuses to press what takes no pointer events.
    await expect(user.click(allowOf("Bash: pnpm lint"))).rejects.toThrow(/pointer-events/);
    expect(answered()).toEqual([]);

    await pauseEnds();
    await user.click(allowOf("Bash: pnpm lint"));
    expect(answered()).toEqual([["r2", "allow"]]);
  });

  it("a click started on a request that leaves does not land on the one that takes its place", async () => {
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);

    await user.pointer({ keys: "[MouseLeft>]", target: allowOf("Bash: pnpm test") });
    r1Leaves();
    await pauseEnds();
    await user.pointer({ keys: "[/MouseLeft]", target: allowOf("Bash: pnpm lint") });

    expect(answered()).toEqual([]);
  });

  it("a double click on Allow answers one request", async () => {
    const user = await renderInbox([r1, r2]);
    await openWithKeys(user);

    await user.click(allowOf("Bash: pnpm test"));
    await expect(user.click(allowOf("Bash: pnpm lint"))).rejects.toThrow(/pointer-events/);

    expect(answered()).toEqual([["r1", "allow"]]);
  });
});

describe("inbox: what each request shows", () => {
  it("an Edit as a diff, a Write as a preview, a URL, a search and any other tool's input", async () => {
    const user = await renderInbox([
      pendingRequest({
        id: "e",
        toolName: "Edit",
        summary: "src/a.ts",
        detail: { kind: "fileEdit", filePath: "/work/alpha/src/a.ts", oldString: "const a = 1;", newString: "const a = 2;", replaceAll: true },
      }),
      pendingRequest({
        id: "w",
        toolName: "Write",
        summary: "notes.md",
        detail: { kind: "fileWrite", filePath: "/work/alpha/notes.md", content: "# Notes\nfirst" },
      }),
      pendingRequest({
        id: "f",
        toolName: "WebFetch",
        summary: "https://example.test/docs",
        detail: { kind: "webFetch", url: "https://example.test/docs", prompt: "Find the limits" },
      }),
      pendingRequest({ id: "s", toolName: "WebSearch", summary: "tauri 2 deep links", detail: { kind: "webSearch", query: "tauri 2 deep links" } }),
      pendingRequest({ id: "o", toolName: "mcp__db__query", summary: "", detail: { kind: "other" }, toolInputJson: '{\n  "sql": "select 1"\n}' }),
    ]);
    await openWithKeys(user);

    const edit = item("Edit: src/a.ts");
    expect(within(edit).getByText("const a = 1;").closest("[data-diff]")).toHaveAttribute("data-diff", "removed");
    expect(within(edit).getByText("const a = 2;").closest("[data-diff]")).toHaveAttribute("data-diff", "added");
    expect(edit).toHaveTextContent("Every occurrence");
    expect(within(item("Write: notes.md")).getByText("# Notes")).toBeInTheDocument();
    expect(within(item("WebFetch: https://example.test/docs")).getByRole("link", { name: "https://example.test/docs" })).toBeInTheDocument();
    expect(item("WebFetch: https://example.test/docs")).toHaveTextContent("Find the limits");
    expect(item("WebSearch: tauri 2 deep links")).toHaveTextContent("tauri 2 deep links");
    expect(item("mcp__db__query")).toHaveTextContent('"sql": "select 1"');
  });

  it("a question as a form: options, several of a multi-select, or the user's own words", async () => {
    const user = await renderInbox([
      pendingRequest({
        id: "q",
        kind: "question",
        toolName: "AskUserQuestion",
        summary: "Which database?",
        detail: {
          kind: "questions",
          questions: [
            {
              question: "Which database?",
              header: "DB",
              multiSelect: false,
              options: [
                { label: "Postgres", description: "The usual" },
                { label: "SQLite", description: null },
              ],
            },
            {
              question: "Which checks?",
              header: null,
              multiSelect: true,
              options: [
                { label: "lint", description: null },
                { label: "tests", description: null },
              ],
            },
            { question: "Branch name?", header: null, multiSelect: false, options: [] },
          ],
        },
      }),
    ]);
    await openWithKeys(user);
    const question = item("AskUserQuestion: Which database?");
    expect(within(question).queryByRole("button", { name: "Allow" })).not.toBeInTheDocument();
    const send = within(question).getByRole("button", { name: "Send answers" });
    expect(send).toBeDisabled();

    await user.click(within(question).getByRole("radio", { name: /SQLite/ }));
    await user.click(within(question).getByRole("checkbox", { name: "lint" }));
    await user.click(within(question).getByRole("checkbox", { name: "tests" }));
    const branch = within(question).getByRole("group", { name: "Branch name?" });
    await user.type(within(branch).getByRole("textbox", { name: "Answer in your own words" }), "feat/db");
    await user.click(send);

    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "q", {
      kind: "answers",
      answers: { "Which database?": "SQLite", "Which checks?": "lint, tests", "Branch name?": "feat/db" },
    });
  });

  it("keeps what was picked and typed for a question while the inbox is closed", async () => {
    const user = await renderInbox([
      pendingRequest({
        id: "q",
        kind: "question",
        toolName: "AskUserQuestion",
        summary: "Which database?",
        detail: {
          kind: "questions",
          questions: [{ question: "Which database?", header: null, multiSelect: false, options: [{ label: "SQLite", description: null }] }],
        },
      }),
    ]);
    await openWithKeys(user);
    await user.click(within(item("AskUserQuestion: Which database?")).getByRole("radio", { name: "SQLite" }));

    await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
    await openWithKeys(user);

    expect(within(item("AskUserQuestion: Which database?")).getByRole("radio", { name: "SQLite" })).toBeChecked();
  });

  it("a plan rendered, approved only in its terminal, sent back with feedback from here", async () => {
    const user = await renderInbox([
      pendingRequest({
        id: "p",
        kind: "plan",
        toolName: "ExitPlanMode",
        summary: "Add pagination",
        detail: { kind: "plan", plan: "# Add pagination\n\n- cursor API", planFilePath: "/work/alpha/.claude/plans/p.md" },
      }),
    ]);
    await openWithKeys(user);
    const plan = item("ExitPlanMode: Add pagination");

    expect(within(plan).getByRole("heading", { name: "Add pagination" })).toBeInTheDocument();
    expect(plan).toHaveTextContent("Approving a plan only works in its terminal");
    expect(within(plan).queryByRole("button", { name: /^Allow|Approve/ })).not.toBeInTheDocument();
    const sendBack = within(plan).getByRole("button", { name: "Send back with feedback" });
    expect(sendBack).toBeDisabled();

    await user.type(within(plan).getByRole("textbox", { name: "Feedback" }), "Use offsets");
    await user.click(sendBack);
    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "p", { kind: "deny", message: "Use offsets" });
  });

  it("D on a plan puts the keyboard in its feedback, without sending it back", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "r1", receivedAt: 1 }),
      pendingRequest({ id: "p", receivedAt: 2, kind: "plan", toolName: "ExitPlanMode", summary: "Plan", detail: { kind: "plan", plan: "x", planFilePath: null } }),
    ]);
    await openWithKeys(user);

    await user.keyboard("{ArrowDown}");
    expect(current()).toHaveAccessibleName("ExitPlanMode: Plan");
    await user.keyboard("d");

    expect(within(item("ExitPlanMode: Plan")).getByRole("textbox", { name: "Feedback" })).toHaveFocus();
    expect(api.answerPendingRequest).not.toHaveBeenCalled();
  });

  it("a plan's Go to terminal focuses its session", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "p", sessionId: "s-2", kind: "plan", toolName: "ExitPlanMode", summary: "Plan", detail: { kind: "plan", plan: "x", planFilePath: null } }),
    ]);
    await openWithKeys(user);

    await user.click(within(item("ExitPlanMode: Plan")).getByRole("button", { name: "Go to terminal" }));

    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
  });

  it("a session waiting in its terminal (Codex) can only be opened", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "w", sessionId: "s-2", kind: "openSession", toolName: null, summary: "", detail: { kind: "none" }, toolInputJson: "" }),
    ]);
    await openWithKeys(user);
    const waiting = item("Waiting in its terminal");

    expect(within(waiting).queryByRole("button", { name: "Allow" })).not.toBeInTheDocument();
    expect(within(waiting).queryByRole("button", { name: "Deny" })).not.toBeInTheDocument();
    await user.click(within(waiting).getByRole("button", { name: "Open session" }));
    expect(useSessionsStore.getState().activeId).toBe("s-2");
  });
});

describe("inbox: from elsewhere", () => {
  it("a click on a session's notification opens its request", async () => {
    await renderInbox([pendingRequest({ id: "r1", sessionId: "s-1" }), pendingRequest({ id: "r2", sessionId: "s-2", summary: "pnpm lint" })]);

    act(() => {
      notificationClicked?.("s-2");
    });

    expect(screen.getByRole("dialog", { name: "Inbox" })).toBeInTheDocument();
    expect(current()).toHaveAccessibleName("Bash: pnpm lint");
  });

  it("a notification of a session with nothing to answer here does not open it", async () => {
    await renderInbox([pendingRequest({ id: "w", sessionId: "s-2", kind: "openSession", toolName: null, summary: "", detail: { kind: "none" } })]);

    act(() => {
      notificationClicked?.("s-2");
    });

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
  });

  it("the sidebar badge counts a session's requests and opens them", async () => {
    const user = await renderInbox([pendingRequest({ id: "r1", sessionId: "s-1" }), pendingRequest({ id: "r2", sessionId: "s-2", summary: "pnpm lint" })]);

    await user.click(screen.getByRole("button", { name: "1 request waiting: open the inbox" }));

    expect(current()).toHaveAccessibleName("Bash: pnpm lint");
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = await renderInbox([pendingRequest({ id: "r1" })]);

    expect(screen.getByRole("button", { name: "Bandeja: 1 pedido en espera" })).toBeInTheDocument();
    await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
    const inbox = screen.getByRole("dialog", { name: "Bandeja" });
    expect(within(inbox).getByRole("button", { name: "Permitir" })).toBeInTheDocument();
    expect(within(inbox).getByRole("button", { name: "Rechazar" })).toBeInTheDocument();
  });
});

describe("inbox: a request that cannot be drawn", () => {
  const unshown = /This request could not be shown/;

  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
  });

  it("says so in its place, goes to its session and leaves the others answerable", async () => {
    const user = await renderInbox([
      pendingRequest({ id: "bad", sessionId: "s-2", receivedAt: 1, summary: {} as never }),
      pendingRequest({ id: "good", sessionId: "s-1", receivedAt: 2 }),
    ]);
    await openWithKeys(user);
    expect(requests()).toHaveLength(2);
    expect(within(list()).getByRole("alert")).toHaveTextContent(unshown);
    const [, good] = requests();
    await user.click(within(good ?? list()).getByRole("button", { name: /^Allow/ }));
    expect(answered()).toEqual([["good", "allow"]]);
    await pauseEnds();
    await user.click(within(list()).getByRole("button", { name: "Go to the session api" }));
    expect(terminal("s-2")).toHaveFocus();
  });

  it("is not allowed by its key, unseen, until it shows", async () => {
    const user = await renderInbox([pendingRequest({ id: "bad", sessionId: "s-2", summary: {} as never })]);
    await openWithKeys(user);
    await user.keyboard("a");
    expect(answered()).toEqual([]);
    act(() => changed?.({ sessionId: "s-2", requests: [pendingRequest({ id: "bad", sessionId: "s-2" })] }));
    expect(within(list()).queryByText(unshown)).not.toBeInTheDocument();
    await user.keyboard("a");
    expect(answered()).toEqual([["bad", "allow"]]);
  });

  it.each([
    ["a", "allow"],
    ["d", "deny"],
  ])("%s answers nothing while the list that held the request cannot be drawn", async (key, kind) => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    await openWithKeys(user);
    expect(requests()).toHaveLength(1);

    // The session's header fails, and the whole list with it.
    act(() => {
      useSessionsStore.getState().setName("s-1", {} as never);
    });
    expect(requests()).toHaveLength(0);
    expect(within(list()).getByRole("alert")).toBeInTheDocument();
    await user.keyboard(key);
    expect(answered()).toEqual([]);

    act(() => {
      useSessionsStore.getState().setName("s-1", "build");
    });
    await user.click(within(list()).getByRole("button", { name: "Try again" }));
    list().focus();
    await user.keyboard(key);
    expect(answered()).toEqual([["r1", kind]]);
  });

  it.each([
    ["a", "allow"],
    ["d", "deny"],
  ])("%s on a request scrolled out of the list brings it back instead of answering it", async (key, kind) => {
    const user = await renderInbox([pendingRequest({ id: "r1" })]);
    await openWithKeys(user);
    const [shown] = requests();
    if (!shown) throw new Error("no request");
    vi.spyOn(list(), "getBoundingClientRect").mockReturnValue(new DOMRect(0, 100, 400, 300));
    const place = vi.spyOn(shown, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -150, 400, 200));
    const scrolled = vi.spyOn(shown, "scrollIntoView").mockImplementation(() => {
      place.mockReturnValue(new DOMRect(0, 100, 400, 200));
    });

    await user.keyboard(key);
    expect(answered()).toEqual([]);
    expect(scrolled).toHaveBeenCalledOnce();

    await user.keyboard(key);
    expect(answered()).toEqual([["r1", kind]]);
  });
});
