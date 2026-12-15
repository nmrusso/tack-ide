import { render } from "@testing-library/react";
import { StrictMode } from "react";
import { describe, expect, it } from "vitest";
import { Dialog, DialogContent, DialogTitle } from "@/shared/ui/atoms/dialog";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/ui/atoms/popover";
import { isDialogOpen, useDialogOverlay, useOverlay, useOverlaysStore, watchPortals } from "./overlays";
import { settle } from "@/shared/testing/settle";

const open = () => Object.keys(useOverlaysStore.getState().open);

describe("overlays", () => {
  it("a dialog (a portal on <body>) opens the portals overlay until it closes", async () => {
    const stop = watchPortals();
    const view = render(
      <Dialog open>
        <DialogContent>
          <DialogTitle>Title</DialogTitle>
        </DialogContent>
      </Dialog>,
    );
    await settle();
    expect(open()).toEqual(["portals"]);

    view.rerender(<Dialog open={false} />);
    await settle();
    expect(open()).toEqual([]);
    stop();
  });

  it("a popover (the resource monitor, the work context selector) opens the portals overlay until it closes", async () => {
    const stop = watchPortals();
    const view = render(
      <Popover open>
        <PopoverTrigger>Resources</PopoverTrigger>
        <PopoverContent>rows</PopoverContent>
      </Popover>,
    );
    await settle();
    expect(open()).toEqual(["portals"]);

    view.rerender(
      <Popover open={false}>
        <PopoverTrigger>Resources</PopoverTrigger>
        <PopoverContent>rows</PopoverContent>
      </Popover>,
    );
    await settle();
    expect(open()).toEqual([]);
    stop();
  });

  it("the app's own <body> children (the root, a test container) are no overlay", async () => {
    const stop = watchPortals();
    render(<p>app</p>);
    await settle();
    expect(open()).toEqual([]);
    stop();
  });

  it("an overlay stays open while its component is mounted and active (StrictMode)", () => {
    function Probe({ active }: { active: boolean }) {
      useOverlay("toasts", active);
      return null;
    }
    const view = render(
      <StrictMode>
        <Probe active />
      </StrictMode>,
    );
    expect(useOverlaysStore.getState().open).toEqual({ toasts: null });
    view.rerender(
      <StrictMode>
        <Probe active={false} />
      </StrictMode>,
    );
    expect(open()).toEqual([]);
  });

  it("a dialog that holds the keyboard is registered while open, under its name, apart from the overlays (StrictMode)", () => {
    function Probe({ name, open: shown }: { name: string; open: boolean }) {
      useDialogOverlay(name, shown);
      return null;
    }
    const tree = (palette: boolean, finder: boolean) => (
      <StrictMode>
        <Probe name="palette" open={palette} />
        <Probe name="file-finder" open={finder} />
      </StrictMode>
    );
    const view = render(tree(false, false));
    expect(isDialogOpen()).toBe(false);

    view.rerender(tree(true, false));
    expect(isDialogOpen()).toBe(true);
    // The overlays native views hide under are the portals' business: a registered dialog adds none.
    expect(open()).toEqual([]);

    view.rerender(tree(true, true));
    view.rerender(tree(false, true));
    expect(isDialogOpen()).toBe(true);

    view.unmount();
    expect(isDialogOpen()).toBe(false);
  });
});
