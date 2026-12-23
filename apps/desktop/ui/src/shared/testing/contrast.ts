/** Colors as tests measure them: sRGB channels from 0 to 1, and the WCAG 2 contrast between two. */
import { hexChannels } from "@/shared/lib/contrast";

export { contrast } from "@/shared/lib/contrast";

/** Gamma-encoded sRGB (clipped to the gamut) of an oklch color. */
function fromOklch(lightness: number, chroma: number, hue: number): number[] {
  const a = chroma * Math.cos((hue * Math.PI) / 180);
  const b = chroma * Math.sin((hue * Math.PI) / 180);
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ].map((v) => {
    const c = Math.min(1, Math.max(0, v));
    return c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055;
  });
}

/** An opaque color as a stylesheet writes it (`oklch(L C H)` or `#rrggbb`), as sRGB. */
export function srgbOf(color: string): number[] {
  const oklch = /^oklch\(([\d.]+)\s+([\d.]+)\s+([\d.]+)\)$/.exec(color.trim());
  if (oklch) return fromOklch(Number(oklch[1]), Number(oklch[2]), Number(oklch[3]));
  const hex = color.trim().length === 7 ? hexChannels(color) : null;
  if (hex) return hex;
  throw new Error(`not an opaque oklch() or #rrggbb color: ${color}`);
}

/** `color` at `alpha` over `surface` (a tinted chip such as `bg-warning/15`). */
export const tint = (color: number[], alpha: number, surface: number[]): number[] =>
  color.map((c, i) => c * alpha + (surface[i] ?? 0) * (1 - alpha));
