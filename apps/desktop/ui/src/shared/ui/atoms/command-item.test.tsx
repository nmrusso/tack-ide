import { screen } from "@testing-library/react";
import { Command } from "cmdk";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { CommandGroup, CommandItem } from "./command-item";

describe("CommandItem", () => {
  // cmdk measures its list.
  beforeEach(() => {
    installFakeResizeObserver();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("is an option with its icon hidden from screen readers, its text and an end slot; Enter runs it", async () => {
    const onRun = vi.fn();
    const other = vi.fn();
    function Palette() {
      return (
        <Command label="Commands">
          <Command.Input />
          <Command.List>
            <CommandGroup heading="Sessions">
              <CommandItem value="open claude" keywords={["claude"]} icon={<svg data-testid="icon" />} end={<kbd>F2</kbd>} onRun={onRun}>
                Open Claude
              </CommandItem>
              <CommandItem value="open codex" keywords={[]} icon={null} onRun={other}>
                Open Codex
              </CommandItem>
            </CommandGroup>
          </Command.List>
        </Command>
      );
    }
    const { user } = await renderApp(Palette);

    expect(screen.getByRole("group", { name: "Sessions" })).toBeInTheDocument();
    const item = screen.getByRole("option", { name: /Open Claude/ });
    expect(item).toHaveTextContent("Open ClaudeF2");
    expect(screen.getByTestId("icon").parentElement).toHaveAttribute("aria-hidden", "true");
    expect(item).toHaveAttribute("data-selected", "true");

    await user.click(screen.getByRole("combobox"));
    await user.keyboard("{Enter}");

    expect(onRun).toHaveBeenCalledTimes(1);
    expect(other).not.toHaveBeenCalled();
  });
});
