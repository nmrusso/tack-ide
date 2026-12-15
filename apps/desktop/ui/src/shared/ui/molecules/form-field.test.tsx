import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Input } from "@/shared/ui/atoms/input";
import { FormField } from "./form-field";

function Field({ hint, error }: { hint?: string; error?: string | null }) {
  return (
    <FormField label="Scrollback" hint={hint} error={error}>
      {({ id, describedBy }) => <Input id={id} aria-describedby={describedBy} />}
    </FormField>
  );
}

describe("FormField", () => {
  it("labels its control and describes it with the hint", async () => {
    await renderApp(() => <Field hint="Lines kept above the screen" />);

    const field = screen.getByRole("textbox", { name: "Scrollback" });
    expect(field).toHaveAccessibleDescription("Lines kept above the screen");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("announces why the last change was refused and points the control at it", async () => {
    await renderApp(() => <Field hint="Lines kept above the screen" error="Not a number" />);

    const field = screen.getByRole("textbox", { name: "Scrollback" });
    expect(screen.getByRole("alert")).toHaveTextContent("Not a number");
    expect(field).toHaveAccessibleDescription("Lines kept above the screen Not a number");
  });

  it("describes nothing without a hint or an error", async () => {
    await renderApp(() => <Field />);

    expect(screen.getByRole("textbox", { name: "Scrollback" })).not.toHaveAttribute("aria-describedby");
  });
});
