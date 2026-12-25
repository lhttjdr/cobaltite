---
id: T0378
title: "XML PARSE: refusal partway through a document after events already ran"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 14
progress: 100
state: merged
worktree: ../koopa-rs-t0378-xml-parse-partway
branch: t0378-xml-parse-partway
depends: T0364
claims: crates/cobaltite-description/src/markup.rs
commits: [f99022115]
---

## Brief

Refusals of UXJ005, UXJ023, UXJ028 (crates/cobaltite-description/src/markup.rs ~638/650) can happen after earlier XML events already ran the processing procedure: partial execution before a refusal, against the rule "refuse executes nothing". Pre-existing, found in the T0364 review (tasks/done/T0364 or tasks/T0364, Log 2026-12-24). Fix at the source: decide such points before the first event (scan the document first) or prove they cannot follow executed events; test that no event runs before the refusal, interpreter and native.

## Time
- 2026-12-25 20:59 → 2026-12-25 21:13 runtime-engineer (14 min)
- 2026-12-25 21:14 → 2026-12-25 21:16 reviewer (2 min)

## Log

- 2026-12-24 pm: created from the T0364 review.

- 2026-12-25 21:04 runtime-engineer: read_xml in markup.rs reads events up to END-OF-INPUT or the end before telling any; UXJ005/023/028 and not-supported texts refused there; tests in interp unspecified_markup.rs (3 new) and compile markup-xml-partway-mf; docs execution.md en/zh/ja. Claims extended to these test/doc files (not claimed by any running task). progress 60 (code+tests+docs written, not run)

- 2026-12-25 21:09 runtime-engineer: EC2: check workspace --tests 0 warnings; interp unspecified_markup 5/5 (3 new), markup 189+4 ignored, micro_focus 20/20; description 58+13 passed; cli compile running. progress 85

- 2026-12-25 21:13 runtime-engineer: cli compile compiled_programs_do_what_run_does 1/1 (clang present, no Skipped; new markup-xml-partway-mf); rules manual_pages 3/3; target/tmp removed; committed f99022115. progress 100 (brief steps done)

- 2026-12-25 21:16 reviewer: PASS for f99022115 (read-only, nothing run). read_xml queues the segment's events before the first is told (start_xml, and after each END-OF-INPUT answer); UXJ005/023/028, not-supported and the size check all sit there; xml_event's size check is unreachable (internal error). A fatal exception sets Stage::Done, so nothing is read past it; valid documents give the same events, order and XML-CODE, and the -1/exception/END-OF-INPUT answer handling is unchanged. Tests reach every place at the default and at UXJ=unguaranteed, with a procedure that DISPLAYs; compile case uses !event/!after; docs en/zh/ja agree. Limits accepted: refusing the rest of a segment that -1 or an exception would have skipped is the conservative choice; a later segment cannot be known before the procedure supplies it. Non-blocking: (a) docs/unspecified-inventory.tsv still points UXJ005/023 at markup.rs:638 and UXJ028 at :650 (now 687/693; other rows were already stale); (b) execution.md names only -1 as an early stop, the code comment also names an exception the procedure leaves (IBM undeclared-prefix warning); (c) memory: each queued event copies its namespace URI, so many elements under one long default namespace cost about URI length + ~100 bytes each, linear in the segment but larger than the document; acceptable, no cap.

## Result
- Commit f99022115 on t0378-xml-parse-partway. markup.rs: read_xml reads events up to END-OF-INPUT or the document end before the first is told (start_xml, and after each END-OF-INPUT answer); UXJ005/UXJ023/UXJ028 and not-supported (DOCTYPE with declarations, text longer than XML-NAMESPACE) refused there; the old length check in xml_event is now an internal error (unreachable).
- Tests: interp unspecified_markup 5/5 (new: xml_parse_refuses_before_the_first_event [UXJ005 IBM, UXJ023, UXJ028 MF, -1 early stop; default + UXJ=unguaranteed], xml_parse_refuses_unsupported_before_the_first_event [IBM+MF], xml_parse_refuses_a_segment_before_its_first_event); markup 189 (+4 ignored), micro_focus 20, description 58+13, cli compile 1/1 incl. markup-xml-partway-mf.cbl, manual_pages 3/3; check --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}dialects/compatibility/execution.md (XML and JSON bullet). Compatibility README unchanged (support unchanged: still refused, now earlier).
- Limits (documented): a program that would stop early (-1) is refused all the same; what follows END-OF-INPUT depends on the procedure, so a later segment is refused after the earlier segments' events ran (before any event of that segment). Not changed: the error when the procedure puts a value other than 0/-1 (1 at END-OF-INPUT) into XML-CODE comes after events, as it depends on the procedure.
- Claims extended to the test/doc files above (no running task claimed them).

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-25 20:59 pm: dispatched from main 5b64b76ce (load-based fill while batch 271 runs).
- 2026-12-25 21:14 pm: f99022115 verified; wider claims accepted (tests, compile case, execution.md); review dispatched.
- 2026-12-25 21:16 pm: review PASS (a072f080324516efc); ready-to-merge at f99022115 (next batch). Optional notes (inventory line numbers, IBM warning early stop in docs, memory per queued event) left for a later markup task.
- 2026-12-25 23:15 pm: merged in batch 272 (main ea4d11447).
