import { screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { MarkdownLink } from "@/shared/lib/markdownLinks";
import { renderApp } from "@/shared/testing/renderApp";
import { Markdown, type MarkdownLabels } from "./markdown";

const LABELS: MarkdownLabels = {
  externalLink: (href) => `Opens ${href}`,
  image: (alt) => `Picture ${alt}`,
  imageUnavailable: (src) => `Hidden ${src}`,
  overLimit: "Over the limit",
  failed: "Not formatted",
};

/** A resolver that names what it was given, so the test sees the organism used it. */
function resolveLink(href: string): MarkdownLink {
  if (href.startsWith("#")) return { kind: "anchor", id: href.slice(1) };
  if (href.startsWith("https:")) return { kind: "external", href };
  return { kind: "file", path: `/docs/${href}` };
}

async function renderMarkdown(source: string, extra: { codeBlockActions?: (code: string) => React.ReactNode } = {}) {
  const onOpenLink = vi.fn();
  const rendered = await renderApp(() => (
    <Markdown source={source} resolveLink={resolveLink} onOpenLink={onOpenLink} labels={LABELS} {...extra} />
  ));
  return { ...rendered, onOpenLink };
}

describe("Markdown", () => {
  it("renders GFM without raw HTML", async () => {
    await renderMarkdown("# Title\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n<script>alert(1)</script>");
    expect(screen.getByRole("heading", { level: 1, name: "Title" })).toBeInTheDocument();
    expect(screen.getByRole("table")).toBeInTheDocument();
    expect(document.querySelector("script")).toBeNull();
  });

  it("opens every link through the injected handler with the injected resolution", async () => {
    const { user, onOpenLink } = await renderMarkdown("[readme](README.md) [site](https://example.com) [top](#top)");

    await user.click(screen.getByRole("link", { name: "readme" }));
    expect(onOpenLink).toHaveBeenLastCalledWith({ kind: "file", path: "/docs/README.md" });

    const site = screen.getByRole("link", { name: "site" });
    expect(site).toHaveAttribute("title", "Opens https://example.com");
    await user.click(site);
    expect(onOpenLink).toHaveBeenLastCalledWith({ kind: "external", href: "https://example.com" });

    await user.click(screen.getByRole("link", { name: "top" }));
    expect(onOpenLink).toHaveBeenLastCalledWith({ kind: "anchor", id: "top" });
    expect(onOpenLink).toHaveBeenCalledTimes(3);
  });

  it("opens local images in the file viewer", async () => {
    const { user, onOpenLink } = await renderMarkdown("![logo](img/logo.png)");
    const image = screen.getByRole("img", { name: "Picture logo" });
    await user.click(image);
    expect(onOpenLink).toHaveBeenCalledWith({ kind: "file", path: "/docs/img/logo.png" });
    expect(image).toHaveAttribute("data-src", "/docs/img/logo.png");
  });

  it("highlights fenced code and adds the actions under each block", async () => {
    await renderMarkdown("```ts\nconst answer = 42;\n```", {
      codeBlockActions: (code) => <button type="button">{`Copy ${code}`}</button>,
    });
    expect(screen.getByRole("button", { name: "Copy const answer = 42;" })).toBeInTheDocument();
    await waitFor(() => {
      expect(document.querySelector("pre .tok-keyword")).toHaveTextContent("const");
    });
  });
});
