import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useLanguageNoticeStore } from "@/features/language/ui/stores/languageNoticeStore";
import { i18n } from "@/shared/i18n";
import { MissingLanguageServerNotice } from "./MissingLanguageServerNotice";

const ROOT = "/work/app";
const FILE = "/work/app/src/lib.rs";

function reportMissing() {
  act(() => {
    useLanguageNoticeStore.getState().report(ROOT, {
      status: "notInstalled",
      languageId: "rust",
      program: "rust-analyzer",
      installCommand: "rustup component add rust-analyzer",
    });
  });
}

describe("MissingLanguageServerNotice", () => {
  it("shows the missing program and the command to install it", () => {
    render(<MissingLanguageServerNotice root={ROOT} path={FILE} />);
    reportMissing();

    const notice = screen.getByRole("status", { name: "Missing language server" });
    expect(notice).toHaveTextContent("rust-analyzer is not installed");
    expect(notice).toHaveTextContent("never installs anything by itself");
    expect(screen.getByText("rustup component add rust-analyzer").tagName).toBe("CODE");
  });

  it("copies the install command and never runs it", async () => {
    const user = userEvent.setup();
    const writeText = vi.spyOn(navigator.clipboard, "writeText").mockResolvedValue();
    reportMissing();
    render(<MissingLanguageServerNotice root={ROOT} path={FILE} />);

    await user.click(screen.getByRole("button", { name: "Copy install command" }));

    expect(writeText).toHaveBeenCalledWith("rustup component add rust-analyzer");
    expect(await screen.findByText("Copied")).toBeInTheDocument();
  });

  it("goes away when dismissed and stays away for that language and root", async () => {
    const user = userEvent.setup();
    reportMissing();
    render(<MissingLanguageServerNotice root={ROOT} path={FILE} />);

    await user.click(screen.getByRole("button", { name: "Dismiss" }));
    reportMissing();

    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("shows nothing for another language, an unsupported one or a file with no language", () => {
    reportMissing();
    act(() => {
      useLanguageNoticeStore.getState().report(ROOT, { status: "unsupported", languageId: "markdown" });
    });

    const { rerender } = render(<MissingLanguageServerNotice root={ROOT} path="/work/app/main.py" />);
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    rerender(<MissingLanguageServerNotice root={ROOT} path="/work/app/README.md" />);
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    rerender(<MissingLanguageServerNotice root="/work/other" path={FILE} />);
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    rerender(<MissingLanguageServerNotice root={ROOT} path="/work/app/notes.txt" />);
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    reportMissing();
    render(<MissingLanguageServerNotice root={ROOT} path={FILE} />);

    expect(screen.getByRole("status", { name: "Falta un servidor de lenguaje" })).toHaveTextContent(
      "rust-analyzer no está instalado",
    );
    expect(screen.getByRole("button", { name: "Copiar el comando de instalación" })).toBeInTheDocument();
  });
});
