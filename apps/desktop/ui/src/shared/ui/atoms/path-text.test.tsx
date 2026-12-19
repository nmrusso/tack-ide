import { render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import { describe, expect, it } from "vitest";
import { PathText, splitForMiddleTruncation } from "./path-text";

const LONG = "apps/web/test/checkout/integration/[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts";

describe("splitForMiddleTruncation", () => {
  it("keeps the first folder and the file name apart from the folders between them", () => {
    expect(splitForMiddleTruncation(LONG)).toEqual({
      head: "apps/",
      middle: "web/test/checkout/integration/",
      tail: "[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts",
    });
  });

  it("has nothing in the middle for one folder, nor a head for a bare name", () => {
    expect(splitForMiddleTruncation("src/app.ts")).toEqual({ head: "src/", middle: "", tail: "app.ts" });
    expect(splitForMiddleTruncation("README.md")).toEqual({ head: "", middle: "", tail: "README.md" });
  });

  it("keeps an absolute path's root with its first folder", () => {
    expect(splitForMiddleTruncation("/home/dev/code/acme")).toEqual({ head: "/home/", middle: "dev/code/", tail: "acme" });
  });

  it("cuts a Windows path at its backslashes, its drive with its first folder", () => {
    expect(splitForMiddleTruncation("C:\\Users\\dev\\code\\acme")).toEqual({
      head: "C:\\Users\\",
      middle: "dev\\code\\",
      tail: "acme",
    });
  });
});

describe("PathText", () => {
  it("shows the whole path, gives it as tooltip, and lets only the middle give way first", () => {
    render(
      <StrictMode>
        <PathText path={LONG} />
      </StrictMode>,
    );
    const label = screen.getByTitle(LONG);
    expect(label).toHaveTextContent(LONG);
    const middle = label.querySelector("[data-path-part=middle]");
    const tail = label.querySelector("[data-path-part=tail]");
    expect(middle).toHaveTextContent("web/test/checkout/integration/");
    // The folders in between give way first, keeping their end ("…/integration/"); the file name does
    // not shrink while they can.
    expect(middle).toHaveClass("truncate");
    expect(middle).toHaveAttribute("dir", "rtl");
    expect(tail).toHaveClass("shrink-0");
    expect(tail).toHaveTextContent("[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts");
    // Even the file name, when it has to, keeps its end.
    expect(tail?.lastElementChild).toHaveTextContent("threshold.test.vitest.ts".slice(-16));
    expect(tail?.lastElementChild).toHaveClass("shrink-0");
  });

  it("takes another tooltip when asked", () => {
    render(<PathText path="src/app.ts" title="Diff of src/app.ts" />);
    expect(screen.getByTitle("Diff of src/app.ts")).toHaveTextContent("src/app.ts");
  });
});
