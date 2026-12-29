---
id: T1124
title: Root 5: which length of a group with OCCURS DEPENDING ON counts is a required argument of one function, in ir and Java
short: 根源：变长表长度各处各选
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer (a4fa61e1dd340653e)
worktree: /home/demo/Workspaces/koopa-rs-t1124-odo-length
branch: t1124-odo-length
depends: [T1122, T1069, T1105, T1106]
claims: [crates/cobaltite-ir/src/operands.rs, crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-ir/src/cics.rs, crates/cobaltite-ir/src/dli.rs, crates/cobaltite-interp/src/dli.rs, crates/cobaltite-native/src/dli.rs, crates/cobaltite-java/src, design/cases/tables-sort.tsv, design/tables-sort.md]
progress: 25
batch: 296
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 5. Joins T1114, the DLI line of found.md, and T1000.

- Holds T1114 (its file has rows and pages).

- Holds T1000 (its file has rows and pages).

## Log
- 2026-12-29 13:52 stopped for the return of T1122. Only read so far, no code, no rows. Places in cobaltite-ir: operands.rs `place`, `target`/`received`, `passed_whole`, `initialized`, `changed`; cics.rs `cics_option`, `cics_target`; dli.rs `dli_area`; about 70 callers. Wrong by reading: DLI LOG FROM, KEYS, KEYFEEDBACK without a length take the maximum (cobaltite-description/src/dli/exec/command.rs:149, 227, 445). To check: calls.rs:809 (RETURNING takes the maximum by HRLHLHPDF620S007 but clears only `cut`, not `slides`, so not with ODOSLIDE and an item behind); CICS and DLI with an explicit LENGTH and a count outside the table stop; a receiver of MF with ODOSLIDE, count inside and an item behind: HRLHLHPDF40F says the maximum without the condition of IBM (`received` takes today's). Right by reading: CALL BY CONTENT (HRLHLHDPF602), INVOKE arguments, ADDRESS OF.
- 2026-12-29 14:10 step 1, not ended; no row written yet. By reading, wrong: EXEC DLI LOG FROM, KEYS and KEYFEEDBACK without a length take the maximum (description/src/dli/exec/command.rs:149, 227, 445; DL/I takes that of now); EXEC CICS and EXEC DLI with a LENGTH stop on a count outside the table, though the length does not need it. To settle: MF ODOSLIDE, count inside, an item behind: MOVE to the group takes the length of now, HRLHLHPDF40F says the maximum without IBM's exception (LR 6.4 p. 206), and the ODOSLIDE pages looked at say nothing of it; RETURNING (calls.rs:809, objects.rs:1277) clears `cut`, not `slides`; INSPECT of such a group. No test found yet for: UNSTRING DELIMITER IN, ACCEPT, XML/JSON GENERATE, RECEIVE/SEND, PERFORM section, INVOKE, DEBUG-CONTENTS, report SOURCE, lengths of EXEC CICS.
- 2026-12-29 14:15 step 1 done, uncommitted in the worktree: TABLE-580 to 617 (38 rows: 9 defect, 24 no-test, 5 unsettled) and design/tables-sort.md. By reading; design_cases not run (needs cargo). The columns and page editions were checked by a script.
  - Seen with the old binary of 2026-12-29 00:53: MOVE CORRESPONDING to a group with its count in it gives [4ABzzz] for [4ABCDE], MF and IBM (`corresponding` in ir/statements.rs uses `place_in`, never `received`); ODOSLIDE and an item behind, MOVE to the group gives `4AB   ZZ`.
  - Settled: (1) ODOSLIDE with an item behind the group: greatest length for MF; HRLHLHPDF40F and HRCDRHCDIR18 (ANS85) have no exception, only IBM p. 206 has. (2) RETURNING: HRLHLHPDF620S007, greatest; calls.rs:809 leaves `slides`; INVOKE uses the storage of the item, no defect found. (3) INSPECT: its page says "as if it were a sending data item" for the length: today's is right.
  - Open (no page): KEYFEEDBACK with the count inside; an explicit length with a count outside its limits (CICS, DL/I); a DL/I segment longer than the part by the count without SEGLENGTH. GnuCOBOL MOVE CORRESPONDING: to be measured with cobc.
  - Slices of step 2: A `place(node, Length)` in ir with Sent, Received, Whole, Initialized, bare `place` private, all callers moved, no change of results; B the wrong ones of ir: CORRESPONDING, `is_followed` for MF with ODOSLIDE, `slides` at RETURNING; C DL/I `area_size` in interp and native; D Java: one function for the length; E tests for the no-test rows, each way; F ODOOSVS of T1000 as one more source of the count (rows MDV).

## Time
- 2026-12-29 14:16 → (open) runtime-engineer (step 2)
- 2026-12-29 14:11 → 2026-12-29 14:15 runtime-engineer (step 1)
- 2026-12-29 14:05 → 2026-12-29 14:10 runtime-engineer (T1122 between)
- 2026-12-29 13:50 → 2026-12-29 13:52 runtime-engineer

## Result

## Notes for others

## Review 1 (RETURN)

T1124 table review (TABLE-580 to 617): RETURN, small. No wrong expected result in the 9 defect rows; four rows need a condition, their bytes or their basis. By reading, plus trials with main's binary of 00:53; cobc not run.
1. 580, 582-585 are supported (HRLHLHPDF40F; HRLHLHPDF620S007 for 585). 586-588: no DL/I page tells the default length; it is inferred from the COBOL sending/outside rule (LR 6.4 p. 205). Say "inferred" in the rows. IMS p. 337 says only that KEYLENGTH and SEGLENGTH are optional. C4 M2 R2 G1 U3
2. 581, also 601, 603, 605: true only with nothing behind the group. LR p. 206: followed by a nonsubordinate item, "the actual length" is used. Add the condition and an IBM MOVE CORRESPONDING row with an item behind: a fix that always takes the greatest would overwrite it. That sentence stands right after the one on CALL BY REFERENCE; we apply it to MOVE too (trial: item behind kept), so say that this is our reading. C8 M4 R4 G2 U6
3. 582-585: give the exact bytes of the group AND of the item behind it, for a new count that is smaller, equal and larger. Running ODOSLIDE programs change here, so docs/using/occurs-count.md (3 languages) needs old, new and what to do. C8 M3 R3 G2 U7
4. Settled points: all three agree with the pages. HRCDRHCDIR18 is the ANS85 page, so cite it as "ANS85, the default". NOANS85 is refused (MDR-325), so no row is needed.
5. 606 is Micro Focus only. IBM XML/JSON GENERATE sets the greatest length today (trial), but p. 206 does not list them, the same argument by which 599 takes today's length. Add an IBM row: either the general receiving rule of p. 205 decides, or it is unsettled. C5 M2 R2 G1 U3
6. Missing, I found no row: EXEC SQL host variables that are or contain such a group, in and out (run and Java). C7 M3 R4 G3 U8
7. Missing: arguments of functions other than LENGTH. REVERSE goes by the count today (trial), no row pins it. C5 M2 R3 G2 U4
8. Missing: receiver with one count inside and one outside (operands.rs refuses it: needs a row and a test at its place); count in the outer group while only the subgroup is moved; IBM OCCURS UNBOUNDED, always the actual length (p. 206). C5 M3 R2 G2 U4
9. Missing: SORT/MERGE USING and GIVING with such records; MOVE CORRESPONDING with ODOSLIDE and an item behind, and with the group as sender. C6 M2 R3 G2 U5
10. Already covered, no new rows: WRITE/REWRITE/RELEASE FROM 340-344 and 353-362, READ/RETURN INTO 345-346, UNSTRING INTO 348, SORT of a table 319, JSON/XML FROM (JOD), CICS without LENGTH 594-596.
11. 592: measure with cobc 3.2 before slice B, since B changes the shared CORRESPONDING path and GC could change unnoticed. C5 M2 R2 G1 U2
Before the code: 2, 3, 6, 11. The others can go in with their slice.
