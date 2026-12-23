---
id: T0024
title: "Calls: Hitachi CALL constants research (25.4.5); implementation in T0339, ASSIGN CHANNEL in T0340"
owner: manual-researcher
state: merged
priority: low
size: M
estimate_h: 1.0
actual_min: 16
progress: 100
started: 2026-12-23 14:43
finished:
worktree: ../koopa-rs-t0024-calls-rest
branch: t0024-calls-rest
depends: []
claims:
  - crates/cobaltite-semantics/**
evidence:
  - COBOL2002 言語 拡張仕様編 04-70 (3021-3-605-60) 25.4.5 p.502, 25.1.4 p.484, 16.3.2 p.324
  - 3020-3-D45-Q0 26.4.5 GD450550, 26.1.4 GD450535; 3020-3-D45-J0 24.4.5 GD450532, 24.1.4 GD450517
  - COBOL2002 使用の手引 手引編 3021-3-602-50 17.1.3 (2) pp.345-346
commits: [939f35553]
updated: 2026-12-23 14:59
---

## Brief

todo.md "Calls": (1) Hitachi 標準仕様編 10.8.4 CALL is missing (manual-researcher first); (2) a container is compared with the programs it is passed on to only when the channel is named by a literal or a known item, not when its name comes from ASSIGN CHANNEL.

## Time

- 2026-12-23 14:43 → 14:59 manual-researcher (16 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 14:43 manual-researcher: started part (1), Hitachi CALL 10.8.4 research in worktree koopa-rs-t0024-calls-rest
- 2026-12-23 14:53 manual-researcher: found 拡張仕様編 25.4.5 (04-70 p.502; 3020-3-D45-Q0 26.4.5, -J0 24.4.5, 605-40/-50 25.4.5): literal-3 BY CONTENT (alnum, integer <=9 digits, float, ZERO; received BY REFERENCE as same-length alnum / 4-byte binary / COMP-2), literal-4 BY VALUE also NULL; 25.1.4(e) NULL BY VALUE; 使用の手引 17.1.3(2) NULL = pointer 4/8 bytes. Current docs and code (constants only BY VALUE, NULL refused) contradict it. 10.8.4 itself still not found (CD-ROM link folder cobol_CDRM3203A0 has only the UNIX 使用の手引 3000-3-D42-90). progress 50% = research done, docs/commit left
- 2026-12-23 14:59 manual-researcher: committed 939f35553 on t0024-calls-rest (docs en/zh/ja compatibility.md new section "Constants as arguments of CALL in COBOL2002" + corrected rows, evidence.md#hitachi-call-constants + corrected T0023 line, todo.md Calls item narrowed, reference README 2 rows + 10 SHA256SUMS lines for reference/hitachi/3020-3-d45-{j0,q0}/). No cargo run (docs only; Hitachi GD45 page names are not matched by manual_pages). progress 35% = part (1) research done; implementation of 25.4.5 and part (2) left. Part (1) handed back to PM.

## Result

Part (1), manual-researcher, 2026-12-23: commit 939f35553 (t0024-calls-rest). 10.8.4 of the 標準仕様編 is still not to be had (CD-ROM only; searched local PDFs, web, itpfdoc CD-ROM link folder, Wayback CDX), but 拡張仕様編 25.4.5 settles the constants: BY CONTENT and BY VALUE take alnum / integer <=9 digits / floating-point / ZERO, BY VALUE also NULL; BY REFERENCE none. The earlier docs and code (constants only BY VALUE, NULL refused per 16.3.2) were wrong. Docs: compatibility.md, evidence.md (en/zh/ja), todo.md, reference/README.md, SHA256SUMS. Tests: none run (docs only). Open: implementation (see Notes) and part (2).

## Notes for others
- 2026-12-23 14:42 pm: part (1) research dispatched to manual-researcher; part (2) after.
- 2026-12-23 14:59 manual-researcher → runtime-engineer (implementation of part (1), not done by me):
  - 25.4.5 (04-70 p.502) allows a constant BY CONTENT: alnum (received BY REFERENCE as an item of its length), integer <=9 digits without decimal point and ZERO (4-byte binary), floating-point (COMP-2). Now refused for HITACHI in crates/cobaltite-semantics/src/calls.rs:748 (NumericArguments::Hitachi). Also check what alnum and floating-point constants BY CONTENT do today. Numeric with decimal point or >9 digits stays refused (rule 1).
  - 25.4.5 rule 1 + 25.1.4 (e): NULL BY VALUE allowed, passed as a pointer of 4 bytes (AIX(32), Linux(x86)) or 8 (AIX(64), Linux(x64)) (使用の手引 3021-3-602-50 17.1.3 (2) p.345); receiving items per table 17-1: index, address, pointer items. Windows size not stated. Now refused: crates/cobaltite-ir/src/calls.rs:692,721 (message cites 16.3.2), crates/cobaltite-rules/rules/HITACHI.toml:43-48 (comments wrong), crates/cobaltite-rules/src/lib.rs:363 (doc comment), test crates/cobaltite-interp/tests/pointers.rs:206,244. Read table 17-1 cells in the PDF itself before relying on them (only the text layer was read).
  - NULL BY REFERENCE / BY CONTENT stay refused, but the message should cite 25.4.5 rule 1, not 16.3.2.
  - Tests should name "拡張仕様編 25.4.5" (and 25.1.4, 使用の手引 17.1.3); then update the docs rows marked "not yet" / "still refuses" in compatibility.md (en/zh/ja) and drop the todo.md Calls item for Hitachi.
- 2026-12-23 15:00 pm: 939f35553 verified (docs); closed as research; implementation -> T0339, part 2 -> T0340.
- 2026-12-23 15:29 pm: merged in batch 229 (main f1aab82c1, 3025/0, oracle 45+10+6).
