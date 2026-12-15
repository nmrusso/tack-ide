/**
 * Regenerates the site's media from the demo (`pnpm capture` at the repo root): stills of every
 * feature (PNG, 2× scale) and the key flows (MP4 + GIF), written to `site/media/`, plus `SHOTS.md`
 * listing them. Headless Chromium only (Playwright's cached browser): no window opens, and the real
 * app and its data are never touched.
 *
 *   pnpm capture                 everything
 *   pnpm capture overview diff   only the shots whose name contains one of the words
 *   pnpm capture --stills | --flows
 */
import { mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { chromium } from "playwright-core";
import { encodeFlow, optimizePng, webpCopy } from "./encode.ts";
import { Driver, Recorder, serveDemo, UI_ROOT } from "./harness.ts";
import { FLOWS, STILLS, type Flow, type Still } from "./shots.ts";

const OUT = path.resolve(UI_ROOT, "../../../site/media");
const VIEWPORT = { width: 1600, height: 1000 };

const args = process.argv.slice(2);
const words = args.filter((a) => !a.startsWith("--"));
const only = (name: string) => words.length === 0 || words.some((w) => name.includes(w));
const doStills = !args.includes("--flows");
const doFlows = !args.includes("--stills");

const kb = (bytes: number) => `${String(Math.round(bytes / 1024))} KB`;

async function main(): Promise<void> {
  mkdirSync(OUT, { recursive: true });
  const { server, url } = await serveDemo();
  // No WebGL: xterm falls back to its DOM renderer, which draws crisply at 2× scale headless.
  const browser = await chromium.launch({ headless: true, args: ["--disable-webgl", "--disable-webgl2"] });
  const failures: string[] = [];
  try {
    if (doStills) {
      for (const still of STILLS.filter((s) => only(s.name))) {
        try {
          await captureStill(still);
        } catch (error) {
          failures.push(still.name);
          console.error(`✗ ${still.name}: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
    }
    if (doFlows) {
      for (const flow of FLOWS.filter((f) => only(f.name))) {
        try {
          await captureFlow(flow);
        } catch (error) {
          failures.push(flow.name);
          console.error(`✗ ${flow.name}: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
    }
  } finally {
    await browser.close();
    await server.close();
  }
  writeShotList();
  if (failures.length > 0) {
    console.error(`failed: ${failures.join(", ")}`);
    process.exitCode = 1;
  }

  async function captureStill(still: Still): Promise<void> {
    const d = await Driver.open(browser, url + (still.query ?? ""), { ...(still.viewport ?? VIEWPORT), scale: still.scale ?? 2 });
    try {
      await d.wait(900);
      await still.run(d);
      await d.hidePointer();
      await d.wait(400);
      const file = path.join(OUT, `${still.name}.png`);
      await d.page.screenshot({ path: file, animations: "disabled", caret: "initial" });
      console.log(`✓ ${still.name}.png ${kb(optimizePng(file))} · .webp ${kb(webpCopy(file))}`);
    } finally {
      await d.close();
    }
  }

  async function captureFlow(flow: Flow): Promise<void> {
    const viewport = flow.viewport ?? VIEWPORT;
    const scale = flow.scale ?? 1;
    const d = await Driver.open(browser, url + (flow.query ?? ""), { ...viewport, scale });
    try {
      await d.wait(900);
      await flow.setup(d);
      const recorder = new Recorder(d.page);
      await recorder.start(scale);
      await flow.run(d);
      const list = await recorder.stop(path.join(tmpdir(), "tack-ide-capture", flow.name), flow.loop ? 2.5 : 1.5);
      const sizes = encodeFlow(list, path.join(OUT, flow.name), flow.gif, flow.loop);
      const extra = [sizes.gif === null ? "" : ` · .gif ${kb(sizes.gif)}`, sizes.poster === null ? "" : ` · .webp ${kb(sizes.poster)}`].join("");
      console.log(`✓ ${flow.name}.mp4 ${kb(sizes.mp4)} · .webm ${kb(sizes.webm)}${extra}`);
    } finally {
      await d.close();
    }
  }
}

/** `SHOTS.md`: every file in `site/media/` with what it shows and how it is made. */
function writeShotList(): void {
  const present = new Set(readdirSync(OUT));
  const size = (file: string) => (present.has(file) ? kb(statSync(path.join(OUT, file)).size) : "missing");
  const lines = [
    "# Site media",
    "",
    "Screenshots and short recordings of Tack IDE for the project page. Everything here is",
    "generated from the app's **demo mode** (the real UI over a scripted fake backend with an invented",
    "sample project, `acme-shop`); no real data, people or projects appear.",
    "",
    "Regenerate everything with `pnpm capture` at the repo root (or `pnpm capture <name>` for some).",
    "See `apps/desktop/ui/scripts/capture/` (scenarios in `shots.ts`) and `apps/desktop/ui/demo/`.",
    "",
    "The page (`site/index.html`) takes its \"Download for Linux\" link from the `RELEASES_URL` constant at",
    "the top of the file (see `site/README.md`).",
    "",
    `Stills are PNG (with a WebP copy for the page) at ${String(VIEWPORT.width)}×${String(VIEWPORT.height)} CSS px and 2× scale, or 1280×800 at 2.5×`,
    "(the UI reads larger) for the hero and the panel close-ups. Flows are MP4 (H.264) and WebM (VP9) at",
    "the recorded size, and GIF: 1200 px wide at 12 fps for the key flows, 960 px at 10 fps for the short ones.",
    "The hero loop is recorded at 1280×800 and 1.5× scale, fades in and out, has a WebP poster and no GIF.",
    "",
    "## Flows",
    "",
    "| File | Shows | Size |",
    "| --- | --- | --- |",
    ...FLOWS.flatMap((f) => [
      `| \`${f.name}.webm\` | **${f.title}.** ${f.shows} | ${size(`${f.name}.webm`)} |`,
      `| \`${f.name}.mp4\` | Same flow, MP4. | ${size(`${f.name}.mp4`)} |`,
      f.gif ? `| \`${f.name}.gif\` | Same flow, GIF. | ${size(`${f.name}.gif`)} |` : `| \`${f.name}.webp\` | Its poster (the last moment before the fade). | ${size(`${f.name}.webp`)} |`,
    ]),
    "",
    "## Stills",
    "",
    "| File | Shows | Size |",
    "| --- | --- | --- |",
    ...STILLS.flatMap((s) => [
      `| \`${s.name}.png\` | **${s.title}.** ${s.shows} | ${size(`${s.name}.png`)} |`,
      `| \`${s.name}.webp\` | Same still, WebP (what the page uses). | ${size(`${s.name}.webp`)} |`,
    ]),
    "",
  ];
  writeFileSync(path.join(OUT, "SHOTS.md"), lines.join("\n"));
}

await main();
