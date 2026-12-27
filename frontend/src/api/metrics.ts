export type Metrics = {
    cpu_percent: number;
  // la resta de camps. Option<f32> → number | null
    memory_used_bytes: number,
    memory_total_bytes: number,
    memory_percent: number,
    uptime_secs: number,
    temperature_celsius: number | null,
};

export async function fetchMetrics(): Promise<Metrics> {
  const res = await fetch("/api/metrics");

  if (!res.ok){
    throw new Error("Error al rebre les metriques")
  }

  return res.json();
}