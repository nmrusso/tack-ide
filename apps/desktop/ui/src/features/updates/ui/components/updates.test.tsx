import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openExternal } from "@/shared/adapters/opener";
import { i18n } from "@/shared/i18n";
import * as api from "@/features/updates/adapters/updatesApi";
import type { AvailableUpdate, DownloadProgress } from "../../domain/types";
import { UpdateNotice } from "./UpdateNotice";
import { useUpdatesEvents } from "../hooks/useUpdatesEvents";
import { flushPromises } from "@/shared/testing/settle";
import { resetStores } from "@/shared/testing/resetStores";

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));
vi.mock("@/features/updates/adapters/updatesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isUpdateCommandError: actual.isUpdateCommandError,
    checkForUpdate: vi.fn(),
    installUpdate: vi.fn(),
    restartApp: vi.fn(),
    onUpdateAvailable: vi.fn(),
  };
});

const MiB = 1024 * 1024;

const UPDATE: AvailableUpdate = {
  version: "0.3.0",
  currentVersion: "0.2.0",
  notes: "Sessions restore **faster**.\n\n- Fixed the file tree",
  date: "2026-12-10T12:00:00Z",
};

/** Delivers the `update-available` event to the notice's listener. */
let announce: (update: AvailableUpdate) => void = () => undefined;
/** Reports download progress to the running `installUpdate`. */
let progress: (p: DownloadProgress) => void = () => undefined;
/** Settles the running `installUpdate`. */
let finishInstall: (error?: Error) => void = () => undefined;

const settle = () =>
  act(async () => {
    await flushPromises();
  });

/** The app's root: the events hook fills the store, the notice shows it. */
function Root({ onClosed }: { onClosed: () => void }) {
  useUpdatesEvents();
  return <UpdateNotice onClosed={onClosed} />;
}

async function renderNotice(onClosed = vi.fn()) {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Root onClosed={onClosed} />
    </StrictMode>,
  );
  await settle();
  return { user, onClosed };
}

const notice = () => screen.getByRole("region", { name: "Update available" });
const queryNotice = () => screen.queryByRole("region", { name: "Update available" });

beforeEach(() => {
  vi.mocked(api.checkForUpdate).mockResolvedValue(null);
  vi.mocked(api.onUpdateAvailable).mockImplementation((listener) => {
    announce = (update) => {
      act(() => {
        listener(update);
      });
    };
    return Promise.resolve(() => undefined);
  });
  vi.mocked(api.installUpdate).mockImplementation(
    (onProgress) =>
      new Promise<void>((resolve, reject) => {
        progress = (p) => {
          act(() => {
            onProgress(p);
          });
        };
        finishInstall = (error) => {
          if (error === undefined) resolve();
          else reject(error);
        };
      }),
  );
  vi.mocked(api.restartApp).mockReturnValue(new Promise<void>(() => undefined));
});

afterEach(() => {
  vi.clearAllMocks();
});

