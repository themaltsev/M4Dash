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
