---
id: T0280
title: "T0273 S6: optional hex bytes field in CFG/DFD JSON"
owner: runtime-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 16
progress: 100
state: merged
worktree: ../koopa-rs-t0280-literal-bytes-json
branch: t0280-literal-bytes-json
depends: [T0276]
claims: [graph/json export, docs json.md graph-export.md]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
commits: [1d589ed23]
finished: 2026-12-23 07:11
updated: 2026-12-23 07:11
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S6. Keep scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 06:55 → 07:11 runtime-engineer (16 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:57 runtime-engineer: started; read T0273 design S6, T0276 Result.
- 2026-12-23 07:03 runtime-engineer: code done (core encoder_bytes, backend Retained.source_bytes -> model, graph Statement.bytes), test cli graph two_code_characters_have_bytes_hrlhlhdbcs0zu902, docs graph-export/input/compatibility en/zh/ja; progress 60% (code+docs, tests not run)
- 2026-12-23 07:10 runtime-engineer: EC2 check --workspace --tests 0 warnings; core encoder_bytes 1/1; -p cobaltite-graph -p cobaltite-backend all green; cli --test graph 34 passed (2 ignored, ArcadeDB) incl. new two_code_characters_have_bytes_hrlhlhdbcs0zu902, --test bad_bytes 4/4; rules manual_pages 2/2.
- 2026-12-23 07:11 runtime-engineer: committed 1d589ed23; progress 100% (code, test, docs done).

## Result
Done. Commit 1d589ed23 on t0280-literal-bytes-json (from t0276 cf3b7dc19).

- Graph (`cobaltite analyze`): a `Statement` whose `text` has a two-code character whose source code is not the one the encoder gives (WHATWG: ≒ X'81E0', 纊 X'FA5C') gets `bytes` = hex (upper case) of the text (same 200 chars) with the source codes. Absent otherwise, so other JSON is unchanged; also absent where a code is not known (documented). Ids and names stay text.
- Plumbing: backend `Retained.source_bytes` (from ParseOutcome) -> `semantics::model` passes it to `Options::source_bytes` (was empty) -> graph `Places.codes`. Core: new `util::encoder_bytes(c, encoding)` (canonical code, test). Core util and backend were not claimed by any running task.
- Keys: unit key hashes source bytes (and the binary), so a code-only change changes the unit; unchanged units keep keys (tested in the upper layer).
- Test: apps/cobaltite-cli/tests/graph.rs two_code_characters_have_bytes_hrlhlhdbcs0zu902 (NEC.cbl with X'8790', copybook, both codes in one literal; JIS.cbl X'81E0' only has no bytes; upper layer).
- Docs: graph-export.md (section "Characters with two codes", Statement row, Tests list), input.md bullet, compatibility.md row note; en/zh/ja.
- Not run: NIST, golden (no grammar/core-parse change).

## Notes for others
- 2026-12-23 06:54 pm: dispatched on top of t0276-literal-bytes-ir cf3b7dc19.
- 2026-12-23 07:11 pm: verified 1d589ed23; ready-to-merge (batch 215).
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
