import { useInfo } from "./useInfo";

export default function DemoBanner(){
    const { data } = useInfo();

    if (!data?.demo) return null;

    return (
        <p
            role="status"
            className="rounded-lg border border-sky-900 bg-sky-950 px-4 py-2 text-sm text-sky-200"
        >
            Demo mode: this data is simulated.
        </p>
    );
}