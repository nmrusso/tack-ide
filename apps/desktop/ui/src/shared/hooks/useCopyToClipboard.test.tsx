import { act, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { writeClipboardText } from "@/shared/adapters/clipboard";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { useCopyToClipboard } from "./useCopyToClipboard";

vi.mock("@/shared/adapters/clipboard", () => ({ writeClipboardText: vi.fn(() => Promise.resolve()) }));

const RESET = 2000;

function CopyButton() {
  const { copied, copy } = useCopyToClipboard(RESET);
  return (
    <button
      type="button"
      onClick={() => {
        void copy("pnpm add -g typescript-language-server");
      }}
    >
      {copied ? "Copied" : "Copy"}
    </button>
  );
}

async function click() {
  fireEvent.click(screen.getByRole("button"));
  await settle();
}

async function elapse(ms: number) {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
  await settle();
}

describe("useCopyToClipboard", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.mocked(writeClipboardText).mockClear();
    vi.mocked(writeClipboardText).mockImplementation(() => Promise.resolve());
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("copies through the clipboard adapter and says so until its timer ends", async () => {
    await renderApp(CopyButton);

    await click();

    expect(writeClipboardText).toHaveBeenCalledWith("pnpm add -g typescript-language-server");
    expect(screen.getByRole("button")).toHaveTextContent("Copied");
    await elapse(RESET - 1);
    expect(screen.getByRole("button")).toHaveTextContent("Copied");
    await elapse(1);
    expect(screen.getByRole("button")).toHaveTextContent("Copy");
  });

  it("starts the timer again on a second copy", async () => {
    await renderApp(CopyButton);

    await click();
    await elapse(RESET - 500);
    await click();
    await elapse(RESET - 500);

    expect(screen.getByRole("button")).toHaveTextContent("Copied");
    await elapse(500);
    expect(screen.getByRole("button")).toHaveTextContent("Copy");
  });

  it("does not claim a copy the clipboard refused", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(writeClipboardText).mockImplementation(() => Promise.reject(new Error("denied")));
    await renderApp(CopyButton);

    await click();

    expect(screen.getByRole("button")).toHaveTextContent("Copy");
    expect(warn).toHaveBeenCalled();
    warn.mockRestore();
  });
});
