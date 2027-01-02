/** The words of a text which may lead somewhere (studies/T1297-file-links.md). What they mean is asked at `GET /api/resolve`; the server
 *  answers [] for those which mean nothing, so this may find too much, but not too little. */
export interface Candidate {
  word: string;
  index: number;
}

const ENDS = "rs|java|py|md|tsv|toml|kg|sh|cbl|cob|cobol|copy|cpy|pco|log|txt|tsx?|mjs|js|json|jsonl|sql|css|html?|c|h|yml|yaml|svg|png|xml|jcl|dat|lock|service|timer|patch|diff|args";
const LINES = String.raw`(?::\d+(?:\s?[-–]\s?\d+|(?:,\d+)+)?)?`;
const PATTERN = new RegExp(
  [
    String.raw`https?:\/\/[^\s<>()"'` + "`" + String.raw`]+`, // passed over: a path in an address is none of ours
    String.raw`(?<![\w.~/…-])(?!\*)(?:~?\/|(?:\.{1,2}\/)+)?(?:[\w.*@+-]|…)*(?:\/(?:[\w.*@+-]|…)+)*(?:\.|…)(?:${ENDS})(?![\w-]|\.\w)${LINES}`,
    String.raw`(?<![\w.-])[TB]\d{3,6}(?:[-.]\d{1,2})?(?![\w]|-\w)`,
    String.raw`(?<![\w-])[A-Z]{2,12}-\d{2,5}[a-z]?(?![\w-])`,
    String.raw`(?<![\w./-])[0-9a-f]{7,40}(?![\w-]|\.\w)`,
  ].join("|"),
  "g",
);

/** In their order; none lies in another. A word which stands twice is there twice: ask for it once. */
export function candidates(text: string): Candidate[] {
  const found: Candidate[] = [];
  for (const m of text.matchAll(PATTERN)) {
    const word = m[0];
    // Seven digits alone are a number, a date or a size.
    if (!/^https?:/.test(word) && !/^\d+$/.test(word)) found.push({ word, index: m.index });
  }
  return found;
}
