import { act, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/shared/ui/atoms/dialog";
import { useReturnFocus } from "./useReturnFocus";

/** A page with two openers and a dialog whose "Choose" button is a choice that moves the keyboard itself. */
function setup(fallback?: () => void) {
  const controls: { open: (value: boolean) => void } = { open: () => undefined };
  function Page() {
    const [open, setOpen] = useState(false);
    const [opener, setOpener] = useState(true);
    controls.open = setOpen;
    const returnFocus = useReturnFocus(open, fallback);
    return (
      <>
        <textarea aria-label="terminal" />
        {opener && (
          <button type="button" onClick={() => { setOpen(true); }}>
            Open
          </button>
        )}
        <button type="button" onClick={() => { setOpener(false); }}>
          Drop opener
        </button>
        <Dialog open={open} onOpenChange={setOpen}>
          <DialogContent onCloseAutoFocus={returnFocus.onCloseAutoFocus}>
            <DialogTitle>Picker</DialogTitle>
            <DialogDescription>Pick one</DialogDescription>
            <button
              type="button"
              onClick={() => {
                returnFocus.forget();
                setOpener(false);
                setOpen(false);
              }}
            >
              Choose
            </button>
            <button
              type="button"
              onClick={() => {
                setOpener(false);
              }}
            >
              Remove opener
            </button>
          </DialogContent>
        </Dialog>
      </>
    );
  }
  return { controls, rendered: renderApp(Page) };
}

const terminal = () => screen.getByRole("textbox", { name: "terminal" });

describe("useReturnFocus", () => {
  it("gives the focus back to where it was when the dialog closes (StrictMode)", async () => {
    const { user } = await setup().rendered;
    await user.click(screen.getByRole("button", { name: "Open" }));
    expect(await screen.findByRole("dialog", { name: "Picker" })).toBeInTheDocument();
    await settle();
    // StrictMode remounts the content's focus scope: the focus stays in the open dialog.
    expect(screen.getByRole("dialog")).toContainElement(document.activeElement as HTMLElement);

    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open" })).toHaveFocus();
  });

  it("takes whatever had the focus, even when the dialog opens from elsewhere (a shortcut)", async () => {
    const { controls, rendered } = setup();
    const { user } = await rendered;
    terminal().focus();
    act(() => {
      controls.open(true);
    });
    await screen.findByRole("dialog");
    await settle();

    await user.keyboard("{Escape}");
    await settle();

    expect(terminal()).toHaveFocus();
  });

  it("leaves the focus alone after a choice that moves it itself", async () => {
    const fallback = vi.fn();
    const { controls, rendered } = setup(fallback);
    const { user } = await rendered;
    terminal().focus();
    act(() => {
      controls.open(true);
    });
    await user.click(await screen.findByRole("button", { name: "Choose" }));
    await settle();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(terminal()).not.toHaveFocus();
    expect(fallback).not.toHaveBeenCalled();
  });

  it("runs the fallback when nothing had the focus or the opener is gone", async () => {
    const fallback = vi.fn();
    const { controls, rendered } = setup(fallback);
    const { user } = await rendered;

    act(() => {
      controls.open(true);
    });
    await screen.findByRole("dialog");
    await user.keyboard("{Escape}");
    await settle();
    expect(fallback).toHaveBeenCalledTimes(1);

    await user.click(screen.getByRole("button", { name: "Open" }));
    await user.click(await screen.findByRole("button", { name: "Remove opener" }));
    await user.keyboard("{Escape}");
    await settle();
    expect(fallback).toHaveBeenCalledTimes(2);
  });

  it("returns to the opener of each opening, not an earlier one", async () => {
    const { controls, rendered } = setup();
    const { user } = await rendered;
    await user.click(screen.getByRole("button", { name: "Open" }));
    await screen.findByRole("dialog");
    await user.keyboard("{Escape}");
    await settle();

    terminal().focus();
    act(() => {
      controls.open(true);
    });
    await screen.findByRole("dialog");
    await user.keyboard("{Escape}");
    await settle();

    expect(terminal()).toHaveFocus();
  });

  it("works for a dialog mounted open and unmounted on close (StrictMode remounts it)", async () => {
    function Picker({ onClose }: { onClose: () => void }) {
      const returnFocus = useReturnFocus(true);
      return (
        <Dialog
          open
          onOpenChange={(open) => {
            if (!open) onClose();
          }}
        >
          <DialogContent onCloseAutoFocus={returnFocus.onCloseAutoFocus}>
            <DialogTitle>Picker</DialogTitle>
            <DialogDescription>Pick one</DialogDescription>
            <button type="button">Inside</button>
          </DialogContent>
        </Dialog>
      );
    }
    function Page() {
      const [shown, setShown] = useState(false);
      return (
        <>
          <button type="button" onClick={() => { setShown(true); }}>
            Open
          </button>
          {shown && <Picker onClose={() => { setShown(false); }} />}
        </>
      );
    }
    const { user } = await renderApp(Page);

    await user.click(screen.getByRole("button", { name: "Open" }));
    await screen.findByRole("dialog");
    await settle();
    expect(screen.getByRole("dialog")).toContainElement(document.activeElement as HTMLElement);
    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open" })).toHaveFocus();
  });
});
