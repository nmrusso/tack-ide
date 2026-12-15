import { fireEvent, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { InlineEditInput, type InlineEditInputProps } from "./inline-edit-input";

type Overrides = Partial<Omit<InlineEditInputProps, "value" | "onValueChange">>;

function mount(initial: string, overrides: Overrides = {}) {
  const handlers = { onSubmit: vi.fn(), onCancel: vi.fn(), onLeave: vi.fn() };
  function Owner() {
    const [value, setValue] = useState(initial);
    return (
      <div>
        <button type="button">Elsewhere</button>
        <InlineEditInput label="Name" {...handlers} {...overrides} value={value} onValueChange={setValue} />
      </div>
    );
  }
  return { handlers, rendered: renderApp(Owner) };
}

const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Name" });
const selected = () => field().value.slice(field().selectionStart ?? 0, field().selectionEnd ?? 0);

describe("InlineEditInput", () => {
  it("opens focused with the whole value selected: typing replaces it", async () => {
    const { rendered } = mount("Claude 1");
    const { user } = await rendered;

    expect(field()).toHaveFocus();
    expect(selected()).toBe("Claude 1");
    await user.keyboard("review");
    expect(field()).toHaveValue("review");
  });

  it("selects only the part it is told to (a file name's stem)", async () => {
    await mount("main.test.ts", { selectEnd: 4 }).rendered;

    expect(selected()).toBe("main");
  });

  it("can take the focus one tick later (opened from a menu that still holds it)", async () => {
    const { rendered } = mount("notes.md", { deferFocus: true, selectEnd: 5 });
    // Rendered, effects run: the focus is still where it was.
    expect(field()).not.toHaveFocus();
    await rendered;

    expect(field()).toHaveFocus();
    expect(selected()).toBe("notes");
  });

  it("Enter submits and Escape cancels; neither key goes further", async () => {
    const outer = vi.fn();
    const { handlers, rendered } = mount("a");
    await rendered;
    document.body.addEventListener("keydown", outer);

    fireEvent.keyDown(field(), { key: "Enter" });
    fireEvent.keyDown(field(), { key: "Escape" });
    document.body.removeEventListener("keydown", outer);

    expect(handlers.onSubmit).toHaveBeenCalledTimes(1);
    expect(handlers.onCancel).toHaveBeenCalledTimes(1);
    expect(outer).not.toHaveBeenCalled();
  });

  it("other keys reach the page (the owner may swallow more through stopKeys)", async () => {
    const outer = vi.fn();
    const { rendered } = mount("a", { stopKeys: ["F2"] });
    await rendered;
    document.body.addEventListener("keydown", outer);

    fireEvent.keyDown(field(), { key: "F2" });
    fireEvent.keyDown(field(), { key: "a" });
    document.body.removeEventListener("keydown", outer);

    expect(outer).toHaveBeenCalledTimes(1);
  });

  it("leaving the field calls onLeave with the value typed", async () => {
    const { handlers, rendered } = mount("a");
    const { user } = await rendered;

    await user.keyboard("b");
    await user.click(screen.getByRole("button", { name: "Elsewhere" }));

    expect(handlers.onLeave).toHaveBeenCalledTimes(1);
    expect(field()).toHaveValue("b");
  });

  it("is a labelled text field that passes its other props through", async () => {
    await mount("a", { "aria-invalid": true, className: "w-full" }).rendered;

    expect(field()).toHaveAttribute("aria-invalid", "true");
    expect(field()).toHaveClass("w-full");
    expect(field()).toHaveAttribute("spellcheck", "false");
  });
});
