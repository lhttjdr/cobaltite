---
id: T0640
title: "Micro Focus on UNIX: dd_LPT1=\">lp\" (pipe to a printer or command) is refused at OPEN; ASSIGN TO PRINTER-1 without a name (LPT2) unsupported"
owner: runtime-engineer
priority: high
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0638
claims: crates/cobaltite-interp/src/files.rs, crates/cobaltite-ir/src/files.rs, Java file runtime, docs of file name mapping
---

## Brief

Left by T0638. Documented Micro Focus code still refused; downstream is UNIX.
1. Names that start a process (">cmd", "<cmd", "|cmd") from dd_ values and literals: find every page (file handler, file name mapping) and its rules on status, CLOSE and the exit code; then run them on UNIX, in Java too, or refuse with the page.
2. ASSIGN TO PRINTER-1 (and further) without a name: LPT2 ... on UNIX by the pages.
Check first what is really refused today (read from the code only).

## Time

## Notes for others
- 2026-12-26 04:14 pm: created from T0638.
