interface LiveIndicatorProps {
    isLive: boolean
}

export default function LiveIndicator ( { isLive }:LiveIndicatorProps ) {
    return(
        <div className={`size-2 rounded-full ${isLive ? "bg-emerald-400" : "bg-amber-400"}`}/>
    )
}