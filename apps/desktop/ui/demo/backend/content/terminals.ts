/**
 * Scripted terminal output for the demo's sessions: ANSI text that looks like a coding-agent CLI at
 * work (prompts, tool calls, results, a spinner). Written for the demo; not any real CLI's output.
 */

const CSI = "\x1b[";
const reset = `${CSI}0m`;
const style = (code: string) => (text: string) => `${CSI}${code}m${text}${reset}`;

export const dim = style("2");
export const bold = style("1");
const green = style("32");
const red = style("31");
const yellow = style("33");
const blue = style("34");
const magenta = style("35");
const cyan = style("36");
const gray = style("90");
const inverse = style("7");

/** One line (CRLF-terminated, as a PTY sends it). */
const line = (text = "") => `${text}\r\n`;

/** One step of a script: `text` written `delay` ms after the previous step. */
export interface Step {
  delay: number;
  text: string;
}

const now = (text: string): Step => ({ delay: 0, text });
const after = (delay: number, text: string): Step => ({ delay, text });

/** A boxed header, the way agent CLIs greet a new conversation (no logo). */
function header(agent: string, folder: string, branch: string): string {
  const width = 58;
  const pad = (text: string, visible: number) => `${text}${" ".repeat(Math.max(0, width - 4 - visible))}`;
  const title = `${bold(agent)} ${gray("· agent session")}`;
  const where = `${gray("folder")} ${folder}`;
  const on = `${gray("branch")} ${cyan(branch)}`;
  return [
    line(gray(`╭${"─".repeat(width - 2)}╮`)),
    line(`${gray("│")} ${pad(title, agent.length + 16)} ${gray("│")}`),
    line(`${gray("│")} ${pad(where, folder.length + 7)} ${gray("│")}`),
    line(`${gray("│")} ${pad(on, branch.length + 7)} ${gray("│")}`),
    line(gray(`╰${"─".repeat(width - 2)}╯`)),
    line(),
  ].join("");
}

const user = (text: string) => line(`${bold(blue("›"))} ${bold(text)}`);
const tool = (name: string, arg: string) => line(`${green("●")} ${bold(name)}${gray("(")}${arg}${gray(")")}`);
const result = (text: string) => line(`  ${gray("└")} ${gray(text)}`);
const say = (text: string) => line(`${magenta("◆")} ${text}`);
const plain = (text: string) => line(`  ${text}`);
const added = (no: number, text: string) => line(`    ${gray(String(no).padStart(3))} ${green(`+ ${text}`)}`);
const removed = (no: number, text: string) => line(`    ${gray(String(no).padStart(3))} ${red(`- ${text}`)}`);
const spinner = (text: string) => `${yellow("✱")} ${text} ${gray("(esc to interrupt)")}`;

/** Glyphs a working spinner cycles through in the live scene. */
const SPINNER_FRAMES = ["✱", "✲", "✳", "✴"];

/** A spinner line redrawn in place (`frame` picks the glyph): working sessions keep moving. */
export function spinnerFrame(text: string, frame: number): string {
  const glyph = SPINNER_FRAMES[frame % SPINNER_FRAMES.length] ?? "✱";
  return `\r${CSI}2K${yellow(glyph)} ${text} ${gray("(esc to interrupt)")}`;
}

const elapsed = (seconds: number) => `${String(Math.floor(seconds / 60))}m ${String(seconds % 60).padStart(2, "0")}s`;

/** What a session still working at the end of the live scene shows on its spinner, by seconds since. */
export const LIVE_SPINNERS: Record<string, (seconds: number) => string> = {
  "s-coupons": (seconds) => `Waiting for 2 subagents… ${elapsed(72 + seconds)}`,
  "s-ratelimit": () => "Fixing the window reset…",
};

/** The input box an agent CLI waits in; the cursor is left inside it. */
export function promptBox(hint = ""): string {
  return `\r\n${gray("─".repeat(58))}\r\n${PROMPT_MARK}${hint ? gray(hint) : ""}`;
}

/** How the input box's prompt ends: text written after it lands in the box. */
export const PROMPT_MARK = `${bold(">")} `;

/** Replaces the input box with the prompt the user just submitted (cursor on the box's last line). */
export function submittedPrompt(text: string): string {
  return `\r${CSI}1A${CSI}J${user(text)}`;
}

/** The first output of a freshly started session. */
export function bootScript(agent: string, folder: string, branch: string): Step[] {
  return [now(dim("starting…\r\n")), after(500, `${CSI}2J${CSI}H${header(agent, folder, branch)}`), after(150, promptBox())];
}

