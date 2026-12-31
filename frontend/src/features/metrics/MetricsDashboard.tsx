import MetricCard from "@/src/features/metrics/components/MetricCard"
import { useMetrics } from "@/src/features/metrics/useMetrics"
import { useMetricsStream } from "./useMetricsStream";
import { formatUptime, formatBytes } from "./format"
import CpuChart from "@/src/features/metrics/components/CpuChart";
import DemoBanner from "@/src/features/info/DemoBanner";
import LiveIndicator from "@/src/features/metrics/components/LiveIndicator";
import TalaiaLogo from "@/src/assets/logo/logo-fons-fosc.svg"
import DiskPanel from "@/src/features/metrics/components/DiskPanel";
import NetworkPanel from "@/src/features/metrics/components/NetworkPanel";

export default function MetricsDashboard() {
    const { data, isPending } = useMetrics();
    const { isLive, history} = useMetricsStream();

    if (isPending) return <p>Loading...</p>;
    if (!data) return <p>Error connecting to server</p>;

    const formattedUsedRam = formatBytes(data.memory_used_bytes);
    const formattedTotalRam = formatBytes(data.memory_total_bytes);
    const formattedUptime = formatUptime(data.uptime_secs);

    return (
        <div className="space-y-6">
            <header className="flex items-center justify-between">
                <h1><img src={TalaiaLogo} alt="Talaia" className="h-10 w-auto"/></h1>
                <div className="flex items-center gap-2">
                    <LiveIndicator isLive={isLive}/>
                    {isLive ? <p>Live</p> : <p>Reconnecting...</p>}
                 </div>
            </header>
            <DemoBanner/>

            <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
                <MetricCard 
                    title="CPU" 
                    value={`${data.cpu_percent.toFixed(1)} %`} 
                />
                <MetricCard 
                    title="Memory" 
                    value={`${data.memory_percent.toFixed(1)} %`}
                    detail = {`${formattedUsedRam} / ${formattedTotalRam}`}
                />
                <MetricCard 
                    title="Temperature" 
                    value={data.temperature_celsius === null ? 'no data' : `${data.temperature_celsius.toFixed(1)} °C`}
                />
                <MetricCard
                    title="Uptime"
                    value={formattedUptime}
                />
            </div>
            <DiskPanel disks={data.disks} />
            <NetworkPanel network={data.network} />
            <div className="rounded-xl border border-slate-800 bg-slate-900 p-5">
                <h2 className="mb-4 text-sm text-slate-400">CPU, last minute</h2>
                <CpuChart history={history}/>
            </div>
        
        </div>
    );
}