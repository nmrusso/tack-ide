import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { ExternalLink } from "./external-link";

const PR_URL = "https://github.com/acme/app/pull/7";

describe("ExternalLink", () => {
  it("hands its address to the opener and never navigates the app's window", async () => {
    const onOpen = vi.fn();
    await renderApp(() => (
      <ExternalLink href={PR_URL} onOpen={onOpen}>
        #7 Albums
      </ExternalLink>
    ));

    const link = screen.getByRole("link", { name: "#7 Albums" });
    expect(link).toHaveAttribute("href", PR_URL);
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    fireEvent(link, click);

    expect(click.defaultPrevented).toBe(true);
    expect(onOpen).toHaveBeenCalledWith(PR_URL);
  });

  it("takes a label as its accessible name and tooltip", async () => {
    await renderApp(() => (
      <ExternalLink href={PR_URL} onOpen={vi.fn()} label="Open ABC-3 in the tracker">
        ABC-3
      </ExternalLink>
    ));

    const link = screen.getByRole("link", { name: "Open ABC-3 in the tracker" });
    expect(link).toHaveAttribute("title", "Open ABC-3 in the tracker");
  });
});