/** What the session prints once the user submits a prompt (the new-session flow). */
export function firstTurnScript(): Step[] {
  return [
    after(300, line()),
    after(300, spinner("Thinking…")),
    after(900, `\r${CSI}2K${tool("Search", 'pattern: "ProductPage", path: "src"')}`),
    after(500, result("Found 2 files")),
    after(400, tool("Read", "src/products/ProductPage.tsx")),
    after(400, result("Read 21 lines")),
    after(700, say("The page has no breadcrumb or stock status yet. I'll add both,")),
    after(50, plain("then cover them with a test.")),
    after(600, tool("Update", "src/products/ProductPage.tsx")),
    after(300, result("Updated with 9 additions and 1 removal")),
    after(200, added(9, '<nav aria-label="Breadcrumb" className="crumbs">')),
    after(60, added(10, '  <a href="/">Home</a> / <a href="/mugs">Mugs</a>')),
    after(60, added(11, "</nav>")),
    after(60, removed(14, '<p className="price">{formatPrice(product.price)}</p>')),
    after(60, added(14, '<p className="price">{formatPrice(product.price)} <StockBadge sku={product.sku} /></p>')),
    after(500, spinner("Writing tests…")),
  ];
}

const coupons: Step[] = [
  now(header("claude", "acme-shop/.worktrees/checkout-coupons", "feat/checkout-coupons")),
  now(user("Add percent and fixed-amount coupons to checkout.")),
  now(line(`  ${bold("Follow PLAN.md, keep totals in cents, test each rule.")}`)),
  now(line()),
  now(tool("Read", ".changelog/ABC-123/PLAN.md")),
  now(result("Read 46 lines")),
  now(tool("Read", "src/cart/totals.ts")),
  now(result("Read 37 lines")),
  now(say("Coupons apply before shipping and tax, so free")),
  now(plain("shipping is decided on the discounted subtotal.")),
  now(line()),
  now(tool("Write", "src/cart/coupons.ts")),
  now(result("Wrote 31 lines")),
  now(tool("Update", "src/cart/totals.ts")),
  now(result("Updated with 9 additions and 3 removals")),
  now(added(31, "const discount = applyCoupon(coupon, subtotal);")),
  now(added(32, "const discounted = subtotal - discount;")),
  now(removed(31, "const shipping = shippingFor(subtotal);")),
  now(added(34, "const shipping = shippingFor(discounted);")),
  now(tool("Update", "src/checkout/CheckoutSummary.tsx")),
  now(result("Updated with 6 additions and 1 removal")),
  now(line()),
  now(say("Splitting the rest between subagents:")),
  now(tool("Task", "Write coupon tests")),
  now(result("Running in the background")),
  now(tool("Task", "Check totals against the API contract")),
  now(result("Running in the background")),
  now(tool("Task", "Explore how checkout reads totals")),
  now(result("Done · 14 tool uses · 38s")),
  now(line()),
  after(400, spinner("Waiting for 2 subagents… 1m 12s")),
];

const rounding: Step[] = [
  now(header("codex", "acme-shop/.worktrees/fix-cart-rounding", "fix/cart-rounding")),
  now(user("Some orders total one cent too much. Fix it.")),
  now(line()),
  now(line(`${cyan("•")} ${bold("Explored")}`)),
  now(line(`  ${gray("└")} Read money.ts, totals.ts`)),
  now(line(`    Search roundCents in src`)),
  now(line()),
  now(line(`${cyan("•")} Math.round rounds every half cent up, so carts`)),
  now(line(`  with many taxed lines drift upwards. Switching`)),
  now(line(`  roundCents to banker's rounding.`)),
  now(line()),
  now(line(`${cyan("•")} ${bold("Edited")} src/lib/money.ts ${green("(+7")} ${red("-1)")}`)),
  now(line(`${cyan("•")} ${bold("Added")} src/lib/money.test.ts ${green("(+8)")}`)),
  now(line()),
  now(line(`${yellow("▌")} ${bold(yellow("Permission needed"))}`)),
  now(line(`${yellow("▌")} Run ${bold("pnpm vitest run src/lib")}`)),
  now(line(`${yellow("▌")} ${gray("to check the new rounding against the tests")}`)),
  now(line()),
  now(`  ${inverse(" y ")} allow   ${gray("a")} always   ${gray("n")} deny`),
];

const accessibility: Step[] = [
  now(header("claude", "acme-shop", "main")),
  now(user("Audit the product page for accessibility issues.")),
  now(line()),
  now(tool("Read", "src/products/ProductPage.tsx")),
  now(result("Read 21 lines")),
  now(tool("Bash", "pnpm lint src/products")),
  now(result("2 problems (0 errors, 2 warnings)")),
  now(tool("Update", "src/products/ProductPage.tsx")),
  now(result("Updated with 4 additions and 2 removals")),
  now(tool("Bash", "pnpm test --run src/products")),
  now(result("12 passed (12)")),
  now(line()),
  now(say("Done. The product page now:")),
  now(plain(`${green("✓")} gives the image a descriptive alt text`)),
  now(plain(`${green("✓")} labels the quantity input`)),
  now(plain(`${green("✓")} keeps a focus ring on "Add to cart"`)),
  now(plain("[image] /tmp/acme-shop-shots/product-focus.png")),
  now(promptBox()),
];

