import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/settings/adapters/settingsApi";
import { resetSettingsApiFake } from "@/features/settings/adapters/settingsApi.fake";
import { i18n } from "@/shared/i18n";
import { FormField } from "@/shared/ui/molecules/form-field";
import { useAppSettingsStore } from "../stores/appSettingsStore";
import { LanguagePicker, LanguageSelect } from "./LanguageSelect";

vi.mock("@/features/settings/adapters/settingsApi", async (importOriginal) =>
  (await import("@/features/settings/adapters/settingsApi.fake")).mockSettingsApi(importOriginal),
);

beforeEach(() => {
  resetSettingsApiFake();
});

/** The status bar's picker and Settings → General's field, side by side. */
function renderBoth() {
  const user = userEvent.setup();
  render(
    <>
      <footer>
        <LanguagePicker />
      </footer>
      <form aria-label="General">
        <FormField label="Interface language">{({ id }) => <LanguageSelect variant="field" id={id} />}</FormField>
      </form>
    </>,
  );
  return user;
}

const statusBarPicker = () => within(screen.getByRole("contentinfo")).getByRole("combobox");
const generalField = () => within(screen.getByRole("form", { name: "General" })).getByRole("combobox");

describe("LanguageSelect", () => {
  it("saves the language as a general setting, and both pickers show it", async () => {
    await useAppSettingsStore.getState().load();
    const user = renderBoth();

    await user.click(statusBarPicker());
    await user.click(await screen.findByRole("option", { name: "Español" }));

    await waitFor(() => {
      expect(i18n.language).toBe("es");
    });
    expect(api.updateSettings).toHaveBeenCalledWith({ general: { uiLanguage: "es" } });
    expect(statusBarPicker()).toHaveTextContent("Español");
    expect(generalField()).toHaveTextContent("Español");
  });

  it("keeps the language for this run when it cannot be saved, and the status bar says so", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({ kind: "storageReadOnly", message: "x" });
    await useAppSettingsStore.getState().load();
    const user = renderBoth();

    await user.click(generalField());
    await user.click(await screen.findByRole("option", { name: "Español" }));

    await waitFor(() => {
      expect(statusBarPicker()).toHaveAttribute("title", "El idioma se aplica ahora, pero no se pudo guardar.");
    });
    expect(i18n.language).toBe("es");
    expect(generalField()).toHaveTextContent("Español");
  });
});
