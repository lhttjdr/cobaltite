---
id: T0597
title: "COMP"UNPACKED" decision and ASSIGN-PRINTER"" (R4)"
owner: manual-researcher
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 50
state: running
worktree: ../koopa-rs-t0597-mf-comp-unpacked
branch: t0597-mf-comp-unpacked
depends: T0592
claims: docs/evidence/micro-focus.md, reference/
---

## Brief

UDI016: RM User Guide 12 App. C (00h-09h digits, sign 0Ch/0Dh) vs ED 12.0 COMP page (display representation) disagree; settle or register. ASSIGN-PRINTER"" from sej1742953123279. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 00:26 → (open) manual-researcher

## Log

- 2026-12-26 pm: created from T0592's split.

- 2026-12-26 00:26 manual-researcher: started; reading T0592 Result and micro-focus.md.

- 2026-12-26 00:45 manual-researcher: local evidence: ASSIGN-PRINTER empty value `()` in OC 4.1, SE 1.0-5.1, ED 2.1-2.3 (cyadir, HRCDRHCDIR1E), `""` in syntax from ED/VC 2.3U1 to 12.0 (comment still `ASSIGN-PRINTER()`); COMP"UNPACKED": ldo1742952238637 / BKCGCGRMDF (ED 2.2-12.0) "all data types behave in the same way that they do in RM/COBOL", HRLHLHDRMF01/zwz "version 12 of RM/COBOL" -> RM UG 12 App. C; SE 4.0 SP2 cgrmdf and COBOL 3.2 compat guide p.32 describe RM COMP digits 00h-09h. progress 50% (evidence found; web search, docs, commit left).

## Result

## Notes for others
- 2026-12-26 00:24 pm: note from T0592 review: zms1742952256573 continues "one decimal digit per byte with a trailing sign byte" (same layout as RM UG 12 App. C); only the byte values (00h-09h vs display digits) are open.
- 2026-12-26 00:26 pm: when decided, also update docs/evidence/micro-focus.md list item ~line 590 (says the bytes of COMP"UNPACKED" are not told).
- 2026-12-26 00:26 pm: dispatched from origin/main.
