---
id: T0998
title: Micro Focus - ORGANIZATION BINARY SEQUENTIAL is refused; RECORD DELIMITER is ignored
short: MF：BINARY SEQUENTIAL 等文件写法
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1060-exec-tabs
branch: t1060-t0998-on-files-294
depends: [T0958, T0921]
claims: [files of cobaltite-ir, runtime, Cobol.kg]
progress: 100
batch: 294
---

## Brief

BINARY SEQUENTIAL is valid and refused (FILES-367). RECORD DELIMITER IS LINE-SEQUENTIAL is ignored without a word, while HRLHLHPDF209 and GUID-C343BC7C disagree: search by release, then rule or registered point.

## Cases

BINARY SEQUENTIAL (1 to 23) and RECORD DELIMITER (24 to 40). Written from the pages and the decisions of the PM, no code yet. All ways share the IR (`files.rs`, `organizationClause`), so run, compiled and Java change together. Every row gets a program in `file_cases.txt` and a row in `design/cases/files.tsv`.

What the pages say:

- The picture HRLHLHDRMF02IMG (stored, spec `HRLHLHDRMF02IMG.ebnf`) draws `ORGANIZATION [IS] BINARY SEQUENTIAL`; its page HRLHLHDRMF01U904 (27 editions, 2.1 to 11.0), lhdrmf01 (Server Express 4.0 SP1 to 5.1, Net Express 5.0 and 5.1, Mainframe Express 3.0) and additional-topics-63 (COBOL 3.2, HP MPE/iX 5.0) have the same rule: as `ORGANIZATION IS SEQUENTIAL`, but with `RM"ANSI"` as `ORGANIZATION IS LINE SEQUENTIAL`.
- Plain `RM`, which sets SEQUENTIAL"LINE": compatibility-guide-102 (COBOL 3.2, table of RM) has "ORGANIZATION: BINARY SEQUENTIAL (sequential)", since 2.0, with no effect of the directive, and next to it "ORGANIZATION SEQUENTIAL treated as LINE SEQ" with C, "changes program behavior" (key: compatibility-guide-94). So BINARY SEQUENTIAL stays record sequential with `RM`, and with SEQUENTIAL"LINE", by which `RM` does it. fhdfed (Net Express 3.0) agrees for the qualifiers LINE and RECORD and does not name BINARY.

