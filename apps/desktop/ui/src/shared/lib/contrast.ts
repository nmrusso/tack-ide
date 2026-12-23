/** WCAG 2 contrast ratio of two colors given as sRGB channels from 0 to 1. */
export function contrast(x: readonly number[], y: readonly number[]): number {
  const luminance = (rgb: readonly number[]) => {
    const [r = 0, g = 0, b = 0] = rgb.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [high, low] = [luminance(x), luminance(y)].sort((p, q) => q - p);
  return ((high ?? 0) + 0.05) / ((low ?? 0) + 0.05);
}

/** The sRGB channels of a `#rrggbb` color (an alpha after them is left out), or `null` when it is not one. */
export function hexChannels(color: string): number[] | null {
  const hex = /^#([\da-f]{2})([\da-f]{2})([\da-f]{2})(?:[\da-f]{2})?$/i.exec(color.trim());
  return hex?.slice(1).map((channel) => parseInt(channel, 16) / 255) ?? null;
}
