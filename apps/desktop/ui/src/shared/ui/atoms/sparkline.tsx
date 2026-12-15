interface SparklineProps {
  points: readonly number[];
  /** The value the line reaches the top at, unless it peaks higher (then its peak). */
  scale: number;
  width?: number;
  height?: number;
  className?: string | undefined;
}

/** A tiny line of recent values. Decorative: the figures are next to it. */
export function Sparkline({ points, scale, width = 64, height = 16, className }: SparklineProps) {
  if (points.length < 2) return <svg aria-hidden width={width} height={height} className={className} />;
  const top = Math.max(scale, ...points);
  const step = width / (points.length - 1);
  const line = points
    .map((point, index) => `${(index * step).toFixed(1)},${(height - 1 - (point / top) * (height - 2)).toFixed(1)}`)
    .join(" ");
  return (
    <svg aria-hidden width={width} height={height} viewBox={`0 0 ${width} ${height}`} className={className}>
      <polyline points={line} fill="none" stroke="currentColor" strokeWidth={1.25} strokeLinejoin="round" />
    </svg>
  );
}
