import type { Disk } from "@/src/api/metrics";
import { formatBytes } from "@/src/features/metrics/format";

const ALMOST_FULL_PERCENT = 90;

interface DiskPanelProps {
  disks: Disk[];
}

export default function DiskPanel({ disks }: DiskPanelProps) {
  if (disks.length === 0) return null;

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900 p-5">
      <h2 className="mb-4 text-sm text-slate-400">Disks</h2>

      <ul className="space-y-4">
        {disks.map((disk) => {
          const isAlmostFull = disk.used_percent >= ALMOST_FULL_PERCENT;

          return (
            <li key={disk.mount_point}>
              <div className="flex items-baseline justify-between gap-4 text-sm tabular-nums">
                <span className="truncate">{disk.mount_point}</span>
                <span className="shrink-0">
                  {disk.used_percent.toFixed(1)} %
                  <span className="ml-3 text-slate-400">
                    {formatBytes(disk.used_bytes)} / {formatBytes(disk.total_bytes)}
                  </span>
                </span>
              </div>

              <div className="mt-2 h-2 rounded-full bg-slate-800">
                <div
                  className={`h-2 rounded-full ${isAlmostFull ? "bg-amber-400" : "bg-emerald-400"}`}
                  style={{ width: `${disk.used_percent}%` }}
                />
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}