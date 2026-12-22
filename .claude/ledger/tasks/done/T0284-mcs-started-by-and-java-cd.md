---
id: T0284
title: "MCS names follow-up: --started-by / COBALTITE_STARTED_BY counted in the source encoding; Java CD names"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 8
progress: 100
state: merged
worktree: ../koopa-rs-t0284-mcs-followup
branch: t0284-mcs-followup
depends: [T0267, T0268]
claims: [crates/cobaltite-mcs/src/lib.rs queue_names, cobaltite-java communication]
evidence: [tasks/T0267-mcs-names-encoding.md Result/Open; atcomm (SE 4.0 SP2)]
updated: 2026-12-23 07:05
commits: [077d7c29c, 7133f7f60]
finished: 2026-12-23 07:03
---

## Brief

From T0267 Open: (1) mcs lib.rs queue_names (--started-by, COBALTITE_STARTED_BY) counts 12 bytes of UTF-8, so a 5-6 kanji name that fits 12 bytes of Shift_JIS is falsely refused: count in the source encoding. (2) Java translation of CD names in the source encoding, equal to the interpreter (cross-check), or refuse with a reason if Java has no MCS.

## Time
- 2026-12-23 06:56 → 07:03 runtime-engineer (7 min)
- 2026-12-23 07:04 → 07:05 runtime-engineer (1 min)

## Log

- 2026-12-23 pm: created from T0267 Open.
- 2026-12-23 06:56 runtime-engineer: started in worktree koopa-rs-t0284-mcs-followup.
- 2026-12-23 06:59 runtime-engineer: (1) mcs lib.rs queue_names counts characters (1-12); bytes of the source encoding checked by cd::put_initial (already refuses >12 bytes); 2 mcs unit tests. (2) Java refuses the whole communication module (cobaltite-java src/lib.rs, per CD): pinned by new tests/communication.rs (Shift_JIS + EUC-JP). Docs communication.md + compatibility row ◐→✔ en/zh/ja. Progress 70% (written, not run).
- 2026-12-23 07:03 runtime-engineer: EC2: check --workspace --tests 0 warnings; -p cobaltite-mcs -p cobaltite-interp 0 failed; -p cobaltite-java all binaries ok incl. communication 1/1; mcs started_by 2/2; manual_pages 2/2 (after docs). Commit 077d7c29c. Progress 100% (brief steps 1+2, docs, tests).
- 2026-12-23 07:05 runtime-engineer: per PM, compatibility row kept ◐ (en/zh/ja) with reasons: Java only refuses CD names; component signal/socket/method names read lossily in the interpreter. manual_pages 2/2. Commit 7133f7f60.

## Result

Commit 077d7c29c on t0284-mcs-followup (from main 4bef3684a).

- cobaltite-mcs lib.rs queue_names: 1 to 4 names of 1 to 12 characters (was 12 bytes of UTF-8). The 12 bytes of the PIC X(12) item (atcomm) are counted in the source encoding by cd::put_initial (interp and native both call it), which refuses, not cuts. Tests: mcs lib tests started_by_counts_the_bytes_of_the_encoding_of_the_source_atcomm (6 kanji fit in Shift_JIS/EUC-JP, 7 refused with the byte count; 表 x6 = 12 bytes), started_by_has_1_to_4_names_of_1_to_12_characters_atcomm.
- Java: the translation refuses every program with a CD (cobaltite-java src/lib.rs, one error per CD), so no CD name is read in Java; nothing to translate. Pinned by new crates/cobaltite-java/tests/communication.rs cd_names_in_shift_jis_and_euc_jp_are_refused_with_the_module_atcomm.
- Docs en/zh/ja: communication.md (--started-by bullet: characters, then bytes of the encoding; Java bullet), compatibility.md row "Names which literals give" stays ◐ with reasons (Java only refuses CD names; component names read lossily).
- Tests (EC2): check --workspace --tests 0 warnings; -p cobaltite-mcs -p cobaltite-interp 0 failed; -p cobaltite-java 0 failed; manual_pages 2/2.
- Open: the compile harness still has no case for COBALTITE_STARTED_BY (covered by mcs unit tests via cd::put_initial, as T0267 noted). input.md left as is (claimed by T0277/T0250; not contradicted).
- Merge note: compatibility.md row "Names which literals give" may also be touched by T0277 (claims compatibility.md) - one-line conflict possible.

## Notes for others
- 2026-12-23 06:55 pm: dispatched from main 4bef3684a.
- 2026-12-23 07:04 pm: verified 077d7c29c; sent back: keep the names row at ◐ (Java refuses CD programs; T0285 open).
- 2026-12-23 07:05 pm: verified 7133f7f60; ready-to-merge.
- 2026-12-23 07:28 pm: merged in batch 214 (main d8963a744, pushed).
