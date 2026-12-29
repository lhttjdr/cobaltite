---
id: T0297
title: "CALL ... OMITTED accepted for Fujitsu and Hitachi without manual support"
owner: grammar-engineer
priority: low
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: dropped
worktree: ../koopa-rs-t0297-omitted-fj-hitachi
branch: t0297-omitted-fj-hitachi
depends: T0023
claims: crates/cobaltite-grammars/kg (Fujitsu, Hitachi CALL), rules
evidence: T0023 Open (tasks/T0023-calls-null-argument.md)
commits:
updated: 2026-12-30 04:24
---

## Brief

From T0023 Open: the grammar accepts CALL ... OMITTED for Fujitsu and Hitachi, but their manuals show no OMITTED in CALL. Research first (manual-researcher: NetCOBOL 12.2, Hitachi COBOL2002), then refuse with the page, or keep it with the page that allows it. Tests, docs en/zh/ja, compatibility row.

## Time

## Log

- 2026-12-23 pm: created from T0023 Open.

## Result

## Notes for others
- 2026-12-23 08:09 pm: added from the T0023 re-review: (a) Hitachi NULL without BY VALUE is refused as if forbidden, but 標準仕様編 10.8.4 (CALL) is not in reference/; fetch it or say "not supported" with the missing page; (b) `null_argument` gives the COBOL 85 message to any refused rule set whose syntax is not MF/IBM/FUJITSU/HITACHI (e.g. a --rules file set to refused); give a neutral message there.
- 2026-12-30 04:24 pm: goes on inside T0318 (backlog check): tried: check --strict FUJITSU and HITACHI silent on CALL ... USING OMITTED; the transcribed diagrams have OMITTED only in LABEL, INVOKE and in-line invocation
