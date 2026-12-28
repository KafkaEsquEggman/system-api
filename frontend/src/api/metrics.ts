export type Metrics = {
    cpu_percent: number;
    memory_used_bytes: number,
    memory_total_bytes: number,
    memory_percent: number,
    uptime_secs: number,
    temperature_celsius: number | null,
};

export async function fetchMetrics(): Promise<Metrics> {
  const res = await fetch("/api/metrics");

  if (!res.ok){
    throw new Error("Error recieving the metrics")
  }

  return res.json();
}