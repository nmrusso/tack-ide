import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/settings/adapters/settingsApi";
import { emitSettingsChanged, resetSettingsApiFake, seedSettings } from "@/features/settings/adapters/settingsApi.fake";
import { appSettings } from "@/features/settings/domain/appSettings.fixtures";
import { preferenceKey } from "@/shared/adapters/localPreferences";
import { i18n } from "@/shared/i18n";
import { showColorScheme } from "@/shared/lib/colorScheme";
import { useAppearanceStore, useInterfaceSizeStore } from "@/features/layout";
import {
  attachShortcutDispatcher,
  formatShortcut,
  registerShortcutHandler,
  resetShortcutHandlers,
  resetShortcutOverrides,
  setKeyPlatform,
} from "@/shared/shortcuts";
import { attachTerminal, fakeXterms, resetTerminalPool } from "@/features/terminals/testing";
import { useTerminalAppearance } from "@/features/terminals";
import { useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import { SettingsButton } from "./SettingsButton";
import { SettingsDialog } from "./SettingsDialog";
import { useAppSettings } from "../hooks/useAppSettings";
import { resetProvidersApiFake } from "@/features/providers/testing";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/settings/adapters/settingsApi", async (importOriginal) =>
  (await import("@/features/settings/adapters/settingsApi.fake")).mockSettingsApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/terminalsApi");
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");

/** The app's root wiring of Settings: read at startup, followed live, terminals updated. */
function Root({ onClosed }: { onClosed?: () => void }) {
  useAppSettings();
  useTerminalAppearance(useAppSettingsStore((s) => s.settings?.terminal ?? null));
  return (
    <>
      <SettingsButton />
      <SettingsDialog {...(onClosed ? { onClosed } : {})} />
    </>
  );
}

let detach: () => void;

async function renderSettings(onClosed?: () => void) {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Root {...(onClosed ? { onClosed } : {})} />
    </StrictMode>,
  );
  await settle();
  return user;
}

/** Defaults, with the UI in Spanish. */
const spanish = () => appSettings({ general: { ...appSettings().general, uiLanguage: "es" } });

const dialog = () => screen.getByRole("dialog", { name: "Settings" });

async function openSection(user: ReturnType<typeof userEvent.setup>, name: string) {
  await user.click(screen.getByRole("button", { name: "Settings" }));
  await user.click(within(dialog()).getByRole("tab", { name }));
}

beforeEach(() => {
  resetSettingsApiFake();
  resetProvidersApiFake();
  installFakeResizeObserver();
  resetShortcutHandlers();
  resetTerminalPool();
  fakeXterms.length = 0;
  detach = attachShortcutDispatcher();
});

afterEach(() => {
  detach();
  resetShortcutOverrides();
  setKeyPlatform("pc");
});

describe("opening Settings", () => {
  it("opens with Ctrl+Shift+, (the comma arrives as <) and closes back to the terminal", async () => {
    const onClosed = vi.fn();
    const user = await renderSettings(onClosed);

    await user.keyboard("{Control>}{Shift>}<{/Shift}{/Control}");
    expect(dialog()).toBeInTheDocument();
    expect(within(dialog()).getByRole("tab", { name: "General", selected: true })).toBeInTheDocument();

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(onClosed).toHaveBeenCalled();
  });

  it("opens from the status bar, whose tooltip shows the effective shortcut", async () => {
    const user = await renderSettings();
    const button = screen.getByRole("button", { name: "Settings" });
    expect(button).toHaveAttribute("title", "Settings (Ctrl+Shift+,)");

    await user.click(button);

    expect(dialog()).toBeInTheDocument();
  });

  it("shows every page in Spanish", async () => {
    await i18n.changeLanguage("es");
    seedSettings(spanish());
    const user = await renderSettings();

    await user.click(screen.getByRole("button", { name: "Configuración" }));

    const pages = within(screen.getByRole("dialog", { name: "Configuración" })).getAllByRole("tab");
    expect(pages.map((tab) => tab.textContent)).toEqual([
      "General",
      "Apariencia",
      "Terminal",
      "Teclado",
      "Servidores de lenguaje",
      "Asistente",
    ]);
  });
});

