import { describe, expect, it } from "vitest";
import { linksOfRow, type ScreenRow } from "./pathLinks";

/** Rows as xterm keeps them: one string per column (`""` under the second half of a wide character, a mark with its letter). */
function screen(cols: number, lines: readonly string[], wrapped: readonly number[] = []): (ScreenRow | undefined)[] {
  return lines.map((line, y) => {
    const cells = (line.match(/.\p{M}*/gu) ?? []).flatMap((char) => (/[\u1100-\u{1ffff}]/u.test(char) && !/[─-◿]/u.test(char) ? [char, ""] : [char]));
    if (cells.length > cols) throw new Error(`row ${y} is ${cells.length} columns wide`);
    return { cells: [...cells, ...Array.from({ length: cols - cells.length }, () => " ")], isWrapped: wrapped.includes(y) };
  });
}

/** What a hover on each row finds: the links' texts, one list per row. */
function links(cols: number, lines: readonly string[], wrapped: readonly number[] = []): string[][] {
  const rows = screen(cols, lines, wrapped);
  return lines.map((_, y) => linksOfRow((row) => rows[row], cols, y).map((link) => link.text));
}

/** `text` cut every `width` characters. */
const cut = (text: string, width: number) => text.match(new RegExp(`.{1,${width}}`, "g")) ?? [];

const IMAGE = "/tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-light/the-cart-with-three-lines-and-a-coupon-applied-to-it.png";
const CODE = "apps/storefront/src/features/checkout/ui/components/CheckoutSummaryWithCouponsAndShipping.tsx";

describe("paths printed on one row", () => {
  it.each([
    ["see docs/a.md, then src/b.ts:12:5)", ["docs/a.md", "src/b.ts:12:5"]],
    ["/tmp/a.png ./b.md ../c/d.csv ~/notes/e.md", ["/tmp/a.png", "./b.md", "../c/d.csv", "~/notes/e.md"]],
    ["C:\\Users\\demo\\a.png and c:/work/b.ts:3", ["C:\\Users\\demo\\a.png", "c:/work/b.ts:3"]],
    ["file:///tmp/acme/a.png", ["file:///tmp/acme/a.png"]],
    ["The plan is in docs/a.md. Read `src/b.ts` or \"c.md\"", ["docs/a.md", "src/b.ts", "c.md"]],
    ["│ docs/a.md │", ["docs/a.md"]],
  ])("%s", (line, texts) => {
    expect(links(80, [line])).toEqual([texts]);
  });

  it("leaves web addresses to the browser", () => {
    expect(links(80, ["https://example.com/docs/a.html and http://localhost:4179/b/c.png"])).toEqual([[]]);
  });

  it("takes a path with spaces in backticks or quotes, and only a path", () => {
    expect(links(80, ["`/tmp/My captures/the cart.png` '~/My notes.md:4' \"docs/My plan.md\""])).toEqual([
      ["/tmp/My captures/the cart.png", "~/My notes.md:4", "docs/My plan.md"],
    ]);
    // A command or a phrase in backticks is no path; the paths in it still are.
    expect(links(80, ["`cat docs/a.md` `src/a.ts src/b.ts` \"it's in docs/c.md\""])).toEqual([
      ["docs/a.md", "src/a.ts", "src/b.ts", "docs/c.md"],
    ]);
    expect(links(80, ["/tmp/My captures/the.png"])).toEqual([["captures/the.png"]]);
  });

  it("says where the link is in columns, wide characters before it included", () => {
    const rows = screen(40, ["画像: docs/a.md"]);
    expect(linksOfRow((y) => rows[y], 40, 0)).toEqual([
      { text: "docs/a.md", start: { x: 6, y: 0 }, end: { x: 14, y: 0 } },
    ]);
  });
});

