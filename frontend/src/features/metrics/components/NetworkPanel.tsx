import type { Network } from "@/src/api/metrics";
import { formatSpeed } from "../format";

interface NetworkPanelProps {
    network: Network | null;
}

export default function NetworkPanel({ network } : NetworkPanelProps){
    return (
        <div className="rounded-xl border border-slate-800 bg-slate-900 p-5">
              <h2 className="mb-4 text-sm text-slate-400">Network</h2>

                {network === null ? (
                <p className="text-sm text-slate-400">no data</p>
                ) : (
                <dl className="grid grid-cols-2 gap-4">
                    <div>
                        <dt className="text-sm text-slate-400">↓ Download</dt>
                        <dd className="mt-1 text-2xl font-semibold tabular-nums">
                            {formatSpeed(network.received_bytes_per_sec)}
                        </dd>
                    </div>
                    <div>
                        <dt className="text-sm text-slate-400">↑ Upload</dt>
                        <dd className="mt-1 text-2xl font-semibold tabular-nums">
                            {formatSpeed(network.sent_bytes_per_sec)}
                        </dd>
                    </div>
                </dl>
                )}
            </div>
    )
}