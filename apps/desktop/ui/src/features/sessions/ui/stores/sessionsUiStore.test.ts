import { describe, expect, it } from "vitest";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { useSessionsUiStore } from "./sessionsUiStore";

const ui = () => useSessionsUiStore.getState();

describe("sessions UI store", () => {
  it("tracks the session being renamed and where, until the rename stops", () => {
    ui().startRename("a");
    expect(ui()).toMatchObject({ renamingId: "a", renameSurface: "sidebar" });

    ui().startRename("b", "pane");
    expect(ui()).toMatchObject({ renamingId: "b", renameSurface: "pane" });

    ui().stopRename();
    expect(ui().renamingId).toBeNull();
  });

  it("forgets the rename when that session closes, and only then", () => {
    ui().startRename("a");

    announceSessionClosed("b");
    expect(ui().renamingId).toBe("a");

    announceSessionClosed("a");
    expect(ui().renamingId).toBeNull();
  });

  it("opens the new-session dialog for a project (or the active one) and forgets it on close", () => {
    ui().setDialogOpen(true, "p-beta");
    expect(ui()).toMatchObject({ dialogOpen: true, dialogProjectId: "p-beta" });

    ui().setDialogOpen(false, "p-beta");
    expect(ui()).toMatchObject({ dialogOpen: false, dialogProjectId: null });

    ui().setDialogOpen(true);
    expect(ui()).toMatchObject({ dialogOpen: true, dialogProjectId: null });
  });
});
