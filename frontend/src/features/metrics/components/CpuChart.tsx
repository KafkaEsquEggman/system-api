import { ResponsiveContainer, LineChart, Line, XAxis, YAxis } from "recharts";
import type { MetricsPoint } from "../useMetricsStream";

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
                    />
                <YAxis domain={[0,100]} width="auto"/>
                <Line dataKey="cpu" type="monotone" isAnimationActive={false} dot={false}>
                </Line>
            </LineChart>
        </ResponsiveContainer>

    )
}