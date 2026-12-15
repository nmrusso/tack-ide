import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { PlainText } from "./plain-text";
import { RenderBoundary } from "./render-boundary";

function Content({ text }: { text: string }) {
  if (text.startsWith("bad")) throw new Error(`cannot draw ${text}`);
  return <p>{text}</p>;
}

function Window({ text, keys }: { text: string; keys?: readonly unknown[] }) {
  return (
    <StrictMode>
      <aside>sibling</aside>
      <RenderBoundary
        resetKeys={keys}
        fallback={(retry) => (
          <button type="button" onClick={retry}>
            failed, retry
          </button>
        )}
      >
        <Content text={text} />
      </RenderBoundary>
    </StrictMode>
  );
}

const failed = () => screen.queryByRole("button", { name: "failed, retry" });

beforeEach(() => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

describe("RenderBoundary", () => {
  it("shows its fallback in place of what failed, and leaves what is around it", () => {
    render(<Window text="bad" />);
    expect(failed()).toBeInTheDocument();
    expect(screen.getByText("sibling")).toBeInTheDocument();
  });

  it("holds a failure that arrives together with new keys, and draws again when they change", () => {
    const view = render(<Window text="good" keys={["good"]} />);
    const sibling = screen.getByText("sibling");
    view.rerender(<Window text="bad" keys={["bad"]} />);
    expect(failed()).toBeInTheDocument();
    view.rerender(<Window text="bad 2" keys={["bad 2"]} />);
    expect(failed()).toBeInTheDocument();
    view.rerender(<Window text="good again" keys={["good again"]} />);
    expect(failed()).not.toBeInTheDocument();
    expect(screen.getByText("good again")).toBeInTheDocument();
    expect(screen.getByText("sibling")).toBe(sibling);
  });

  it("draws again on its fallback's retry", async () => {
    const view = render(<Window text="bad" />);
    await userEvent.click(screen.getByRole("button", { name: "failed, retry" }));
    expect(failed()).toBeInTheDocument();
    view.rerender(<Window text="good" />);
    expect(failed()).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "failed, retry" }));
    expect(screen.getByText("good")).toBeInTheDocument();
  });

  it("lets its parent contain a fallback that fails too", () => {
    const Nested = ({ children }: { children: ReactNode }) => (
      <RenderBoundary fallback={() => <p>outer fallback</p>}>{children}</RenderBoundary>
    );
    const target = document.createElement("div");
    const root = createRoot(target);
    act(() => {
      root.render(
        <Nested>
          <RenderBoundary fallback={() => <Content text="bad fallback" />}>
            <Content text="bad" />
          </RenderBoundary>
        </Nested>,
      );
    });
    expect(target).toHaveTextContent("outer fallback");
  });
});

describe("PlainText", () => {
  it("shows every character of a long text, in blocks that cut no character", () => {
    const text = `${"line\n".repeat(5_000)}${"👩‍💻".repeat(5_000)}x`;
    const { container } = render(<PlainText text={text} />);
    expect(container.textContent).toBe(text);
    const blocks = [...(container.firstElementChild?.children ?? [])].map((block) => block.textContent);
    expect(blocks.length).toBeGreaterThan(3);
    for (const block of blocks) expect(block).not.toMatch(/^[\uDC00-\uDFFF]|[\uD800-\uDBFF]$/);
  });

  it("keeps markup as text", () => {
    const { container } = render(<PlainText text={"<b>x</b>\n\n- y"} />);
    expect(container.textContent).toBe("<b>x</b>\n\n- y");
    expect(container.querySelector("b")).toBeNull();
  });
});
