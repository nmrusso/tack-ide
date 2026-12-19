import { describe, expect, it } from "vitest";
import { pathStyleOf } from "./hostPathStyle";

describe("pathStyleOf", () => {
  it("reads Windows from the webview's user agent (WebView2)", () => {
    expect(
      pathStyleOf(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
      ),
    ).toBe("windows");
  });

  it("reads Linux, macOS and anything else as POSIX", () => {
    expect(pathStyleOf("Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)")).toBe("posix");
    expect(pathStyleOf("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15")).toBe("posix");
    expect(pathStyleOf("")).toBe("posix");
  });
});
