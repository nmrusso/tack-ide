import { screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { ConfirmDialog } from "./confirm-dialog";

function Harness({ onConfirm, onCancel }: { onConfirm: () => void; onCancel: () => void }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        type="button"
        onClick={() => {
          setOpen(true);
        }}
      >
        Delete src
      </button>
      <ConfirmDialog
        open={open}
        title="Move src to the trash?"
        description="You can restore it from the system trash."
        cancelLabel="Cancel"
        confirmLabel="Move to trash"
        onConfirm={onConfirm}
        onCancel={() => {
          onCancel();
          setOpen(false);
        }}
      />
    </>
  );
}

describe("ConfirmDialog", () => {
  it("asks with its title and description, and confirms", async () => {
    const onConfirm = vi.fn();
    const { user } = await renderApp(() => <Harness onConfirm={onConfirm} onCancel={() => undefined} />);
    await user.click(screen.getByRole("button", { name: "Delete src" }));

    const dialog = screen.getByRole("alertdialog", { name: "Move src to the trash?" });
    expect(dialog).toHaveAccessibleDescription("You can restore it from the system trash.");
    const confirm = screen.getByRole("button", { name: "Move to trash" });
    expect(confirm).toHaveAttribute("data-variant", "destructive");
    await user.click(confirm);
    expect(onConfirm).toHaveBeenCalledOnce();
  });

  it("focuses Cancel first and cancels with Esc", async () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    const { user } = await renderApp(() => <Harness onConfirm={onConfirm} onCancel={onCancel} />);
    await user.click(screen.getByRole("button", { name: "Delete src" }));

    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
    await user.keyboard("{Escape}");

    expect(onCancel).toHaveBeenCalled();
    expect(onConfirm).not.toHaveBeenCalled();
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
  });
});
