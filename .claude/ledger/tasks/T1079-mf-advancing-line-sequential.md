---
id: T1079
title: WRITE ADVANCING on a LINE SEQUENTIAL file is refused in Micro Focus programs
short: MF：行顺序文件的 ADVANCING 被拒绝
state: dropped
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1079-line-sequential-advancing
branch: t1079-line-sequential-advancing
depends: [T0940]
claims: [crates/cobaltite-interp/src/files.rs]
progress: 0
batch: 295
---

## Brief

Found in T0940: ADVANCING on a LINE SEQUENTIAL file is refused in every Micro Focus program though HRLHLHPDFC0E describes it. Valid code refused. Read the page and its neighbours, the samples and the web; run, compiled and Java; rows and tests; guide in en, zh, ja.

## Log

- Nothing coded. Read so far, not yet weighed into cases:
  - COBOL for UNIX 5.0, `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/system-reference-2-54.htm`: a delimiter is written after every record; "ADVANCING phrases other than BEFORE 1 causes control characters in addition to the delimiter to be output". Not in our records.
  - HRLHLHPDFC0E: format 1 is for record and line sequential files; without ADVANCING usually as BEFORE ADVANCING 1.
  - COBOL 3.2 (`cobol-3.2-sun/file.1.html`, `cobol-3.2.20-dgux/file.html`): a line sequential file must not use BEFORE or AFTER.
  - Open: how many line feeds AFTER n puts. Left to search: other editions, samples, the web.
- The refusal is in `crates/cobaltite-ir/src/files.rs`, `write()`; rows FILES-209 to 211; UFI042 in `docs/evidence/micro-focus.md`.

## Time

- 2026-12-29 10:39 → 10:41 runtime-engineer
- 2026-12-29 10:45 → 2026-12-29 10:47 runtime-engineer

## Result

No code: a duplicate of T0921, defect 9 (T1064 is a third one). T0921 executes BEFORE n (n >= 1) and has AFTER, PAGE and 0 lines as the point UFI042, with rows FILES-209 to 211 and 353 to 369, the guide, and the search (reference/, vendor samples on GitHub, X-COBOL, web; docs/evidence/README.md#mf-line-sequential-advancing). My worktree has no change.

New for UFI042, not among the pages T0921 names: COBOL for UNIX 5.0, `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/system-reference-2-54.htm`, "Line Sequential Organization":

- "A record delimiter is written after every record", x"0A" on UNIX, x"0D0A" on DOS, Windows and OS/2.
- "Inclusion of ADVANCING phrases other than BEFORE 1 causes control characters in addition to the delimiter to be output."

What follows:

- The text of UFI042 and of its evidence ("nor whether the last line gets its end") is wrong for that edition: every record gets its delimiter.
- The value `as-printer` of `unguaranteed` (x"0D" after the text, no delimiter: FILES-366 to 369) contradicts the page. For AFTER PAGE the page and HRLHLHPDF205 (x"0C") give x"0C", text, delimiter.
- Still not told: how many x"0A" AFTER n puts before the text (n, or n - 1 as the delimiter before it has advanced one), the order of x"0C" and the delimiter for BEFORE PAGE, and 0 lines.
- COBOL 3.2 (`cobol-3.2-sun/file.1.html`, `cobol-3.2.20-dgux/file.html`): a line sequential file "must not use the BEFORE or AFTER clause in the WRITE statement". So "BEFORE n in every version" of T0921 does not hold for 3.2.

## Notes for others
- 2026-12-29 10:49 pm: dropped, a duplicate of T0921 (defect 9)
