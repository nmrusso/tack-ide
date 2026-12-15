import { describe, expect, it } from "vitest";
import { invalidField } from "@/features/settings/adapters/settingsApi";
import { i18n } from "@/shared/i18n";
import { settingsErrorText } from "./settingsErrorText";

describe("settings error text", () => {
  it("reads the field an invalidInput rejection names", () => {
    expect(invalidField({ kind: "invalidInput", message: "`terminal.fontSize` is invalid: must be between 6 and 72" })).toBe(
      "terminal.fontSize",
    );
    expect(invalidField({ kind: "invalidInput", message: "no field here" })).toBeNull();
    expect(invalidField({ kind: "storage", message: "`x` is not a field" })).toBeNull();
  });

  it("words the field's own rule, else the kind, in the user's language", async () => {
    const t = i18n.t.bind(i18n);
    expect(settingsErrorText(t, { kind: "invalidInput", field: "terminal.fontSize" })).toBe("Use a size from 6 to 72.");
    expect(settingsErrorText(t, { kind: "invalidInput", field: "terminal.theme.palette.3" })).toBe(
      "Use a color like #1e1e2e.",
    );
    expect(settingsErrorText(t, { kind: "invalidInput", field: "keybindings.palette.open" })).toBe(
      "That is not a key combination.",
    );
    expect(settingsErrorText(t, { kind: "invalidInput", field: "general.somethingNew" })).toBe("That value is not valid.");
    expect(settingsErrorText(t, { kind: "invalidInput", field: "assistant.codexModel" })).toBe(
      "Use one word, like sonnet, that does not start with -.",
    );
    expect(settingsErrorText(t, { kind: "invalidInput", field: "assistant.timeoutSecs" })).toBe(
      "Use a number of seconds from 10 to 900.",
    );
    expect(settingsErrorText(t, { kind: "invalidInput", field: "general.resourceTotalRefreshSecs" })).toBe(
      "Use Off or a number of seconds from 5 to 3600.",
    );
    expect(settingsErrorText(t, { kind: "storageReadOnly", field: null })).toMatch(/read-only/);

    await i18n.changeLanguage("es");
    expect(settingsErrorText(i18n.t.bind(i18n), { kind: "invalidInput", field: "general.resourceTotalRefreshSecs" })).toBe(
      "Usa Apagado o una cantidad de segundos de 5 a 3600.",
    );
    expect(settingsErrorText(i18n.t.bind(i18n), { kind: "invalidInput", field: "general.stallSilentAfterSecs" })).toBe(
      "Usa una cantidad de segundos de 10 a 86400.",
    );
  });
});
