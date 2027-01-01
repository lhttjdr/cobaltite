---
id: T1404
title: "Micro Focus 9.0: new reserved words as names, and ASSIGN TO a word declared nowhere"
short: "Micro Focus 9.0：新保留字当名字用、ASSIGN 到未声明的词时，提示要说清楚"
state: running
updated: 2027-01-01 13:52
priority: high
size: S
estimate_h: 5
owner: task-investigator
depends: [T1402]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
actual_min: 24
progress: 10
---

## Brief

- studies/T1401.md rows 5 and list 2; tasks 3 and 4 of its section 7. D2: a warning in run, check and lint without --strict; the misleading "TO is not defined" names the reserved word. D1: search for what 9.0 does (release notes, published results); if a page or a result refuses, it stays refused with a message which says so and names the way out; if nothing is found, the file of that name with a warning, as at 2.3 U2. D3: `p::a` stays refused, the message names the note of 9.0.

## Log
- 2027-01-01 13:28 task-investigator: started study (loop 0); read T1401 study, word tables, strict-mode docs; reproduced reserved words with devbox binary.
- 2027-01-01 13:42 task-investigator: study written in studies/T1404.md (86 lines): 8 new reserved words (ALLOCATE FREE JSON END-JSON 19, JSON-CODE 19 JSON-STATUS 20 DECLARE 21, POINTER-32 22), 31 dropped; D2 warning only under strict today (dialects.rs:2228-2242, parser.rs:900); "TO is not defined" from resolve.rs:1836-1840 / lower.rs:3632-3634; D1 search found 9.0 pages (eci1743705375553, gyz1743705106074, pdh1743705022000_1) + 5.0/unnamed VC results (SF bugs/669, thread 0f5164db51: spaces -> OPEN INPUT 35), no 9.0 refusal; D3 message resolve.rs:511; tried run/check/lint/java at 2.3 U2, 5.0, 6.0, 8.0, 9.0, 10.0, 12.0 with devbox binary. Progress 100% of loop 0 (study deliverable).

- 2027-01-01 13:58 pm: decisions on studies/T1404.md: D2 (b) the 8 new reserved words of 9.0 (levels 19-22: ALLOCATE FREE JSON END-JSON JSON-CODE JSON-STATUS DECLARE POINTER-32); a warning without --strict in run, check and lint naming the word and how the page says to remove the reservation (REMOVE/MFLEVEL); the undefined-name message changes only for these 8 words (says it is a reserved word of Micro Focus 9.0 and how to keep the name); Java and compiled too where they name the word; defined_names extended (DECLARE local, FUNCTION-ID, REPORT, OO names). D1 (a) ASSIGN TO a word declared nowhere at 9.0 stays refused (UFI027) with a message citing the 9.0 pages (compiler creates PIC X(255), the program must set it) and naming the ways out (a literal, a declared item, EXTERNAL); 2.3 U2 stays as it is (opens the file). D3 only dereference_level; wording cites What's New 9.0. T1218 stays separate. Rows: RAD-089 onwards. Order: T1402 (pushed in 311) first.
- 2027-01-01 13:52 feasibility-checker: study checked and passed (studies/T1404.md section 9, binding points B1-B9). Devbox binary of main (9.0 with `--rules MF`) and reading of main/batch311: A2 warning without strict exits 0 in run/check/lint/java (bad-byte warning), strict unchanged; A3 three parser call sites (Options + GrammarParser/PreprocessingParser), dialect available without strict; A4 refuted (10 missing name positions, node names confirmed; defined_names also read by detect.rs:506); A5 ASSIGN ways out run at 9.0 and `$SET REMOVE`/`MFLEVEL"18"` work; A8/A10 proved (p::a one message in run/check/lint/java; UFI027 in check --for run/java/compile, graph text-only); B1: `MOVE FREE TO X` reports `TO is not defined` and TO is not one of the 8, so the FREE-verb rule must be stated; pages cited are not in reference/ (editions.tsv). Open: A6, A7 (pool down; nothing compiled/golden).

## Time
- 2027-01-01 13:26 → 2027-01-01 13:42 task-investigator (16 min)
- 2027-01-01 13:44 → 2027-01-01 13:52 feasibility-checker (8 min)

## Result

Study: `studies/T1404.md` (86 lines), sections 1-8; search record list in it for `docs/evidence/README.md`. No product code changed.

Key facts:
- New reserved words at 9.0 vs 2.3 U2: ALLOCATE, FREE, JSON, END-JSON (level 19), JSON-CODE (19), JSON-STATUS (20), DECLARE (21), POINTER-32 (22); 31 no longer reserved (incl. FIXED at 9.0). Pages HRLHLHARES01U005 (9.0, 2.3 U2, 6.0, 8.0), HRCDRHCDIR4E, Cumulative Changes 12.0 p. 138.
- Without `--strict` no reserved-word warning (dialect.check only under strict: parser.rs:900, backend/parser.rs:379/506); JSON/DECLARE/END-JSON/JSON-CODE/JSON-STATUS/POINTER-32 as data names run; FREE/ALLOCATE break into bare MOVE + FREE/ALLOCATE and give "TO is not defined" (semantics/resolve.rs:1836-1840, ir/lower.rs:3632-3634) / "not supported: MOVE". `defined_names` (dialects.rs:4410-4441) misses DECLARE local, FUNCTION-ID, REPORT and OO names.
- ASSIGN 9.0: pages (HRCDRHCDIR1D 9.0 default DYNAMIC = data name/literal; HRLHLHPDF209 en gyz1743705106074; Dynamic Filename Assignment eci1743705375553: compiler creates PIC X(255), program must set before OPEN) and published results (SF bugs/669, 2020-08-19, Visual COBOL 5.0: Total Messages 0, OPEN INPUT status 35; SF thread 0f5164db51, 2022-04-06: implicit item is SPACE -> 35). No page/result refuses the program; no 9.0-specific result; no page says what an unset item holds. Today 9.0 refuses UFI027; 2.3 U1/U2/6.0 open the file (PRT004); literal, declared item+MOVE and EXTERNAL are working ways out at 9.0.
- `p::a`: message `resolve.rs:511` "came with 10.0, level 23 (Cumulative Changes 12.0, p. 32)" for all three pointer forms at MF <=9.0; 9.0 note is What's New `GUID-66AAEFB6`/Cumulative p. 36.
- Decisions in section 8 (D2 scope/wording; D1 options a-d after search; D3 scope; row range and T1218). Slice cut: S1 3h, S2 2-3h, S3 0.5-1h; no row range in row-ids.md for T1404.

## Notes for others
- PM: no row range is assigned to T1404 in row-ids.md; the designer needs one.
- T1218 (todo) overlaps D1 through UFI027's unguaranteed value (spaces -> 35); settle together or first.
- Search record list is in studies/T1404.md section 2 for docs/evidence/README.md (no new reference/ files were added; pages are in /tmp/T1404/).
