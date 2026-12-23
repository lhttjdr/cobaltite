---
id: T0333
title: "National items of other dialects: needs_national() names the dialect's rule (NetCOBOL ENCODE, COBOL2002 -UniObjGen, ILE NTLCCSID, ACU/RM none); IBM PIC U as UTF-8"
owner: runtime-engineer
priority: low
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0333-national-impl
branch: t0333-national-impl
depends: [T0042]
claims: [crates/cobaltite-ir/src/national.rs, PIC U execution, docs]
evidence: T0042 Result; docs/compatibility.md "National and DBCS items of other dialects"; docs/evidence.md#national-items-of-other-dialects
updated: 2026-12-23
---

## Brief

needs_national() (crates/cobaltite-ir/src/national.rs) refuses other dialects with "it is not known what others do". Using T0042's findings: execute or refuse each dialect by its documented rule (option names in the message; "no national items" for ACU/RM), and execute IBM PIC U as UTF-8 (CCSID 1208, EC 6.4 LR p. 8) or refuse with reason. Tests naming the pages; docs en/zh/ja; compatibility table; todo.md.

## Time

- 2026-12-23 14:27 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0042 Open.
- 2026-12-23 14:27 runtime-engineer: started. Findings: FUJITSU/HITACHI/RM run rules are incomplete, so lower() refuses their programs whole; needs_national's dialect branch is reached only with run rules filled in (as tests/rm_cobol.rs does). No ENCODE, -UniObjGen, NTLCCSID/NATIONAL/NTLPADCHAR options in the option model, ILE has no rule file. PIC U has no layout in semantics; LR 6.4 rules: pp. 7-8 (CCSID 1208), p. 176 (4 bytes a position, UTF-8 blanks), p. 195 DYNAMIC LENGTH, p. 207 BYTE-LENGTH.

## Result

## Notes for others
- 2026-12-23 14:23 pm: dispatched from t0042-national-dialects 56ee2f79a.
