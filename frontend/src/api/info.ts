export type Info = {
    demo: boolean
};

export async function fetchInfo(): Promise<Info> {
  const res = await fetch("/api/info");

  if (!res.ok){
    throw new Error("Error recieving the info")
  }

  return res.json();
}