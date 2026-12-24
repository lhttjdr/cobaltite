---
id: T0422
title: "(N) compared with an alphanumeric item: refusal cites no page; GC accepts"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.0
actual_min: 13
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0422-n-vs-alnum-page
branch: t0422-n-vs-alnum-page
depends: T0418
claims: crates/cobaltite-ir/src/conditions.rs
evidence: [MF HRLHLHPDF60C (ja HRLHLHDPF608; VC 11.0 Vxh3lsxQsU4dRYdy8bgVSA; VC 12.0 ijW50SIhwvZIpfrdytckiQ), ANSI X3.23-1985 6.3.1.1.2 VI-55, ISO FCD 1989:2001 8.8.4.1.1.4, Enterprise COBOL 4.2 Table 24 p.282]
commits: [224cca63e, 295bf99d2]
started: 2026-12-25 07:22
finished: 2026-12-25 07:37
updated: 2026-12-25 07:37
---

## Brief

IF (N) = Z / EVALUATE (N) WHEN (Z), N numeric, Z alphanumeric: Cobaltite refuses ('an arithmetic expression cannot be compared with characters', no page). cobc 3.2 accepts and finds them equal. Research per dialect (MF, ISO85, IBM, GC) what the manuals say; then fix (GC per cobc measurement) or cite the page in the refusal.

## Time
- 2026-12-25 07:22 → 07:33 manual-researcher (11 min)
- 2026-12-25 07:35 → 07:37 manual-researcher (2 min)

## Log

- 2026-12-25 pm: created from T0418 report (tasks/T0418-evaluate-paren-structural.md, Result/report).
- 2026-12-25 07:24 manual-researcher: (N) here is a parenthesized numeric item = arithmetic expression (not national). Found MF HRLHLHPDF60C rule (all ED 2.x, VC 3.0-12.0, ja HRLHLHDPF608), X3.23-1985 VI-55, FCD 2001 8.8.4.1.1.4, EC 4.2 Table 24. progress 50% (research done).
- 2026-12-25 07:27 manual-researcher: cobc 3.2 measured 5 -std; message in conditions.rs cites pages; test added; EC2 micro_focus test 1/1. progress 75%.
- 2026-12-25 07:33 manual-researcher: docs/evidence en/zh/ja appended; EC2 manual_pages 3/3, interp micro_focus/programs/gnucobol all pass, check 0 warnings; commit 224cca63e. progress 100% (brief steps done).
- 2026-12-25 07:40 reviewer: 224cca63e MUST-FIX. (1) The refusal is reached only under Dialect::MicroFocus (micro_focus.rs lowered_with); docs/evidence claims it for ISO and IBM, GC still refuses, but no test drives ISO, IBM or GC to conditions.rs:996 (gnucobol.rs outcome(text, Dialect::Ibm/GnuCobol) can). (2) conditions.rs:999 message cites "ISO/IEC 1989:2002 8.8.4.1.1.4" but only FCD 1989:2001 was read; cite the FCD as the comment and docs do. OK: cited MF/ANSI/ISO/IBM text supports the refusal; refused at lowering, nothing runs or prints; Java uses cobaltite-ir so inherits it; GC message claims no GC manual; en/zh/ja match, CJK spacing fine. Doubt (not this commit): GC is manual-silent, so per design.md it belongs to the unspecified policy (coded; refuse default, measured cobc value), T0442; IBM page not named in the message.

- 2026-12-25 07:37 manual-researcher: review fixes: message cites ISO/IEC FCD 1989:2001 8.8.4.1.1.4 and IBM Enterprise COBOL 4.2 LRM Table 24 p. 282; new test arithmetic_expression_compared_with_characters_by_dialect_vi_55 (gnucobol.rs: IBM, ISO 1985, GC; GC message cites no GC manual); docs Tests lines en/zh/ja; EC2 gnucobol 79/79, micro_focus 179+4 ignored, programs 78/78, check 0 warnings; commit 295bf99d2.

## Result

Commit 224cca63e (branch t0422-n-vs-alnum-page): refusal message of crates/cobaltite-ir/src/conditions.rs (Value::Expression in compared_as_is) now names the pages; test arithmetic_expression_compared_with_characters_refused_hrlhlhpdf60c (cobaltite-interp tests/micro_focus.rs); evidence section #number-in-parentheses-vs-characters-t0422 appended to docs/{,zh/,ja/}evidence/README.md.

Conclusion: (N) is an arithmetic expression (HRLHLHPDF60A, HRLHLPDF603). A numeric operand compared with characters must be an integer data item or an integer literal, so (N) = Z is refused for MF, ISO 85/2002 and IBM:
- MF HRLHLHPDF60C (ED 2.1 en, ED 2.1-2.3 U2 ja, VC 2.3 U2 ja, VC 3.0-11.0 ja; VC 11.0 en Vxh3lsxQsU4dRYdy8bgVSA; VC 12.0 ijW50SIhwvZIpfrdytckiQ): "If one of the operands is specified as numeric, it must be an integer data item or an integer literal"; ja body HRLHLHDPF608 (ED 2.3 ja, VC 2.3 U2 ja).
- ANSI X3.23-1985 6.3.1.1.2, VI-55 (same sentence); ISO FCD 1989:2001 8.8.4.1.1.4 (integer literal or integer numeric data item of usage display/national); Enterprise COBOL 4.2 LRM Table 24 p.282 (Arithmetic expression row blank against alphanumeric = not allowed).
- GC: no GnuCOBOL manual text (OpenCOBOL 1.1 PG 6.1.4.2.5 silent). cobc 3.2 measured (-std default/mf/ibm/cobol85/cobol2002, no diagnostic, N PIC 9(3) VALUE 12): (N)="012" EQ, (N)="12 " NE, (N)=X(2) "12" NE, (N+1)="013" EQ, EVALUATE (N) WHEN (Z="012") EQ: value compared as moved to digits of its own size. Runtime follow-up (not done here): accept for GC dialects by the measured policy; size of an expression result (N+1) needs more measurement.

Tests (after review fix 295bf99d2): interp micro_focus 179 passed 4 ignored, programs 78/78, gnucobol 79/79 (new by_dialect_vi_55 for IBM, ISO 1985, GC); rules manual_pages 3/3; cargo check --tests -p cobaltite-ir -p cobaltite-interp 0 warnings (EC2).
Open: the GC runtime change; the line "Still open ... (T0422)" in the T0406/T0418 section of docs/evidence was left untouched (brief: append only), PM may point it to the new anchor.

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:34 pm: 224cca63e reported ((N) = expression; refusal correct, HRLHLHPDF60C cited); review dispatched. GC measured follow-up -> T0442 (low).
- 2026-12-25 07:35 pm: review 2 must-fix (tests for IBM/ISO/GC at the refusal; cite FCD 2001 not 2002, name IBM page) sent back.
- 2026-12-25 07:38 pm: 295bf99d2 checked (FCD 2001 + IBM Table 24 cited; IBM/ISO/GC test at the refusal); ready-to-merge.
- 2026-12-25 08:09 pm: merged in batch 250 (main ea21fdb64), moved to done.
