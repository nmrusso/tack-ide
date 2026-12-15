import { fireEvent, render, screen, within } from "@testing-library/react";
import { StrictMode } from "react";
import { describe, expect, it, vi } from "vitest";
import type { TaskProgressView, TaskView } from "@/bindings";
import { openExternal } from "@/shared/adapters/opener";
import { TaskList } from "./TaskList";
import { TaskProgress } from "./TaskProgress";

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));

const task = (text: string, line = 1): TaskView => ({ text, line, depth: 0, state: "pending" });

describe("task labels", () => {
  it("render inline Markdown: bold, italic, code and links, never the literal marks", () => {
    render(
      <StrictMode>
        <TaskList
          label="PLAN.md"
          tasks={[task("**T1** Build the *dock* with `dockview`", 1), task("See [the spec](https://example.test/spec) and <b>raw</b>", 2)]}
        />
      </StrictMode>,
    );
    const [first, second] = within(screen.getByRole("list", { name: "Tasks of PLAN.md" })).getAllByRole("listitem") as [HTMLElement, HTMLElement];
    expect(first).toHaveTextContent("T1 Build the dock with dockview");
    expect(first).not.toHaveTextContent("**");
    expect(within(first).getByText("T1").tagName).toBe("STRONG");
    expect(within(first).getByText("dock").tagName).toBe("EM");
    expect(within(first).getByText("dockview").tagName).toBe("CODE");

    const link = within(second).getByRole("link", { name: "the spec" });
    expect(fireEvent.click(link)).toBe(false);
    expect(openExternal).toHaveBeenCalledWith("https://example.test/spec");
    expect(second.querySelector("b")).toBeNull();
  });

  it("render the current task inline too, its tooltip without marks", () => {
    const progress = { done: 1, total: 3, blocked: 0, current: "**T2** Wire the `store`" } as TaskProgressView;
    render(<TaskProgress progress={progress} />);
    const line = screen.getByText((_, element) => element?.tagName === "P" && element.textContent === "Now: T2 Wire the store");
    expect(line).toHaveAttribute("title", "T2 Wire the store");
    expect(within(line).getByText("T2").tagName).toBe("STRONG");
  });
});
