import { fireEvent, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { RadioGroup, RadioGroupItem } from "@/shared/ui/atoms/radio-group";
import { DialogForm } from "./dialog-form";

function setup({ checkboxesSubmit = false }: { checkboxesSubmit?: boolean } = {}) {
  const onSubmit = vi.fn();
  function Form() {
    return (
      <DialogForm onSubmit={onSubmit} checkboxesSubmit={checkboxesSubmit} aria-label="Save set">
        <RadioGroup defaultValue="new" aria-label="Target">
          <RadioGroupItem value="update" aria-label="Update" />
          <RadioGroupItem value="new" aria-label="New" />
        </RadioGroup>
        <Checkbox aria-label="Keep open" />
        <input aria-label="Name" />
        <button type="button">Cancel</button>
        <button type="submit">Save</button>
      </DialogForm>
    );
  }
  return { onSubmit, rendered: renderApp(Form) };
}

describe("DialogForm", () => {
  // Radix radios and checkboxes measure themselves.
  beforeEach(installFakeResizeObserver);

  it("submits with Enter on a radio, without changing the choice", async () => {
    const { onSubmit, rendered } = setup();
    const { user } = await rendered;
    screen.getByRole("radio", { name: "New" }).focus();

    await user.keyboard("{Enter}");

    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("radio", { name: "New" })).toBeChecked();
  });

  it("leaves Enter on a checkbox alone: it neither submits nor toggles", async () => {
    const { onSubmit, rendered } = setup();
    const { user } = await rendered;
    screen.getByRole("checkbox", { name: "Keep open" }).focus();

    await user.keyboard("{Enter}");

    expect(onSubmit).not.toHaveBeenCalled();
    expect(screen.getByRole("checkbox", { name: "Keep open" })).not.toBeChecked();
  });

  it("with checkboxesSubmit, submits with Enter on a checkbox, without toggling it", async () => {
    const { onSubmit, rendered } = setup({ checkboxesSubmit: true });
    const { user } = await rendered;
    screen.getByRole("checkbox", { name: "Keep open" }).focus();

    await user.keyboard("{Enter}");

    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("checkbox", { name: "Keep open" })).not.toBeChecked();
  });

  it("submits once from a text field and from the submit button", async () => {
    const { onSubmit, rendered } = setup();
    const { user } = await rendered;

    await user.type(screen.getByRole("textbox", { name: "Name" }), "api{Enter}");
    expect(onSubmit).toHaveBeenCalledTimes(1);

    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(onSubmit).toHaveBeenCalledTimes(2);
  });

  it("leaves Enter alone while an input method composes, and on other buttons", async () => {
    const { onSubmit, rendered } = setup();
    const { user } = await rendered;

    fireEvent.keyDown(screen.getByRole("radio", { name: "New" }), { key: "Enter", isComposing: true });
    screen.getByRole("button", { name: "Cancel" }).focus();
    await user.keyboard("{Enter}");

    expect(onSubmit).not.toHaveBeenCalled();
  });
});
