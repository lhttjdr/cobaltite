// Maps backend char offsets (Unicode scalar values over the raw text) to
// CodeMirror document positions (UTF-16 code units, with every line break,
// including "\r\n", counted as one position) and back.

export interface OffsetMap {
  toDoc(charOffset: number): number;
  toChar(docPos: number): number;
}

const identity: OffsetMap = { toDoc: (c) => c, toChar: (d) => d };

export function makeOffsetMap(text: string): OffsetMap {
  if (!/[\r\uD800-\uDFFF]/.test(text)) return identity;

  // docPos[charIndex], monotonic non-decreasing; one extra entry for the end.
  const positions: number[] = [];
  let pos = 0;
  let i = 0; // UTF-16 index into text
  while (i < text.length) {
    const code = text.codePointAt(i)!;
    positions.push(pos);
    if (code === 0x0d && text.charCodeAt(i + 1) === 0x0a) {
      positions.push(pos); // the "\n" of "\r\n" merges into the same break
      pos += 1;
      i += 2;
    } else if (code > 0xffff) {
      pos += 2;
      i += 2;
    } else {
      pos += 1;
      i += 1;
    }
  }
  positions.push(pos);
  const doc = Uint32Array.from(positions);

  return {
    toDoc(c) {
      if (c <= 0) return 0;
      return c >= doc.length ? doc[doc.length - 1] : doc[c];
    },
    toChar(d) {
      // Largest char index whose doc position is <= d.
      let lo = 0;
      let hi = doc.length - 1;
      while (lo < hi) {
        const mid = (lo + hi + 1) >> 1;
        if (doc[mid] <= d) lo = mid;
        else hi = mid - 1;
      }
      return lo;
    },
  };
}
