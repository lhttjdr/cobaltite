---
id: T0172
title: "MF/IBM/GC with UTF-8 sources: are columns bytes? (today Koopa widths, a line crossing 72 in bytes runs silently)"
owner: manual-researcher
priority: high
size: M
estimate_h: 1
actual_min: 0
progress: 40
started: 2026-12-22 05:54
state: running
worktree:
branch:
depends: [T0169]
claims: []
evidence: [MF glossary (cited in T0169 review), IBM SC27-8713-03 p. 809]
commits: []
updated: 2026-12-22 06:10
---

## Brief

Found in the T0169 review (tasks/T0169-straddle-unknown-bytes.md Log 05:45): the MF glossary and IBM SC27-8713-03 p. 809 point to byte columns for UTF-8 sources too, but Cobaltite counts Koopa widths for UTF-8 in MF/IBM/GC (`Dialect::counts_bytes` only for non-UTF-8 encodings, T0157). A UTF-8 line whose bytes cross column 72 runs without a message. Research first (MF per version, IBM, cobc 3.2 for GC with -std values), record in evidence.md; then an implementation task (runtime-engineer: cobaltite-cobol program_area/util, formatter, LSP) is split off with the decision. Note the earlier user decision: Pro*COBOL 11.1+ UTF-8 non-ASCII is refused everywhere — keep it. Start after T0169 is merged (same files).

## Time
- 2026-12-22 05:54 → (open) manual-researcher

## Log
- 2026-12-22 05:54 manual-researcher: started; reading T0169 MF search extension

- 2026-12-22 06:10 manual-researcher: cobc 3.2 measured (-std=default/mf/ibm, fixed and -fformat=variable, UTF-8): bytes in every case; 72|73 split keeps the lead byte silently, 6|7 and 7|8 splits give invalid indicator. MF VC 12 en SOURCE-ENCODING/RUNTIME-ENCODING/Unicode Support/cobutf8 pages fetched: silent on columns; free format 256 bytes in UTF8 (VC 11/12 en, ja 3.0-11). Progress 40% (GC done, MF partly, IBM open).

## Result

## Notes for others
