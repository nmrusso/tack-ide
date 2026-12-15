/**
 * The files of the sample shop: what is on `main`, and what the agents changed in their worktrees
 * (the diffs the Changes tab shows). All code here is invented for the demo.
 */

const TOTALS_BEFORE = `import type { Cart, CartLine } from "./cart";
import { roundCents } from "../lib/money";

export interface Totals {
  subtotal: number;
  shipping: number;
  tax: number;
  total: number;
}

const FREE_SHIPPING_FROM = 50_00;
const FLAT_SHIPPING = 4_90;
const TAX_RATE = 0.08;

function lineTotal(line: CartLine): number {
  return line.unitPrice * line.quantity;
}

export function subtotalOf(cart: Cart): number {
  return cart.lines.reduce((sum, line) => sum + lineTotal(line), 0);
}

export function shippingFor(subtotal: number): number {
  return subtotal >= FREE_SHIPPING_FROM ? 0 : FLAT_SHIPPING;
}

export function computeTotals(cart: Cart): Totals {
  const subtotal = subtotalOf(cart);
  const shipping = shippingFor(subtotal);
  const tax = roundCents(subtotal * TAX_RATE);
  return { subtotal, shipping, tax, total: subtotal + shipping + tax };
}
`;

const TOTALS_AFTER = `import type { Cart, CartLine } from "./cart";
import { applyCoupon, type Coupon } from "./coupons";
import { roundCents } from "../lib/money";

export interface Totals {
  subtotal: number;
  discount: number;
  shipping: number;
  tax: number;
  total: number;
}

const FREE_SHIPPING_FROM = 50_00;
const FLAT_SHIPPING = 4_90;
const TAX_RATE = 0.08;

function lineTotal(line: CartLine): number {
  return line.unitPrice * line.quantity;
}

export function subtotalOf(cart: Cart): number {
  return cart.lines.reduce((sum, line) => sum + lineTotal(line), 0);
}

export function shippingFor(subtotal: number): number {
  return subtotal >= FREE_SHIPPING_FROM ? 0 : FLAT_SHIPPING;
}

export function computeTotals(cart: Cart, coupon: Coupon | null = null): Totals {
  const subtotal = subtotalOf(cart);
  const discount = coupon ? applyCoupon(coupon, subtotal) : 0;
  const discounted = subtotal - discount;
  // Free shipping is decided on what the customer pays, after the coupon.
  const shipping = shippingFor(discounted);
  const tax = roundCents(discounted * TAX_RATE);
  return { subtotal, discount, shipping, tax, total: discounted + shipping + tax };
}
`;

const COUPONS = `/** A checkout coupon: a percentage off, or a fixed amount in cents. */
export type Coupon =
  | { kind: "percent"; code: string; percent: number; minSubtotal?: number }
  | { kind: "fixed"; code: string; amount: number; minSubtotal?: number };

export class CouponError extends Error {
  constructor(
    readonly code: string,
    readonly reason: "expired" | "belowMinimum" | "unknown",
  ) {
    super(\`coupon \${code}: \${reason}\`);
  }
}

/** The discount a coupon gives on \`subtotal\` (cents), never more than the subtotal. */
export function applyCoupon(coupon: Coupon, subtotal: number): number {
  if (coupon.minSubtotal !== undefined && subtotal < coupon.minSubtotal) {
    throw new CouponError(coupon.code, "belowMinimum");
  }
  const raw = coupon.kind === "percent" ? Math.round((subtotal * coupon.percent) / 100) : coupon.amount;
  return Math.min(raw, subtotal);
}

/** Normalizes what the customer typed: trimmed, upper case, no inner spaces. */
export function normalizeCode(input: string): string {
  return input.trim().toUpperCase().replace(/\\s+/g, "");
}
`;

const COUPONS_TEST = `import { describe, expect, it } from "vitest";
import { applyCoupon, CouponError, normalizeCode } from "./coupons";

describe("applyCoupon", () => {
  it("takes a percentage off the subtotal", () => {
    expect(applyCoupon({ kind: "percent", code: "SPRING10", percent: 10 }, 80_00)).toBe(8_00);
  });

  it("never discounts more than the subtotal", () => {
    expect(applyCoupon({ kind: "fixed", code: "WELCOME15", amount: 15_00 }, 12_00)).toBe(12_00);
  });

  it("rejects a coupon below its minimum subtotal", () => {
    const coupon = { kind: "fixed", code: "BIG20", amount: 20_00, minSubtotal: 100_00 } as const;
    expect(() => applyCoupon(coupon, 60_00)).toThrow(CouponError);
  });
});

describe("normalizeCode", () => {
  it("trims, upper-cases and removes spaces", () => {
    expect(normalizeCode("  spring 10 ")).toBe("SPRING10");
  });
});
`;

