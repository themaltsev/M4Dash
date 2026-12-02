export function summarizeSamples(values: readonly number[]) {
  const clean = values.filter(Number.isFinite);
  if (!clean.length) return null;
  return {
    min: Math.min(...clean),
    avg: clean.reduce((sum, value) => sum + value / clean.length, 0),
    max: Math.max(...clean),
  };
}
