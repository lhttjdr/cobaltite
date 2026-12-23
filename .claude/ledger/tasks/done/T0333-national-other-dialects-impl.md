---
id: T0333
title: "National items of other dialects: needs_national() names the dialect's rule (NetCOBOL ENCODE, COBOL2002 -UniObjGen, ILE NTLCCSID, ACU/RM none); IBM PIC U as UTF-8"
owner: runtime-engineer
priority: low
size: M
estimate_h: 2.0
actual_min: 11
progress: 100
state: merged
worktree: ../koopa-rs-t0333-national-impl
branch: t0333-national-impl
depends: [T0042]
claims: [crates/cobaltite-ir/src/national.rs, PIC U execution, docs]
evidence: T0042 Result; docs/compatibility.md "National and DBCS items of other dialects"; docs/evidence.md#national-items-of-other-dialects
updated: 2026-12-23
commits: [28347c5a1]
---

## Brief

needs_national() (crates/cobaltite-ir/src/national.rs) refuses other dialects with "it is not known what others do". Using T0042's findings: execute or refuse each dialect by its documented rule (option names in the message; "no national items" for ACU/RM), and execute IBM PIC U as UTF-8 (CCSID 1208, EC 6.4 LR p. 8) or refuse with reason. Tests naming the pages; docs en/zh/ja; compatibility table; todo.md.

## Time

- 2026-12-23 14:27 → 14:38 runtime-engineer (11 min)

## Log

- 2026-12-23 pm: created from T0042 Open.
- 2026-12-23 14:27 runtime-engineer: started. Findings: FUJITSU/HITACHI/RM run rules are incomplete, so lower() refuses their programs whole; needs_national's dialect branch is reached only with run rules filled in (as tests/rm_cobol.rs does). No ENCODE, -UniObjGen, NTLCCSID/NATIONAL/NTLPADCHAR options in the option model, ILE has no rule file. PIC U has no layout in semantics; LR 6.4 rules: pp. 7-8 (CCSID 1208), p. 176 (4 bytes a position, UTF-8 blanks), p. 195 DYNAMIC LENGTH, p. 207 BYTE-LENGTH.
- 2026-12-23 14:32 runtime-engineer: EC2 cargo test -p cobaltite-interp --test national → 26/26 (5 new tests). Decision: refuse every dialect, as none of ENCODE, -UniObjGen, NTLCCSID/NATIONAL/NTLPADCHAR, nor the platform is in the option model; PIC U refused with its pages (execution is L-sized: three forms, moves, comparisons, functions in 3 back ends).
- 2026-12-23 14:36 runtime-engineer: EC2 cargo check --locked --workspace --tests → 0 warnings; -p cobaltite-ir all → ok; interp rm_cobol 21/21, micro_focus 164/164 (4 ignored); rules manual_pages 3/3. Commit 28347c5a1. progress 100% (all brief items done or refused with reason).

## Result

Commit 28347c5a1 in t0333-national-impl (from 56ee2f79a).

- needs_national() (crates/cobaltite-ir/src/national.rs, other_dialect_national) checks the syntax of the rules first: FUJITSU (ENCODING/ENCODE + platform, LR 12.2 pp. 159-160, UG pp. 67/60), HITACHI (-UniObjGen/-UniEndian, p. 30, pp. 621-627, 24.3.5), ILE (NTLCCSID, NATIONAL, NTLPADCHAR, SC09-2539-09), ACU/RM/ISO:1985 "no national or DBCS items" with pages (ANSI X3.23-1985 p. VI-29 new), ISO 2002+ implementor-defined (8.1.1). Fallback for unread dialects names the dialect.
- PIC U / U literals: refused with the exact reason (utf8_refused): IBM UTF-8 CCSID 1208 (LR 6.4 pp. 7-8) but none of PIC U(n) p. 176, BYTE-LENGTH p. 207, DYNAMIC LENGTH p. 195 in the runtime; other dialects: IBM-only. Not executed: needs its own task (L).
- Equality: all refusals are in cobaltite-ir lowering, which interpreter, native and Java share.
- Tests: crates/cobaltite-interp/tests/national.rs utf8_items_are_refused_with_the_reason, netcobol_national_items_need_encode, cobol2002_national_items_need_uniobjgen, ile_national_items_need_its_options, dialects_without_national_items_say_so.
- Docs: compatibility.md (en/zh/ja) section + table rows National items / PIC U; evidence.md (en/zh/ja) list; todo.md (resolved item removed, PIC U item reworded).
- Open: executing PIC U (new task suggested); COBOL2002 SJIS national space only by example (stays in todo).

## Notes for others
- 2026-12-23 14:23 pm: dispatched from t0042-national-dialects 56ee2f79a.
- 2026-12-23 14:37 pm: 28347c5a1 verified; refusal messages with page tests, accepted without second review; PIC U execution -> T0336 (low, planned).
- 2026-12-23 15:29 pm: merged in batch 229 (main f1aab82c1, 3025/0, oracle 45+10+6).