const SUMMARY_BEFORE = `import { formatPrice } from "../lib/money";
import type { Totals } from "../cart/totals";

export function CheckoutSummary({ totals }: { totals: Totals }) {
  return (
    <dl className="checkout-summary">
      <dt>Subtotal</dt>
      <dd>{formatPrice(totals.subtotal)}</dd>
      <dt>Shipping</dt>
      <dd>{totals.shipping === 0 ? "Free" : formatPrice(totals.shipping)}</dd>
      <dt>Tax</dt>
      <dd>{formatPrice(totals.tax)}</dd>
      <dt className="total">Total</dt>
      <dd className="total">{formatPrice(totals.total)}</dd>
    </dl>
  );
}
`;

const SUMMARY_AFTER = `import { formatPrice } from "../lib/money";
import type { Totals } from "../cart/totals";

export function CheckoutSummary({ totals, couponCode }: { totals: Totals; couponCode?: string }) {
  return (
    <dl className="checkout-summary">
      <dt>Subtotal</dt>
      <dd>{formatPrice(totals.subtotal)}</dd>
      {totals.discount > 0 && (
        <>
          <dt>Coupon {couponCode}</dt>
          <dd className="discount">-{formatPrice(totals.discount)}</dd>
        </>
      )}
      <dt>Shipping</dt>
      <dd>{totals.shipping === 0 ? "Free" : formatPrice(totals.shipping)}</dd>
      <dt>Tax</dt>
      <dd>{formatPrice(totals.tax)}</dd>
      <dt className="total">Total</dt>
      <dd className="total">{formatPrice(totals.total)}</dd>
    </dl>
  );
}
`;

const MONEY_BEFORE = `/** Prices are integers in cents. */
export function roundCents(value: number): number {
  return Math.round(value);
}

export function formatPrice(cents: number, currency = "USD"): string {
  return new Intl.NumberFormat("en-US", { style: "currency", currency }).format(cents / 100);
}
`;

const MONEY_AFTER = `/** Prices are integers in cents. */
export function roundCents(value: number): number {
  // Banker's rounding: halves go to the even cent, so line sums do not drift upwards.
  const floor = Math.floor(value);
  const diff = value - floor;
  if (diff > 0.5) return floor + 1;
  if (diff < 0.5) return floor;
  return floor % 2 === 0 ? floor : floor + 1;
}

export function formatPrice(cents: number, currency = "USD"): string {
  return new Intl.NumberFormat("en-US", { style: "currency", currency }).format(cents / 100);
}
`;

const MONEY_TEST = `import { expect, it } from "vitest";
import { roundCents } from "./money";

it("rounds halves to the even cent", () => {
  expect(roundCents(10.5)).toBe(10);
  expect(roundCents(11.5)).toBe(12);
  expect(roundCents(11.49)).toBe(11);
});
`;

const CART = `export interface CartLine {
  sku: string;
  name: string;
  unitPrice: number;
  quantity: number;
}

export interface Cart {
  id: string;
  lines: CartLine[];
}

export function addLine(cart: Cart, line: CartLine): Cart {
  const existing = cart.lines.find((l) => l.sku === line.sku);
  if (!existing) return { ...cart, lines: [...cart.lines, line] };
  return {
    ...cart,
    lines: cart.lines.map((l) => (l.sku === line.sku ? { ...l, quantity: l.quantity + line.quantity } : l)),
  };
}
`;

const PRODUCT_PAGE = `import { useCart } from "../cart/useCart";
import { formatPrice } from "../lib/money";
import type { Product } from "./catalog";

export function ProductPage({ product }: { product: Product }) {
  const { add } = useCart();
  return (
    <article className="product">
      <img src={product.image} alt={product.name} />
      <h1>{product.name}</h1>
      <p className="price">{formatPrice(product.price)}</p>
      <p>{product.description}</p>
      <button className="add-to-cart" onClick={() => add(product)}>
        Add to cart
      </button>
    </article>
  );
}
`;

const PACKAGE_JSON = `{
  "name": "acme-shop",
  "private": true,
  "type": "module",
  "scripts": {
    "dev": "vite --port 5173",
    "build": "tsc --noEmit && vite build",
    "test": "vitest run",
    "lint": "eslint ."
  },
  "dependencies": {
    "react": "^19.0.0",
    "react-dom": "^19.0.0"
  },
  "devDependencies": {
    "typescript": "^5.6.0",
    "vite": "^6.0.0",
    "vitest": "^2.1.0"
  }
}
`;

