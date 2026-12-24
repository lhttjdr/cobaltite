---
id: T0401
title: "MF 2.x: DIALECT directive sets by version; COB370 vs COBOL370 as unspecified point"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0401-mf-23-dialect-sets
branch: t0401-mf-23-dialect-sets
depends: T0400 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area D: DIALECT sets are taken from 11.0; the 2.x dialect pages differ (no ALIGN OPT, no FASTINIT, no TRUNCCALLNAME"8", HOSTNUM*"2", the COB370 names, COMS85). The 2.x DIALECT page (2P) lists COBOL370, its sub-page B3 says COB370/371/372; T0395 searched ED 2.1 English (no directive pages) and English 2.3 (404). Before deciding, search 3.0+ ja/en DIALECT pages and record in evidence; if still conflicting, register an unspecified point per the policy (refuse by default; unguaranteed accepts both names).
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

- 2026-12-25 02:16 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

## Result

## Notes for others
- 2026-12-25 pm: from T0399 (tasks/T0399-mf-23-defaults.md Notes): $SET DIALECT"MF" at 2.x still turns FASTINIT on (dialect sets from 11.0); handle here.
- 2026-12-25 pm: from T0400 review (tasks/T0400-mf-23-values.md Log): the 11.0 DIALECT sets also apply at 2.x DIALECT"MF" SIGN"DYNAMIC" and BS2000-OFFLOAD SIGN"EXTERNAL"; handle with the dialect sets by version.
- 2026-12-25 02:16 pm: dispatched from t0400 tip 648a1af92. Also check: a directive 2.3 lacks (e.g. EBC-COL-SEQ) given in cobol.dir is passed over silently (T0400 Result) — is that what the 2.3 pages say for cobol.dir, or a hidden refusal?
