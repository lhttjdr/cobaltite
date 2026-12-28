---
id: T0998
title: Micro Focus - ORGANIZATION BINARY SEQUENTIAL is refused; RECORD DELIMITER is ignored
short: MF：BINARY SEQUENTIAL 等文件写法
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0958, T0921]
claims: [files of cobaltite-ir, runtime, Cobol.kg]
progress: 0
batch: 294
---

## Brief

BINARY SEQUENTIAL is valid and refused (FILES-343). RECORD DELIMITER IS LINE-SEQUENTIAL is ignored without a word, while HRLHLHPDF209 and GUID-C343BC7C disagree: search by release, then rule or registered point.

## Cases

BINARY SEQUENTIAL only; the half of RECORD DELIMITER waits for the research. Written from the pages, no code yet. All ways share the IR (`files.rs`, `organizationClause`), so run, compiled and Java change together. Every row gets a program in `file_cases.txt` and a row in `design/cases/files.tsv`.

What the pages say:

- The picture HRLHLHDRMF02IMG (stored, spec `HRLHLHDRMF02IMG.ebnf`) draws `ORGANIZATION [IS] BINARY SEQUENTIAL`; its page HRLHLHDRMF01U904 (27 editions, 2.1 to 11.0), lhdrmf01 (Server Express 4.0 SP1 to 5.1, Net Express 5.0 and 5.1, Mainframe Express 3.0) and additional-topics-63 (COBOL 3.2, HP MPE/iX 5.0) have the same rule: as `ORGANIZATION IS SEQUENTIAL`, but with `RM"ANSI"` as `ORGANIZATION IS LINE SEQUENTIAL`.
- Plain `RM`, which sets SEQUENTIAL"LINE": compatibility-guide-102 (COBOL 3.2, table of RM) has "ORGANIZATION: BINARY SEQUENTIAL (sequential)", since 2.0, with no effect of the directive, and next to it "ORGANIZATION SEQUENTIAL treated as LINE SEQ" with C, "changes program behavior" (key: compatibility-guide-94). So BINARY SEQUENTIAL stays record sequential with `RM`, and with SEQUENTIAL"LINE", by which `RM` does it. fhdfed (Net Express 3.0) agrees for the qualifiers LINE and RECORD and does not name BINARY.