| id | Situation | Expected | Source | Now |
| --- | --- | --- | --- | --- |
| 1 | `ORGANIZATION IS BINARY SEQUENTIAL`; without IS | record sequential: `ab  c   ` without line ends | HRLHLHDRMF01U904; HRLHLHDRMF02IMG | refused (FILES-367) |
| 2 | `BINARY SEQUENTIAL` without ORGANIZATION | the same | HRLHLHPDF206IMG (6.0 on, drawn); before it as the grammar takes it | refused |
| 3 | releases: `MF:COBOL-3.2`, `MF:OC-4.1`, `MF:SX-4.0-SP2`, `MF:VC-2.1`, `MF:VC-5.0`, `MF:VC-6.0`, `MF` | the same in all | compatibility-guide-102 (since 2.0); HRLHLHDRMF01U904 | refused |
| 4a | `MF:LEVEL-1` to `LEVEL-3` | refused before anything runs; the message names the two pages: it came with language level 2.0 (COBOL/2 1.0), and level 3 ends with 1.5 | compatibility-guide-102; language-reference-81 (levels of the versions: compatibility-guide-84, -85) | refused |
| 4b | `MF:LEVEL-4` to `LEVEL-9` | as 1 | as 4a: MF(4) is COBOL/2 1.1, language level 2.1 | refused |
| 5 | `RM"ANSI"` with BINARY SEQUENTIAL | line sequential | HRLHLHDRMF01U904 | refused |
| 6 | `RM"ANSI"` with SEQUENTIAL and without ORGANIZATION | record sequential, unchanged | HRLHLHDRMF01U904; HRCDRHCDIR5R | runs |
| 7 | `RM` with BINARY SEQUENTIAL | record sequential | compatibility-guide-102; HRLHLHDRMF01U904 | refused |
| 8 | `RM` with SEQUENTIAL and without ORGANIZATION | line sequential, unchanged | HRCDRHCDIR5R; compatibility-guide-102 | runs |
| 9 | `SEQUENTIAL"LINE"` without RM, with BINARY SEQUENTIAL | record sequential, as 7 | compatibility-guide-102 with HRCDRHCDIR5R | refused |
| 10 | `SEQUENTIAL"ADVANCING"` with BINARY SEQUENTIAL | registered point (new code): refused by default and with `measured` (no source); `unguaranteed`: record sequential, with a warning | no page names the two together; searched: fhdfed, HRCDRHCDIR5X, compatibility-guide-102, HRLHLHDRMF01U904 | refused |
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
| 21 | GnuCOBOL | as SEQUENTIAL, unchanged | cobc 3.2 (FILES-366) | runs |
| 22 | IBM, ISO | unknown to the grammar, unchanged | grammar | refused |
| 23 | `check`, `check --for run`, graph (organization of the file), FLAG and strict mode | graph names the organization; the `known:` lines of the two specs stay | HRLHLHPDF206IMG, HRLHLHDRMF02IMG | to look at (`cobaltite-graph/src/data.rs:242`) |
| 24 | RECORD DELIMITER with any name, `MF:LEVEL-1` to `MF:VC-3.0` | no effect | "documentary only": HRLHLHPDF209 (2.1 to 3.0), lhpdf209, lrpdf2 | runs so |
| 25 | from `MF:VC-4.0` on: LINE-SEQUENTIAL with ORGANIZATION SEQUENTIAL, with and without IS | registered point (new code): refused by default and with `measured`; `unguaranteed`: no effect, as today, with a warning | HRLHLHPDF209 (4.0 to 11.0) against GUID-DE0AF376 | ignored without a word |
| 26 | the same without ORGANIZATION | the same point | as 25 | ignored without a word |
| 27 | the release before and the first: `MF:VC-3.0` and `MF:VC-4.0`; `MF`, `MF:VC-12.0`, `MF:LEVEL-19` | no effect; from 4.0 on the point | HRLHLHPDF209 of 3.0 and 4.0 | ignored |
| 28 | LINE-SEQUENTIAL with ORGANIZATION LINE SEQUENTIAL | line sequential, no point | both readings the same | runs |
| 29 | LINE-SEQUENTIAL where a directive makes the file line sequential (`RM`, `SEQUENTIAL"LINE"`; `RM"ANSI"` with BINARY SEQUENTIAL) | line sequential, no point | both readings the same | runs; the last refused |
| 30 | LINE-SEQUENTIAL with RECORD SEQUENTIAL or BINARY SEQUENTIAL, from 4.0 on | record sequential, no point: in format 1 only BINARY-SEQUENTIAL is more than documentary (our reading) | HRLHLHPDF209; GUID-DE0AF376 | runs; BINARY refused |
| 31 | LINE-SEQUENTIAL with `SEQUENTIAL"ADVANCING"`, from 4.0 on | the point of 25 | as 25 | ignored |
| 32 | BINARY-SEQUENTIAL with SEQUENTIAL, RECORD or BINARY SEQUENTIAL, or none, where the file is record sequential | record sequential, no point | both readings the same | runs; BINARY refused |
| 33 | BINARY-SEQUENTIAL with SEQUENTIAL or none under `RM` or `SEQUENTIAL"LINE"`, from 4.0 on | the point of 25; `unguaranteed`: no effect, so line sequential as today, with a warning | as 25 | line sequential, the clause ignored |
| 34 | BINARY-SEQUENTIAL with LINE SEQUENTIAL | line sequential, no point: in format 2 only LINE-SEQUENTIAL is more than documentary (our reading) | HRLHLHPDF209 | runs |
| 35 | STANDARD-1, another or a misspelt name | no effect at each release | HRLHLHPDF209; GUID-C343BC7C | runs |
| 36 | RECORD DELIMITER of a relative, indexed or sort file | as today, to look at in the grammar; no effect if taken | HRLHLHPDF209 | to look at |
| 37 | `DIALECT"RM"` | the directive stays refused, so COBCH1773 is not reached | HRCDRHCDIR2P; GUID-C343BC7C, GUID-6B4CFA02 | refused |
| 38 | the point in a program which never opens the file; two such files | refused before anything runs; each file is named | rule of the project | ignored |
| 39 | GnuCOBOL: LINE-SEQUENTIAL makes the file line sequential | unchanged | cobc 3.2 | runs |
| 40 | other dialects | unchanged | their grammar | runs |

