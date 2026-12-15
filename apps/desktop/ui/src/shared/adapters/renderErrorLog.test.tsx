import { act } from "@testing-library/react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { renderErrorLog } from "./renderErrorLog";

const SECRET = "line one of the file\nand line two";

function Failing(): never {
  throw new RangeError(`cannot draw "${SECRET}"`);
}

const logged = () => JSON.stringify(vi.mocked(console.error).mock.calls);

beforeEach(() => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

describe("render error log", () => {
  it("says what failed and where, without the text that caused it", () => {
    const root = createRoot(document.createElement("div"), renderErrorLog);
    act(() => {
      root.render(
        <RenderBoundary fallback={() => null}>
          <Failing />
        </RenderBoundary>,
      );
    });
    expect(console.error).toHaveBeenCalledExactlyOnceWith(
      "a part of the window could not be drawn",
      expect.objectContaining({ kind: "RangeError" }),
    );
    expect(logged()).toContain("Failing");
    expect(logged()).not.toContain("line one");
    expect(logged()).not.toContain("line two");
  });

  it("logs only the kind of a thrown value that is no error", () => {
    renderErrorLog.onUncaughtError(SECRET, { componentStack: "\n    at App" });
    expect(logged()).toContain("string");
    expect(logged()).not.toContain("line");
  });

  it("drops a call site that quotes the text, whatever the engine's stack looks like", () => {
    const error = new Error(SECRET);
    error.stack = `draw@tauri://localhost/assets/index.js:10:20\n${SECRET}\nparse@tauri://localhost/assets/index.js:3:4`;
    renderErrorLog.onCaughtError(error, {});
    expect(logged()).toContain("draw@tauri");
    expect(logged()).not.toContain("line");
  });
});