| id | Situation | Expected | Source | Now |
| --- | --- | --- | --- | --- |
| 1 | `ORGANIZATION IS BINARY SEQUENTIAL`; without IS | record sequential: `ab  c   ` without line ends | HRLHLHDRMF01U904; HRLHLHDRMF02IMG | refused (FILES-343) |
| 2 | `BINARY SEQUENTIAL` without ORGANIZATION | the same | HRLHLHPDF206IMG (6.0 on, drawn); before it as the grammar takes it | refused |
| 3 | releases: `MF:COBOL-3.2`, `MF:OC-4.1`, `MF:SX-4.0-SP2`, `MF:VC-2.1`, `MF:VC-5.0`, `MF:VC-6.0`, `MF` | the same in all | compatibility-guide-102 (since 2.0); HRLHLHDRMF01U904 | refused |
| 4 | `MF:LEVEL-1` to `LEVEL-9` | to decide: the book gives version 2.0, not the level which it is; the grammar takes it at each | compatibility-guide-102 | refused |
| 5 | `RM"ANSI"` with BINARY SEQUENTIAL | line sequential | HRLHLHDRMF01U904 | refused |
| 6 | `RM"ANSI"` with SEQUENTIAL and without ORGANIZATION | record sequential, unchanged | HRLHLHDRMF01U904; HRCDRHCDIR5R | runs |
| 7 | `RM` with BINARY SEQUENTIAL | record sequential | compatibility-guide-102; HRLHLHDRMF01U904 | refused |
| 8 | `RM` with SEQUENTIAL and without ORGANIZATION | line sequential, unchanged | HRCDRHCDIR5R; compatibility-guide-102 | runs |
| 9 | `SEQUENTIAL"LINE"` without RM, with BINARY SEQUENTIAL | record sequential, as 7 | compatibility-guide-102 with HRCDRHCDIR5R | refused |
| 10 | `SEQUENTIAL"ADVANCING"` with BINARY SEQUENTIAL | open: record sequential by the same reading, but no page names the two together | fhdfed; HRCDRHCDIR5X | refused |
| 11 | `SEQUENTIAL"RECORD"` | as 1 | HRCDRHCDIR5X | refused |
| 12 | `SEQUENTIAL"ANSI"` | the directive stays refused | HRCDRHCDIR5X | refused |
| 13 | order: `RM"ANSI" NORM`, `RM RM"ANSI"`, `RM"ANSI" SEQUENTIAL"RECORD"` | as 1; as 5; as 5, as the rule names RM"ANSI" and not the directive which it sets | HRLHLHDRMF01U904; HRCDRHCDIR5R | refused |
| 14 | `DIALECT"RM"` | the directive stays refused | HRCDRHCDIR2P | refused |
| 15 | `ASSIGN TO PRINTER`, `LINE ADVANCING` with BINARY SEQUENTIAL | as with SEQUENTIAL | HRLHLHDRMF01U904; prdevc | refused |
| 16 | `ASSIGN TO KEYBOARD` or `DISPLAY` with a name, with BINARY SEQUENTIAL | as with SEQUENTIAL: UFI029 where the pages disagree | HRLHLHPDF209; prdevc | refused |
| 17 | records of several lengths, `RECORD VARYING`, `RECORDING MODE V` | as with SEQUENTIAL; with RM"ANSI" as LINE SEQUENTIAL | HRLHLHDRMF01U904 | refused |
| 18 | `OPEN I-O` with `REWRITE`; `EXTEND`; `EXTERNAL`, also with SEQUENTIAL in the other program | as with SEQUENTIAL | HRLHLHDRMF01U904 | refused |
| 19 | a sort file (SD) with BINARY SEQUENTIAL; `USING` and `GIVING` files with it | as with SEQUENTIAL | HRLHLHDRMF01U904 | refused |
| 20 | BINARY before RELATIVE or INDEXED | refused before anything runs: no page has it | HRLHLHPDF206IMG (sequential only) | to look at |
| 21 | GnuCOBOL | as SEQUENTIAL, unchanged | cobc 3.2 (FILES-342) | runs |
| 22 | IBM, ISO | unknown to the grammar, unchanged | grammar | refused |
| 23 | `check`, `check --for run`, graph (organization of the file), FLAG and strict mode | graph names the organization; the `known:` lines of the two specs stay | HRLHLHPDF206IMG, HRLHLHDRMF02IMG | to look at (`cobaltite-graph/src/data.rs:242`) |
| 24 | RECORD DELIMITER BINARY-SEQUENTIAL or LINE-SEQUENTIAL with BINARY SEQUENTIAL | waits for the research | HRLHLHPDF209; GUID-C343BC7C | ignored |

Programs which run today and change: none by rows 1 to 23, as BINARY SEQUENTIAL is refused for Micro Focus everywhere.

To decide: row 4 (accept at each level, or find the level of version 2.0) and row 10 (record sequential, or a registered point).

## Log
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.
- 2026-12-29: case table of BINARY SEQUENTIAL written (runtime-engineer); compatibility-guide-102 settles plain RM.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)

## Result

Research of the second half (docs/evidence/micro-focus.md#mf-record-delimiter), state left to the owner:
- Up to 3.0 documentary (HRLHLHPDF209), 2.3 on with DIALECT"RM": sets the file, conflict = ignored with COBCH1773 (GUID-C343BC7C, GUID-6B4CFA02).
- 4.0 to 13.0 without DIALECT"RM": HRLHLHPDF209 says it sets the file, GUID-DE0AF376 and sjz1742952238557 say it does not. Register a point for LINE-SEQUENTIAL with ORGANIZATION SEQUENTIAL or none; with ORGANIZATION LINE SEQUENTIAL nothing is open.
- national-dbcs.md says "Only for GnuCOBOL RECORD DELIMITER IS LINE-SEQUENTIAL makes a file LINE SEQUENTIAL": to correct.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
Row 4: at levels 1 to 9 BINARY SEQUENTIAL is refused, the message says that no book of these levels is at hand. Row 10 (with SEQUENTIAL"ADVANCING"): a registered point. RECORD DELIMITER IS LINE-SEQUENTIAL: by release as in Result; from 4.0 on without DIALECT"RM" a registered point.
