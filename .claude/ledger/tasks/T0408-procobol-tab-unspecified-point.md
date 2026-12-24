---
id: T0408
title: "Pro*COBOL: tab in an EXEC SQL line as a registered unspecified point (unguaranteed: compiler tab stops)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0408-sql-tab-point
branch: t0408-sql-tab-point
depends: batch 242 merged (Unspecified.java regenerated there)
claims: crates/cobaltite-parser/src/tokens.rs (tab refusal in EXEC SQL), crates/cobaltite-rules/unspecified/sql.toml, generated Unspecified.java, docs/evidence/README.md + docs/unspecified-behaviour.md + docs/using/input/README.md (en/zh/ja)
---

## Brief

T0405 (tasks/T0405-procobol-tab-and-ambiguous-host.md, Result) found no Oracle page that says how Pro*COBOL counts a tab in an EXEC SQL line; the guides defer to "your COBOL compiler" / system manuals (26 GUID-776F3ADD, GUID-B054DAC4 = 19c p.14-20). Under the unspecified-behaviour policy (design.md, T0356) this is a point no manual settles, so it goes into the central registry instead of a bare refusal: new USQ code, scope SQL, class unknown, `searched` = T0405's record. refuse (default) keeps today's refusal with the code in the message; measured: no allowed source (Oracle Free has no Pro*COBOL) so still refused; unguaranteed: accept, expanding the tab to the Micro Focus SOURCETABSTOP stops (default 8, HRCDRHCDIRCE, docs/using/input/README.md ~101) with a WARN naming the code. Tests drive a program with a tab in an EXEC SQL line to the refusal at default and to acceptance at unguaranteed (and the WARN), naming the pages. Add GUID-B054DAC4 to the existing citation (input.rs:483 per T0405). Search record into docs/evidence/README.md (en/zh/ja). Regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1); Java: the same point refused/accepted or "not yet" with reason.

## Time

## Log

- 2026-12-25 pm: created from T0405 Result (PM decision under the 12-24 policy, no new user decision needed). Starts after batch 242 merges.

## Result

## Notes for others
- 2026-12-25 02:03 pm: batch 242 merged; dispatched from main 6fc7a3406.
