import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/inbox/adapters/inboxApi";
import { pendingRequest } from "@/features/inbox/domain/pendingRequests.fixtures";
import type { PendingRequest, RequestDetail } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { i18n } from "@/shared/i18n";
import { InboxDialog } from "./InboxDialog";

vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) => vi.mockObject(await importOriginal()));

type Of<K extends RequestDetail["kind"]> = Extract<RequestDetail, { kind: K }>;

const command = (overrides: Partial<Of<"command">> = {}): Of<"command"> => ({
  kind: "command",
  command: "pnpm test",
  description: null,
  sandboxDisabled: false,
  runInBackground: false,
  ...overrides,
});

const notebook = (overrides: Partial<Of<"notebookEdit">> = {}): Partial<PendingRequest> => ({
  toolName: "NotebookEdit",
  summary: "/work/alpha/a.ipynb",
  detail: {
    kind: "notebookEdit",
    filePath: "/work/alpha/a.ipynb",
    cellId: "c-7",
    cellType: "code",
    editMode: "replace",
    newSource: "print(1)",
    ...overrides,
  },
});

/** Opens the inbox on these requests of session `s-1`, once its list takes clicks. */
async function openInbox(...requests: (Partial<PendingRequest> & { id?: string })[]) {
  const user = userEvent.setup();
  render(<InboxDialog />);
  act(() => {
    const store = useInboxStore.getState();
    store.apply({ sessionId: "s-1", requests: requests.map((r, index) => pendingRequest({ id: `r${index + 1}`, ...r })) });
    store.open();
  });
  await pauseEnds();
  return user;
}

const list = () => screen.getByRole("group", { name: "Pending requests" });
const isSettling = () => list().hasAttribute("data-settling");
const pauseEnds = () =>
  waitFor(() => {
    expect(isSettling()).toBe(false);
  });
const item = (index = 0) => {
  const found = within(list()).getAllByRole("listitem", { name: /^\w+/ }).filter((li) => li.hasAttribute("data-request-id"))[index];
  if (!found) throw new Error(`no request #${index}`);
  return found;
};

beforeEach(() => {
  vi.mocked(api.answerPendingRequest).mockResolvedValue(undefined);
});

describe("inbox: a Bash call", () => {
  it("warns when it disables the sandbox, and labels one that runs in the background", async () => {
    await openInbox({ detail: command({ sandboxDisabled: true, runInBackground: true }) });

    expect(within(item()).getByRole("note", { name: "Outside the sandbox" })).toHaveTextContent(
      "Claude Code's limits on files and network would not apply to this command.",
    );
    expect(within(item()).getByText("In the background")).toBeInTheDocument();
  });

  it("says neither of an ordinary one", async () => {
    await openInbox({});

    expect(within(item()).queryByRole("note")).not.toBeInTheDocument();
    expect(within(item()).queryByText("In the background")).not.toBeInTheDocument();
    expect(within(item()).queryByRole("button", { name: "Show the full input" })).not.toBeInTheDocument();
  });
});

describe("inbox: a notebook edit", () => {
  it.each([
    [{}, "Replaces the content of cell c-7"],
    [{ cellId: null }, "Replaces the content of a cell. The request does not say which one."],
    [{ editMode: "insert" }, "Inserts a new cell after c-7"],
    [{ editMode: "insert", cellId: null }, "Inserts a new cell at the start"],
    [{ editMode: null }, "Changes the notebook in a way this app does not know. Check the full input."],
  ] as const)("says what %j does, with the cell's new content", async (overrides, text) => {
    await openInbox(notebook(overrides));

    expect(within(item()).getByText(text)).toBeInTheDocument();
    expect(within(item()).getByText("Cell type: code")).toBeInTheDocument();
    expect(within(item()).getByRole("figure", { name: "New content of the cell in /work/alpha/a.ipynb" })).toHaveTextContent("print(1)");
    expect(within(item()).queryByRole("note")).not.toBeInTheDocument();
  });

  it("sets a deletion apart from a replacement", async () => {
    await openInbox(notebook({ editMode: "delete", newSource: "" }));

    expect(within(item()).getByRole("note")).toHaveTextContent("Deletes cell c-7");
    expect(within(item()).queryByRole("figure")).not.toBeInTheDocument();
    expect(within(item()).queryByText("The new content is empty.")).not.toBeInTheDocument();
  });

  it("says when a replacement leaves the cell empty", async () => {
    await openInbox(notebook({ newSource: "" }));

    expect(within(item()).getByText("The new content is empty.")).toBeInTheDocument();
  });
});

