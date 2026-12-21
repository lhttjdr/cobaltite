---
id: T0147
title: "CICS containers: CCSID 1200/1201/1202 conversions"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.3
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0147-cics-utf16
branch: t0147-cics-utf16
depends: [T0061, T0141]
claims: [crates/**/channels.rs 1200-family transforms, cics tests, docs/{,zh/,ja/}cics.md conversion table]
evidence: [CICS TS 5.3 Internet Guide SC34-7416-00 Appendix A Table 27 p. 396 (1201 utf-16be, 1202 utf-16le), 5.6 dfhtldy, IBM Globalization CCSID 1201/1202 (encoding schemes 7200/720B), dfhp3_dcprep (1200 big-endian without BOM); T0141 f6666b8c5]
commits: [d663a8be0, e05c1a43e]
updated: 2026-12-22
---
## Brief

Implement 1200<->1201 (bytes unchanged) and to/from 1202 (swap each 16-bit unit), 1200 with a BOM as dfhp3_dcprep says. BOM at the start of 1201/1202 data: no page says; keep that refused. Branch from T0061's final tip merged with f6666b8c5. Tests cite Table 27 / dfhtldy. Done: interp cics and native compile case green, docs en/zh/ja, compatibility row, 0 new warnings, committed.

## Time

- 2026-12-22 03:02 → 03:15 (13 min) runtime-engineer
- 2026-12-22 03:15 → 03:19 (4 min) runtime-engineer (BOM review)

## Log
- 2026-12-22 03:03 worktree from 021d08bb2 + merge f6666b8c5 (658441e1d).
- 2026-12-22 03:07 channels.rs: utf16_converted (1200<->1201 identity, 1202 swap, 1200 BOM FE FF/FF FE honoured and dropped per dfhp3_dcprep "respects ... inbound ... not able to retain ... outbound 1200 is UTF16-BE"; BOM at start of 1201/1202 and odd length refused). Test containers_of_utf16 (Table 27 / dfhtldy / dfhp3_dcprep); old refusal lines removed from containers_not_converted. Compile case cics-codepage-ibm gets 1200->1202.
- 2026-12-22 03:12 EC2: interp --test cics 59/59; cli compile compiled_programs_do_what_run_does 1/1 (not skipped); check --workspace --tests 0 warnings; rules manual_pages 2/2.
- 2026-12-22 03:13 PM notes (T0141 review): (1) BOM case handled explicitly and no-BOM case tested; docs say "1200 data without a byte order mark"; (2) cics.md stale 1201/1202 lines removed in en/zh/ja; todo.md:791 updated.
- 2026-12-22 03:15 commit d663a8be0; state review.
- 2026-12-22 03:19 PM: dropping the 1200 BOM needs more than dfhp3_dcprep. Unicode 15.0 ch03 D98 drops it in the UTF-16 scheme, D96 keeps FE FF as U+FEFF in UTF-16BE; IBM CCSID 1200 = scheme 7200 (BE order), not 720F (BOM-determined). Not settled → 1200 data starting FE FF/FF FE refused. Test containers_of_utf16 updated; evidence.md + cics.md en/zh/ja. EC2: interp cics 59/59, manual_pages 2/2, check 0 warnings. Commit e05c1a43e.
- 2026-12-22 03:23 reviewer: verdict PASS for d663a8be0+e05c1a43e. Checked Table 27 p. 396 (pdf p. 408), dfhp3_dcprep APG p. 296, ccsid1200/1201/1202 + es.html (7200/720B/720F), Unicode 15.0 D96-D98 p. 131, API ref BYTEOFFSET (offset in the requested code page, matches give_container after conversion). No confirmed bug, no hiding fallback; docs en/zh/ja, compatibility row, todo.md consistent. Doubts: untested (FE FF, 1202) mark and odd length from 1201/1202; FE FF in 1201/1202 arguably settled by D96/D97 + schemes 7200/720B, refusal still defensible since the BOM sentence of dfhp3_dcprep covers all three CCSIDs; reference/unicode PDF not yet in README/SHA256SUMS (PM note).

## Result
- d663a8be0 in t0147-cics-utf16 (on 021d08bb2 + f6666b8c5): PUT/GET CONTAINER convert among 1200/1201/1202 in cobaltite-description (shared by run and native).
- 1200 data starting with a BOM is refused (e05c1a43e): dfhp3_dcprep says the BOM is respected but not whether it is kept; Unicode 15.0 D98 (UTF-16 scheme: BOM not content) and D96 (UTF-16BE: FE FF is U+FEFF) and IBM CCSID 1200 scheme 7200 (BE order, not 720F) do not settle it.
- Refused: BOM at start of 1201/1202 data; odd byte count (no page).
- Docs: cics.md, compatibility.md (en/zh/ja), todo.md.

## Notes for others
- PM: reference/unicode/unicode-15.0-ch03.pdf (not committed), https://www.unicode.org/versions/Unicode15.0.0/ch03.pdf, SHA-256 cca252ce22090e0825d20621de504070636d9fe1bb5ba5d4271c9b7281635030, fetched 2026-12-22; needs a reference/README.md row and SHA256SUMS line.
- 2026-12-22 PM: merged in batch 192 (origin/main bd91316e7), moved to done.
