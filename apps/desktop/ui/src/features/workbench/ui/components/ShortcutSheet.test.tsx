import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { i18n } from "@/shared/i18n";
import {
  applyKeybindingOverrides,
  attachShortcutDispatcher,
  resetShortcutHandlers,
  resetShortcutOverrides,
} from "@/shared/shortcuts";
import { ShortcutSheet } from "./ShortcutSheet";

let detach: () => void;

beforeEach(() => {
  resetShortcutHandlers();
  detach = attachShortcutDispatcher();
});

afterEach(() => {
  detach();
  resetShortcutOverrides();
});

function renderSheet(onClosed?: () => void) {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <ShortcutSheet {...(onClosed ? { onClosed } : {})} />
    </StrictMode>,
  );
  return user;
}

const sheet = () => screen.getByRole("dialog", { name: "Keyboard shortcuts" });
const group = (name: string) => within(sheet()).getByRole("region", { name });

describe("shortcut sheet (F1)", () => {
  it("opens with F1 and lists every shortcut by scope with its keys", async () => {
    const user = renderSheet();

    await user.keyboard("{F1}");

    const anywhere = group("Anywhere (also in the terminal)");
    expect(within(anywhere).getByText("New session").parentElement).toHaveTextContent("CtrlShiftT");
    expect(within(anywhere).getByText("Settings")).toBeInTheDocument();
    expect(within(group("Editor")).getByText("Save file")).toBeInTheDocument();
    expect(within(group("File tree")).getByText("Duplicate file or folder").parentElement).toHaveTextContent("CtrlD");
    expect(within(group("Diff view")).getByText("Next change in the diff")).toBeInTheDocument();
  });

  it("shows the effective bindings: an override, and an unbound action", async () => {
    applyKeybindingOverrides({ "session.new": "Ctrl+Shift+Y", "pane.close": null });
    const user = renderSheet();

    await user.keyboard("{F1}");

    expect(within(sheet()).getByText("New session").parentElement).toHaveTextContent("CtrlShiftY");
    expect(within(sheet()).getByText("Close pane").parentElement).toHaveTextContent("Unbound");
    act(() => {
      applyKeybindingOverrides({});
    });
    expect(within(sheet()).getByText("New session").parentElement).toHaveTextContent("CtrlShiftT");
  });

  it("finds shortcuts by name or by keys", async () => {
    const user = renderSheet();
    await user.keyboard("{F1}");
    const search = within(sheet()).getByRole("searchbox", { name: "Search shortcuts" });
    expect(search).toHaveFocus();

    await user.type(search, "split");
    expect(within(sheet()).getAllByRole("listitem").map((item) => item.firstChild?.textContent)).toEqual([
      "Split pane right",
      "Split pane down",
    ]);

    await user.clear(search);
    await user.type(search, "shift+k");
    expect(within(sheet()).getAllByRole("listitem").map((item) => item.firstChild?.textContent)).toEqual([
      "Palette / find session",
    ]);

    await user.clear(search);
    await user.type(search, "zzz");
    expect(within(sheet()).getByText("No shortcut matches.")).toBeInTheDocument();
  });

  it("closes with F1 or Esc and gives the keyboard back", async () => {
    const onClosed = vi.fn();
    const user = renderSheet(onClosed);

    await user.keyboard("{F1}");
    await user.keyboard("{F1}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();

    await user.keyboard("{F1}");
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(onClosed).toHaveBeenCalled();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = renderSheet();

    await user.keyboard("{F1}");

    const dialog = screen.getByRole("dialog", { name: "Atajos de teclado" });
    expect(within(dialog).getByRole("region", { name: "Árbol de archivos" })).toBeInTheDocument();
    expect(within(dialog).getByText("Nueva sesión")).toBeInTheDocument();
  });
});
