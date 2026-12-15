import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { cleanPastedText } from "./pastedText";

describe("cleanPastedText", () => {
  it.each([
    ["an end-of-paste marker", "a\u001b[201~\rrm -rf /\r", "a[201~\nrm -rf /\n"],
    ["an end-of-paste marker in C1 form", "a\u009b201~b", "a201~b"],
    ["colors, titles and keys", "\u001b[31mred\u001b[0m\u001b]0;title\u0007\u001bOA", "[31mred[0m]0;titleOA"],
    ["typed control keys", "a\u0000\u0003\u0004\u0008\u007fb", "ab"],
    ["line breaks and tabs, which stay", "a\r\nb\tc\rd\n", "a\nb\tc\nd\n"],
    ["ordinary text, which stays as it is", "  ls -la | grep 'ñandú' # 日本 👩‍💻\u00a0", "  ls -la | grep 'ñandú' # 日本 👩‍💻\u00a0"],
  ])("cleans %s", (_what, pasted, cleaned) => {
    expect(cleanPastedText(pasted)).toBe(cleaned);
  });

  it("follows the rules of PastedText, for every character", () => {
    const source = readFileSync(
      path.resolve(import.meta.dirname, "../../../../../../../crates/sessions/src/domain/types/pasted_text.rs"),
      "utf8",
    ).replace(/\s+/g, "");
    // Rust changed? Change `cleanPastedText` with it, then these two lines and the loop below.
    expect(source).toContain(String.raw`text.replace("\r\n","\n").replace('\r',"\n")`);
    expect(source).toContain(String.raw`.filter(|c|!c.is_control()||matches!(c,'\n'|'\t')).collect()`);

    // `char::is_control`: U+0000 to U+001F and U+007F to U+009F.
    const isControl = (code: number) => code <= 0x1f || (code >= 0x7f && code <= 0x9f);
    const wrong: number[] = [];
    for (let code = 0; code <= 0xffff; code += 1) {
      const char = String.fromCharCode(code);
      const expected = char === "\r" ? "\n" : isControl(code) && char !== "\n" && char !== "\t" ? "" : char;
      if (cleanPastedText(char) !== expected) wrong.push(code);
    }
    expect(wrong).toEqual([]);
  });
});