describe("Settings → Appearance", () => {
  it("sets the theme on this machine, Dark until chosen, and resets it (S19)", async () => {
    const user = await renderSettings();
    await openSection(user, "Appearance");

    const field = within(dialog()).getByRole("combobox", { name: "Theme" });
    expect(field).toHaveTextContent("Dark");
    await user.click(field);
    expect((await screen.findAllByRole("option")).map((option) => option.textContent)).toEqual(["Dark", "Light", "System"]);
    await user.click(screen.getByRole("option", { name: "Light" }));

    expect(useAppearanceStore.getState().theme).toBe("light");
    expect(localStorage.getItem(preferenceKey("appearance"))).toContain('"theme":"light"');

    await user.click(within(dialog()).getByRole("button", { name: "Reset this page" }));
    expect(useAppearanceStore.getState().theme).toBe("dark");
  });

  it("shows the terminal's app colors of the theme in use, the user's own in both (S21)", async () => {
    seedSettings(appSettings({ terminal: { ...appSettings().terminal, theme: { ...appSettings().terminal.theme, cursorAccent: "#123456" } } }));
    const user = await renderSettings();
    await openSection(user, "Terminal");
    const background = within(dialog()).getByLabelText("Background");
    const preview = within(dialog()).getByTestId("terminal-preview");
    expect(background).toHaveValue("#0a0a0a");

    act(() => {
      showColorScheme("light");
    });
    expect(background).toHaveValue("#ffffff");
    expect(preview).toHaveStyle({ background: "#ffffff" });
    expect(within(dialog()).getByLabelText("Text under the cursor")).toHaveValue("#123456");
  });

  it("previews the colors a terminal with only a background set takes, in both themes (S22)", async () => {
    seedSettings(appSettings({ terminal: { ...appSettings().terminal, theme: { ...appSettings().terminal.theme, background: "#fdf6e3" } } }));
    const user = await renderSettings();
    await openSection(user, "Terminal");
    for (const scheme of ["dark", "light"] as const) {
      act(() => {
        showColorScheme(scheme);
      });
      expect(within(dialog()).getByTestId("terminal-preview")).toHaveStyle({ background: "#fdf6e3" });
      expect(within(dialog()).getByLabelText("Background")).toHaveValue("#fdf6e3");
      expect(within(dialog()).getByLabelText("Text")).toHaveValue("#0a0a0a");
      expect(within(dialog()).getByLabelText("Color 2")).toHaveValue("#137a39");
    }
  });

  it("sets the interface size on this machine, Automatic saying what it stands for, and resets it", async () => {
    act(() => {
      useInterfaceSizeStore.setState({ automatic: 125 });
    });
    const user = await renderSettings();
    await openSection(user, "Appearance");

    const field = within(dialog()).getByRole("combobox", { name: "Interface size" });
    expect(field).toHaveTextContent("Automatic (125% on this monitor)");
    await user.click(field);
    const options = (await screen.findAllByRole("option")).map((option) => option.textContent);
    expect(options).toEqual(["Automatic (125% on this monitor)", "80%", "90%", "100%", "110%", "125%", "150%", "175%", "200%"]);
    await user.click(screen.getByRole("option", { name: "150%" }));

    expect(useAppearanceStore.getState().interfaceSize).toBe(150);
    expect(localStorage.getItem(preferenceKey("appearance"))).toContain('"interfaceSize":150');

    await user.click(within(dialog()).getByRole("button", { name: "Reset this page" }));
    expect(useAppearanceStore.getState().interfaceSize).toBe("auto");
  });

  it("sets compact panel tabs (Off / On / Auto) on this machine, and resets it", async () => {
    const user = await renderSettings();
    await user.click(screen.getByRole("button", { name: "Settings" }));
    await user.click(within(dialog()).getByRole("tab", { name: "Appearance" }));

    const field = within(dialog()).getByRole("combobox", { name: "Compact panel tabs" });
    expect(field).toHaveTextContent("Auto");
    await user.click(field);
    await user.click(await screen.findByRole("option", { name: "On" }));

    expect(useAppearanceStore.getState().compactPanelTabs).toBe("on");
    expect(localStorage.getItem(preferenceKey("appearance"))).toContain('"on"');
    expect(api.updateSettings).not.toHaveBeenCalled();

    await user.click(within(dialog()).getByRole("button", { name: "Reset this page" }));
    expect(useAppearanceStore.getState().compactPanelTabs).toBe("auto");
    expect(api.resetSettings).not.toHaveBeenCalled();
  });
});

