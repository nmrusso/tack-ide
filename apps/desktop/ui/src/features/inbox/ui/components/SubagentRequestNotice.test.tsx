import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { pendingRequest } from "@/features/inbox/domain/pendingRequests.fixtures";
import { keyOf } from "@/features/inbox/domain/requests";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { goToRequest } from "../actions/inboxActions";
import { SubagentRequestNotice } from "./SubagentRequestNotice";

vi.mock("../actions/inboxActions", () => ({ goToRequest: vi.fn() }));

function renderNotice(...requests: PendingRequest[]) {
  useInboxStore.setState({ bySession: { "s-1": requests } });
  return render(<SubagentRequestNotice sessionId="s-1" agentId="a1" />);
}

describe("what a waiting subagent asks for, where it is shown", () => {
  it("says it and reviews it in the inbox", () => {
    renderNotice(pendingRequest({ id: "other", agentId: "a2" }), pendingRequest({ id: "r1", agentId: "a1" }));

    expect(screen.getByRole("status")).toHaveTextContent("Waiting for you: Bash: pnpm test");
    fireEvent.click(screen.getByRole("button", { name: "Review" }));

    expect(useInboxStore.getState()).toMatchObject({ isOpen: true, current: keyOf(pendingRequest({ id: "r1" })) });
  });

  it("sends the user to the terminal when only it takes the answer", () => {
    const late = pendingRequest({ id: "late", agentId: "a1", kind: "openSession" });
    renderNotice(late);

    expect(screen.getByRole("status")).toHaveTextContent("Waiting for you in the terminal: Bash: pnpm test");
    fireEvent.click(screen.getByRole("button", { name: "Go to terminal" }));

    expect(goToRequest).toHaveBeenCalledWith(late);
  });

  it("is nothing while it asks nothing", () => {
    const { container } = renderNotice(pendingRequest({ id: "main" }));

    expect(container).toBeEmptyDOMElement();
  });
});
