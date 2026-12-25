---
id: T0542
title: "Java fails a PL/SQL block whose VARRAW group has length 0 ('(1:0) is not within 4 characters'); Rust runs it"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 8
progress: 100
state: merged
updated: 2026-12-25 19:43
commits: [7497ed276]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0541-raw-varraw
branch: t0541-raw-varraw
depends: T0518
claims: Java CobolSql block binds
---

## Brief

From T0518 (tasks/T0518-raw-length-mismatch.md, Open): Java rejects a VARRAW group of length 0 as a block bind, while run executes it. Make Java bind it as run does (cross-check test with RG-LEN 0), or refuse before running. Tests name the page IDs; Rust and Java equal; docs en/zh/ja. Start after T0518 is merged.

## Time

- 2026-12-25 18:40 → 19:43 procobol-engineer (8 min of 63, shared by T0541/T0544/T0542)

- 2026-12-25 19:44 → 19:51 reviewer (7 min, review of branch t0541-raw-varraw, shared by the three)

- 2026-12-25 20:00 → 20:05 reviewer (5 min, re-review of 0c3c60641, shared)

## Log

- 2026-12-25 19:43 procobol-engineer: java sql 231/231 with the new case; committed 7497ed276. progress 100.

- 2026-12-25 19:18 procobol-engineer: cause: CobolSql.Memory.bytesPart/writePart made an Area part of 0 bytes (Cobol.checkPart). Fixed: 0 bytes return none. Tests: raw_longer block case now with RG-LEN 0, new an_empty_varraw_group_bound_in_a_block_4_8_6_8; java sql 231/231. Note: 10.2 6-8 says the length field of a VARCHAR output host variable in a block must be set to the maximum before the block; run does not check that (possible follow-up). progress 85.
- 2026-12-25 pm: created from T0518 report.

- 2026-12-25 19:50 reviewer: PASS for T0542 itself (bytesPart/writePart of 0 bytes; an_empty_varraw_group_bound_in_a_block_4_8_6_8 cross-checked in Java; docs en/zh/ja). The branch is returned for the T0541/T0544 items, see those files.

## Result

Done: Java bytesPart gives no bytes for a length 0 and writePart writes none, so a block bind of a VARRAW group with RG-LEN 0 works as in run. Tests: an_empty_varraw_group_bound_in_a_block_4_8_6_8 and the block case of raw_longer_than_its_host_variable_is_cut (RG-LEN 0), both cross-checked in Java. Docs en/zh/ja (using/input/sql, compatibility).

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
- 2026-12-25 19:44 pm: commits verified; review dispatched. Follow-ups -> T0561 (indicator -2 in descriptors/SQLDA), T0562 (10.2 6-8 VARCHAR length in blocks).
- 2026-12-25 19:50 pm: review RETURN (Java LONG-text limit unrecorded + indminus2 half dropped; java.md VARRAW line). PM: compiled/Java refusing short VARRAW accepted as documented limit until T0326. Sent to author.
- 2026-12-25 20:03 pm: 0c3c60641 verified; re-review sent.
- 2026-12-25 20:04 pm: re-review PASS; ready-to-merge at 0c3c60641 (next batch; batch 270 rerun already running).
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
