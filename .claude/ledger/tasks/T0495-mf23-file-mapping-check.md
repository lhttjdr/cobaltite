---
id: T0495
title: "MF 2.3 (levels 16-18) file-name mapping checked against the VC 2.3 U2 ja pages (dd_ only, ';' path lists on UNIX?)"
owner: manual-researcher
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0495-mf23-file-mapping
branch: t0495-mf23-file-mapping
depends:
claims: research first (task Result, docs/evidence); code later in crates/cobaltite-runtime/src/files.rs after T0243
---

## Brief

From T0243 (tasks/T0243-mf-3-2-file-name-mapping.md, Result): levels 16-18 use `EveryElement`, which cites ED 3.0+ and SE 4.0 SP2 for `DD_`. The VC 2.3 U2 ja page BKFHFHNAMEU002 (now in reference/) names only `dd_`, and BKFHFHNAMES009 shows ';' path lists on UNIX. 2.3 is the main MF target: a wrong mapping opens the wrong file. Research step: read all COBOL Server / VC / ED 2.1-2.3 (ja first, en) file-name mapping pages, state the exact 2.3 rule (prefixes, dd_/DD_, $ forms, path-list separator per platform, COBDATA, extension, cobconfig path) with page IDs, compare with the current code (files.rs MappingVersion for 16-18, configuration.rs), and list exact changes and tests. Then the code part follows T0243 in files.rs (runtime-engineer).

## Time
- 2026-12-25 11:55 → (open) manual-researcher

## Log

- 2026-12-25 pm: created from the T0243 research report.

- 2026-12-25 11:55 manual-researcher: started; reading T0243 Result, reference/ VC 2.3 pages, files.rs.

## Result

## Notes for others
