---
id: T0567
title: "ISO-2022-JP outside COBSQL: kanji X'2F' in UNIX file names, screen cursor on escape sequences, BMS LENGTH leaving ESC $ B open, BMS checks skipped on all-ASCII-byte lines"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0567-iso2022-outside-cobsql
branch: t0567-iso2022-outside-cobsql
depends: T0478
claims: crates/cobaltite-runtime/src/files.rs (text_of), crates/cobaltite-description/src/screens.rs, crates/cobaltite-description/src/cics/bms.rs
---

## Brief

Found while fixing T0478 (tasks/T0478-iso2022-column-split.md, Log 20:19 and 20:20, Result). After T0478, character stepping knows ISO-2022-JP escape sequences; four places still behave in ways no manual supports:
(a) a kanji byte X'2F' in a UNIX file name is no longer a separator for the mapping but is one for UNIX (ENOENT); (b) the screen cursor can stop on an invisible escape sequence and typing replaces its bytes; (c) BMS LENGTH=5 on '日本' accepts ESC $ B F| without the closing ESC ( B; (d) bms.rs statements() skips UCI001 and the non-ASCII-outside-quotes check on ISO-2022-JP lines because all bytes are ASCII.
Search manuals first (manual-researcher if needed); where silent, refuse at the place with a test reaching it (and register a point if it is a choice no manual settles). Docs en/zh/ja.

## Time

- 2026-12-25 22:08 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from the T0478 fix report.

## Result

## Notes for others
- 2026-12-25 22:07 pm: dispatched, worktree ../koopa-rs-t0567-iso2022-outside-cobsql from origin/main.
