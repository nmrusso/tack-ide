import { act, render } from "@testing-library/react";
import { StrictMode } from "react";
import { describe, expect, it, vi } from "vitest";
import { useProjectsStore } from "@/features/projects";
import { alpha } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { pendingRequest } from "@/features/inbox/domain/pendingRequests.fixtures";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { settle } from "@/shared/testing/settle";
import { InboxDialog } from "./InboxDialog";

/** Render counter: the inbox list through its `InboxItem`s (one per request). */
const renders = vi.hoisted(() => ({ inboxItems: new Map<string, number>() }));

vi.mock("./InboxItem", () => ({
  InboxItem: ({ request, sessionName }: { request: PendingRequest; sessionName: string }) => {
    renders.inboxItems.set(request.id, (renders.inboxItems.get(request.id) ?? 0) + 1);
    return <li>{sessionName}</li>;
  },
}));

const sessions = ["s-1", "s-2", "s-3"].map((id, tabOrder) => session(id, { name: id, tabOrder }));

/** The renders `count` makes, after `change` (in `act`). */
async function rendersOf(count: () => number, change: () => void): Promise<number> {
  const before = count();
  act(change);
  await settle();
  return count() - before;
}

describe("Inbox list renders", () => {
  it("ignores session changes that do not change a shown name or provider", async () => {
    renders.inboxItems.clear();
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
    useSessionsStore.setState({ sessions });
    render(
      <StrictMode>
        <InboxDialog />
      </StrictMode>,
    );
    act(() => {
      useInboxStore.getState().apply({ sessionId: "s-1", requests: [pendingRequest({ id: "r-1" })] });
      useInboxStore.getState().open();
    });
    await settle();
    const item = () => renders.inboxItems.get("r-1") ?? 0;
    expect(item()).toBeGreaterThan(0);

    expect(await rendersOf(item, () => { useSessionsStore.getState().setStatus("s-1", { state: "running" }); })).toBe(0);
    expect(await rendersOf(item, () => { useSessionsStore.getState().setStatus("s-2", { state: "running" }); })).toBe(0);
    expect(await rendersOf(item, () => { useSessionsStore.getState().activate("s-2"); })).toBe(0);
    // A rename shows.
    expect(await rendersOf(item, () => { useSessionsStore.getState().setName("s-1", "renamed"); })).toBeGreaterThan(0);
  });
});
