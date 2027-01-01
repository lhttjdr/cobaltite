---
id: T1273
title: "WRITE and REWRITE of a record shorter than the area: undefined bytes behind it go into the file without a word"
short: "短记录后面写出未赋值的字节，没有提示"
state: running
priority: high
size: M
estimate_h: 3.5
depends: [T1217, T1125]
claims: []
progress: 15
updated: 2027-01-01 11:14
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

it/B303-review-1.md point 1, case 143. Places: record_bytes in interp/src/files.rs; llvm/src/emit/undefined.rs:200 with check_written in native/src/undefined.rs; writing() in java/src/undefined.rs. MF plain WRITE and REWRITE; HOSTFD after OPEN; IBM RECORD VARYING with REWRITE after a shorter READ. Decision of the PM: NO stop, as files with header, detail and trailer records of different length are common and run today: the bytes as today, and a warning once per file which says where they come from. To design: which bytes each manual names for the area after OPEN; level by [unspecified]. Batch 304 or 305.
- 2026-12-31 21:46 pm: study given out now; does not hold delivery 308 (more reach by T1217, told in the guide as not yet).

## Log

- 2027-01-01 11:39 runtime-engineer: took over after the session stopped. Previous session recorded: code in e692cbdda2 (run, compiled, Java; 67 programs CHK-209..253 and the `--- warned` mark in file_cases.rs; guide docs/using/{files,other-results,json}.md in en, zh, ja with tests; ID and rows); its precheck stopped at clippy::single_range_in_vec_init in strings.rs and its controls at MUT=6. This session: clippy fix committed e0fc2cbbf; joined delivery 311 tip 35f35d44c1 (one conflict in a doc comment of file_cases.rs, resolved); check/tests/controls/precheck queued in the pool behind another run.
- 2027-01-01 04:01 pm: design passed (0b93facde6, words e259d1b640); the code waits for T1228 (same flag, in correction)

- 2026-12-31 22:06 task-investigator: study written, studies/T1273.md; trials on main in ~/.cobaltite/scratch-moved/T1273, 308 read only. No code. Progress 15 %: study of four loops.
- 2026-12-31 22:21 feasibility-checker: study passed for slice 1, with corrections and four rules for the design in studies/T1273.md section 9. run and Java tried, compiled read only.
- 2027-01-01 01:29 internal-designer: design 7a76cf3cb9 in t1273 (on t1228): design/checks-of-operations.md section 5, CHK-193 changed, CHK-209 to 238, proof whole. ID run.file.undefined-bytes. Wider than the brief: FILLER of the record named is told and not refused, also without INITIALIZE (HOSTFD stopped there by UFI040); a named item without a value stops as today. The line of CHK-193 in the guide of T1228 changes with this task.
- 2027-01-01 01:49 internal-designer: return 1 answered, 35b8655983: only bytes which no elementary item names are told; CHK-235 changed, CHK-239 to 248 new. Found: Java puts x"00" into an index data item at INITIALIZE of its group, run and compiled leave it (CHK-240, defect of main).
- 2027-01-01 01:54 internal-designer: decision on P16 in the design, 96f82fe755: marks of READ and ACCEPT on an index data item, pointer or object reference which INITIALIZE passed over get a flag and are told, not refused, at every use. ID is now run.data.undefined-bytes. CHK-240 b, 243 changed, 249 to 252 new. T1228 builds flag, line and ID.
- 2027-01-01 01:57 internal-designer: second decision on P16, 0b93facde6: the flag takes all which INITIALIZE (Fill) passes over, no list of kinds; CHK-190 to 192, 232, 249, 250, 252 go on and are told, 253 new (REPLACING BY an item stops, as on main). Replaces 96f82fe755 for T1228.
- 2027-01-01 02:55 internal-designer: e259d1b640, words only: passed_text(name, item) and Cause::Passed(name) as coded in c06ab17678 (t1228). When t1228 is joined: 'What INITIALIZE passed over' stands twice, keep that of t1228 with the row ids of this one; rows CHK-190 to 192 from t1228, CHK-193 from here once the line with the file is coded.

## Where it stands

- Branch t1273 in /home/demo/Workspaces/koopa-rs-t1273; commits e692cbdda2 (code, docs, tests), e0fc2cbbf (clippy), merge of delivery 311 tip 35f35d44c1 in progress (all resolved, not committed until the merged tree compiles and tests green).
- Next: run check + file_cases CHK-19x/2xx + docs tests on the merged tree; commit merge; run controls MUT 1..19 in koopa-rs-t1273-controls; precheck on the commit; write selfcheck/T1273-code.tsv; submit code.
- Nothing blocked except the pool queue (t1379 ahead).

## Time

- 2026-12-31 21:41 → 22:08 task-investigator (study)
- 2026-12-31 22:08 pm: decisions on studies/T1273.md: D1 only the bytes marked undefined today; D2 `unspecified::tell`, once per file, no point with a level (the page settles it: "meaningless data"); D3, D4 as recommended. Code on a tree with T1125.
- 2026-12-31 22:06 → 22:21 feasibility-checker (study)
- 2026-12-31 22:26 pm: study passed; slice 1 also corrects the order of points and told warnings in Java (fc/order); the text names program and file and says in one general sentence where the bytes come from.
- 2027-01-01 00:31 pm: design given out.
- 2027-01-01 00:31 → 2027-01-01 01:29 internal-designer (design, with T1333; stopped by the usage limit 00:35 to 01:01)
- 2027-01-01 01:30 pm: FILLER without a value in the record written is told, not refused (yes).
- 2027-01-01 01:31 → 2027-01-01 01:49 internal-designer (design, return 1)
