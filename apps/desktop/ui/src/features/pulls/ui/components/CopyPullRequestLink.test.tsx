import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { pullStatus } from "@/features/pulls/domain/pullRequests.fixtures";
import * as clipboard from "@/shared/adapters/clipboard";
import { useToastsStore } from "@/shared/state/toasts";
import { CopyPullRequestLink } from "./CopyPullRequestLink";

vi.mock("@/shared/adapters/clipboard");

const button = () => screen.getByRole("button", { name: "Copy the link to pull request #42" });
const toasts = () => useToastsStore.getState().toasts.map(({ message, tone }) => ({ message, tone }));
const FAILED = { message: "The link to pull request #42 could not be copied.", tone: "warning" };

it("copies the address GitHub gave, and says so on the button and to screen readers", async () => {
  vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
  render(<CopyPullRequestLink status={pullStatus()} />);
  expect(screen.getByRole("status")).toBeEmptyDOMElement();

  await userEvent.click(button());

  expect(clipboard.writeClipboardText).toHaveBeenCalledExactlyOnceWith("https://github.com/acme/app/pull/42");
  expect(screen.getByRole("status")).toHaveTextContent("Link copied");
  expect(button()).toHaveAttribute("data-copied");
  expect(button()).toHaveAttribute("title", "Link copied");
  expect(toasts()).toEqual([]);
});

it("tells the user when the clipboard refuses", async () => {
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  vi.mocked(clipboard.writeClipboardText).mockRejectedValue(new Error("denied"));
  render(<CopyPullRequestLink status={pullStatus()} />);

  await userEvent.click(button());

  expect(toasts()).toEqual([FAILED]);
  expect(button()).not.toHaveAttribute("data-copied");
});

it.each(["javascript:alert(1)", "file:///etc/passwd", "not an address"])("copies nothing the app would not open: %s", async (url) => {
  render(<CopyPullRequestLink status={pullStatus({ url })} />);

  await userEvent.click(button());

  expect(clipboard.writeClipboardText).not.toHaveBeenCalled();
  expect(toasts()).toEqual([FAILED]);
});