describe("a path the terminal wrapped", () => {
  it("is one link from any of its rows, over all of them", () => {
    const line = `Saved ${IMAGE}:7 now`;
    const lines = cut(line, 40);
    const rows = screen(40, lines, [1, 2, 3]);
    lines.forEach((_, y) => {
      const [link, ...more] = linksOfRow((row) => rows[row], 40, y);
      expect(more).toEqual([]);
      const end = line.indexOf(" now") - 1;
      expect(link).toEqual({ text: `${IMAGE}:7`, start: { x: 6, y: 0 }, end: { x: end % 40, y: Math.floor(end / 40) } });
    });
  });

  it("keeps its spaces when it is quoted, also at the cut", () => {
    const line = "Open '/tmp/My captures of/the week/one.png' now";
    for (const cols of [18, 24, 25, 30]) {
      const lines = cut(line, cols);
      const found = links(cols, lines, lines.map((_, y) => y).slice(1));
      expect(found.flat().length).toBeGreaterThan(0);
      expect(new Set(found.flat())).toEqual(new Set(["/tmp/My captures of/the week/one.png"]));
    }
  });

  it("does not join a row that only starts below", () => {
    expect(links(20, ["docs/a.md", "docs/b.md"], [])).toEqual([["docs/a.md"], ["docs/b.md"]]);
  });
});

// The rows below are what each CLI drew at 80 columns for a synthetic answer (Claude Code 2.1.356, Codex 0.179.0).
describe("a path Claude Code cut (at the full width, with its indent on the next row)", () => {
  it("is one link from any of its rows, in a paragraph and in a list", () => {
    expect(
      links(80, [
        "● I saved the capture in /tmp/acme/screenshots-of-the-checkout/2026-12-22/deskto",
        "  p-light/the-cart-with-three-lines-and-a-coupon-applied-to-it.png so you can",
        "  open it.",
        "",
        "  The capture is in /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-lig",
        "  ht/the-cart-with-three-lines-and-a-coupon-applied-to-it.png.",
        "",
        "  - The first one is /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-li",
        "    ght/the-cart-with-three-lines-and-a-coupon-applied-to-it.png",
        "  - And the code is in apps/storefront/src/features/checkout/ui/components/Check",
        "    outSummaryWithCouponsAndShipping.tsx:120:7",
      ]),
    ).toEqual([[IMAGE], [IMAGE], [], [], [IMAGE], [IMAGE], [], [IMAGE], [IMAGE], [`${CODE}:120:7`], [`${CODE}:120:7`]]);
  });

  it("does not join the paths of a list with each other", () => {
    expect(
      links(80, [
        "  apps/storefront/src/features/checkout/ui/components/CheckoutSummaryWithCoupons",
        "  AndShipping.tsx",
        "  /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-light/the-cart-with-t",
        "  hree-lines-and-a-coupon-applied-to-it.png",
        "  docs/a.md",
      ]),
    ).toEqual([[CODE], [CODE], [IMAGE], [IMAGE], ["docs/a.md"]]);
  });

  it("is one link per row in a table's cell, never over the other columns", () => {
    const lines = [
      "  │ /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-light/th │ The  │",
      "  │ e-cart-with-three-lines-and-a-coupon-applied-to-it.png            │ cart │",
    ];
    expect(links(80, lines)).toEqual([[IMAGE], [IMAGE]]);
    const rows = screen(80, lines);
    expect(linksOfRow((y) => rows[y], 80, 0)).toEqual([{ text: IMAGE, start: { x: 4, y: 0 }, end: { x: 68, y: 0 } }]);
    expect(linksOfRow((y) => rows[y], 80, 1)).toEqual([{ text: IMAGE, start: { x: 4, y: 1 }, end: { x: 57, y: 1 } }]);
  });

  it("keeps the spaces of a quoted one, cut at a space", () => {
    const text = "/tmp/acme/My captures of the week/the cart with three lines and a coupon applied to it, final version.png";
    expect(
      links(80, [
        '  A quoted one: "/tmp/acme/My captures of the week/the cart with three lines and',
        '  a coupon applied to it, final version.png" and more words after it.',
      ]),
    ).toEqual([[text], [text]]);
  });
});