Programs which run today and change:

- by BINARY SEQUENTIAL (1 to 23): none, as it is refused for Micro Focus everywhere;
- by RECORD DELIMITER (25 to 27, 31, 33): programs at 4.0 and later, so also at plain `MF`, stop by default. The guide (en, zh, ja) needs a tested example: write the kind of file in ORGANIZATION and take the clause out, or `--unspecified <code>=unguaranteed`.

Docs to correct with it: `national-dbcs.md:655` (en, zh, ja), "Only for GnuCOBOL ... makes a file LINE SEQUENTIAL".

Rows 4a, 4b and 33 are confirmed by the PM (2026-12-29); for row 4 this replaces the decision below.

## Log
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.
- 2026-12-29 07:05: case table of BINARY SEQUENTIAL written (runtime-engineer); compatibility-guide-102 settles plain RM.
- 2026-12-29 07:06: table completed with the decisions and the research; rows 4b and 33 to confirm.
- 2026-12-29 07:06: rows 4 and 33 confirmed and entered; the table is complete. Waits for T0957/T0958.
- 2026-12-29 09:19: implemented and written with tests and docs, only parsed by rustfmt. Points UFI053 (RECORD DELIMITER) and UFI054 (SEQUENTIAL"ADVANCING"); cases FILES-367, FILES-440 to FILES-469. BINARY-SEQUENTIAL with SEQUENTIAL"ADVANCING" is UFI053 too (as row 33). Built without T0921.
- 10:20 review 1 done: UFI053 cites GUID-C343BC7C, Unspecified.java in, rows FILES-479 to 483; FILES-360 to 368 renumbered to 470 to 478.
- 2026-12-29 12:48 PM: closed, in main with 4126d5f64.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 09:10 → 09:19 runtime-engineer
- 2026-12-29 09:22 → 10:20 runtime-engineer (T1060 and T0998 together)

## Result

Commit 4126d5f64 on 5b5bf9356; t0998.patch is the new one.


Patch /home/demo/.cobaltite/patches/batch294/t0998.patch, on t1060.patch (tree cfc828020). Not compiled, not tested: waits for a machine. There, first regenerate crates/cobaltite-java/src/Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1).

Research of the second half (docs/evidence/micro-focus.md#mf-record-delimiter), state left to the owner:
- Up to 3.0 documentary (HRLHLHPDF209), 2.3 on with DIALECT"RM": sets the file, conflict = ignored with COBCH1773 (GUID-C343BC7C, GUID-6B4CFA02).
- 4.0 to 13.0 without DIALECT"RM": HRLHLHPDF209 says it sets the file, GUID-DE0AF376 and sjz1742952238557 say it does not. Register a point for LINE-SEQUENTIAL with ORGANIZATION SEQUENTIAL or none; with ORGANIZATION LINE SEQUENTIAL nothing is open.
- national-dbcs.md says "Only for GnuCOBOL RECORD DELIMITER IS LINE-SEQUENTIAL makes a file LINE SEQUENTIAL": to correct.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
Row 4: at levels 1 to 9 BINARY SEQUENTIAL is refused, the message says that no book of these levels is at hand. Row 10 (with SEQUENTIAL"ADVANCING"): a registered point. RECORD DELIMITER IS LINE-SEQUENTIAL: by release as in Result; from 4.0 on without DIALECT"RM" a registered point.

## Confirmed (pm, 2026-12-29 07:06)
Row 4: runs at levels 4 to 9 (compatibility-guide-102, language-reference-81), refused at 1 to 3. Row 33: the same registered point as RECORD DELIMITER IS LINE-SEQUENTIAL.


## Review 1

Return, small; points under **T0998** in `tasks/T1060-exec-after-tab-columns.md`, last review.