describe("update available notice", () => {
  it("only shows the store: the notice alone neither checks nor listens", async () => {
    render(
      <StrictMode>
        <UpdateNotice />
      </StrictMode>,
    );
    await settle();

    expect(api.checkForUpdate).not.toHaveBeenCalled();
    expect(api.onUpdateAvailable).not.toHaveBeenCalled();
  });

  it("asks for an update once on start and shows the version found, with its notes as Markdown", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user } = await renderNotice();

    expect(api.checkForUpdate).toHaveBeenCalledTimes(1);
    expect(notice()).toHaveTextContent("Version 0.3.0 is ready to install");
    expect(notice()).toHaveTextContent("You have 0.2.0");
    expect(within(notice()).queryByText("faster")).not.toBeInTheDocument();

    await user.click(within(notice()).getByRole("button", { name: "What's new" }));

    expect(within(notice()).getByText("faster").tagName).toBe("STRONG");
    expect(within(notice()).getByRole("listitem")).toHaveTextContent("Fixed the file tree");
  });

  it("opens the notes' web links in the browser; relative links lead nowhere", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue({
      ...UPDATE,
      notes: "See [the changelog](https://example.com/changes) and [a file](docs/a.md).",
    });
    const { user } = await renderNotice();
    await user.click(within(notice()).getByRole("button", { name: "What's new" }));

    const changelog = within(notice()).getByRole("link", { name: "the changelog" });
    expect(changelog).toHaveAttribute("title", "Opens in the browser: https://example.com/changes");
    await user.click(changelog);
    expect(openExternal).toHaveBeenCalledExactlyOnceWith("https://example.com/changes");

    await user.click(within(notice()).getByRole("link", { name: "a file" }));
    expect(openExternal).toHaveBeenCalledOnce();
  });

  it("shows nothing when the app is up to date, updates are off, or the check fails", async () => {
    await renderNotice();
    expect(queryNotice()).not.toBeInTheDocument();

    resetStores();
    vi.mocked(api.checkForUpdate).mockRejectedValue({ kind: "disabled", message: "no updater" });
    await renderNotice();
    expect(queryNotice()).not.toBeInTheDocument();
  });

  it("shows the update the startup event announces", async () => {
    await renderNotice();

    announce(UPDATE);

    expect(notice()).toHaveTextContent("Version 0.3.0 is ready to install");
  });

  it("Later hides it for the rest of the run and gives the focus back", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user, onClosed } = await renderNotice();

    await user.click(within(notice()).getByRole("button", { name: "Later" }));

    expect(queryNotice()).not.toBeInTheDocument();
    expect(onClosed).toHaveBeenCalled();
    announce(UPDATE);
    expect(queryNotice()).not.toBeInTheDocument();
    expect(api.installUpdate).not.toHaveBeenCalled();
  });

  it("installs only on Install: disabled while downloading, with progress, then Restart to update", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user } = await renderNotice();
    expect(api.installUpdate).not.toHaveBeenCalled();

    await user.click(within(notice()).getByRole("button", { name: "Install" }));

    expect(api.installUpdate).toHaveBeenCalledTimes(1);
    expect(within(notice()).getByRole("button", { name: "Installing…" })).toBeDisabled();
    expect(within(notice()).queryByRole("button", { name: "Later" })).not.toBeInTheDocument();

    progress({ downloadedBytes: 5 * MiB, totalBytes: 20 * MiB });
    const bar = within(notice()).getByRole("progressbar", { name: "Downloading the update" });
    expect(bar).toHaveAttribute("aria-valuenow", "25");
    expect(notice()).toHaveTextContent("5 MB of 20 MB");

    await act(async () => {
      finishInstall();
      await Promise.resolve();
    });

    expect(within(notice()).queryByRole("progressbar")).not.toBeInTheDocument();
    expect(notice()).toHaveTextContent("Version 0.3.0 is installed");
    expect(notice()).toHaveTextContent("your open sessions come back");
    await user.click(within(notice()).getByRole("button", { name: "Restart to update" }));
    expect(api.restartApp).toHaveBeenCalledTimes(1);
    expect(within(notice()).getByRole("button", { name: "Restarting…" })).toBeDisabled();
  });

  it("shows a download without a known size as an indeterminate bar", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user } = await renderNotice();
    await user.click(within(notice()).getByRole("button", { name: "Install" }));

    progress({ downloadedBytes: 1.5 * MiB, totalBytes: null });

    const bar = within(notice()).getByRole("progressbar", { name: "Downloading the update" });
    expect(bar).not.toHaveAttribute("aria-valuenow");
    expect(notice()).toHaveTextContent("1.5 MB");
  });

  it("says in the user's words why the install failed, and lets them try again", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user } = await renderNotice();
    await user.click(within(notice()).getByRole("button", { name: "Install" }));

    await act(async () => {
      finishInstall(Object.assign(new Error("signature mismatch at byte 42"), { kind: "failed" }));
      await Promise.resolve();
    });

    const alert = within(notice()).getByRole("alert");
    expect(alert).toHaveTextContent("The update could not be installed");
    expect(alert).not.toHaveTextContent("signature mismatch");
    await user.click(within(notice()).getByRole("button", { name: "Try again" }));
    expect(api.installUpdate).toHaveBeenCalledTimes(2);
  });

  it("says the update is already being installed when the backend is busy", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    const { user } = await renderNotice();
    await user.click(within(notice()).getByRole("button", { name: "Install" }));

    await act(async () => {
      finishInstall(Object.assign(new Error("install running"), { kind: "busy" }));
      await Promise.resolve();
    });

    expect(within(notice()).getByRole("alert")).toHaveTextContent("The update is already being installed.");
  });

  it("says so when the restart fails", async () => {
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    vi.mocked(api.restartApp).mockRejectedValue(new Error("cannot spawn"));
    const { user } = await renderNotice();
    await user.click(within(notice()).getByRole("button", { name: "Install" }));
    await act(async () => {
      finishInstall();
      await Promise.resolve();
    });

    await user.click(within(notice()).getByRole("button", { name: "Restart to update" }));

    expect(within(notice()).getByRole("alert")).toHaveTextContent("The app could not restart");
    expect(within(notice()).getByRole("button", { name: "Restart to update" })).toBeEnabled();
  });

  it("speaks Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    vi.mocked(api.checkForUpdate).mockResolvedValue(UPDATE);
    await renderNotice();

    const region = screen.getByRole("region", { name: "Actualización disponible" });
    expect(region).toHaveTextContent("La versión 0.3.0 está lista para instalar");
    expect(within(region).getByRole("button", { name: "Instalar" })).toBeInTheDocument();
    expect(within(region).getByRole("button", { name: "Más tarde" })).toBeInTheDocument();
  });
});
