---
id: T0339
title: "Hitachi COBOL2002: CALL constants by 拡張仕様編 25.4.5 (BY CONTENT/BY VALUE constants, NULL), replacing the 16.3.2 reading"
owner: runtime-engineer
priority: low
size: M
estimate_h: 1.5
actual_min: 24
progress: 100
state: merged
worktree: ../koopa-rs-t0339-hitachi-call-constants
branch: t0339-hitachi-call-constants
depends: [T0024]
claims: [crates/cobaltite-semantics/src/calls.rs, crates/cobaltite-ir/src/calls.rs, rules HITACHI.toml, interp tests/pointers.rs]
evidence: 拡張仕様編 25.4.5 (04-70 p.502), 25.1.4 (e), 使用の手引 17.1.3 (2) p.345; T0024 Result and Notes for others
updated: 2026-12-23 15:46
commits: [e9292b85d, 2966f4531]
finished: 2026-12-23 15:38
---

## Brief

Implement 25.4.5 as T0024 found it (paths in tasks/T0024-calls-hitachi-channel.md Notes for others). Check table 17-1 cells in the PDF, not only the text layer. Tests name the pages; docs en/zh/ja; compatibility rows.

## Time
- 2026-12-23 15:18 → 15:38 runtime-engineer (20 min)
- 2026-12-23 15:42 → 15:46 runtime-engineer (4 min)

## Log

- 2026-12-23 pm: created from T0024.
- 2026-12-23 15:22 runtime-engineer: started. Table 17-1 (使用の手引 3021-3-602-50 pp.345-346) read from the rendered PDF pages (pdfjs in scratchpad; the text layer has no Japanese): BY VALUE only; ○ 数字定数→2進項目, 英数字定数→英字/英数字/外部10進, 浮動→倍精度内部浮動 (COMP-2), ZERO→2進, NULL→指標データ/アドレス/ポインタ; 空白 = platform-dependent, user responsibility; × = must not; ※ AIX(32)/Linux(x86): ×※ becomes 空白. Hitachi has no run.by-value (and, found later, no run rules at all: its programs are refused whole). Extra paths needed beyond claims: crates/cobaltite-rules/src/{lib,file}.rs (new null-arguments value), crates/cobaltite-semantics/tests/calls.rs; docs/todo.md is claimed by T0002 but the brief asks for the one Calls item, a one-item deletion.
- 2026-12-23 15:34 runtime-engineer: code done (semantics hitachi_constant + BY CONTENT sizes; ir BY CONTENT int/ZERO 4-byte binary, float COMP-2; NullArguments::PointerByValue "pointer-by-value" for HITACHI, needs run.by-value, refuses unknown address length); docs compatibility/evidence en/zh/ja, todo item replaced by the open table 17-1 receiving-item check.
- 2026-12-23 15:37 runtime-engineer: EC2: semantics --test calls 21/21, interp --test pointers 17/17 (new constants_of_hitachi_call_25_4_5 in both), semantics --test understood 12/12, cobaltite-rules all (lib 66, files 16, manual_pages 3, others) passed; cargo check --workspace --tests 0 warnings. Commit e9292b85d. progress 100 (all brief items done).

- 2026-12-23 15:41 reviewer: reviewed e9292b85d read-only: no confirmed bug; 25.4.5 text checked against GD450550 (26.4.5, 3020-3-D45-Q0), table 17-1 not re-rendered (no pdftoppm); minor: Some(n) address-size refusal untested, check.calls.literal description stale (ids.rs, json.md en/zh/ja), HITACHI syntax + refused now gets COBOL 85 message. Verdict: ready to merge.

- 2026-12-23 15:46 runtime-engineer: review fixes in 2966f4531: test for the address-length (2 bytes) refusal; HITACHI + "refused" message names 25.4.5 again (BY VALUE: not supported by these rules; otherwise 25.4.5 refusal), tested; check.calls.literal reworded in ids.rs and json.md en/zh/ja. EC2: interp pointers 17/17, semantics calls 21/21, semantics lib 18/18, cli json 20/20; check --workspace --tests 0 warnings.

## Result

Commits e9292b85d, 2966f4531 (review fixes) (t0339-hitachi-call-constants). Hitachi CALL constants per 拡張仕様編 25.4.5: semantics refuses constants BY REFERENCE, decimals/>9 digits, figuratives other than ZERO/NULL, other constants (rule 1) and compares BY CONTENT parameters with 4-byte binary / COMP-2 / alnum length (GR 3); lowering passes BY CONTENT ints and ZERO as 4-byte binary, floats as COMP-2; NULL only BY VALUE as a null pointer of storage.address (17.1.3 (2)), new rule value calls.null-arguments = "pointer-by-value". Table 17-1 cells read from rendered pages (in compatibility.md). Hitachi programs still do not run at all (HITACHI-run has no run rules), so the interp test uses MF/IBM run rules with Hitachi CALL rules; Java/native consume the same IR and have no Hitachi runs, so nothing to cross-check. Open (todo.md Calls): receiving items of table 17-1 BY VALUE not checked. Note: docs/todo.md is claimed by T0002 (one-item edit in Calls). check.calls.literal description reworded in 2966f4531.

## Notes for others
- 2026-12-23 15:18 pm: dispatched from t0024-calls-rest (main c775b65f1); refill parallel slots.
- 2026-12-23 15:39 pm: e9292b85d verified; review dispatched.
- 2026-12-23 15:42 pm: review passed; 3 small fixes (refusal test, Hitachi message, check.calls.literal wording) sent back.
- 2026-12-23 15:46 pm: 2966f4531 verified; ready-to-merge (batch 231; todo.md conflict with T0002 possible).
- 2026-12-23 15:48 pm: in batch 231.
- 2026-12-23 16:01 pm: merged in batch 231 (main 445a59191, pushed).
