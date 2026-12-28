import { useInfo } from "./useInfo";

export default function DemoBanner(){
    const { data } = useInfo();

    if (!data?.demo) return null;

    return <p role="status">Demo mode: this data is simulated.</p>;
}