describe("a path Codex cut (after a `/` or a `-`, before the full width)", () => {
  it("is one link from any of its rows", () => {
    expect(
      links(80, [
        "• I saved the capture in /tmp/acme/screenshots-of-the-checkout/2026-12-22/",
        "  desktop-light/the-cart-with-three-lines-and-a-coupon-applied-to-it.png so you",
        "  can open it.",
        "  The capture is in /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-",
        "  light/the-cart-with-three-lines-and-a-coupon-applied-to-it.png.",
        "  • And the code is in apps/storefront/src/features/checkout/ui/components/",
        "    CheckoutSummaryWithCouponsAndShipping.tsx:120:7",
        "  Files:",
        "  apps/storefront/src/features/checkout/ui/components/",
        "  CheckoutSummaryWithCouponsAndShipping.tsx",
        "  /tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-light/the-cart-with-",
        "  three-lines-and-a-coupon-applied-to-it.png",
      ]),
    ).toEqual([
      [IMAGE], [IMAGE], [], [IMAGE], [IMAGE], [`${CODE}:120:7`], [`${CODE}:120:7`], [], [CODE], [CODE], [IMAGE], [IMAGE],
    ]);
  });
});

describe("rows a CLI did not cut", () => {
  it("stay apart when the next piece would have fitted", () => {
    expect(links(80, ["  the folder docs/", "  a.md is there"])).toEqual([[], ["a.md"]]);
    expect(links(80, ["  see docs/readme", "  index.md"])).toEqual([[], ["index.md"]]);
  });

  it("stay apart when each one is a whole path, though the first fills the row", () => {
    const first = "src/features/checkout/summary/the-first.png";
    const cols = first.length;
    for (const second of ["docs/b.md", "notes.md", "/tmp/c.png", "~/d.md", "./e.md", "C:\\f.md", "file:///g.md"]) {
      expect(links(cols, [first, second]), second).toEqual([[first], [second]]);
    }
    expect(links(cols, [first, "are ready"])).toEqual([[first], []]);
    expect(links(cols, [first, "- docs/b.md"])).toEqual([[first], ["docs/b.md"]]);
    expect(links(cols, [first, "2. docs/b.md"])).toEqual([[first], ["docs/b.md"]]);
    expect(links(cols, [first, ""])).toEqual([[first], []]);
  });

  it("stay apart when both start in the same folder, without an extension to tell where the first ends", () => {
    const first = "services/storefront-checkout/deploy/Dockerfile";
    expect(links(first.length, [first, "services/orders/deploy/app.yaml"])).toEqual([[], ["services/orders/deploy/app.yaml"]]);
  });

  it("stay apart when the next one is not indented like a continuation", () => {
    const first = "      /tmp/acme/screenshots/the-cart-with-three-li";
    expect(links(first.length, [first, "nes.png"])).toEqual([[], ["nes.png"]]);
  });
});

describe("a cut path, whatever the cut falls on", () => {
  it("is found at every width, with a border and a margin of the CLI's own", () => {
    const path = "~/work/acme-shop/src/pages/cart.stories.test.tsx:120:7";
    for (let width = 12; width < path.length; width += 1) {
      const pieces = cut(path, width);
      const lines = pieces.map((piece) => `│  ${piece.padEnd(width)}  │`);
      const expected = pieces.map(() => [path]);
      expect(links(width + 6, lines), `width ${width}`).toEqual(expected);
    }
  });

  it("runs over more than two rows", () => {
    const lines = cut(IMAGE, 30).map((piece) => `  ${piece}`);
    expect(lines.length).toBe(4);
    expect(links(32, lines)).toEqual(lines.map(() => [IMAGE]));
  });

  it("does not make a file link of a cut web address", () => {
    const url = "https://example.com/acme/shop/releases/download/v2/the-cart-page.html";
    const lines = cut(url, 40).map((piece) => `  ${piece}`);
    expect(links(42, lines)).toEqual(lines.map(() => []));
  });
});

