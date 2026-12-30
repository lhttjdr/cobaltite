---
id: T1195
title: "Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK"
short: "Micro Focus：语句之间的 $SET 被拒绝"
state: running
priority: high
size: M
estimate_h: 5
depends: [T1149, T1150]
claims: []
branch: t1195-set
worktree: ../koopa-rs-t1195-set
batch: 304
progress: 45
updated: 2026-12-30 20:27
---

## Brief

studies/found-2026-12-30.md section 2, No. 9.

## Log
- 2026-12-30 18:41 task-investigator: Study written: 52 directives with any, 9 not by place. REMAINDER and RETRYLOCK by the page, SWITCH-TYPE with a decision; 4 slices, 5 h. studies/T1195.md, selfcheck/T1195-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 20:06 feasibility-checker: review 1 answered, eb93c35d9: REMAINDER"1" stays for Server Express, every late form named in the guide, SYNC from 12.0 and seven others from 11.0 on.
- 2026-12-30 20:12 engineer: code started in t1195-set c917c3a22; no pool today, code checked by reading and local-run.sh.
- 2026-12-30 20:26 engineer: STOPPED at the RETRYLOCK rule of the design (back to loop 1). `RecordLocks` is compared as a whole between the programs which have one EXTERNAL file (`OnePath::also` one_path.rs 971, `is_shared_as` connection.rs 627, `locksRecords.contains` CobolFile.java 843; more than one kind is refused). `lets_retry` set for every file is another value where one program has FILE STATUS (up to 2.3, SX) or FILE STATUS, USE and RM (from 2.3 U1) and the other has not, also without any RETRYLOCK. Those programs run today and would stop. Proof: selfcheck/T1195-logs/code-external-locks.log (v23 and rm run; v23r and rmr, which differ in just this value, are refused).
- 2026-12-30 20:26 engineer: two gaps of the guide text, selfcheck/T1195-logs/code-late-more.log: METHODDEFAULT"REFERENCE" (P18) is not in the three lists; a late REMAINDER"1" also stops at MF:LEVEL-11, which stands for SX-2.2.
- 2026-12-30 20:26 engineer: written in t1195-set, NOT committed, NOT compiled, no test yet (copy: ~/.cobaltite/scratch-moved/T1195/code/partial.patch): REMAINDER by statement in ir, interp, llvm, native, java; SWITCH-TYPE by its uses; the 68 entries and REMAINDER of SX in MF.toml; `never` in general. RUNTIME-ENCODING has the plain entry (P21). RETRYLOCK is untouched and refuses as on main. local-run.sh check was queued from 20:21 to 20:26 and never began. Progress 45: 3 of 4 rules written, no rows, no docs.
- 2026-12-30 20:27 engineer: PM: RETRYLOCK is cut out as T1282 (way A); the other three rules go on.

## Affected

- A late directive which has to stand first and changes nothing ran without a word and stops now (list and message in `selfcheck/T1195-guide.md`). What to do: move the line before IDENTIFICATION DIVISION, or take it out.
- One of 19 directives which cannot be in `$SET`: `check` has a remark, `lint` a warning, so its status is 1. What to do: take it out, or `--directives`.
- `--dialect MF:SX-2.0` to `MF:SX-5.0`: REMAINDER behind the first line stops there. No result of a DIVIDE changes.
- REMAINDER, RETRYLOCK and SWITCH-TYPE behind a statement, refused today, run.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:33 → 2026-12-30 20:06 feasibility-checker (corrections of the designs, T1190, T1193 and T1195 together)
- 2026-12-30 20:12 → 2026-12-30 20:26 engineer (code) (14 min)
- 2026-12-30 20:27 → (open) engineer (code)

## Notes for others

- For the design, RETRYLOCK, two ways (neither chosen here): (A) the READ alone has the product, directive of its place and condition of its file, set in `assign_declaratives`, and `RecordLocks` loses the field; then RETRYLOCK no longer makes two programs differ, and v23r, refused today, runs. (B) `lets_retry` is only set where a READ of the file in that program has RETRYLOCK; then today's refusals stay. The dimension missing in the matrix: two programs with one EXTERNAL file, with and without RETRYLOCK, FILE STATUS and USE.
- Files which T1193 changes too: crates/cobaltite-ir/src/lower.rs now; docs/dialects/compatibility/README.md (en, zh, ja) when the docs of T1195 are written.
- 2026-12-30 20:27 PM: RETRYLOCK is T1282 now; T1195 goes on with REMAINDER, SWITCH-TYPE and the table. RETRYLOCK late is refused as on main; its rows leave the branch or are 'not yet'.
