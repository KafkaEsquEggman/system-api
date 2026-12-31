export function formatUptime(secs: number): string{
    const d = Math.floor(secs / (3600 * 24))
    const h = Math.floor((secs % (3600 * 24)) / 3600)
    const m = Math.floor((secs % 3600) / 60)
    const s = Math.floor(secs % 60)

    return `${d}d ${h}h ${m}m ${s}s`;
}

export function formatBytes(bytes: number): string{
    if (bytes === 0) return "0 B";

    const units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    const index = Math.floor(Math.log(bytes) / Math.log(1024));

    const value = bytes / Math.pow(1024, index);

    return `${value.toFixed(1)} ${units[index]}`;
}

export function formatSpeed(bytesPerSec: number): string {
    return `${formatBytes(bytesPerSec)}/s`;
}