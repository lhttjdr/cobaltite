---
id: T0183
title: "IBM rest of area: short READ of a parent's GLOBAL file by a nested program, or of an EXTERNAL file, leaves no marks (unchecked later use)"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 15
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0183-undefined-global-read
branch: t0183-undefined-global-read
depends: [T0181]
claims: [crates/cobaltite-ir/src/undefined.rs tracks/Own area, interp/native/java undefined checks]
evidence: [tasks/T0181-undefined-reads-through-pointer-global.md Log 10:44 review: pre-existing; tracks requires file.outer None; EXTERNAL records not in the Own area]
commits: [2fe2e24f9]
updated: 2026-12-22
---

## Brief

Found in the T0181 review (pre-existing): a nested program doing a short READ of its parent's GLOBAL file, and any short READ of an EXTERNAL file, produce no marks, so a later use of the rest of the record is not checked in any back end (silent acceptance of undefined bytes). Fix: mark in the owner's storage area, or refuse such READs under rest-of-area = undefined, with tests citing the IBM pages of T0110/T0134; interp, native, Java equal; 79 NIST programs unchanged.

## Time

- 2026-12-22 11:46 → 12:01 runtime-engineer (15 min)
- 2026-12-22 12:17 → 12:20 reviewer (3 min, review, not in actual_min)

## Log

- 2026-12-22 11:47 runtime-engineer: start; branch from t0181 tip ffa00dabf. Chose refusal (marking in the owner area would still leave the contained program's own uses unchecked, as its watched places exclude the parent record).
- 2026-12-22 12:00 runtime-engineer: undefined::refused_short(rules, file): rest-of-area undefined, smallest < size, not sort/Lines/Print, but not tracks (outer Some or record area not Own); interp files.rs read returns Problem::Text when length < area; LLVM emits cbl_read_refused after such READs (also in programs without tracked files), native fails when the recorded read was short; Java Cobol.shortRead(file.length(), size, text) after the record is set (before it the read expression is not yet evaluated). Tests: options.rs ibm_rest_of_area_global_and_external_reads (4 cases: GLOBAL/EXTERNAL short refused, full-length runs), Java undefined_global_and_external_reads (own file names per group: EXTERNAL files are shared across the classes of one JVM run), compile undefined-global-read-ibm, undefined-external-read-ibm. Docs compatibility.md, native.md en/zh/ja. EC2: check 0 warnings; interp options 31/31; cli compile 8/8; java files_and_calls 19/19, keyed_and_sorted 16/16; manual_pages 2/2; NIST 79 plain rows equal to the tsv (refused 0), Java 78 same / 1 refused / 0 different x3, compiled 79 x3. Commit 2fe2e24f9. progress 100

- 2026-12-22 12:20 reviewer: review 2fe2e24f9 pass. refused_short covers exactly the files which can leave bytes undefined but are not tracked (outer GLOBAL, EXTERNAL); interp refuses inside the successful-READ branch before the record is copied, LLVM cbl_read_refused right after the READ (uses ctx.undefined.read from cbl_read), Java Cobol.shortRead after the record set and before INTO and the AT END/NOT AT END code; full-length reads run; tests interp/compile/Java present. A run-time end at the READ fits "refuse what is unknown": nothing which uses the undefined rest has run, and the statements before are defined behaviour (the over-strictness, refusing at the READ and not at a use, is on the refusal side). Doubt, pre-existing and the same for own files: marks and this refusal are only in the status-0 branch; a record which arrives with another successful status (e.g. 04) gets neither.
## Result

- Commit 2fe2e24f9 on t0183-undefined-global-read (on T0181 ffa00dabf). A short READ of an outer GLOBAL file in a contained program, or of an EXTERNAL file, ends the run as not supported in run, compile and Java (undefined::refused_short, "READ statement notes" 6.4 LR); full-length records read as usual. No NIST program affected.
## Notes for others
