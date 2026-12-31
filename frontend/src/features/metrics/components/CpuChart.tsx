import { ResponsiveContainer, LineChart, Line, XAxis, YAxis } from "recharts";
import type { MetricsPoint } from "@/src/features/metrics/useMetricsStream";

interface CpuChartProps {
  history: MetricsPoint[];
}

export default function CpuChart({ history }: CpuChartProps){
    return(

        <ResponsiveContainer height={240}>
            <LineChart      
                data={history}
                margin={{
                    top: 20,
                    right: 0,
                    left: 0,
                    bottom: 0,
                }}>
                <XAxis   
                    dataKey="time"
                    type="number"
                    domain={["dataMin", "dataMax"]}
                    tickFormatter={(t) => new Date(t).toLocaleTimeString()} 
                    stroke="#94a3b8"
                    fontSize={12}
                    minTickGap={40}
                    />
                <YAxis 
                    domain={[0,100]} 
                    width={40} 
                    stroke="#94a3b8"
                    fontSize={12}
                    unit="%"
                />
                <Line 
                    dataKey="cpu" 
                    type="monotone" 
                    isAnimationActive={false} 
                    dot={false} 
                    stroke="#34d399" 
                    strokeWidth={2}
                />
            </LineChart>
        </ResponsiveContainer>

    )
}