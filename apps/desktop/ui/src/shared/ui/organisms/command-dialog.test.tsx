import { screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { CommandItem } from "@/shared/ui/atoms/command-item";
import { CommandDialog } from "./command-dialog";

const FRUITS = ["apple", "banana", "cherry"];

/** A trigger button that opens the dialog; each fruit is an item that reports its run. */
function Fruits({
  onRun,
  filtered,
  loop = false,
}: {
  onRun: (fruit: string) => void;
  /** The owner filters (as a backend search would): the dialog lists what it gets. */
  filtered?: boolean;
  loop?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const shown = filtered ? FRUITS.filter((fruit) => fruit.startsWith(search)) : FRUITS;
  return (
    <>
      <button
        type="button"
        onClick={() => {
          setOpen(true);
        }}
      >
        Open
      </button>
      <CommandDialog
        open={open}
        onOpenChange={setOpen}
        title="Fruits"
        placeholder="Type a fruit…"
        listLabel="Matching fruits"
        hint={<kbd>Ctrl+Shift+F</kbd>}
        empty="Nothing matches"
        loop={loop}
        {...(filtered ? { shouldFilter: false, search, onSearchChange: setSearch } : {})}
      >
        {shown.map((fruit) => (
          <CommandItem
            key={fruit}
            value={fruit}
            keywords={[fruit]}
            icon={null}
            onRun={() => {
              setOpen(false);
              onRun(fruit);
            }}
          >
            {fruit}
          </CommandItem>
        ))}
      </CommandDialog>
    </>
  );
}

const options = () => screen.getAllByRole("option").map((option) => option.textContent);
const selected = () => screen.getByRole("option", { selected: true }).textContent;

describe("CommandDialog", () => {
  beforeEach(() => {
    // cmdk measures its list.
    installFakeResizeObserver();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("is a named dialog whose input takes the keyboard, with its hint and the same overlay as every command dialog", async () => {
    const { user } = await renderApp(() => <Fruits onRun={vi.fn()} />);
    await user.click(screen.getByRole("button", { name: "Open" }));

    const dialog = screen.getByRole("dialog", { name: "Fruits" });
    expect(dialog).toHaveAttribute("data-slot", "command-dialog");
    expect(dialog).toHaveAttribute("data-position", "top");
    const input = screen.getByRole("combobox", { name: "Fruits" });
    expect(input).toHaveFocus();
    expect(input).toHaveAttribute("placeholder", "Type a fruit…");
    expect(screen.getByRole("listbox", { name: "Matching fruits" })).toBeInTheDocument();
    expect(screen.getByText("Ctrl+Shift+F")).toBeInTheDocument();
  });

  it("typing filters, arrows move, Enter runs the selected item and the dialog closes", async () => {
    const onRun = vi.fn();
    const { user } = await renderApp(() => <Fruits onRun={onRun} />);
    await user.click(screen.getByRole("button", { name: "Open" }));

    expect(options()).toEqual(FRUITS);
    expect(selected()).toBe("apple");
    await user.keyboard("{ArrowDown}");
    expect(selected()).toBe("banana");

    await user.keyboard("an");
    expect(options()).toEqual(["banana"]);
    await user.keyboard("{Enter}");

    expect(onRun).toHaveBeenCalledWith("banana");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("says when nothing matches", async () => {
    const { user } = await renderApp(() => <Fruits onRun={vi.fn()} />);
    await user.click(screen.getByRole("button", { name: "Open" }));

    await user.keyboard("zzz");

    expect(screen.getByText("Nothing matches")).toBeInTheDocument();
  });

  it("stops at the ends, or wraps around with loop", async () => {
    const { user, view } = await renderApp(() => <Fruits onRun={vi.fn()} />);
    await user.click(screen.getByRole("button", { name: "Open" }));
    await user.keyboard("{ArrowUp}");
    expect(selected()).toBe("apple");
    view.unmount();

    const looping = await renderApp(() => <Fruits onRun={vi.fn()} loop />);
    await looping.user.click(screen.getByRole("button", { name: "Open" }));
    await looping.user.keyboard("{ArrowUp}");
    expect(selected()).toBe("cherry");
  });

  it("lists what its owner filtered, as given, with a controlled search", async () => {
    const onRun = vi.fn();
    const { user } = await renderApp(() => <Fruits onRun={onRun} filtered />);
    await user.click(screen.getByRole("button", { name: "Open" }));

    await user.keyboard("c");
    expect(screen.getByRole("combobox")).toHaveValue("c");
    expect(options()).toEqual(["cherry"]);
    await user.keyboard("{Enter}");

    expect(onRun).toHaveBeenCalledWith("cherry");
  });

  it("Esc closes it and the keyboard goes back to where it was", async () => {
    const { user } = await renderApp(() => <Fruits onRun={vi.fn()} />);
    const trigger = screen.getByRole("button", { name: "Open" });
    await user.click(trigger);
    expect(screen.getByRole("combobox")).toHaveFocus();

    await user.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });
});