describe("Settings → General", () => {
  it("saves the default shell, the worktree mode for new projects and the times", async () => {
    const user = await renderSettings();
    await openSection(user, "General");

    await user.type(within(dialog()).getByLabelText("Default shell"), "/usr/bin/fish{Enter}");
    expect(api.updateSettings).toHaveBeenLastCalledWith({ general: { shell: "/usr/bin/fish" } });

    const grace = within(dialog()).getByLabelText("Stop an unused language server after");
    await user.clear(grace);
    await user.type(grace, "120{Enter}");
    expect(api.updateSettings).toHaveBeenLastCalledWith({ general: { lspIdleGraceSecs: 120 } });

    await user.click(within(dialog()).getByLabelText("Worktree for new projects"));
    await user.click(await screen.findByRole("option", { name: "Ask each time" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ general: { defaultWorktreeMode: "ask" } });
  });

  it("sets how often the Resources button's total is refreshed, or turns it off", async () => {
    const user = await renderSettings();
    await openSection(user, "General");

    const refresh = within(dialog()).getByLabelText("Total CPU and memory on the Resources button");
    expect(refresh).toHaveTextContent("Every 30 seconds");
    await user.click(refresh);
    await user.click(await screen.findByRole("option", { name: "Off" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ general: { resourceTotalRefreshSecs: 0 } });

    await user.click(within(dialog()).getByLabelText("Total CPU and memory on the Resources button"));
    await user.click(await screen.findByRole("option", { name: "Every minute" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ general: { resourceTotalRefreshSecs: 60 } });
  });

  it("says why a value was refused, in the user's words, next to its field", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({
      kind: "invalidInput",
      message: "`general.stallToolAfterSecs` is invalid: must be between 10 and 86400 seconds",
    });
    const user = await renderSettings();
    await openSection(user, "General");

    const field = within(dialog()).getByLabelText("Flag a subagent stuck in one tool after");
    await user.clear(field);
    await user.type(field, "5{Enter}");

    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Use a number of seconds from 10 to 86400.");
    expect(field).toHaveAttribute("aria-invalid", "true");
  });

  it("refuses what is not a number without asking the backend", async () => {
    const user = await renderSettings();
    await openSection(user, "General");

    const field = within(dialog()).getByLabelText("Flag a silent subagent after");
    await user.clear(field);
    await user.type(field, "soon{Enter}");

    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Enter a number.");
    expect(api.updateSettings).not.toHaveBeenCalled();
  });

  it("changes the UI language at once", async () => {
    const user = await renderSettings();
    await openSection(user, "General");

    await user.click(within(dialog()).getByLabelText("Interface language"));
    await user.click(await screen.findByRole("option", { name: "Español" }));

    await waitFor(() => {
      expect(i18n.language).toBe("es");
    });
    expect(api.updateSettings).toHaveBeenCalledWith({ general: { uiLanguage: "es" } });
  });

  it("resets the page", async () => {
    const user = await renderSettings();
    await openSection(user, "General");

    await user.click(within(dialog()).getByRole("button", { name: "Reset this page" }));

    expect(api.resetSettings).toHaveBeenCalledWith("general");
  });
});

describe("Settings → Terminal", () => {
  it("previews a font size while typing, and every open terminal takes it once saved", async () => {
    const user = await renderSettings();
    attachTerminal("s-1", document.createElement("div"));
    const sessionTerminal = fakeXterms.at(-1);
    await openSection(user, "Terminal");
    const preview = fakeXterms.at(-1);
    expect(preview).not.toBe(sessionTerminal);

    const size = within(dialog()).getByLabelText("Font size");
    await user.clear(size);
    await user.type(size, "18");
    expect(preview?.setAppearance).toHaveBeenLastCalledWith(expect.objectContaining({ fontSize: 18 }));
    expect(sessionTerminal?.setAppearance).not.toHaveBeenCalled();

    await user.keyboard("{Enter}");

    expect(api.updateSettings).toHaveBeenLastCalledWith({ terminal: { fontSize: 18 } });
    await waitFor(() => {
      expect(sessionTerminal?.setAppearance).toHaveBeenLastCalledWith(expect.objectContaining({ fontSize: 18 }));
    });
  });

  it("follows a change saved elsewhere (settings-changed): terminals and the page update live", async () => {
    const user = await renderSettings();
    attachTerminal("s-1", document.createElement("div"));
    const sessionTerminal = fakeXterms.at(-1);
    await openSection(user, "Terminal");

    act(() => {
      emitSettingsChanged(appSettings({ terminal: { ...appSettings().terminal, cursorStyle: "bar", scrollback: 500 } }));
    });

    expect(sessionTerminal?.appearance).toMatchObject({ cursorStyle: "bar", scrollback: 500 });
    expect(within(dialog()).getByLabelText("Scrollback")).toHaveValue("500");
  });

  it("saves the cursor and the scrollback", async () => {
    const user = await renderSettings();
    await openSection(user, "Terminal");

    await user.click(within(dialog()).getByRole("checkbox", { name: "Blinking cursor" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ terminal: { cursorBlink: false } });

    const scrollback = within(dialog()).getByLabelText("Scrollback");
    await user.clear(scrollback);
    await user.type(scrollback, "2000");
    await user.tab();
    expect(api.updateSettings).toHaveBeenLastCalledWith({ terminal: { scrollback: 2000 } });
  });

  it("saves a color once the picker settles, with the rest of the theme", async () => {
    const user = await renderSettings();
    await openSection(user, "Terminal");

    const background = within(dialog()).getByLabelText("Background");
    await act(async () => {
      background.focus();
      await user.click(background);
    });
    // A color input's value is set, not typed.
    const { fireEvent } = await import("@testing-library/react");
    fireEvent.input(background, { target: { value: "#282a36" } });

    await waitFor(() => {
      expect(api.updateSettings).toHaveBeenLastCalledWith({
        terminal: { theme: expect.objectContaining({ background: "#282a36", name: "default" }) as unknown },
      });
    });
  });
});

describe("Settings → Terminal without an import", () => {
  it("offers no import from another terminal's config", async () => {
    const user = await renderSettings();
    await openSection(user, "Terminal");

    expect(within(dialog()).queryByRole("button", { name: /import/i })).not.toBeInTheDocument();
  });
});

describe("Settings → Keyboard", () => {
  const row = (name: string) => within(dialog()).getByRole("listitem", { name });

  it("lists every action by scope with its effective keys", async () => {
    seedSettings(appSettings({ keybindings: { "pane.close": null } }));
    const user = await renderSettings();
    await openSection(user, "Keyboard");

    expect(within(dialog()).getByRole("region", { name: "Anywhere (also in the terminal)" })).toBeInTheDocument();
    expect(within(dialog()).getByRole("region", { name: "File tree" })).toBeInTheDocument();
    expect(within(row("Ask the code assistant")).getByLabelText("Ctrl+K")).toBeInTheDocument();
    expect(within(dialog()).getByRole("region", { name: "Code assistant (prompt and result)" })).toBeInTheDocument();
    expect(within(row("New session")).getByLabelText("Ctrl+Shift+T")).toBeInTheDocument();
    expect(row("Close pane")).toHaveTextContent("Unbound");
    expect(row("Close pane")).toHaveTextContent("Changed");
  });

  it("records a combination, shows the action of the same scope that uses it, and reassigns it", async () => {
    const user = await renderSettings();
    await openSection(user, "Keyboard");

    await user.click(within(row("Plans index")).getByRole("button", { name: "Change the keys of Plans index" }));
    const recorder = within(dialog()).getByRole("textbox", { name: "Press the new keys for Plans index" });
    expect(recorder).toHaveFocus();
    await user.keyboard("{Control>}{Shift>}T{/Shift}{/Control}");

    expect(recorder).toHaveTextContent("CtrlShiftT");
    expect(within(row("Plans index")).getByRole("alert")).toHaveTextContent(
      "Already used here by: New session. Saving unbinds it there.",
    );
    await user.click(within(row("Plans index")).getByRole("button", { name: "Save and unbind there" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({
      keybindings: { set: { "session.new": null, "plans.index": "Ctrl+Shift+T" } },
    });
  });

  it("warns when a global shortcut would take a key from the terminal, and Esc is recorded, not a close", async () => {
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    await user.click(within(row("Plans index")).getByRole("button", { name: "Change the keys of Plans index" }));

    await user.keyboard("{Control>}k{/Control}");
    expect(within(row("Plans index")).getByRole("alert")).toHaveTextContent(/takes the keys away from the shell/);

    await user.keyboard("{Escape}");
    expect(dialog()).toBeInTheDocument();
    expect(within(dialog()).getByRole("textbox", { name: "Press the new keys for Plans index" })).toHaveTextContent("Esc");
  });

  it("on macOS shows ⌘, records Cmd and stores it as Meta, and warns with the Mac's rule", async () => {
    setKeyPlatform("mac");
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    expect(within(row("New session")).getByLabelText("⇧⌘T")).toBeInTheDocument();
    await user.click(within(row("Plans index")).getByRole("button", { name: "Change the keys of Plans index" }));

    await user.keyboard("{Control>}k{/Control}");
    expect(within(row("Plans index")).getByRole("alert")).toHaveTextContent(/Prefer ⌘ with a key/);
    await user.keyboard("{Meta>}{Shift>}Y{/Shift}{/Meta}");
    expect(within(dialog()).getByRole("textbox", { name: "Press the new keys for Plans index" })).toHaveTextContent("⇧⌘Y");
    expect(within(row("Plans index")).queryByRole("alert")).not.toBeInTheDocument();
    await user.click(within(row("Plans index")).getByRole("button", { name: "Save" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({ keybindings: { set: { "plans.index": "Shift+Meta+Y" } } });
  });

  it("does not warn for a scoped shortcut on plain Ctrl+<key>", async () => {
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    await user.click(within(row("Save file")).getByRole("button", { name: "Change the keys of Save file" }));

    await user.keyboard("{Control>}w{/Control}");

    expect(within(row("Save file")).queryByRole("alert")).not.toBeInTheDocument();
  });

  it("keeps app shortcuts from firing while it records", async () => {
    const plans = vi.fn();
    registerShortcutHandler("plans.index", plans);
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    await user.click(within(row("New session")).getByRole("button", { name: "Change the keys of New session" }));

    await user.keyboard("{Control>}{Shift>}L{/Shift}{/Control}");

    expect(plans).not.toHaveBeenCalled();
  });

  it("recording an action's default again drops its override", async () => {
    seedSettings(appSettings({ keybindings: { "plans.index": "F9" } }));
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    await user.click(within(row("Plans index")).getByRole("button", { name: "Change the keys of Plans index" }));

    await user.keyboard("{Control>}{Shift>}L{/Shift}{/Control}");
    await user.click(within(row("Plans index")).getByRole("button", { name: "Save" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({ keybindings: { reset: ["plans.index"], set: {} } });
  });

  it("unbinds an action, resets one and resets all", async () => {
    seedSettings(appSettings({ keybindings: { "session.new": "Ctrl+Shift+Y" } }));
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+Y");

    await user.click(within(row("Plans index")).getByRole("button", { name: "Unbind Plans index" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ keybindings: { set: { "plans.index": null } } });

    await user.click(within(row("New session")).getByRole("button", { name: "Reset New session" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ keybindings: { reset: ["session.new"] } });

    await user.click(within(dialog()).getByRole("button", { name: "Reset all shortcuts" }));
    expect(api.resetSettings).toHaveBeenCalledWith("keyboard");
    await waitFor(() => {
      expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
    });
  });

  it("exports the changes as JSON and imports them back, replacing every change", async () => {
    seedSettings(appSettings({ keybindings: { "pane.close": null } }));
    const user = await renderSettings();
    await openSection(user, "Keyboard");

    await user.click(within(dialog()).getByRole("button", { name: "Export…" }));
    const exported = await screen.findByRole("dialog", { name: "Export shortcuts" });
    expect(JSON.parse(within(exported).getByRole<HTMLTextAreaElement>("textbox").value)).toEqual({
      version: 1,
      keybindings: { "pane.close": null },
    });
    await user.keyboard("{Escape}");

    await user.click(within(dialog()).getByRole("button", { name: "Import…" }));
    const importing = await screen.findByRole("dialog", { name: "Import shortcuts" });
    const text = within(importing).getByRole("textbox", { name: "Shortcuts JSON" });
    await user.click(text);
    await user.paste('{"version": 1, "keybindings": {"palette.open": "ctrl+shift+y", "old.action": "F3"}}');
    await user.click(within(importing).getByRole("button", { name: "Import" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({
      keybindings: { replaceAll: true, set: { "palette.open": "Ctrl+Shift+Y" } },
    });
    expect(await within(importing).findByRole("status")).toHaveTextContent("Unknown actions skipped: old.action");
  });

  it("says when the pasted text is not a shortcuts export", async () => {
    const user = await renderSettings();
    await openSection(user, "Keyboard");
    await user.click(within(dialog()).getByRole("button", { name: "Import…" }));
    const importing = await screen.findByRole("dialog", { name: "Import shortcuts" });

    await user.click(within(importing).getByRole("textbox", { name: "Shortcuts JSON" }));
    await user.paste("hello");
    await user.click(within(importing).getByRole("button", { name: "Import" }));

    expect(within(importing).getByRole("alert")).toHaveTextContent("That is not a shortcuts export.");
    expect(api.updateSettings).not.toHaveBeenCalled();
  });
});

describe("Settings → Language servers", () => {
  it("shows each language's built-in server and lets the user give it another command", async () => {
    const user = await renderSettings();
    await openSection(user, "Language servers");

    const rust = await within(dialog()).findByRole("listitem", { name: "rust" });
    expect(rust).toHaveTextContent("Built-in: rust-analyzer");
    const typescript = within(dialog()).getByRole("listitem", { name: "typescript" });
    expect(typescript).toHaveTextContent("Install with: npm install -g typescript-language-server typescript");

    await user.click(within(rust).getByRole("button", { name: "Change the server of rust" }));
    const command = within(rust).getByLabelText("Command");
    await user.clear(command);
    await user.type(command, "/opt/ra/bin/rust-analyzer");
    await user.type(within(rust).getByLabelText("Arguments"), "--log-file /tmp/ra.log");
    await user.click(within(rust).getByRole("button", { name: "Save" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({
      languageServers: { set: { rust: { command: "/opt/ra/bin/rust-analyzer", args: ["--log-file", "/tmp/ra.log"] } } },
    });
  });

  it("shows a custom server over the built-in one and puts the built-in one back", async () => {
    seedSettings(
      appSettings({ languageServers: { rust: { command: "ra-multiplex", args: [] } } }),
    );
    const user = await renderSettings();
    await openSection(user, "Language servers");

    const rust = await within(dialog()).findByRole("listitem", { name: "rust" });
    expect(rust).toHaveTextContent("Custom: ra-multiplex");
    await user.click(within(rust).getByRole("button", { name: "Use the built-in server for rust" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({ languageServers: { reset: ["rust"] } });
  });

  it("names the refused field", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({
      kind: "invalidInput",
      message: "`languageServers.rust` is invalid: the command must not be empty",
    });
    const user = await renderSettings();
    await openSection(user, "Language servers");
    const rust = await within(dialog()).findByRole("listitem", { name: "rust" });

    await user.click(within(rust).getByRole("button", { name: "Change the server of rust" }));
    await user.clear(within(rust).getByLabelText("Command"));
    await user.click(within(rust).getByRole("button", { name: "Save" }));

    expect(await within(rust).findByRole("alert")).toHaveTextContent("Enter the server's program.");
  });
});

describe("Settings → Assistant", () => {
  it("shows the defaults: Claude Code, each CLI's own model, project context on, 120 seconds", async () => {
    const user = await renderSettings();
    await openSection(user, "Assistant");

    expect(within(dialog()).getByText(/code assistant \(Ctrl\+K\)/)).toBeInTheDocument();
    expect(within(dialog()).getByRole("combobox", { name: "Run on" })).toHaveTextContent("Claude Code");
    expect(within(dialog()).getByRole("combobox", { name: "Claude Code model" })).toHaveTextContent("Default");
    expect(within(dialog()).getByRole("combobox", { name: "Codex model" })).toHaveTextContent("Default");
    expect(within(dialog()).getByRole("checkbox", { name: "Load the project's instructions and skills" })).toBeChecked();
    expect(within(dialog()).getByLabelText("Give up after")).toHaveValue("120");
  });

  it("saves the provider, each model, the project context and the timeout", async () => {
    vi.mocked(providersApi.listProviderModels).mockImplementation((provider) =>
      Promise.resolve(provider === "claude" ? [{ id: "haiku", name: "haiku" }] : []),
    );
    const user = await renderSettings();
    await openSection(user, "Assistant");

    await user.click(within(dialog()).getByRole("combobox", { name: "Run on" }));
    await user.click(screen.getByRole("option", { name: "Codex" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ assistant: { provider: "codex" } });

    await user.click(within(dialog()).getByRole("combobox", { name: "Claude Code model" }));
    await user.click(screen.getByRole("option", { name: "haiku" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ assistant: { claudeModel: "haiku" } });

    const codexModel = within(dialog()).getByRole("combobox", { name: "Codex model" });
    await user.click(codexModel);
    await user.click(screen.getByRole("option", { name: "Other…" }));
    await settle();
    expect(within(dialog()).getByRole("textbox", { name: "Other Codex model" })).toHaveFocus();
    const saves = vi.mocked(api.updateSettings).mock.calls.length;
    await user.keyboard("gpt-5-codex{Enter}");
    await settle();
    expect(vi.mocked(api.updateSettings).mock.calls.slice(saves)).toEqual([[{ assistant: { codexModel: "gpt-5-codex" } }]]);
    expect(within(dialog()).queryByRole("textbox", { name: "Other Codex model" })).not.toBeInTheDocument();
    expect(codexModel).toHaveTextContent("gpt-5-codex");
    expect(codexModel).toHaveFocus();

    await user.click(within(dialog()).getByRole("checkbox", { name: "Load the project's instructions and skills" }));
    expect(api.updateSettings).toHaveBeenLastCalledWith({ assistant: { loadProjectContext: false } });

    const timeout = within(dialog()).getByLabelText("Give up after");
    await user.clear(timeout);
    await user.type(timeout, "300{Enter}");
    expect(api.updateSettings).toHaveBeenLastCalledWith({ assistant: { timeoutSecs: 300 } });
  });

  it("shows a saved model that is not in the list, and Default goes back to the CLI's own", async () => {
    seedSettings(appSettings({ assistant: { ...appSettings().assistant, claudeModel: "my-model" } }));
    const user = await renderSettings();
    await openSection(user, "Assistant");

    const model = within(dialog()).getByRole("combobox", { name: "Claude Code model" });
    expect(model).toHaveTextContent("my-model");
    await user.click(model);
    await user.click(screen.getByRole("option", { name: "Default" }));

    expect(api.updateSettings).toHaveBeenLastCalledWith({ assistant: { claudeModel: "" } });
    await waitFor(() => {
      expect(model).toHaveTextContent("Default");
    });
  });

  it("keeps a refused model in its field, with why", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({
      kind: "invalidInput",
      message: "`assistant.claudeModel` is invalid: must be one word (no spaces)",
    });
    const user = await renderSettings();
    await openSection(user, "Assistant");

    await user.click(within(dialog()).getByRole("combobox", { name: "Claude Code model" }));
    await user.click(screen.getByRole("option", { name: "Other…" }));
    await settle();
    await user.keyboard("two words{Enter}");

    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Use one word, like sonnet, that does not start with -.");
    const other = within(dialog()).getByRole("textbox", { name: "Other Claude Code model" });
    expect(other).toHaveValue("two words");
    expect(other).toHaveAttribute("aria-invalid", "true");
    expect(other).toHaveAccessibleDescription(/Use one word/);
  });

  it("says why a timeout was refused, next to its field", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({
      kind: "invalidInput",
      message: "`assistant.timeoutSecs` is invalid: must be between 10 and 900",
    });
    const user = await renderSettings();
    await openSection(user, "Assistant");

    const timeout = within(dialog()).getByLabelText("Give up after");
    await user.clear(timeout);
    await user.type(timeout, "5{Enter}");
    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Use a number of seconds from 10 to 900.");

    await user.clear(timeout);
    await user.type(timeout, "soon{Enter}");
    expect(within(dialog()).getByRole("alert")).toHaveTextContent("Enter a number.");
  });

  it("resets the page", async () => {
    seedSettings(appSettings({ assistant: { ...appSettings().assistant, provider: "codex", timeoutSecs: 60 } }));
    const user = await renderSettings();
    await openSection(user, "Assistant");

    await user.click(within(dialog()).getByRole("button", { name: "Reset this page" }));

    expect(api.resetSettings).toHaveBeenCalledWith("assistant");
    await waitFor(() => {
      expect(within(dialog()).getByLabelText("Give up after")).toHaveValue("120");
    });
  });
});
