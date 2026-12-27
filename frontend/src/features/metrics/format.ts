export function formatUptime(secs: number): string{
    const d = Math.floor(secs / (3600 * 24))
    const h = Math.floor((secs % (3600 * 24)) / 3600)
    const m = Math.floor((secs % 3600) / 60)
    const s = Math.floor(secs % 60)

    return `${d}d ${h}h ${m}m ${s}s`;
}

export function bytesToGib(ram: number): number{
    return (ram / (1000 * 1000 * 1000))
}