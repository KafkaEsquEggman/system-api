export type Metrics = {
    cpu_percent: number;
    memory_used_bytes: number,
    memory_total_bytes: number,
    memory_percent: number,
    uptime_secs: number,
    temperature_celsius: number | null,
    disks: Disk[],
    network: Network | null, 
};

export type Disk = {
    mount_point: string,
    used_bytes: number,
    total_bytes: number,
    used_percent: number,
}

export type Network = {
    received_bytes_per_sec: number,
    sent_bytes_per_sec: number,
}

export async function fetchMetrics(): Promise<Metrics> {
  const res = await fetch("/api/metrics");

  if (!res.ok){
    throw new Error("Error recieving the metrics")
  }

  return res.json();
}