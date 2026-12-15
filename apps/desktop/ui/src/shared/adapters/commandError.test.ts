import { afterEach, describe, expect, it, vi } from "vitest";
import { isCommandError, toUiError } from "./commandError";

type Kind = "notFound" | "tooLarge";

const isSampleError = isCommandError<Kind>({ notFound: true, tooLarge: true });

afterEach(() => {
  vi.restoreAllMocks();
});

describe("isCommandError", () => {
  it("accepts a known kind with a string message", () => {
    expect(isSampleError({ kind: "notFound", message: "gone" })).toBe(true);
    expect(isSampleError({ kind: "tooLarge", message: "" })).toBe(true);
  });

  it("refuses unknown kinds, missing or non-string messages, and anything that is not such an object", () => {
    const refused: unknown[] = [
      { kind: "io", message: "disk" },
      { kind: "toString", message: "inherited" },
      { kind: "notFound" },
      { kind: "notFound", message: 42 },
      { kind: 1, message: "number" },
      { message: "no kind" },
      "notFound",
      new Error("notFound"),
      null,
      undefined,
    ];
    for (const error of refused) expect(isSampleError(error)).toBe(false);
  });
});

describe("toUiError", () => {
  it("keeps a known rejection's kind and message, without logging", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);

    expect(toUiError(isSampleError, { kind: "tooLarge", message: "5 MB" }, "sample: reading")).toEqual({
      kind: "tooLarge",
      message: "5 MB",
    });
    expect(warn).not.toHaveBeenCalled();
  });

  it("maps anything else to `unexpected` and logs what failed", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const broken = new Error("ipc closed");

    expect(toUiError(isSampleError, broken, "sample: reading")).toEqual({
      kind: "unexpected",
      message: "Error: ipc closed",
    });
    expect(toUiError(isSampleError, { kind: "io", message: "disk" }, "sample: reading").kind).toBe("unexpected");
    expect(warn).toHaveBeenCalledWith("sample: reading failed", broken);
  });
});
