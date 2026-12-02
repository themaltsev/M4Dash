export function summarizeSamples(values: readonly number[]) {
  const clean = values.filter(Number.isFinite);
  if (!clean.length) return null;
  return {
    min: Math.min(...clean),
    avg: clean.reduce((sum, value) => sum + value / clean.length, 0),
    max: Math.max(...clean),
  };
}

// Display rounded values consistently even when floating-point averages
// are fractionally below or above an integer. Do not round the samples.
const compactNumber = new Intl.NumberFormat("ru-RU", { minimumFractionDigits: 0, maximumFractionDigits: 1 });
export function formatChartNumber(value: unknown): string {
  return typeof value === "number" && Number.isFinite(value) ? compactNumber.format(value) : "—";
}

/** Snap pointer movement to an actual sample, never an interpolated value. */
export function sampleFraction(fraction: number, count: number): number | null {
  if (!Number.isFinite(fraction) || !Number.isInteger(count) || count < 1) return null;
  if (count === 1) return 0;
  return Math.round(Math.max(0, Math.min(1, fraction)) * (count - 1)) / (count - 1);
}
