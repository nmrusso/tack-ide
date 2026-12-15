/**
 * Turns a recorded flow (frames + ffmpeg concat list) into an MP4 (H.264, full size) and an optimized
 * GIF (palettegen/paletteuse, smaller and at a lower frame rate), and re-encodes stills losslessly.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, renameSync, statSync, unlinkSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";

/** `$FFMPEG`, else `ffmpeg` on the PATH, else `~/.local/bin/ffmpeg`. */
function ffmpegBinary(): string {
  const fromEnv = process.env.FFMPEG;
  if (fromEnv) return fromEnv;
  try {
    execFileSync("ffmpeg", ["-version"], { stdio: "ignore" });
    return "ffmpeg";
  } catch {
    const local = path.join(homedir(), ".local/bin/ffmpeg");
    if (existsSync(local)) return local;
    throw new Error("ffmpeg not found: install it or set FFMPEG");
  }
}

const FFMPEG = ffmpegBinary();

function ffmpeg(args: string[]): void {
  execFileSync(FFMPEG, ["-hide_banner", "-loglevel", "error", "-y", ...args], { stdio: "inherit" });
}

export interface GifOptions {
  /** Width of the GIF in pixels (height follows). */
  width: number;
  fps: number;
  /** Colors of the palette (fewer: smaller file). */
  colors: number;
}

/** Seconds a fade lasts at each end of a loop. */
const FADE = 0.5;

/** The recording's length in seconds, from the concat list's durations. */
function listDuration(list: string): number {
  return readFileSync(list, "utf8")
    .split("\n")
    .filter((line) => line.startsWith("duration "))
    .reduce((sum, line) => sum + Number(line.slice("duration ".length)), 0);
}

/**
 * MP4 (H.264, for Safari) and WebM (VP9, for browsers without H.264, like Chromium builds) at the
 * recorded size; GIF scaled to `gif.width` (none when `null`). A `loop` fades in from and out to the
 * page's background, and gets a WebP poster of its last moment before the fade. Returns the sizes in bytes.
 */
export function encodeFlow(
  list: string,
  out: string,
  gif: GifOptions | null,
  loop = false,
): { mp4: number; webm: number; gif: number | null; poster: number | null } {
  const mp4 = `${out}.mp4`;
  const webm = `${out}.webm`;
  const gifFile = `${out}.gif`;
  const poster = `${out}.webp`;
  const duration = listDuration(list);
  const fades = loop ? `,fade=t=in:st=0:d=${String(FADE)},fade=t=out:st=${(duration - FADE).toFixed(3)}:d=${String(FADE)}` : "";
  ffmpeg([
    "-f", "concat", "-safe", "0", "-i", list,
    "-vf", `fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2${fades},format=yuv420p`,
    "-c:v", "libx264", "-preset", "slow", "-crf", "22", "-tune", "stillimage",
    "-movflags", "+faststart", "-an", mp4,
  ]);
  if (gif) {
    const filter = [
      `fps=${String(gif.fps)},scale=${String(gif.width)}:-1:flags=lanczos,split[a][b]`,
      `[a]palettegen=max_colors=${String(gif.colors)}:stats_mode=diff[p]`,
      "[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle",
    ].join(";");
    ffmpeg(["-i", mp4, "-filter_complex", filter, "-loop", "0", gifFile]);
  }
  ffmpeg(["-i", mp4, "-c:v", "libvpx-vp9", "-crf", "36", "-b:v", "0", "-row-mt", "1", "-deadline", "good", "-cpu-used", "2", "-an", webm]);
  if (loop) {
    const at = Math.max(0, duration - FADE - 0.3).toFixed(3);
    ffmpeg(["-ss", at, "-i", mp4, "-frames:v", "1", "-c:v", "libwebp", "-quality", "90", poster]);
  }
  return {
    mp4: statSync(mp4).size,
    webm: statSync(webm).size,
    gif: gif ? statSync(gifFile).size : null,
    poster: loop ? statSync(poster).size : null,
  };
}

/** Re-encodes a PNG with the best predictor (lossless, usually a bit smaller). */
export function optimizePng(file: string): number {
  const tmp = `${file}.tmp.png`;
  ffmpeg(["-i", file, "-pred", "mixed", "-compression_level", "9", tmp]);
  if (statSync(tmp).size < statSync(file).size) renameSync(tmp, file);
  else unlinkSync(tmp);
  return statSync(file).size;
}

/** A WebP copy of a still next to it (lossy, quality 90): what the page shows; the PNG stays for docs. */
export function webpCopy(file: string): number {
  const out = file.replace(/\.png$/, ".webp");
  ffmpeg(["-i", file, "-c:v", "libwebp", "-quality", "90", "-compression_level", "6", out]);
  return statSync(out).size;
}
