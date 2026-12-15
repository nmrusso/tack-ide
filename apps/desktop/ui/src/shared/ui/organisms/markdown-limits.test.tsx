import { render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import ReactMarkdown from "react-markdown";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MarkdownLink } from "@/shared/lib/markdownLinks";
import { LABELS, PLAN, README } from "@/shared/testing/realisticMarkdown";
import { settle } from "@/shared/testing/settle";
import { InlineMarkdown } from "../molecules/inline-markdown";
import { Markdown, type MarkdownLabels } from "./markdown";

/** The real parser, counted, and broken for a text that says so (what no limit foresaw). */
vi.mock("react-markdown", async (importOriginal) => {
  const actual = await importOriginal<typeof import("react-markdown")>();
  return {
    ...actual,
    default: vi.fn((props: Parameters<typeof actual.default>[0]) => {
      if (props.children?.includes("UNRENDERABLE")) throw new RangeError("Maximum call stack size exceeded");
      return actual.default(props);
    }),
  };
});

const LABELS_OF: MarkdownLabels = {
  externalLink: (href) => `Opens ${href}`,
  image: (alt) => `Picture ${alt}`,
  imageUnavailable: (src) => `Hidden ${src}`,
  overLimit: "Over the limit",
  failed: "Not formatted",
};
const resolveLink = (href: string): MarkdownLink => (href.startsWith("http") ? { kind: "external", href } : { kind: "file", path: href });

function Document({ source }: { source: string }) {
  return (
    <StrictMode>
      <aside>sibling</aside>
      <Markdown source={source} resolveLink={resolveLink} onOpenLink={vi.fn()} labels={LABELS_OF} />
    </StrictMode>
  );
}

function Label({ text }: { text: string }) {
  return (
    <StrictMode>
      <aside>sibling</aside>
      <p data-testid="label">
        <InlineMarkdown text={text} onOpenLink={vi.fn()} plainMark="(plain)" />
      </p>
    </StrictMode>
  );
}

const plain = () => document.querySelector("[data-plain-text]");
const parsed = vi.mocked(ReactMarkdown);

beforeEach(() => {
  parsed.mockClear();
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

describe("Markdown above the limits", () => {
  const NESTED = `${">".repeat(12_000)}x`;

  it("shows the text as it was written, with why, and never calls the parser", () => {
    render(<Document source={NESTED} />);
    expect(plain()?.textContent).toBe(NESTED);
    expect(screen.getByRole("note")).toHaveTextContent("Over the limit");
    expect(screen.getByText("sibling")).toBeInTheDocument();
    expect(parsed).not.toHaveBeenCalled();
  });

  it("follows the text: plain while it is above them, formatted again once it is not", () => {
    const view = render(<Document source="Fine **text**" />);
    const sibling = screen.getByText("sibling");
    view.rerender(<Document source={NESTED} />);
    expect(plain()).toBeInTheDocument();
    view.rerender(<Document source="Fixed **text**" />);
    expect(plain()).not.toBeInTheDocument();
    expect(screen.getByText("text").tagName).toBe("STRONG");
    expect(screen.getByText("sibling")).toBe(sibling);
  });

  it("shows a text the parser fails on as plain text, until it changes", () => {
    const view = render(<Document source="Fine **text**" />);
    view.rerender(<Document source="UNRENDERABLE **text**" />);
    expect(plain()?.textContent).toBe("UNRENDERABLE **text**");
    expect(screen.getByRole("note")).toHaveTextContent("Not formatted");
    expect(screen.getByText("sibling")).toBeInTheDocument();
    view.rerender(<Document source="Fixed **text**" />);
    expect(screen.getByText("text").tagName).toBe("STRONG");
  });
});

describe("InlineMarkdown", () => {
  it.each([
    ["long", "x".repeat(1_001)],
    ["full of marks", "*a ".repeat(60) + "b* ".repeat(60)],
  ])("shows a label that is %s as it was written, and never calls the parser", (_why, text) => {
    render(<Label text={text} />);
    expect(screen.getByTestId("label").textContent).toBe(`${text} (plain)`);
    expect(parsed).not.toHaveBeenCalled();
  });

  it("builds no block, so nested ones cost nothing: their marks stay as written", () => {
    for (const text of ["> > > deep", "- - - item", "1. first", "# title", "```code", "    indented", "[a]: notes.md", "<div>x</div>"]) {
      const view = render(<Label text={text} />);
      const label = screen.getByTestId("label");
      expect(label.textContent.trim()).toBe(text === "<div>x</div>" ? "x" : text.trim());
      expect(label.children).toHaveLength(0);
      view.unmount();
    }
  });

  it("shows a label the parser fails on as plain text, until it changes", () => {
    const view = render(<Label text="Fine **text**" />);
    view.rerender(<Label text="UNRENDERABLE **text**" />);
    expect(screen.getByTestId("label").textContent).toBe("UNRENDERABLE **text** (plain)");
    view.rerender(<Label text="Fixed **text**" />);
    expect(screen.getByText("text").tagName).toBe("STRONG");
  });
});

describe("ordinary Markdown", () => {
  it.each([
    ["readme", README],
    ["plan", PLAN],
  ])("draws a realistic %s as it did before the limits", async (name, source) => {
    const { container } = render(<Markdown source={source} resolveLink={resolveLink} onOpenLink={vi.fn()} labels={LABELS_OF} />);
    await settle();
    await vi.waitFor(() => {
      if (name === "readme") expect(container.querySelector(".tok-keyword")).not.toBeNull();
    });
    await expect(container.innerHTML.replaceAll("><", ">\n<")).toMatchFileSnapshot(`./__snapshots__/markdown-${name}.html`);
  });

  it("draws realistic labels as it did before the limits", async () => {
    const { container } = render(
      <ul>
        {LABELS.map((text) => (
          <li key={text}>
            <InlineMarkdown text={text} onOpenLink={vi.fn()} plainMark="(plain)" />
          </li>
        ))}
      </ul>,
    );
    await expect(container.innerHTML.replaceAll("</li><", "</li>\n<")).toMatchFileSnapshot("./__snapshots__/inline-markdown-labels.html");
  });
});