describe("inbox: what the detail leaves out", () => {
  const unknown = {
    detail: command(),
    unshownFields: ["env", "timeout"],
    toolInputJson: '{\n  "command": "pnpm test",\n  "env": { "TOKEN": "x" },\n  "timeout": 90500\n}',
  };
  const noticeName = { name: "Part of this request is not shown above" };
  const notice = () => within(item()).getByRole("note", noticeName);

  it("names the unknown fields and opens the full input in place", async () => {
    const user = await openInbox(unknown);

    expect(within(notice()).getByText("env")).toBeInTheDocument();
    expect(within(notice()).queryByText("timeout")).not.toBeInTheDocument();
    expect(within(item()).getByText("Time limit: 90.5 sec")).toBeInTheDocument();

    const show = within(item()).getByRole("button", { name: "Show the full input" });
    expect(show).toHaveAttribute("aria-expanded", "false");
    await user.click(show);
    expect(within(item()).getByLabelText("Tool input")).toHaveTextContent('"env": { "TOKEN": "x" }');

    await pauseEnds();
    await user.click(within(item()).getByRole("button", { name: "Hide the full input" }));
    expect(within(item()).queryByLabelText("Tool input")).not.toBeInTheDocument();
  });

  it("shows a Read's range as plain details, with no notice", async () => {
    await openInbox({
      toolName: "Read",
      detail: { kind: "file", filePath: "/work/alpha/a.ts" },
      unshownFields: ["limit", "offset"],
      toolInputJson: '{"file_path":"/work/alpha/a.ts","limit":20,"offset":100}',
    });

    expect(within(item()).getByText("From line 100")).toBeInTheDocument();
    expect(within(item()).getByText("Up to 20 lines")).toBeInTheDocument();
    expect(within(item()).queryByRole("note", noticeName)).not.toBeInTheDocument();
    expect(within(item()).getByRole("button", { name: "Show the full input" })).toBeInTheDocument();
  });

  it.each([
    ["a common field of another tool", { detail: { kind: "webSearch", query: "x" }, unshownFields: ["timeout"], toolInputJson: '{"timeout":1}' }],
    ["a common field with an odd value", { unshownFields: ["timeout"], toolInputJson: '{"timeout":"rm -rf /"}' }],
    ["a common name inside another field", { unshownFields: ["options.timeout"], toolInputJson: '{"options":{"timeout":1}}' }],
    ["an input that cannot be read", { unshownFields: ["timeout"], toolInputJson: "{" }],
  ] as const)("gives the notice for %s", async (_, request) => {
    await openInbox({ ...request, unshownFields: [...request.unshownFields] });

    expect(notice()).toBeInTheDocument();
  });

  it("gives the notice for a question too", async () => {
    await openInbox({
      kind: "question",
      toolName: "AskUserQuestion",
      detail: { kind: "questions", questions: [{ question: "Which?", header: null, multiSelect: false, options: [] }] },
      unshownFields: ["questions[0].preview"],
    });

    expect(within(notice()).getByText("questions[0].preview")).toBeInTheDocument();
  });

  it("opening it pauses the list: no click or key reaches the request that moved", async () => {
    const user = await openInbox(unknown, { summary: "pnpm lint" });
    const allow = (index: number) => within(item(index)).getByRole("button", { name: "Allow" });

    await user.click(within(item()).getByRole("button", { name: "Show the full input" }));
    expect(isSettling()).toBe(true);
    await expect(user.click(allow(1))).rejects.toThrow(/pointer-events/);

    // The keys stay with the request the user is reading.
    await user.keyboard("a");
    expect(vi.mocked(api.answerPendingRequest).mock.calls.map(([, id]) => id)).toEqual(["r1"]);
  });

  it("a held Enter opens it once", async () => {
    const user = await openInbox(unknown);
    act(() => {
      within(item()).getByRole("button", { name: "Show the full input" }).focus();
    });

    await user.keyboard("{Enter>4/}");

    expect(within(item()).getByRole("button", { name: "Hide the full input" })).toBeInTheDocument();
  });
});

