import { screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { ErrorLine } from "./error-line";
import { NameField } from "./name-field";

function Form({ refused }: { refused: boolean }) {
  const [name, setName] = useState("");
  return (
    <div>
      <NameField
        label="Set name"
        placeholder="e.g. review"
        value={name}
        onValueChange={setName}
        invalid={refused}
        errorId="name-error"
      />
      <ErrorLine id="name-error">{refused ? "That name is taken." : null}</ErrorLine>
    </div>
  );
}

describe("NameField and ErrorLine", () => {
  it("is a labelled text field that reports what is typed", async () => {
    const { user } = await renderApp(() => <Form refused={false} />);
    const field = screen.getByRole("textbox", { name: "Set name" });

    await user.type(field, "review");

    expect(field).toHaveValue("review");
    expect(field).toHaveAttribute("placeholder", "e.g. review");
    expect(field).not.toHaveAttribute("aria-invalid");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("points at the error line while the name is refused", async () => {
    await renderApp(() => <Form refused />);
    const field = screen.getByRole("textbox", { name: "Set name" });

    expect(field).toHaveAttribute("aria-invalid", "true");
    expect(field).toHaveAccessibleDescription("That name is taken.");
    expect(screen.getByRole("alert")).toHaveTextContent("That name is taken.");
  });
});
