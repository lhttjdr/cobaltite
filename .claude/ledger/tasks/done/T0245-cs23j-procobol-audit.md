---
id: T0245
title: "Pro*COBOL option profile audit (details kept locally)"
owner: procobol-engineer
priority: high (user 2026-12-23)
size: S
estimate_h: 0.6
actual_min: 8
started: 2026-12-23 02:56
finished: 2026-12-23 03:04
progress: 100
state: merged
worktree: ../koopa-rs-t0245-cs23j-procobol
branch: t0245-cs23j-procobol
depends: []
claims: [none in the repo]
evidence: [kept outside the repo]
commits: []
updated: 2026-12-23 03:08
---

## Brief

Audit a set of a Pro*COBOL setup. The list is confidential to the user and kept outside the repo: C:/Users/lhttjdr/.cobaltite/local-profile.md. Results go to C:/Users/lhttjdr/.cobaltite/audit-T0245.md, never into the repo. Follow-ups are proposed as generic product work with page IDs.

## Time

- 2026-12-23 02:56 → 03:04 procobol-engineer (8 min)

## Log

- 2026-12-23 pm: created from the user's notes (kept outside the repo); dispatched.
- 2026-12-23 02:58 procobol-engineer: read option handling (cobaltite-rules oracle.rs, grammars pro_cobol.rs), NLS/charset path (description sql.rs, sql/nls.rs, sql/oracle.rs, vendor/oracle), JDBC (CobolDatabase.java), Pro*COBOL 19c ch. 14.7 and 4.9, Globalization Support Guide 19.
- 2026-12-23 03:00 procobol-engineer: coordinator's rule change: results stay outside the repo; no repo edits, no commit (worktree untouched).
- 2026-12-23 03:04 procobol-engineer: audit written outside the repo; progress 100 (all brief items covered: each option, defaults, NLS, byte semantics; run-only points given as commands there).

## Result

Audit done; results kept outside the repo (path given to the PM). No commits, no docs. Generic follow-up proposals (product work):
- P1 INCLUDE=path of Pro*COBOL taken as the search list of EXEC SQL INCLUDE only (current directory, INCLUDE paths in order, standard files), instead of refused (19c 14.7.24 GUID-FEDE115B; 2.3.3.2). S–M, 1–1.5 h.
- P2 Session NLS_LANGUAGE/NLS_TERRITORY from the description's NLS_LANG after CONNECT, Rust (ODPI-C) and Java (JDBC) alike (Globalization Support Guide 19, GUID-7ADAF88C, GUID-1EAA7CFD). S, 1 h.
- P3 SQLERRMC/SQLERRML and SQLGLM cut and counted in bytes of the NLS_LANG character set, not UTF-8 (sql.rs prefix_bytes). S, 0.5 h.
- P4 PIC X values whose bytes do not round-trip through Oracle's JA16SJIS table (NEC-selected IBM extensions, NEC/IBM duplicates, invalid bytes) refused instead of silently changed, where the client and database character sets are the same (Globalization Support Guide 19, GUID-372A5104). S, 1 h; byte-transparent binding through ODPI-C encoding = NLS_LANG charset later, L, 6–8 h.
- P5 SQLCHECK: refuse embedded PL/SQL under SYNTAX in strict mode (S, 0.5 h); with SEMANTICS check table/column names against DECLARE TABLE or the dictionary as check diagnostics (M, 3–4 h) (19c 14.7.54 GUID-314BF652, Table 14-5).
- P6 Value checks of RELEASE_CURSOR/HOLD_CURSOR (boolean) and MAXLITERAL (integer; inline only before the first EXEC SQL) (19c GUID-79149A44, GUID-EF5CB1FC). S, 0.3 h.
- P7 (only if needed) PIC N in JA16SJIS with NLS_NCHAR unset (19c 4.9, 4.9.7). M, 3 h.
Box runs to confirm P2/P3/P4: commands in the outside file.

## Notes for others
- 2026-12-23 03:08 pm: verified (outside file present, worktree clean); closed. Follow-ups T0248, T0249, T0250.
