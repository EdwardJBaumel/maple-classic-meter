import type { RateSample } from "../types";

interface SparklineProps {
  samples: RateSample[];
  height?: number;
}

export function Sparkline({ samples, height = 42 }: SparklineProps) {
  const width = 320;
  if (samples.length < 2) {
    return (
      <div className="sparkline-empty" style={{ height }}>
        Collecting rate samples...
      </div>
    );
  }

  const values = samples.map((s) => s.exp_per_hr);
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = Math.max(max - min, 1);

  const points = values.map((v, idx) => {
    const x = (idx / (values.length - 1)) * width;
    const y = height - 4 - ((v - min) / span) * (height - 8);
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });

  const area = `0,${height} ${points.join(" ")} ${width},${height}`;

  return (
    <svg
      className="sparkline-svg"
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      aria-label="Rolling EXP per hour trend"
    >
      <defs>
        <linearGradient id="expFill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="var(--accent-gold)" stopOpacity="0.28" />
          <stop offset="100%" stopColor="var(--accent-gold)" stopOpacity="0.0" />
        </linearGradient>
      </defs>
      <polygon points={area} fill="url(#expFill)" />
      <polyline
        fill="none"
        stroke="var(--accent-gold)"
        strokeWidth="1.75"
        strokeLinejoin="round"
        strokeLinecap="round"
        points={points.join(" ")}
      />
    </svg>
  );
}
