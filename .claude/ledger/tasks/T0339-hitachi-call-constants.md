---
id: T0339
title: "Hitachi COBOL2002: CALL constants by 拡張仕様編 25.4.5 (BY CONTENT/BY VALUE constants, NULL), replacing the 16.3.2 reading"
owner: runtime-engineer
priority: low
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0339-hitachi-call-constants
branch: t0339-hitachi-call-constants
depends: [T0024]
claims: [crates/cobaltite-semantics/src/calls.rs, crates/cobaltite-ir/src/calls.rs, rules HITACHI.toml, interp tests/pointers.rs]
evidence: 拡張仕様編 25.4.5 (04-70 p.502), 25.1.4 (e), 使用の手引 17.1.3 (2) p.345; T0024 Result and Notes for others
updated: 2026-12-23 15:35
---

## Brief

Implement 25.4.5 as T0024 found it (paths in tasks/T0024-calls-hitachi-channel.md Notes for others). Check table 17-1 cells in the PDF, not only the text layer. Tests name the pages; docs en/zh/ja; compatibility rows.

## Time
- 2026-12-23 15:18 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0024.
- 2026-12-23 15:35 runtime-engineer: started. Table 17-1 (使用の手引 3021-3-602-50 pp.345-346) read from the rendered PDF pages (pdfjs in scratchpad; the text layer has no Japanese): BY VALUE only; ○ 数字定数→2進項目, 英数字定数→英字/英数字/外部10進, 浮動→倍精度内部浮動 (COMP-2), ZERO→2進, NULL→指標データ/アドレス/ポインタ; 空白 = platform-dependent, user responsibility; × = must not; ※ AIX(32)/Linux(x86): ×※ becomes 空白. Hitachi has no run.by-value, so every CALL BY VALUE stays refused by "no rule for run.by-value"; BY CONTENT constants can run. Extra paths needed beyond claims: crates/cobaltite-rules/src/{lib,file}.rs (new null-arguments value), crates/cobaltite-semantics/tests/calls.rs; docs/todo.md is claimed by T0002 but the brief asks for the one Calls item, a one-item deletion.

## Result

## Notes for others
- 2026-12-23 15:18 pm: dispatched from t0024-calls-rest (main c775b65f1); refill parallel slots.
