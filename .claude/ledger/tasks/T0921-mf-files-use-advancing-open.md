---
id: T0921
title: Micro Focus - USE ON INPUT/OUTPUT/I-O/EXTEND, WRITE ADVANCING of line sequential files, status of OPEN OUTPUT of a folder, compiled RELATIVE KEY without VALUE
short: MF 文件声明部分与写入
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0921-mf-file-declaratives
branch: t0921-mf-file-declaratives
depends: [T0894, T0920]
claims: []
size: M
estimate_h: 6
progress: 95
started: 2026-12-29 04:17
updated: 2026-12-29 06:44
commits: [c2f7b4ab8, 02ff8ca15]
actual_min: 131
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defects 5, 6, 8 and 9.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

Rows of design/cases/files.tsv (programs: apps/cobaltite-cli/tests/file_cases.txt).

| Defect | Rows | Result |
| --- | --- | --- |
| 5, OPEN OUTPUT and folders | 037, 039, 336-343 | 9/021, 9/009; four organizations, with and without FILE STATUS |
| 6, RELATIVE KEY in sequential access, compiled | 088, 241 | as run |
| 8, USE for a mode | 179-184, 344-352 | X3.23-1985 VII-51 and X-34: modes, two files, folder, nested programs |
| 9, WRITE ADVANCING of line sequential | 210, 353-360 | BEFORE n executed; an item which is 0 ends the run |
| 9, the same, not told | 209, 211, 361-365 | point UFI042, refused by default |
| 9, the same, accepted | 366-369 | UFI042=unguaranteed: bytes of a line advancing file |

Claims to correct with the code: design/files.md, compatibility (README, execution), semantic-rules, unspecified-behaviour, inventory; new guide docs/using/files.md.

## Time

- 2026-12-29 04:17 → 2026-12-29 04:20 runtime-engineer (paused for T0920)
- 2026-12-29 04:35 → 2026-12-29 04:46 runtime-engineer (mostly on T0920)
- 2026-12-29 04:47 → 2026-12-29 06:44 runtime-engineer

## Log

- 2026-12-29 04:46 runtime-engineer: branch at e195c1028; 8d9ca8c77 is still to be merged in. L2 switch read (Visual COBOL Hub 7.0, Visual Studio 2019 7.0, Server Express 5.1 WP2): files "written using a WRITE ... AFTER ADVANCING statement" are read rightly with +L2, whose terminator is x"0A" on UNIX and x"0D0A" on Windows; the bytes written are not given. Examples: no program with WRITE ... AFTER or BEFORE in the kept pages, in personal-cobol-1.1 (95 files) or in oracle/procobol-samples (searched as text). Still to read: public samples of the vendor, COBSOFT. Then rows and code.

- 2026-12-29 04:20 runtime-engineer: read only, no code yet. USE for a mode: X3.23-1985 VII-51 GR 5 b to e settles it (URR014 value "no"). WRITE ADVANCING of line sequential: BEFORE n (n >= 1) is settled by HRLHLHPDFC0E (record, then n line ends); the bytes of AFTER, PAGE and 0 are not told in reference/ (search script scratchpad/t0921/find.py). Next: the L2 run-time switch page (docs.rocketsoftware.com, "files written using a WRITE ... AFTER ADVANCING statement"), not yet read. Searched: docs.rocketsoftware.com (en, ja), Yahoo! JAPAN: nothing on the bytes; Bing and DuckDuckGo gave no readable results.

- 2026-12-29 05:09 runtime-engineer: batch292 merged (1692256d4). Vendor samples on GitHub and X-COBOL read: no evidence of the bytes of AFTER, PAGE and 0 -> point UFI042, search in docs/evidence/README.md#mf-line-sequential-advancing. URR014 and URR015 retired: X3.23-1985 VII-51 and X-34 settle them (X-34 read in the PDF). Code, 34 new rows, docs in three languages and the guide page written; first tests run on i-08c0835d41f384824.

- 2026-12-29 06:41 runtime-engineer: c2f7b4ab8 (code, tests, docs) and 02ff8ca15 (merge of batch292 at 3f53c385f). On i-08c0835d41f384824, merged tree: rules, interp and java whole, cli file_cases, compile, unspecified, rules: 3059 passed, 0 failed; runtime 221 passed. `cargo check --workspace --tests` without warnings. Precheck of 02ff8ca15 against 3f53c385f: ok (all six steps).

## Result

- Defect 5: OPEN OUTPUT of a Micro Focus program in a folder which is not there gives 9/009 (before: 30), of a folder 9/021 (before: 37); run, compiled, Java. OPEN I-O and EXTEND in a missing folder are rows 282 and 283 (T0947).
- Defect 6: compiled programs do not read the RELATIVE KEY item in sequential access.
- Defect 8: USE for INPUT, OUTPUT, I-O, EXTEND by X3.23-1985 VII-51 and X-34. URR014 and URR015 are retired; a setting which names one stops with a message.
- Defect 9: WRITE BEFORE ADVANCING n of a line sequential file (HRLHLHPDFC0E). AFTER, PAGE and 0 lines: point UFI042, refused by default, `unguaranteed` writes them as a line advancing file. Search: docs/evidence/README.md#mf-line-sequential-advancing.
- Guide: docs/using/files.md (en, zh, ja), its examples run by `files_as_the_guide_tells`. Rows FILES-336 to 369 are new.
- Open: the books disagree on error 021: recoverable in the Japanese contents of Enterprise Developer 6.0 to 11.0, fatal in the English ones (7.0, 8.0, 12.0) and in Server Express. 9/021 rests on emrunt; the docs state the conflict.

## Added by the PM

From "Review 1" of T0894: points 18 (REWRITE of a line sequential record by a shorter one is stopped, HRLHLHPDFB05 format 1 and U908 call it successful: a valid program), 19 (by a longer one), 12 (065: a part record at the end of the file is 9/018, not 04), 9 (037: editions; OPEN INPUT, I-O, EXTEND in a folder which is not there).
