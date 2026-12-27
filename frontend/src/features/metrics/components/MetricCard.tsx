interface MetricCardProps {
  title: string;
  value: string;
}

export default function MetricCard({ title, value }: MetricCardProps){
    return(
        <>
            <div>
                <p>{title}</p>
                <p>{value}</p>
            </div>
        </>
    )
}