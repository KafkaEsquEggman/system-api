import { useQuery } from "@tanstack/react-query";
import { fetchInfo } from "../../api/info";

export function useInfo() {
    return useQuery({
        queryKey: ["info"],   
        queryFn: fetchInfo,
        staleTime: Infinity
    });
}