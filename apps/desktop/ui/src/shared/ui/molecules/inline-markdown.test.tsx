import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { InlineMarkdown } from "./inline-markdown";

describe("InlineMarkdown", () => {
  it("renders inline marks and flattens blocks", async () => {
    await renderApp(() => (
      <p data-testid="line">
        <InlineMarkdown text="Ship **fast** with `pnpm`" onOpenLink={vi.fn()} plainMark="(plain)" />
      </p>
    ));
    expect(screen.getByText("fast").tagName).toBe("STRONG");
    expect(screen.getByText("pnpm").tagName).toBe("CODE");
    expect(screen.getByTestId("line").querySelector("p")).toBeNull();
  });

  it("opens web links through the injected handler; other links stay text", async () => {
    const onOpenLink = vi.fn();
    const { user } = await renderApp(() => (
      <InlineMarkdown
        plainMark="(plain)"
        text="[docs](https://example.com/docs) and [local](notes.md)"
        onOpenLink={onOpenLink}
        linkTitle={(href) => `Opens ${href}`}
      />
    ));

    const docs = screen.getByRole("link", { name: "docs" });
    expect(docs).toHaveAttribute("title", "Opens https://example.com/docs");
    await user.click(docs);
    expect(onOpenLink).toHaveBeenCalledExactlyOnceWith("https://example.com/docs");

    expect(screen.queryByRole("link", { name: "local" })).not.toBeInTheDocument();
    expect(screen.getByText(/local/)).toBeInTheDocument();
  });
});
