import { describe, expect, it } from "vitest";
import { keyPlatformOf } from "./hostKeyPlatform";

describe("keyPlatformOf", () => {
  it("reads macOS from the webview's user agent (WKWebView)", () => {
    expect(
      keyPlatformOf("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)"),
    ).toBe("mac");
  });

  it("reads Linux (WebKitGTK) and anything else as a PC", () => {
    expect(keyPlatformOf("Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)")).toBe("pc");
    expect(keyPlatformOf("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")).toBe("pc");
    expect(keyPlatformOf("")).toBe("pc");
  });
});