describe("names with letters of any language and with signs (`+`, `#`, brackets)", () => {
  const FOLDER = "/tmp/acme/capturas-de-la-página-de-diseño/2026-12-22/";
  const NAMES = [
    "/tmp/diseño/captura.png",
    "docs/diseño.md",
    "/tmp/a+b.png",
    "/tmp/a#b.png",
    "/tmp/captura(1).png",
    "/tmp/copia-(final)/año.png:12:3",
    "app/[slug]/page.tsx",
    "(auth)/login/page.tsx",
    "[slug].tsx",
    "+page.svelte",
    "~/Imágenes/año_nuevo.png",
    "C:\\Diseños\\año.png",
    // `ñ` and `á` as a letter and its mark apart (how macOS names files).
    "/tmp/disen\u0303o/pa\u0301gina.png",
    "/tmp/設計/画面.png",
  ];

  it.each(NAMES)("%s is one link, whole", (path) => {
    for (const line of [path, `Ver ${path} ahora`, `(${path})`, `[x](${path})`, `Read(${path})`, `\`${path}\``, `¿Es ${path}?`, `En ${path}, y`, `En ${path}.`, `«${path}»`]) {
      expect(links(80, [line]), line).toEqual([[path]]);
    }
  });

  it.each(NAMES)("%s is one link when it is cut over two rows, wherever the cut falls", (path) => {
    const cols = 40;
    for (let at = 1; at < path.length; at += 1) {
      const [above, below] = [path.slice(0, at), path.slice(at)];
      if (/^\p{M}/u.test(below)) continue;
      const width = Array.from(above).reduce((sum, char) => sum + (/\p{M}/u.test(char) ? 0 : /[\u1100-\uffff]/u.test(char) ? 2 : 1), 0);
      expect(links(cols, [`${"x".repeat(cols - width - 1)} ${above}`, below], [1]), `cut at ${String(at)}`).toEqual([[path], [path]]);
    }
  });

  it.each(["año-(copia).png", "a+b.png", "a#b.png", "[slug]/ñandú.png", "ñandú(1).png:4", "(copia)-ñandú.png"])(
    "a long path to %s is one link however a CLI cut it",
    (name) => {
      const path = FOLDER + name;
      for (let cols = 30; cols < path.length; cols += 1) {
        const lines = cut(path, cols - 2).map((piece) => `  ${piece}`);
        expect(links(cols, lines), `${String(cols)} columns`).toEqual(lines.map(() => [path]));
      }
      // As Codex does: before the full width, after a `/`.
      expect(links(FOLDER.length + 4, [`  ${FOLDER}`, `  ${name}`])).toEqual([[path], [path]]);
    },
  );

  it("never starts in the middle of a word, or after a character no name has", () => {
    for (const line of ["/tmp/a%b.png", "/tmp/a&b.png", "/tmp/a$b/c.png", "/tmp/a!b.png", "/tmp/a=b.png", "/tmp/a,b.png", "/tmp/d'or.png", "/tmp/a(b.png", "/tmp/a)b.png", "/tmp/a]b.png", "/tmp/a🎉b.png", "src/*b.ts", "docs/a.mdñ"]) {
      expect(links(80, [line]), line).toEqual([[]]);
      const cols = line.length - 3;
      expect(links(cols, cut(line, cols), [1]), `${line} cut`).toEqual([[], []]);
    }
  });

  it("keeps what is around a path out of it", () => {
    expect(links(80, ["(docs/a.md) [x](docs/b.md) docs/c.md, docs/d.md:12:3"])).toEqual([["docs/a.md", "docs/b.md", "docs/c.md", "docs/d.md:12:3"]]);
    expect(links(80, ["[docs/a.md](docs/b.md) [docs/readme](docs/readme.md) Update(src/a.ts)"])).toEqual([["docs/a.md", "docs/b.md", "docs/readme.md", "src/a.ts"]]);
    expect(links(80, ["docs/a.md,docs/b.md --out=docs/c.md {src/d.ts;src/e.ts} →docs/f.md"])).toEqual([
      ["docs/a.md", "docs/b.md", "docs/c.md", "src/d.ts", "src/e.ts", "docs/f.md"],
    ]);
    expect(links(80, ['"docs/mi diseño (final).md"'])).toEqual([["docs/mi diseño (final).md"]]);
  });

  it("does not join a whole path with the next one, whatever its letters", () => {
    const first = "diseño/páginas/captura-de-la-página.png";
    for (const second of ["año/b.png", "ñandú.md", "(auth)/page.tsx"]) {
      expect(links(first.length, [first, second]), second).toEqual([[first], [second]]);
    }
  });
});