describe("inbox: a long file", () => {
  it("opens past its first lines in place, and pauses the list", async () => {
    const content = Array.from({ length: 205 }, (_, index) => `line ${index + 1}`).join("\n");
    const user = await openInbox({ toolName: "Write", detail: { kind: "fileWrite", filePath: "/work/alpha/a.txt", content } });
    expect(within(item()).queryByText("line 201")).not.toBeInTheDocument();
    expect(within(item()).getByText("… 5 more lines")).toBeInTheDocument();

    await user.click(within(item()).getByRole("button", { name: "Show all 205 lines" }));

    expect(within(item()).getByText("line 205")).toBeInTheDocument();
    expect(within(item()).queryByText("… 5 more lines")).not.toBeInTheDocument();
    expect(isSettling()).toBe(true);
    await pauseEnds();
    await user.click(within(item()).getByRole("button", { name: "Show fewer lines" }));
    expect(within(item()).queryByText("line 205")).not.toBeInTheDocument();
  });
});

describe("inbox: always allow", () => {
  it("shows the whole rule and where it is kept as text", async () => {
    const ruleContent = `pnpm --filter ${"very-long-package-name-".repeat(8)}test:*`;
    const rule = { kind: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent }], mode: null, directories: [] };
    const user = await openInbox({
      suggestions: [
        { ...rule, destination: "userSettings" },
        { ...rule, destination: null },
      ],
    });

    const [first, second] = within(item()).getAllByRole("button", { name: `Always allow Bash(${ruleContent})` });
    if (!first) throw new Error("no choice");
    expect(first).toHaveAccessibleDescription("Kept in your user settings (~/.claude/settings.json)");
    expect(within(item()).getByText("Kept in your user settings (~/.claude/settings.json)")).toBeInTheDocument();
    expect(second).toHaveAccessibleDescription("The request does not say where this is kept");
    expect(first.querySelector(".truncate")).toBeNull();

    await user.click(first);
    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "r1", { kind: "allowAlways", suggestion: 0 });
  });
});

describe("inbox: characters that do not show", () => {
  it("are marked in commands, names, diffs and the full input", async () => {
    await openInbox(
      {
        summary: "rm \u202Etxt",
        detail: command({ command: "rm \u202Etxt\u200B" }),
        unshownFields: ["e\u200Bnv"],
        toolInputJson: '{"e\u200Bnv":1}',
      },
      { toolName: "Edit", detail: { kind: "fileEdit", filePath: "/a\u2066.ts", oldString: "a", newString: "a\u{E0041}", replaceAll: false } },
    );

    expect(item()).toHaveAccessibleName("Bash: rm U+202Etxt");
    expect(item()).toHaveTextContent("$ rm U+202EtxtU+200B");
    expect(item()).toHaveTextContent("eU+200Bnv");
    expect(within(item(1)).getByRole("figure")).toHaveTextContent("aU+E0041");
    expect(within(item(1)).getByText("U+2066")).toBeInTheDocument();
    expect(list().textContent).not.toMatch(/[\u200B\u202E\u2066]/);
  });
});

it("speaks Spanish", async () => {
  await i18n.changeLanguage("es");
  const user = userEvent.setup();
  render(<InboxDialog />);
  act(() => {
    const request = { id: "r1", unshownFields: ["env"], detail: command({ sandboxDisabled: true }) };
    useInboxStore.getState().apply({ sessionId: "s-1", requests: [pendingRequest(request)] });
    useInboxStore.getState().open();
  });
  await waitFor(() => {
    expect(screen.getByRole("group", { name: "Pedidos pendientes" })).not.toHaveAttribute("data-settling");
  });

  expect(screen.getByRole("note", { name: "Fuera del sandbox" })).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Mostrar la entrada completa" }));
  expect(screen.getByRole("button", { name: "Ocultar la entrada completa" })).toBeInTheDocument();
});
