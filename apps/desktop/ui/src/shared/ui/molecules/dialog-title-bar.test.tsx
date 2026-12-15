import { screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Dialog, DialogContent } from "@/shared/ui/atoms/dialog";
import { DialogTitleBar } from "./dialog-title-bar";

function Page({ position }: { position: "bottom-right" | "top" }) {
  const [open, setOpen] = useState(true);
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent position={position}>
        <DialogTitleBar
          title="Inbox"
          description="Every request waiting for you"
          closeLabel="Close the inbox"
          aside={<kbd>Ctrl+Shift+A</kbd>}
        />
      </DialogContent>
    </Dialog>
  );
}

describe("DialogTitleBar", () => {
  it("names and describes the dialog, shows what sits by the title, and closes with its button", async () => {
    const { user } = await renderApp(() => <Page position="bottom-right" />);
    const dialog = screen.getByRole("dialog", { name: "Inbox" });

    expect(dialog).toHaveAccessibleDescription("Every request waiting for you");
    expect(screen.getByText("Ctrl+Shift+A")).toBeInTheDocument();
    const close = screen.getByRole("button", { name: "Close the inbox" });
    expect(close).toHaveAttribute("title", "Close the inbox");

    await user.click(close);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("places the dialog where its position says", async () => {
    await renderApp(() => <Page position="top" />);

    expect(screen.getByRole("dialog")).toHaveAttribute("data-position", "top");
  });
});
