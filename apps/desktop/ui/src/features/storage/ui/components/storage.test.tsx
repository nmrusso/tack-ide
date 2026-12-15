import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import type { StorageStatus } from "../../domain/types";
import { useStorageStore } from "@/features/storage/ui/stores/storageStore";
import { i18n } from "@/shared/i18n";
import { StorageFailedScreen } from "./StorageFailedScreen";
import { StorageReadOnlyBanner } from "./StorageReadOnlyBanner";

const failed: StorageStatus = {
  kind: "failed",
  error: "migration 20261201000000_sessions_add failed: no such table",
  restoredBackupPath: "/data/state.db.bak-20261101000000",
  databasePath: "/data/state.db",
  logDir: "/data/logs",
};
const newer: StorageStatus = {
  kind: "newerThanApp",
  databaseVersion: "20270101000000",
  appVersion: "20261201000000",
  databasePath: "/data/state.db",
};

function given(status: StorageStatus, continued = false) {
  useStorageStore.setState({ loadState: "loaded", status, continuedWithoutSaving: continued });
}

describe("storage failure screen", () => {
  it("shows the error, the data file, the restored backup and the log folder", () => {
    given(failed);
    render(<StorageFailedScreen />);

    expect(screen.getByRole("heading", { name: "Your saved data could not be opened" })).toBeInTheDocument();
    const main = screen.getByRole("main");
    expect(main).toHaveTextContent("migration 20261201000000_sessions_add failed: no such table");
    expect(main).toHaveTextContent("/data/state.db");
    expect(main).toHaveTextContent("/data/state.db.bak-20261101000000");
    expect(main).toHaveTextContent("/data/logs");
  });

  it("leaves out the paths the backend does not know", () => {
    given({ kind: "failed", error: "no data folder", restoredBackupPath: null, databasePath: null, logDir: null });
    render(<StorageFailedScreen />);

    expect(screen.queryByText("Data file")).not.toBeInTheDocument();
    expect(screen.queryByText("Logs")).not.toBeInTheDocument();
    expect(screen.queryByText(/put back from the backup/)).not.toBeInTheDocument();
  });

  it("focuses Continue without saving, which lets the app run", async () => {
    given(failed);
    render(<StorageFailedScreen />);

    const button = screen.getByRole("button", { name: "Continue without saving" });
    expect(button).toHaveFocus();
    await userEvent.click(button);

    expect(useStorageStore.getState().continuedWithoutSaving).toBe(true);
  });

  it("speaks Spanish", async () => {
    given(failed);
    await act(() => i18n.changeLanguage("es"));
    render(<StorageFailedScreen />);

    expect(screen.getByRole("button", { name: "Continuar sin guardar" })).toBeInTheDocument();
  });
});

describe("saving-off banner", () => {
  it("is not shown while the database works", () => {
    useStorageStore.setState({
      loadState: "loaded",
      status: { kind: "ready", schemaVersion: "1", migratedFrom: null, backupPath: null },
    });
    render(<StorageReadOnlyBanner />);

    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("says a newer app wrote the data and changes are not saved, with both versions", () => {
    given(newer);
    render(<StorageReadOnlyBanner />);

    const banner = screen.getByRole("status", { name: "Saving is off" });
    expect(banner).toHaveTextContent("newer version of the app");
    expect(banner).toHaveTextContent("changes are not saved");
    expect(banner).toHaveTextContent("Data version 20270101000000, app version 20261201000000");
  });

  it("after continuing past a failed startup, says nothing is saved on this run", () => {
    given(failed, true);
    render(<StorageReadOnlyBanner />);

    expect(screen.getByRole("status", { name: "Saving is off" })).toHaveTextContent(
      "changes are not saved on this run",
    );
  });
});
