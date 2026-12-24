---
id: T0426
title: "MF: implement IS OMITTED and INSTANCE OF conditions (now refused)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 39
progress: 85
started: 2026-12-25 05:05
state: running
worktree: ../koopa-rs-t0426-mf-omitted-instance-of
branch: t0426-mf-omitted-instance-of
depends: T0418, T0423
claims: crates/cobaltite-ir/src/conditions.rs (touched besides, unclaimed by running tasks: cobaltite-ir src/{lib,lower,objects,show}.rs; cobaltite-interp src/{lib,objects}.rs and tests/{programs,objects,micro_focus}.rs; cobaltite-java src/{nest,texts}.rs and tests/{micro_focus,objects}.rs; cobaltite-llvm src/emit.rs; apps/cobaltite-cli/tests/compile.rs; docs compatibility README/execution/oo-micro-focus and evidence, en/zh/ja)
evidence:
  - HRLHLHPDF60L (ED 2.1 en; ED/VC 3.0-11.0 ja); ISO/IEC FCD 1989:2001 8.8.4.1.7, 14.10.4 GR 11-12
  - HRLHLHPDF60M (ED 2.1 en; ED 2.1-11.0, VC 2.3U2-11.0 ja)
  - OpenCOBOL 1.1 Programmers Guide 6.1.4.2.2 note 6 p. 6-6; cobc 3.2 measured 2026-12-25
  - nil.cbl of Personal COBOL 1.1 (NilObject inherits from Base); 10.6.1 of OO Programming with Object COBOL
commits: [dc358979b]
updated: 2026-12-25 06:36
---

## Brief

T0418 refuses IS OMITTED (HRLHLHPDF60L, ISO FCD 2001 8.8.4.1.7) and INSTANCE OF (HRLHLHPDF60M) with their pages; the author notes both are fully specified in the MF manual. Implement them in the interpreter (and Java, or list as not yet) with tests naming the pages.

