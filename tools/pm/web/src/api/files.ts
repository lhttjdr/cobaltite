import { useQuery } from "@tanstack/react-query";
import { get } from "./client";
import type { Commit, FileText } from "./links";

/** What the address of a file has beside its line; all of it goes to the server. */
export type FileAt = { path?: string; rev?: string; of?: string; tree?: string };

/** A part of a file: at most 2,000 lines, from line `from` on. */
export function useFile({ path, rev, of, tree }: FileAt, from: number) {
  const query = new URLSearchParams(Object.entries({ path, rev, of, tree, from: String(from) }).filter((e): e is [string, string] => !!e[1]));
  const address = `/api/file?${query}`;
  return useQuery({ queryKey: [address], queryFn: () => get<FileText>(address), retry: 1 });
}

export const useCommit = (sha: string) => {
  const address = `/api/commit/${encodeURIComponent(sha)}`;
  return useQuery({ queryKey: [address], queryFn: () => get<Commit>(address), staleTime: Infinity, retry: 1 });
};
