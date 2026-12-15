import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { i18n } from "@/shared/i18n";
import { Dialog, DialogContent, DialogTitle } from "@/shared/ui/atoms/dialog";
import { DialogBoundary, PartBoundary } from "./PartBoundary";

let broken = true;
function Content() {
  if (broken) throw new Error("cannot draw");
  return <p>content</p>;
}

beforeEach(() => {
  broken = true;
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

describe("PartBoundary", () => {
  it.each([
    ["panel", "This panel could not be shown."],
    ["pane", "This pane could not be shown."],
    ["part", "Part of the window could not be shown."],
  ] as const)("says a %s could not be shown, leaves its siblings and tries again", async (part, message) => {
    render(
      <>
        <p>sibling</p>
        <PartBoundary part={part}>
          <Content />
        </PartBoundary>
      </>,
    );
    expect(screen.getByRole("alert")).toHaveTextContent(message);
    expect(screen.getByText("sibling")).toBeInTheDocument();
    broken = false;
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(screen.getByText("content")).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("says it in Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    render(
      <PartBoundary part="panel">
        <Content />
      </PartBoundary>,
    );
    expect(screen.getByRole("alert")).toHaveTextContent("No se pudo mostrar este panel.");
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeInTheDocument();
    await act(() => i18n.changeLanguage("en"));
  });
});

describe("DialogBoundary", () => {
  it("keeps the dialog open, named and closable when its body fails", async () => {
    const onOpenChange = vi.fn();
    render(
      <Dialog open onOpenChange={onOpenChange}>
        <DialogContent>
          <DialogBoundary>
            <DialogTitle>Title</DialogTitle>
            <Content />
          </DialogBoundary>
        </DialogContent>
      </Dialog>,
    );
    const dialog = screen.getByRole("dialog", { name: "This dialog could not be shown." });
    await userEvent.click(within(dialog).getByText("Close", { selector: "[data-render-failed] button" }));
    expect(onOpenChange).toHaveBeenCalledWith(false);
    broken = false;
    await userEvent.click(within(dialog).getByRole("button", { name: "Try again" }));
    expect(screen.getByRole("dialog", { name: "Title" })).toHaveTextContent("content");
  });
});
