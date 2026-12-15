import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { i18n } from "@/shared/i18n";
import { WorkflowProgressBadge } from "./WorkflowProgressBadge";

describe("workflow progress badge", () => {
  it("shows done/total, labelled for screen readers", () => {
    render(<WorkflowProgressBadge progress={{ done: 3, total: 8, blocked: 0, current: null }} />);

    const badge = screen.getByLabelText("3 of 8 tasks done");
    expect(badge).toHaveTextContent("3/8");
    expect(badge.dataset.complete).toBe("false");
    expect(badge.dataset.blocked).toBe("false");
  });

  it("marks a finished list and one with blocked tasks", () => {
    const { rerender } = render(
      <WorkflowProgressBadge progress={{ done: 8, total: 8, blocked: 0, current: null }} />,
    );
    expect(screen.getByText("8/8").dataset.complete).toBe("true");

    rerender(<WorkflowProgressBadge progress={{ done: 2, total: 8, blocked: 1, current: null }} />);
    expect(screen.getByText("2/8").dataset.blocked).toBe("true");
  });

  it("renders nothing for an empty list", () => {
    const { container } = render(
      <WorkflowProgressBadge progress={{ done: 0, total: 0, blocked: 0, current: null }} />,
    );
    expect(container).toBeEmptyDOMElement();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    render(<WorkflowProgressBadge progress={{ done: 3, total: 8, blocked: 0, current: null }} />);
    expect(screen.getByLabelText("3 de 8 tareas hechas")).toBeInTheDocument();
  });
});
