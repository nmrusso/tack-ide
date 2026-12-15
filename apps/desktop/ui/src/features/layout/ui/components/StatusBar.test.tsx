import { act, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { i18n } from "@/shared/i18n";
import { renderApp } from "@/shared/testing/renderApp";
import { StatusBar } from "./StatusBar";

describe("the shell's status bar", () => {
  it("names itself and says there is no active session when it is given none, in the user's language", async () => {
    await renderApp(() => <StatusBar status="Backend: pong" end={<button type="button">settings</button>} />);
    const bar = screen.getByRole("contentinfo", { name: "Status bar" });
    expect(bar).toHaveTextContent(/^No active sessionBackend: pongsettings$/);

    await act(() => i18n.changeLanguage("es"));
    expect(bar).toHaveAccessibleName("Barra de estado");
    expect(bar).toHaveTextContent("Ninguna sesión activa");
  });

  it("shows the session it is given", async () => {
    await renderApp(() => <StatusBar session={<span>api · idle</span>} />);
    expect(screen.getByRole("contentinfo", { name: "Status bar" })).toHaveTextContent(/^api · idle$/);
  });
});
