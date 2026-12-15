import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProviderView } from "@/bindings";
import { reloadCliNotices } from "@/features/providers/ui/stores/cliNoticeStore";
import { i18n } from "@/shared/i18n";
import { UntestedCliIndicator } from "./UntestedCliIndicator";

const CLAUDE_UNTESTED: ProviderView = {
  kind: "claude",
  status: { state: "available", binaryPath: "/usr/bin/claude", version: "2.2.0 (Claude Code)" },
  cliCompatibility: { state: "untested", version: "2.2.0", testedRange: "2.1.x" },
};
const CODEX_TESTED: ProviderView = {
  kind: "codex",
  status: { state: "available", binaryPath: "/usr/bin/codex", version: "codex-cli 0.169.0" },
  cliCompatibility: { state: "tested", testedRange: "0.169.x" },
};
const CODEX_UNKNOWN: ProviderView = {
  kind: "codex",
  status: { state: "notInstalled" },
  cliCompatibility: { state: "unknown", testedRange: "0.169.x" },
};

function renderIndicator(providers: ProviderView[] | null, onClosed = vi.fn()) {
  render(
    <StrictMode>
      <UntestedCliIndicator providers={providers} onClosed={onClosed} />
    </StrictMode>,
  );
  return { onClosed };
}

const indicator = () => screen.getByRole("button", { name: "Untested CLI version" });
const queryIndicator = () => screen.queryByRole("button", { name: "Untested CLI version" });

beforeEach(() => {
  localStorage.clear();
  reloadCliNotices();
});

describe("untested CLI indicator (status bar)", () => {
  it("shows nothing while every CLI is tested or not detected", () => {
    renderIndicator([CODEX_TESTED]);
    expect(queryIndicator()).not.toBeInTheDocument();

    renderIndicator([CODEX_UNKNOWN]);
    expect(queryIndicator()).not.toBeInTheDocument();

    renderIndicator(null);
    expect(queryIndicator()).not.toBeInTheDocument();
  });

  it("warns with a tooltip naming the version and the tested range", () => {
    renderIndicator([CLAUDE_UNTESTED, CODEX_TESTED]);

    expect(indicator()).toHaveAttribute("title", "Claude 2.2.0 has not been tested with this app (tested: 2.1.x)");
  });

  it("opens the details on click and dismisses that provider and version for good", async () => {
    const user = userEvent.setup();
    const { onClosed } = renderIndicator([CLAUDE_UNTESTED]);

    await user.click(indicator());
    const details = await screen.findByRole("dialog", { name: "Untested CLI version" });
    expect(details).toHaveTextContent("The app works, but");
    await user.click(within(details).getByRole("button", { name: "Don't warn again about Claude 2.2.0" }));

    expect(queryIndicator()).not.toBeInTheDocument();
    expect(onClosed).toHaveBeenCalled();
    // A new run reads the dismissal back.
    reloadCliNotices();
    renderIndicator([CLAUDE_UNTESTED]);
    expect(queryIndicator()).not.toBeInTheDocument();
  });

  it("warns again for another untested version", async () => {
    const user = userEvent.setup();
    renderIndicator([CLAUDE_UNTESTED]);
    await user.click(indicator());
    await user.click(await screen.findByRole("button", { name: "Don't warn again about Claude 2.2.0" }));

    renderIndicator([
      { ...CLAUDE_UNTESTED, cliCompatibility: { state: "untested", version: "2.3.0", testedRange: "2.1.x" } },
    ]);

    expect(indicator()).toHaveAttribute("title", "Claude 2.3.0 has not been tested with this app (tested: 2.1.x)");
  });

  it("speaks Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    renderIndicator([CLAUDE_UNTESTED]);

    expect(screen.getByRole("button", { name: "Versión de CLI no probada" })).toHaveAttribute(
      "title",
      "Claude 2.2.0 no se probó con esta app (probadas: 2.1.x)",
    );
  });
});