## Time
- 2026-12-25 05:05 → 05:33 runtime-engineer (28 min)
- 2026-12-25 06:19 → 06:30 (11 min) runtime-engineer
- 2026-12-25 06:31 → 06:36 (5 min) reviewer
- 2026-12-25 06:37 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0418 report.
- 2026-12-25 05:05 runtime-engineer: started in worktree at main 30f969bbb. Read HRLHLHPDF60L/60M (ED 2.1 en, 11.0 ja), FCD 8.8.4.1.7 and 14.10.4 GR 11-12, GC manual 3.2 (no condition), OpenCOBOL 1.1 guide p. 6-6, nil.cbl (PCW 1.1).
- 2026-12-25 05:12 runtime-engineer: cobc 3.2 measured locally (-std=default, mf): OMITTED, trailing omitted, passed-on omitted param and NULL BY REFERENCE are all omitted (same as MF GR 1a-1c); non-parameter items compile silently; main with USING refused by cobc. Recorded in docs/evidence/README.md#omitted-and-instance-of-t0426.
- 2026-12-25 05:25 runtime-engineer: code written (uncommitted, not yet compiled). IR Condition::Omitted(n) and InstanceOf{object,class,factory,only}; Program.parameter_items; lowering in conditions.rs (omitted) and objects.rs (instance_condition); interp is_omitted, passes_omitted (GR 1c, whole BY REFERENCE param), instance_of; Java and LLVM refuse with the page. Refusals: other families (IBM test), CICS program, program with ENTRY, non-formal-parameter (MF and GC texts), main program (runtime); INSTANCE OF: factory of subclass without ONLY, class object vs Base, library objects, class extension, interface, managed expression/type, non-object subject, run.objects=java.
- 2026-12-25 05:30 runtime-engineer: tests written: interp programs.rs omitted_argument_condition_hrlhlhpdf60l, omitted_argument_condition_refused_hrlhlhpdf60l, updated conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l (IBM refusal); interp objects.rs micro_focus_instance_of_hrlhlhpdf60m; micro_focus.rs test renamed contains_is_refused_guid_cf8f85bd; java omitted_argument_condition_is_not_translated_hrlhlhpdf60l, instance_of_is_not_translated_hrlhlhpdf60m; cli compile.rs omitted_and_instance_of_are_not_supported_hrlhlhpdf60l_hrlhlhpdf60m. Docs en/zh/ja done.
- 2026-12-25 05:33 runtime-engineer: waiting for box. Progress 75% (code, tests, docs written; build, test runs, fixes and commit left). Remaining estimate ~1 h of box time (first compile likely needs small fixes; some test expectations, e.g. interface REPOSITORY parse, CICS under MF, may need adjusting).
- 2026-12-25 06:28 runtime-engineer: EC2: first check had 2 compile errors (non-exhaustive match in interp instance_of, iter vs iter_mut in java nest.rs), fixed; check --workspace --tests 0 warnings. Tests: interp programs 80/80, objects 93/93, micro_focus 178/178 (4 ignored); java micro_focus 64/64, objects 77/77; cli compile omitted_and_instance_of 1/1 (ran, not skipped); rules manual_pages 3/3; cobaltite-ir 1/1. target/tmp deleted.
- 2026-12-25 06:30 runtime-engineer: committed dc358979b; state review.
- 2026-12-25 06:35 reviewer: dc358979b NOT PASS, 4 must-fix: (1) interp lib.rs passes_omitted, Area::Based branch not gated by parameter_items: in any dialect (IBM too) an omitted parameter whose address is used (based record, lower.rs:1113-1119) and is passed on whole BY REFERENCE now arrives omitted instead of failing; doc of Program::parameter_items says the opposite. (2) MF rule 1c restricted to whole BY REFERENCE: HRLHLHPDF60L GR 1c and FCD 14.10.4 GR 12 ("except as in an argument") make BY CONTENT/VALUE of an omitted formal parameter omitted too; programs.rs pins the CALL failing for MF and execution.md (en/zh/ja) states it. (3) GC: pass-on (1c) and NULL-as-OMITTED rest only on cobc 3.2 measurement (OC 1.1 guide p. 6-6 silent) and are accepted plainly; needs a registered unspecified point (refuse default, measured with warning, tests at default and non-default) or a document. (4) interp objects.rs instance_of: class object vs class != Base without FACTORY gives false, so K IS INSTANCE OF Behavior is false though the code itself says the metaclass is Behavior; page silent, refuse like Base (and test). Doubts: Java/native not touched for pass-on (Java refuses CALL OMITTED; native passes null); MF family gate covers all MF versions (NE 5.1 lhtocc has the page; older not checked); IS OMITTED in a method untested. Tests/#[test] placement, docs en/zh/ja, refusals at place otherwise OK.

## Result

Committed dc358979b in t0426-mf-omitted-instance-of. IS OMITTED (HRLHLHPDF60L) runs for MF and GC; INSTANCE OF (HRLHLHPDF60M) runs for MF native objects (FACTORY, ONLY, NIL). Remaining refusals each tested at their place (other dialects, CICS, ENTRY, non-parameter, main program; class extension, library objects, interface, managed forms, class-object cases, run.objects=java). Java and native compile refuse both, tested. Docs en/zh/ja: compatibility README, execution.md, oo-micro-focus.md, evidence README. Tests: see Log 06:28. Not run: golden/NIST (no grammar change).

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:33 runtime-engineer → PM: the change needed files outside the claim (listed in `claims`), none claimed by a running task; T0372 claims "cobaltite-java runtime settings", and I only added two match arms to crates/cobaltite-java/src/{nest,texts}.rs. Behaviour change for MF and GC only (Program.parameter_items is empty for other dialects): a whole formal parameter passed on BY REFERENCE while omitted is now passed as omitted (was: "X is used, but the program was called without it" at the CALL), per HRLHLHPDF60L GR 1c and cobc 3.2.
- 2026-12-25 05:33 pm: waiting for box (~1 h). Overlaps at batch time: cobaltite-java nest.rs/texts.rs (T0372), docs/evidence/README.md (T0430, T0435). Review: behaviour change for omitted BY REFERENCE parameters (rule 1c).
- 2026-12-25 06:31 pm: dc358979b checked; review dispatched.
- 2026-12-25 06:36 pm: review 4 must-fix sent back (IBM Based branch; rule 1c all modes; GC points registered; class-object INSTANCE OF refused) + MF version gate check.
