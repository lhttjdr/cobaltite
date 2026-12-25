---
id: T0427
title: "After `A = 1 OR F-ON`, the subject and operator still carry into a later `AND = 3`"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 24
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0427-abbrev-carry
branch: t0427-abbrev-carry
depends: T0423
claims: crates/cobaltite-ir/src/conditions.rs
commits: [3b5092748, b8795e628]
---

## Brief

From the T0423 review (tasks/T0423-relation-with-condition-name.md, Log 03:40): after a complete simple condition (`A = 1 OR F-ON`), the Reader still carries the implied subject and operator into a later abbreviated `AND = 3`. HRLHLHPDF60Q says the insertion ends at a complete simple condition, so `IF A = 1 OR F-ON AND = 3` may be accepted wrongly (silent wrong result). Confirm with a program test; refuse with the page (per dialect) or follow cobc 3.2 for GC per the unspecified policy. From the T0423 tip.

## Time

- 2026-12-25 03:54 → 2026-12-25 04:14 runtime-engineer (20 min)
- 2026-12-25 04:15 → 2026-12-25 04:19 reviewer (4 min)

- 2026-12-25 04:19 → 2026-12-25 04:23 runtime-engineer (4 min, review fix)

## Log

- 2026-12-25 pm: created from T0423 review doubt.

- 2026-12-25 04:05 confirmed: cobaltite carried A and = past F-ON (A = 1 OR F-ON AND = 3 compared A with 3); HRLHLHPDF60Q, ANSI 85 6.3.3 VI-61, ISO 2001 8.8.4.2.4.3 GR1, IBM 4.2 LR rule 10b p. 297 (names condition-name), ACU 8.1.3 6.3.8 p. 6-16 end insertion. cobc 3.2 (default, mf, ibm, cobol85) carries in all 11 forms tried -> new GC point UDT045 (measured carried). Code: Reader.ended + Lowerer::carried_past_condition_name; tests + docs written; merged T0423 93bfbe3d1. EC2 run next.
- 2026-12-25 04:14 EC2 (own target w/t0427-abbrev-carry): check --workspace --tests 0 warnings; interp programs condition_name 5/5; -p cobaltite-interp 48 result lines all ok, no FAILED/panicked; -p cobaltite-ir ok; rules unspecified 19/19, manual_pages 3/3; java unspecified 2/2 after regenerating Unspecified.java (copied back). NIST sources grepped for an abbreviation after a condition-name: none (NC211A chains end at condition-names). Also touched beyond claims, as the brief asks: interp tests/programs.rs, rules unspecified/data.toml, java Unspecified.java, docs evidence + unspecified-behaviour en/zh/ja. Commit 3b5092748. EC2 line removed.

- 2026-12-25 04:19 review (3b5092748, diff 93bfbe3d1..): changes requested, one minor bug. Pages checked: HRLHLHPDF60Q (ED 2.1 en, "terminates once a complete simple condition is encountered") and IBM 4.2 LR rule 10b p. 297 ("A condition-name is encountered") read right. Grammar: relationObject is only [relop] operand or '(' abbreviatedDisjunction ')', guarded against IS/NOT/relop/class/sign, so Item::Named is the only simple condition inside a chain; no false refusals for A = 1 OR 2 AND 3, A = 1 OR = 2, NOT = 1 AND 2, A = 1 OR F-ON AND A = 4 OR 3, a data item C (Item::Object, ended stays None), ALSO/WHEN objects (new Reader each). Tests reach every refusal with its message (MF incl. switch, ISO 1985, ISO 2002, IBM, ACU, generic FUJITSU; GC default, unguaranteed, UDT045=measured, global measured; outputs consistent with carrying). BUG (minor): conditions.rs Reader::simple, arm `Some(Item::Named(c, at, switch)) if stated` does not set self.ended, so with GC and --unspecified UDT044=measured, `IF A = 3 OR = F-ON AND = 4` runs comparing A with 4 without asking UDT045 (default refuse), while `A = 3 OR F-ON AND = 4` is refused; with global measured the value "carried" is applied to a form cobc was not measured on. Fix: set ended when condition_name_as_object returns Ok; measure cobc on that form (or refuse it) and test. Doubts: evidence lists 10 forms, log says 11; `A = 1 OR S-ON OR 3` is in the evidence but not in the UDT045 test. merge-tree vs main 9f3b6692f: conflicts only in docs/{,zh/,ja/}unspecified-behaviour.md status line; resolve to 227 points, UDT 4, UAR 1; Unspecified.java auto-merges (UAR001 + UDT045): run the java unspecified test after the merge.

- 2026-12-25 04:23 review fix (Log 04:19): the stated Named arm now sets ended when condition_name_as_object returns Ok. cobc 3.2 (default, mf, cobol85) carries in A = 3 OR = F-ON AND = 4, A = 1 OR = F-ON AND [=] 4, A = 1 OR = S-ON AND = 4, so measured takes both points; UDT044=measured alone refuses with UDT045. Test extended (+ A = 1 OR S-ON OR 3). Evidence en/zh/ja lists the forms. Merged main 9f3b6692f (status 227, UDT 4, UAR 1). EC2: check 0 warnings; -p cobaltite-interp all ok, no FAILED; java unspecified 2/2; rules unspecified 19/19, manual_pages 3/3. Commit b8795e628.

## Result

Defect confirmed (silent wrong result): the Reader kept subject and operator after a condition-name, so `A = 1 OR F-ON AND = 3` compared A with 3 (shown by reading Reader::simple; the new tests pin the refusal). Fix (3b5092748): Reader.ended marks the condition-name; an abbreviated object after it calls Lowerer::carried_past_condition_name, refused before anything runs with MF HRLHLHPDF60Q, ANSI 85 6.3.3 VI-61, ISO 2001 8.8.4.2.4.3 GR1, IBM 4.2 LR rule 10b p. 297, ACU 8.1.3 6.3.8 p. 6-16, other dialects a generic message. GC: cobc 3.2 carries in all 14 forms tried (10 plain: IF, WHEN, NOT, parentheses, switch; 4 after a UDT044 condition-name) -> point UDT045 (measured carried; default refuse; unguaranteed refuse). Tests: abbreviation_after_a_condition_name_is_refused_hrlhlhpdf60q_vi_61, abbreviation_after_a_condition_name_of_gnucobol_udt045. Docs: evidence section #abbreviation-past-condition-name-t0427, unspecified-behaviour (226, UDT 4), en/zh/ja. Merged T0423 93bfbe3d1 first. Not covered: IBM rule 10c (right parenthesis ending insertion), no grammar path reaches it.

## Notes for others
- 2026-12-25 03:54 pm: dispatched from T0423 tip 2e170df79.
- 2026-12-25 04:14 pm: report received (3b5092748, defect confirmed, UDT045); review dispatched.
- 2026-12-25 04:19 pm: review fix (ended flag after a stated condition-name; measure form; tests) sent back.
- 2026-12-25 04:23 pm: fix b8795e628 checked (ended set after UDT044 condition-name; UDT045 test at both levels; status 227/UDT 4 en/zh/ja; clean, trailer ok). Single review item, no further review; ready-to-merge.
- 2026-12-25 04:49 pm: merged in batch 247 (main a5d096140), pushed.
