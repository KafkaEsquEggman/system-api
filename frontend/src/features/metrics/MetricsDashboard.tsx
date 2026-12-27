import MetricCard from "./components/MetricCard"
import { useMetrics } from "./useMetrics"
import { formatUptime, bytesToGib } from "./format"

export default function MetricsDashboard() {
    const { data, isPending, isError } = useMetrics();




    if (isPending) return <p>Loading...</p>;
    if (isError) return <p>Error connecting to server</p>;

    const formattedUsedRam = bytesToGib(data.memory_used_bytes);
    const formattedTotalRam = bytesToGib(data.memory_total_bytes);
    const formattedUptime = formatUptime(data.uptime_secs);

    return (
        <div>
            <MetricCard 
                title="CPU" 
                value={`${data.cpu_percent.toFixed(1)} %`} 
            />
            <MetricCard 
                title="Ram" 
                value={`${formattedUsedRam.toFixed(1)} / ${formattedTotalRam.toFixed(1)} GB - ${data.memory_percent.toFixed(1)} %`}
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
    );
}