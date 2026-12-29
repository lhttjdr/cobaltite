---
id: T1109
title: Java - EXIT SECTION in a last paragraph that is itself performed comes back from that PERFORM, run goes on behind the section
short: Java：EXIT SECTION 后去向与 run 不同
state: merged
priority: medium
size: S
estimate_h: 1.5
owner: java-engineer (a8859a99a48c79b8e)
worktree: /home/demo/Workspaces/koopa-rs-t1109-exit-section
branch: t1109-exit-section
commits: [9594519c2]
depends: [T1101]
claims: []
progress: 100
batch: 295
---

## Brief

Found by reading, not run (T1101). All dialects except GC+IBM and GC+MVS. First establish the right result per dialect (manual pages, cobc for GC), then make run, compiled and Java equal, with rows in the control flow table.

## Log

- 2026-12-29 13:54 java-engineer: the defect is not in batch295 any more: Java goes to an empty unit at the end of the section (`is_section_end`, `jump_to_section_end` in procedures.rs; CTL-263 has the case for MF). No code to change. Rows CTL-282 (GC), 283 (IBM), 284 (MF) with THRU and an empty last paragraph, design page, and a row in the guide (en, zh, ja) for the changed result of Java. Expected results: HRLHLHPDF907; Enterprise COBOL 6.4 LR p. 345; CD 1.2 ISO/IEC 1989:20xx p. 481 rule 12; cobc 3.2 run with -std=default, ibm, cobol2002, all alike. Rows not run by our build: no machine.
- 2026-12-29 14:12 java-engineer: 9594519c2 on 61de52956. The rows are now CTL-283, 284 and 285 (282 was taken). CTL-263 and these green, guide and docs tests green, precheck ok.

## Time

- 2026-12-29 13:52 → 13:54 java-engineer (rows, docs)
- 2026-12-29 13:55 → 14:06 java-engineer (runs, renumbering; beside T1116)

## Result

## Notes for others

## Review 1 (PASS)

By reading; I compiled and ran none of the new Cobaltite code.

**1. 12c428305 (T1116 part 3): PASS.**
- **Writes beyond the record:** none found. In all three, the place is checked before the CALL or INVOKE against the end of the record, the outermost table or the passed storage, and the held subscript is used afterwards. Compiled code does not repeat the check against the record or table after the call (`place_held`, `None`). That is safe: nothing the program called can change makes the place longer. Storage which is passed or addressed is still checked after the call.
- **Other dialects:** IBM and the others do not change. `holds_returning_subscripts` is only for the `SystemArea` rule, and `Subscript::within` only for `composite-subscripts`; both are Micro Focus. TABLE-551, 557 to 559, 573 and 574 cover CALL, INVOKE, subscript 0, a part and a parameter.

**2. 9594519c2 (T1109), CTL-283 to 285 and the guide row: PASS.** The expectations follow from HRLHLHPDF907 (ED 2.1 en) and Enterprise COBOL 6.4 LR p. 345: "an unnamed empty paragraph" after the last one. I measured all three with cobc 3.2, `-std=default` and `ibm`: `ab/abt`, `ab/bt`, `a/at`, as in the rows.
- Note, guide row (`docs/using/control-flow.md`, en, zh, ja): it names only a `PERFORM` of the last paragraph. A `PERFORM A THRU B` which ends there is the same case (CTL-283); add "or a `PERFORM THRU` which ends with it". C2 M1 R1 G0 U1.

**My mistake:** a failed `cd` put a trial file `a.cbl` into `koopa-rs-join-java-294`; I deleted it, and git status had shown nothing else. The same command ran `rm -rf ../o`, which there means `/home/demo/Workspaces/o`. It does not exist now, and I did not check whether it did before. Tell me if somebody had a folder of that name.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
