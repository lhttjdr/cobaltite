---
id: T0398
title: "MF 2.3: DBSPACE $SET placement by version, refusal reasons by version"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 10
started: 2026-12-25 00:34
state: running
worktree: ../koopa-rs-t0398-mf-23-set-reasons
branch: t0398-mf-23-set-reasons
depends: T0389, T0395 merged
claims: crates/cobaltite-rules/src/options.rs and its tests
updated: 2026-12-25 00:40
---

## Brief

Area A: DBSPACE may be set anywhere in 2.1-2.3 and only initially from 2.3U1 (HRCDRHCDIR2J); Cobaltite refuses a late DBSPACE at every version. Area E: refusal reasons that are wrong for 2.3 (CHECKREFMOD: its 'JVM only' reason; 2.3 has no restriction), keep the refusal where it holds.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

- 2026-12-25 00:34 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

- 2026-12-25 00:40 runtime-engineer: read brief, tsv areas A/E, page copies: 2J $SET 任意 in 2.1/2.2/2.2U1/2.2U2/2.3, 初期 in 2.3U1/2.3U2/3.0/4.0, 最初の行 from 5.0; GUID-874F9C72 2.3 no restriction, 2.3U1/U2 managed only, 11.0 JVM only.
- 2026-12-25 00:40 runtime-engineer: options.rs: dbspace_is_anywhere (levels 16-17, products before 2.3U1) → DBSPACE/NODBSPACE taken between programs, refused in a program where it changes a setting (DBSPACE_IN_PROGRAM); Initial message says 初期 for DBSPACE at levels 18-19; checkrefmod_refused by product (2.3 untold / U1-U2 managed / 19+ JVM). 2 tests. Docs en/zh/ja: options.md, option-effects.md, dialect-versions.md. First lib run (options filter) 46/46 ok. progress 70 (code+tests+docs; left: full rules tests, check, commit).

## Result

## Notes for others
