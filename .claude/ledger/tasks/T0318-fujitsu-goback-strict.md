---
id: T0318
title: "Strict FUJITSU reports GOBACK (NetCOBOL has none); HITACHI GOBACK rules from the COBOL2002 standard volume"
owner: grammar-engineer
priority: low
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0318-fujitsu-goback
branch: t0318-fujitsu-goback
depends: T0310, T0316 (both edit Cobol.kg)
claims: crates/cobaltite-grammars/kg/Cobol.kg (gobackStatement), parser tests/dialects.rs, docs/compatibility-notes.md Note 24
evidence: tasks/T0310-goback-expression-width.md (Open); NetCOBOL V11.1 LR B1WD-3304-05ENZ0 6.4 has no GOBACK
updated: 2026-12-23
kind: code
phases: [study, design, code, unit]
---

## Brief

T0310 found NetCOBOL V11.1 has no GOBACK statement, yet strict FUJITSU does not report GOBACK itself. Confirm in the Fujitsu manuals (all versions in reference/, then the web per .claude/rules/evidence.md), and report it in strict FUJITSU if confirmed. For HITACHI, only the extension volume is in reference/: search for the COBOL2002 standard volume (標準仕様編) before deciding GOBACK GIVING/RETURNING rules; record the search in docs/evidence.md. Tests citing pages; Note 24 en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0310 Open.

## Result

## Notes for others
- 2026-12-30 04:24 pm: takes over T0297 (tasks/done/T0297-omitted-fujitsu-hitachi.md): Research is nearly answered by the diagrams; strict message is left.
