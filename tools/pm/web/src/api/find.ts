import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { get } from "./client";
import type { Category } from "./types";

export type Kind = "issue" | "task" | "page";
export interface Hit {
  /** `T1213`, `T1213-2`, or the path of a page. */
  id: string;
  title: string;
  state: string | null;
  category: Category | null;
  /** Of a page: where it stands in the tree. */
  place: string[];
  /** The heading above the line, or the id of the row. */
  heading: string | null;
  /** The best line; empty when only the title has the words. */
  text: string;
}
export interface Found {
  q: string;
  words: string[];
  groups: { kind: Kind; count: number; hits: Hit[] }[];
}

/** `kind`: only this group, and more of it. */
export const useFound = (q: string, kind: Kind | undefined) => {
  const path = `/api/find?${new URLSearchParams({ q, ...(kind ? { kind, most: "200" } : { most: "10" }) })}`;
  return useQuery({ queryKey: [path], queryFn: () => get<Found>(path), enabled: q !== "", placeholderData: keepPreviousData, staleTime: 10000 });
};
