import { act, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { useOverlaysStore } from "@/shared/state/overlays";
import { useToastsStore } from "@/shared/state/toasts";
import { renderApp } from "@/shared/testing/renderApp";
import { Toaster } from "./Toaster";

describe("the shell's toasts", () => {
  it("shows the toasts store's messages, dismisses them, and covers native previews only while there are any", async () => {
    const { user } = await renderApp(Toaster);
    const region = screen.getByRole("region", { name: "Notifications" });
    expect(useOverlaysStore.getState().open).not.toHaveProperty("toasts");

    act(() => {
      useToastsStore.getState().show("Could not save", "warning");
    });
    expect(screen.getByRole("status")).toHaveTextContent("Could not save");
    expect(useOverlaysStore.getState().open.toasts).toBe(region);

    await user.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    expect(useToastsStore.getState().toasts).toEqual([]);
    expect(useOverlaysStore.getState().open).not.toHaveProperty("toasts");
  });
});
