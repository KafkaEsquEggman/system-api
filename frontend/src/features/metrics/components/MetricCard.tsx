interface MetricCardProps {
  title: string;
  value: string;
  detail?: string
}

export default function MetricCard({ title, value, detail }: MetricCardProps){
    return(
        <>
            <div className="rounded-xl border border-slate-800 bg-slate-900 p-5">
                <p className="text-sm text-slate-400">{title}</p>
                <p className="mt-2 text-2xl font-semibold tabular-nums">{value}</p>
                {detail && (<p className="text-sm text-slate-400">{detail}</p>)}
            </div>
        </>
    )
}