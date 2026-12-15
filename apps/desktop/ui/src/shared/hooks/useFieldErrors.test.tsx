import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { useFieldErrors } from "./useFieldErrors";

type Field = "fontSize" | "scrollback";

function Form() {
  const { errors, setError } = useFieldErrors<Field>();
  const button = (name: string, field: Field, error: string | null) => (
    <button
      type="button"
      onClick={() => {
        setError(field)(error);
      }}
    >
      {name}
    </button>
  );
  return (
    <div>
      {button("Refuse size", "fontSize", "Not a number")}
      {button("Refuse scrollback", "scrollback", "Too many lines")}
      {button("Save size", "fontSize", null)}
      <p data-testid="fontSize">{errors.fontSize ?? "ok"}</p>
      <p data-testid="scrollback">{errors.scrollback ?? "ok"}</p>
      <p data-testid="fields">{Object.keys(errors).filter((field) => errors[field as Field] !== undefined).join(",")}</p>
    </div>
  );
}

const shown = (field: string) => screen.getByTestId(field).textContent;

describe("useFieldErrors", () => {
  it("keeps one refusal per field and clears only the field that saved", async () => {
    await renderApp(Form);
    expect(shown("fontSize")).toBe("ok");

    fireEvent.click(screen.getByRole("button", { name: "Refuse size" }));
    fireEvent.click(screen.getByRole("button", { name: "Refuse scrollback" }));
    expect(shown("fontSize")).toBe("Not a number");
    expect(shown("scrollback")).toBe("Too many lines");

    fireEvent.click(screen.getByRole("button", { name: "Save size" }));
    expect(shown("fontSize")).toBe("ok");
    expect(shown("scrollback")).toBe("Too many lines");
    expect(shown("fields")).toBe("scrollback");
  });
});
