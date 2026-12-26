---
id: T0639
title: "Micro Focus: OSVS, DOSVS, VSC2x, COBOL37x, ENTCOBOL, MVS, OS390, BS2000, ISO2002 do not reset FLAGSTD, PROGID-COMMENT (six: COMS85), which their lists name"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0636
claims: crates/cobaltite-grammars/src/dialects.rs (DIALECT_WORDS), crates/cobaltite-parser/tests/dialects.rs, docs dialects/compatibility/options.md
---

## Brief

Left by T0636 (tasks/T0636-*.md, table and Open). Set each DIALECT from its own list by level, as done there for MF and ANS85, and compare the whole list of each with its pages in the versions held. Also: ANS85 of 12.0 not read; the MFCOMMENT/SOURCEFORMAT readers use the 11.0 list at level 11 (Server Express 2.x) too. Medium: only an earlier setting before DIALECT shows it, mostly in flagging.

## Time

## Notes for others
- 2026-12-26 04:04 pm: created from T0636.
- 2026-12-26 04:07 pm: from the review of T0636: DIALECT"ANS85" FLAG"x" FLAGAS"S" reports by both FLAG and FLAGSTD, HRCDRHCDIR3E says to use only one: settle it here.
- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).