const releaseNotes: Step[] = [
  now(header("claude", "acme-shop", "main")),
  now(user("Draft the 2.4 release notes from merged changes.")),
  now(line()),
  now(tool("Bash", "git log --oneline v2.3.0..main")),
  now(result("23 commits")),
  now(tool("Read", "CHANGELOG.md")),
  now(result("Read 112 lines")),
  now(line()),
  now(line(`${blue("?")} ${bold("Who are the notes for?")}`)),
  now(line(`  ${inverse(" 1 ")} Customers  ${gray("— what changed in the shop")}`)),
  now(line(`  ${gray(" 2 ")} Developers ${gray("— APIs and internals")}`)),
  now(line(`  ${gray(" 3 ")} Both, in two sections`)),
];

const rateLimiter: Step[] = [
  now(header("codex", "acme-api", "main")),
  now(user("Add a per-key rate limit to the API (100/min).")),
  now(line()),
  now(line(`${cyan("•")} ${bold("Explored")}`)),
  now(line(`  ${gray("└")} Read server.ts, middleware/auth.ts`)),
  now(line()),
  now(line(`${cyan("•")} ${bold("Added")} src/middleware/rateLimit.ts ${green("(+48)")}`)),
  now(line(`${cyan("•")} ${bold("Edited")} src/server.ts ${green("(+3")} ${red("-0)")}`)),
  now(line(`${cyan("•")} ${bold("Ran")} pnpm test`)),
  now(line(`  ${gray("└")} ${green("41 passed")}, ${red("1 failed")}: window reset`)),
  now(line()),
  after(400, spinner("Fixing the window reset…")),
];

/** What a session prints once its inbox request is answered (`true`: allowed). */
export const ANSWER_SCRIPTS: Record<string, (allowed: boolean) => Step[]> = {
  "s-rounding": (allowed) =>
    allowed
      ? [
          after(200, `\r${CSI}2K${line(green("  ✓ allowed"))}`),
          after(500, line(`${cyan("•")} ${bold("Ran")} pnpm vitest run src/lib`)),
          after(900, line(`  ${gray("└")} ${green("✓")} money.test.ts ${gray("(3 tests)")}`)),
          after(200, line(`    ${green("Tests  9 passed (9)")}`)),
          after(600, line()),
          after(200, line(`${cyan("•")} Fixed: roundCents now rounds half cents to even.`)),
          after(100, line(`  A 40-line cart totals the same as its receipt.`)),
          after(300, promptBox()),
        ]
      : [after(200, line(red("  ✗ denied"))), after(300, promptBox())],
  "s-notes": () => [
    after(200, line()),
    after(300, line(`${green("●")} ${bold("Write")}${gray("(")}docs/release-notes/2.4.md${gray(")")}`)),
    after(700, result("Wrote 38 lines")),
    after(300, say("Drafted the notes for customers: coupons,")),
    after(50, plain("faster product pages and fixed cart totals.")),
    after(300, promptBox()),
  ],
};

/** How a session ends its turn when the demo asks (see `controls.finishTurn`). */
export const FINISH_SCRIPTS: Record<string, Step[]> = {
  "s-coupons": [
    now(`\r${CSI}2K`),
    now(tool("Task", "Write coupon tests")),
    now(result("Done · 11 tool uses · 1m 41s")),
    now(tool("Task", "Check totals against the API contract")),
    now(result("Done · 8 tool uses · 1m 20s")),
    now(tool("Bash", "pnpm vitest run src/cart")),
    now(result("18 passed (18)")),
    now(line()),
    now(say("Coupons are in: model, totals, summary line and")),
    now(plain("tests. T5–T7 (API validation, the coupon field,")),
    now(plain("docs) are next in PLAN.md.")),
    now(promptBox()),
  ],
};

/** Each demo session's scrollback, by session id. */
export const SESSION_SCRIPTS: Record<string, Step[]> = {
  "s-coupons": coupons,
  "s-rounding": rounding,
  "s-a11y": accessibility,
  "s-notes": releaseNotes,
  "s-ratelimit": rateLimiter,
};

/** How a typed review or annotation shows up in the session's prompt (typed, not submitted). */
export function typedPrompt(text: string): string {
  const lines = text.split("\n");
  return lines.map((l, i) => (i === 0 ? l : `\r\n  ${l}`)).join("");
}

/** The dev server's output for the run of the sample shop. */
export const RUN_OUTPUT: Step[] = [
  now(gray("$ pnpm dev\r\n")),
  after(300, line()),
  after(200, line(`  ${green(bold("VITE"))} ${green("v6.0.3")}  ${gray("ready in")} ${bold("412")} ${gray("ms")}`)),
  after(50, line()),
  after(50, line(`  ${green("➜")}  ${bold("Local")}:   ${cyan("http://localhost:5173/")}`)),
  after(50, line(`  ${green("➜")}  ${gray("Network: use --host to expose")}`)),
  after(1200, line(`${gray("10:42:07")} ${cyan("[vite]")} page reload ${gray("src/products/ProductPage.tsx")}`)),
];
