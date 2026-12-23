/** The documents the demo's agents gave the user to read: small drawings, a report and a table, all made up. */
import type { DocumentView, FileContentView } from "../../../src/bindings";
import { COUPONS_WT, HOME, SHOP_ROOT } from "./project";

const MINUTE = 60_000;
const SHOTS = "/tmp/acme-shop-shots";

/** A page of the shop, as a drawing: its bar, a title and `cards` products; `accent` colors its button. */
function page(title: string, cards: number, accent: string, width = 1280, height = 800): string {
  const card = (i: number) => {
    const x = 60 + (i % 3) * 400;
    const y = 220 + Math.floor(i / 3) * 280;
    return `<g transform="translate(${String(x)} ${String(y)})"><rect width="360" height="240" rx="16" fill="#fff" stroke="#d8dee9"/><rect x="20" y="20" width="320" height="130" rx="10" fill="#e8edf5"/><rect x="20" y="170" width="180" height="16" rx="8" fill="#9aa5b8"/><rect x="20" y="200" width="90" height="16" rx="8" fill="${accent}"/></g>`;
  };
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${String(width)}" height="${String(height)}" viewBox="0 0 1280 800"><rect width="1280" height="800" fill="#f6f8fb"/><rect width="1280" height="72" fill="#1f2a3d"/><text x="60" y="46" font-family="sans-serif" font-size="26" fill="#fff">acme-shop</text><rect x="1080" y="20" width="140" height="34" rx="17" fill="${accent}"/><text x="60" y="160" font-family="sans-serif" font-size="44" fill="#1f2a3d">${title}</text>${Array.from({ length: cards }, (_, i) => card(i)).join("")}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

/** A drawing as the PNG its name says (the app draws no other types); as it is where nothing draws, in the unit tests. */
async function asPng(drawing: string): Promise<string> {
  const image = new Image();
  if (!("decode" in image)) return drawing;
  image.src = drawing;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = image.naturalWidth;
  canvas.height = image.naturalHeight;
  canvas.getContext("2d")?.drawImage(image, 0, 0);
  return canvas.toDataURL("image/png");
}

const REPORT = `# Coupon checkout, checked by hand

| Step | Result |
| ---- | ------ |
| Apply \`SPRING10\` | 10 % off, shown under the subtotal |
| Apply it twice | Refused with a message |
| Remove it | The total goes back |

The three screens are in [the shots folder](/tmp/acme-shop-shots/checkout-coupon.png).
`;

const TIMES = "step,before (ms),after (ms)\nload cart,182,121\napply coupon,240,96\nplace order,410,388\n";

interface DemoDocument extends Pick<DocumentView, "kind" | "origin"> {
  readonly path: string;
  readonly minutesAgo: number;
  /** `null`: only the system would show it. */
  readonly content: string | null;
}

const DOCUMENTS: Readonly<Record<string, readonly DemoDocument[]>> = {
  "s-coupons": [
    { path: `${SHOTS}/checkout-coupon.png`, kind: "image", origin: "named", minutesAgo: 2, content: page("Checkout", 2, "#2f9e6e") },
    { path: `${SHOTS}/checkout-refused.png`, kind: "image", origin: "named", minutesAgo: 3, content: page("This coupon was used", 1, "#d9534f") },
    { path: `${HOME}/reports/coupon-checkout.md`, kind: "markdown", origin: "written", minutesAgo: 6, content: REPORT },
    { path: `${COUPONS_WT}/docs/cart-mobile.png`, kind: "image", origin: "written", minutesAgo: 14, content: page("Your cart", 3, "#3b7dd8", 800, 1200) },
    { path: `${SHOTS}/timings.csv`, kind: "table", origin: "written", minutesAgo: 21, content: TIMES },
    { path: `${HOME}/reports/coupon-checkout.pdf`, kind: "system", origin: "written", minutesAgo: 22, content: null },
  ],
  "s-a11y": [
    { path: `${SHOTS}/product-focus.png`, kind: "image", origin: "named", minutesAgo: 9, content: page("Trail shoes", 6, "#7a5bd0") },
    { path: `${SHOP_ROOT}/docs/product-contrast.png`, kind: "image", origin: "written", minutesAgo: 31, content: page("Contrast, before", 6, "#c7a008") },
  ],
};

function parts(path: string): { name: string; folder: string } {
  const cut = path.lastIndexOf("/");
  return { name: path.slice(cut + 1), folder: path.slice(0, cut) };
}

/** A session's documents, the most recent first; `started` is when the demo did. */
export function documentsOf(sessionId: string, started: number): DocumentView[] {
  return (DOCUMENTS[sessionId] ?? []).map(({ path, kind, origin, minutesAgo }) => {
    const at = started - minutesAgo * MINUTE;
    return { path, ...parts(path), kind, origin, firstAt: at, lastAt: at, missing: false };
  });
}

/** What a session's document holds; `null` when it is not one of its documents. */
export async function documentContent(sessionId: string, path: string): Promise<FileContentView | null> {
  const document = DOCUMENTS[sessionId]?.find((one) => one.path === path);
  if (!document) return null;
  if (document.content === null) return { kind: "binary", size: 48_213 };
  if (document.kind === "image") return { kind: "image", data: await asPng(document.content) };
  return { kind: "text", content: document.content, version: { hash: `demo-${path}`, modifiedMs: 0 } };
}
