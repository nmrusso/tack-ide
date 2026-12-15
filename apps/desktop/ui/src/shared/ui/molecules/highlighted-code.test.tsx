import { waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { HighlightedCode } from "./highlighted-code";

describe("HighlightedCode", () => {
  it("highlights a known language with the editor's token classes", async () => {
    const { view } = await renderApp(() => <HighlightedCode code="const answer = 42;" language="ts" />);
    await waitFor(() => {
      expect(view.container.querySelector(".tok-keyword")).toHaveTextContent("const");
    });
    expect(view.container.querySelector("code")).toHaveTextContent("const answer = 42;");
  });

  it("stays plain text for an unknown language", async () => {
    const { view } = await renderApp(() => <HighlightedCode code="just words" language="no-such-language" />);
    const code = view.container.querySelector("code");
    expect(code).toHaveClass("language-no-such-language");
    expect(code).toHaveTextContent("just words");
    expect(code?.querySelector("span")).toBeNull();
  });
});
