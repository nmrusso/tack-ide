import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { ResizableSplit } from "./resizable-split";

function Harness({ initial = 0.4, onChange = vi.fn<(ratio: number) => void>() }) {
  const [ratio, setRatio] = useState(initial);
  return (
    <ResizableSplit
      label="Resize"
      top={<div>top</div>}
      bottom={<div>bottom</div>}
      ratio={ratio}
      defaultRatio={0.4}
      onRatioChange={(next) => {
        onChange(next);
        setRatio(next);
      }}
    />
  );
}

function renderSplit(initial?: number) {
  const onChange = vi.fn<(ratio: number) => void>();
  const view = render(
    <StrictMode>
      <Harness initial={initial} onChange={onChange} />
    </StrictMode>,
  );
  const container = view.container.firstElementChild as HTMLElement;
  vi.spyOn(container, "getBoundingClientRect").mockReturnValue(DOMRect.fromRect({ x: 0, y: 100, width: 256, height: 400 }));
  return { onChange, user: userEvent.setup(), container };
}

const handle = () => screen.getByRole("separator", { name: "Resize" });

describe("ResizableSplit", () => {
  it("is a horizontal splitter with the top section's share as its value", () => {
    renderSplit();

    expect(handle()).toHaveAttribute("aria-orientation", "horizontal");
    expect(handle()).toHaveAttribute("aria-valuenow", "40");
    expect(handle()).toHaveAttribute("aria-valuemin", "10");
    expect(handle()).toHaveAttribute("aria-valuemax", "90");
  });

  it("follows a vertical drag and reports the new share", () => {
    const { onChange, container } = renderSplit();

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientY: 260 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientY: 340 });
    fireEvent.pointerUp(handle(), { pointerId: 1, clientY: 340 });

    expect(onChange).toHaveBeenLastCalledWith(0.6);
    expect(container.style.gridTemplateRows).toBe("minmax(0px, 0.6fr) auto minmax(0px, 0.4fr)");
  });

  it("moves with the up and down arrows", async () => {
    const { user } = renderSplit();

    handle().focus();
    await user.keyboard("{ArrowDown}");

    expect(handle()).toHaveAttribute("aria-valuenow", "45");
  });

  it("double-click puts the default split back", () => {
    renderSplit(0.7);

    fireEvent.doubleClick(handle());

    expect(handle()).toHaveAttribute("aria-valuenow", "40");
  });
});
