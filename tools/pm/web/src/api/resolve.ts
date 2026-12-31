import { useSyncExternalStore } from "react";
import { get } from "./client";
import type { Resolved, Target } from "./links";

const NONE: Target[] = [];
const FRESH = 60_000;
type Known = { targets: Target[]; at: number };

/** All words which stand on the screen are asked for together, and each only once a minute. */
const known = new Map<string, Known>();
const wanted = new Map<string, Set<string>>();
const listeners = new Set<() => void>();
let timer: ReturnType<typeof setTimeout> | undefined;
const key = (word: string, of: string) => `${of} ${word}`;

async function ask() {
  timer = undefined;
  const all = [...wanted];
  wanted.clear();
  for (const [of, words] of all) {
    const list = [...words];
    for (let n = 0; n < list.length; n += 100) {
      const part = list.slice(n, n + 100);
      const query = new URLSearchParams([...(of ? [["of", of]] : []), ...part.map((w) => ["w", w])]);
      // Without an answer the words stay as they are, and are asked for again when the text is drawn anew.
      const answer = await get<Resolved>(`/api/resolve?${query}`).catch(() => null);
      for (const w of part) known.set(key(w, of), { targets: answer?.words[w] ?? known.get(key(w, of))?.targets ?? NONE, at: answer ? Date.now() : 0 });
      for (const l of listeners) l();
    }
  }
}

function want(word: string, of: string) {
  const have = known.get(key(word, of));
  if (have && (Date.now() - have.at < FRESH || have.at === 0)) return;
  if (have) have.at = Date.now();
  wanted.set(of, (wanted.get(of) ?? new Set()).add(word));
  timer ??= setTimeout(ask, 20);
}

const listen = (l: () => void) => {
  listeners.add(l);
  return () => void listeners.delete(l);
};

export function useTargets(word: string, of: string): Target[] {
  return useSyncExternalStore(listen, () => {
    want(word, of);
    return known.get(key(word, of))?.targets ?? NONE;
  });
}

/** For the tests: nothing is known. */
export const forget = () => known.clear();
