import { render, screen } from "@testing-library/react";
import { act, StrictMode } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { resetShortcutOverrides, setShortcutOverrides, useShortcutTitle, type ShortcutId } from "./index";

function Probe({ label, id }: { label: string; id: ShortcutId | null }) {
  return <button type="button" title={useShortcutTitle(label, id)}>{label}</button>;
}

const renderProbe = (id: ShortcutId | null) =>
  render(
    <StrictMode>
      <Probe label="New file" id={id} />
    </StrictMode>,
  );
const button = () => screen.getByRole("button", { name: "New file" });

afterEach(() => {
  resetShortcutOverrides();
});

describe("useShortcutTitle", () => {
  it("shows the label with the action's effective keys", () => {
    renderProbe("files.newFile");
    expect(button()).toHaveAttribute("title", "New file (Ctrl+N)");
  });

  it("follows a rebinding without remounting", () => {
    renderProbe("files.newFile");

    act(() => {
      setShortcutOverrides({ "files.newFile": ["Ctrl+Alt+N"] });
    });
    expect(button()).toHaveAttribute("title", "New file (Ctrl+Alt+N)");

    act(() => {
      resetShortcutOverrides();
    });
    expect(button()).toHaveAttribute("title", "New file (Ctrl+N)");
  });

  it("is the label alone when the action is unbound", () => {
    renderProbe("files.newFile");

    act(() => {
      setShortcutOverrides({ "files.newFile": [] });
    });
    expect(button()).toHaveAttribute("title", "New file");
  });

  it("is the label alone without an action", () => {
    renderProbe(null);
    expect(button()).toHaveAttribute("title", "New file");
  });
});