const README = `# acme-shop

A small storefront used to try out checkout ideas.

## Scripts

| Command      | What it does                 |
| ------------ | ---------------------------- |
| \`pnpm dev\`   | Starts the shop on port 5173 |
| \`pnpm test\`  | Runs the unit tests          |
| \`pnpm build\` | Type-checks and builds       |

## Layout

- \`src/cart\` — cart, totals and coupons
- \`src/checkout\` — the checkout page
- \`src/products\` — catalog and product pages
`;

/** A file that changed: its content before (base / HEAD) and after (on disk). `null`: absent. */
export interface ChangedFile {
  path: string;
  before: string | null;
  after: string | null;
  /** Committed on the branch (`true`) or still uncommitted. */
  committed: boolean;
}

/** Every file of `main`, by path relative to the project root. */
export const MAIN_FILES: Record<string, string> = {
  "README.md": README,
  "package.json": PACKAGE_JSON,
  "tsconfig.json": `{\n  "compilerOptions": {\n    "target": "ES2022",\n    "jsx": "react-jsx",\n    "strict": true\n  },\n  "include": ["src"]\n}\n`,
  "vite.config.ts": `import react from "@vitejs/plugin-react";\nimport { defineConfig } from "vite";\n\nexport default defineConfig({ plugins: [react()] });\n`,
  "index.html": `<!doctype html>\n<html lang="en">\n  <body>\n    <div id="root"></div>\n    <script type="module" src="/src/main.tsx"></script>\n  </body>\n</html>\n`,
  "src/main.tsx": `import { createRoot } from "react-dom/client";\nimport { App } from "./app";\n\ncreateRoot(document.getElementById("root")!).render(<App />);\n`,
  "src/app.tsx": `import { ProductPage } from "./products/ProductPage";\nimport { featured } from "./products/catalog";\n\nexport function App() {\n  return <ProductPage product={featured} />;\n}\n`,
  "src/cart/cart.ts": CART,
  "src/cart/totals.ts": TOTALS_BEFORE,
  "src/cart/useCart.ts": `import { useState } from "react";\nimport type { Cart } from "./cart";\n\nexport function useCart() {\n  const [cart, setCart] = useState<Cart>({ id: "local", lines: [] });\n  return { cart, add: () => setCart(cart) };\n}\n`,
  "src/checkout/CheckoutSummary.tsx": SUMMARY_BEFORE,
  "src/checkout/CheckoutPage.tsx": `import { CheckoutSummary } from "./CheckoutSummary";\n\nexport function CheckoutPage() {\n  return <main>{/* … */}</main>;\n}\n`,
  "src/lib/money.ts": MONEY_BEFORE,
  "src/products/catalog.ts": `export interface Product {\n  sku: string;\n  name: string;\n  price: number;\n  image: string;\n  description: string;\n}\n\nexport const featured: Product = {\n  sku: "MUG-01",\n  name: "Stoneware Coffee Mug",\n  price: 18_00,\n  image: "/img/mug.jpg",\n  description: "Hand-glazed, 350 ml, dishwasher safe.",\n};\n`,
  "src/products/ProductPage.tsx": PRODUCT_PAGE,
  "src/products/ProductCard.tsx": `export function ProductCard() {\n  return null;\n}\n`,
  "src/styles.css": `.product { display: grid; gap: 1rem; }\n.add-to-cart { padding: 0.75rem 1.25rem; }\n`,
  "public/img/mug.jpg": "",
  "docs/architecture.md": `# Architecture\n\nThe shop is a single-page React app. Prices are integers in cents everywhere.\n`,
};

/** What the coupons session changed in its worktree. */
export const COUPONS_CHANGES: ChangedFile[] = [
  { path: "src/cart/coupons.ts", before: null, after: COUPONS, committed: true },
  { path: "src/cart/totals.ts", before: TOTALS_BEFORE, after: TOTALS_AFTER, committed: false },
  { path: "src/cart/coupons.test.ts", before: null, after: COUPONS_TEST, committed: false },
  { path: "src/checkout/CheckoutSummary.tsx", before: SUMMARY_BEFORE, after: SUMMARY_AFTER, committed: false },
];

/** What the rounding session changed in its worktree. */
export const ROUNDING_CHANGES: ChangedFile[] = [
  { path: "src/lib/money.ts", before: MONEY_BEFORE, after: MONEY_AFTER, committed: false },
  { path: "src/lib/money.test.ts", before: null, after: MONEY_TEST, committed: false },
];

/** Line counts of a change, as `git diff --numstat` would give them (close enough for a demo). */
export function lineStats(file: ChangedFile): { additions: number; deletions: number } {
  const before = file.before?.split("\n") ?? [];
  const after = file.after?.split("\n") ?? [];
  const old = new Set(before);
  const now = new Set(after);
  return {
    additions: after.filter((line) => !old.has(line)).length,
    deletions: before.filter((line) => !now.has(line)).length,
  };
}
