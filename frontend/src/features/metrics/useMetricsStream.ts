import { useQueryClient } from "@tanstack/react-query";
import { useState, useEffect } from "react"
import type { Metrics } from "../../api/metrics";

const TIMEOUT_MILISECONDS = 5000;
const HISTORY_MS = 60_000;

export type MetricsPoint = {
    time: number,
    cpu: number
}

export function useMetricsStream(): { isLive: boolean, history: MetricsPoint[] }  {
    const queryClient = useQueryClient();
    const [isLive, setIsLive] = useState(false);
    const [history, setHistory] = useState<MetricsPoint[]>([]);

    useEffect(() => {
        let source: EventSource;
        let watchdog: number;

        function connect() {
            source = new EventSource("/api/stream");
            resetWatchdog();
            source.onmessage = (event) => {
                const data: Metrics = JSON.parse(event.data)
                queryClient.setQueryData(["metrics"], data)

                const point: MetricsPoint = { time: Date.now(), cpu: data.cpu_percent };
                setHistory((prev) => [
                    ...prev.filter((p) => p.time > point.time - HISTORY_MS), 
                    point
                ]);

                setIsLive(true)
                resetWatchdog();
            };
        }

        function resetWatchdog() {
            window.clearTimeout(watchdog);
            watchdog = window.setTimeout(() => {
                setIsLive(false);
                source.close();
                connect();
            }, TIMEOUT_MILISECONDS)
        }

        connect();
        return () => {
            source.close();
            window.clearTimeout(watchdog);
        };
    }, [queryClient]);

    return { isLive, history };
}