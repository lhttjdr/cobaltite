---
id: T0416
title: "MF: IDXFORMAT"3" refused without indexed files; extfh.cfg / $EXTFH not read and nothing says so"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 44
progress: 75
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0416-idxformat-extfh
branch: t0416-idxformat-extfh
depends: T0401 (options.rs)
commits: [1ef5ed692]
claims: crates/cobaltite-rules/src/options.rs (IDXFORMAT), file handler config reading, tests, docs (en/zh/ja), reference/ pages
---

## Brief

(1) IDXFORMAT"3" is refused even in a program with no indexed file, while "0" is accepted; Cobaltite writes neither format. Refuse only where an indexed file is opened (with the page), accept otherwise; test both. (2) $EXTFH / extfh.cfg is never read and nothing says so (a file with an MF header opens with status 39). Download the 2.3 file-handler configuration pages into reference/ (README row + SHA256SUMS), then either read the options that matter (IDXFORMAT, …) or refuse/warn explicitly when a configuration is given that Cobaltite does not apply. Decide with pages; record the search.

## Time
- 2026-12-25 03:14 → 03:48 runtime-engineer (34 min)
- 2026-12-25 03:48 → 03:58 reviewer (10 min)
- 2026-12-25 03:58 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

- 2026-12-25 03:58 reviewer: REVIEW 1ef5ed692 → CHANGES REQUIRED (2 must-fix, 2 minor). (1) MUST: config IDXFORMAT≠0/8 is refused at OPEN/sort_open at run time (interp files.rs:271, sorting.rs:113, native cbl_open/sort_open), so earlier statements run; extfh-idxformat-mf.shows even pins BEFORE + written SEQ file; SORT ... GIVING F runs the whole input phase first. A static check is possible: interp start() (lib.rs ~197) already holds all lowered programs and refuses EXEC SQL/CICS by scanning operations right after configuration::start; after handler::start scan Operation::Open/SortUsing/SortGiving of indexed files without index_format_given (tag is ignored anyway, so decidable); native cbl_start has meta.files shapes (add an opened flag or refuse any indexed file). Then fix the test to !BEFORE. (2) MUST: 2.3U2 BKFHFHCNFGS008 (in the downloaded set) lists six more extfh.cfg options (MAXSTRIPEDIGITS def 2, MAXSTRIPEFILES def 16, MAXSTRIPESIZE def 1GB, STRIPE-x, STRIPENAMETYPE def 0, STRIPING def OFF; case-insensitive, examples Striping=on in S009). handler.rs refuses them as "no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)" — false message, and the unit test uses MAXSTRIPEDIGITS as the example non-option; STRIPING=OFF (default) refused against the default-only policy; docs say 71 options. Classify them (STRIPE-x Not; others default only, case-insensitive) and fix test/docs en/zh/ja. (3) minor: reference/SHA256SUMS line of visual-cobol-2.3-u2-ja/sources.tsv stale (file got 80+ rows appended; sha256sum -c FAILED). (4) minor/doubt: HRFLRHEXFH15 says IDXFORMAT 17-21 cannot be under [XFH-DEFAULT] (accepted, refused only at OPEN); UNIX COBDIR with several paths joined as one path (silently misses); EXTFH set by the program itself before its first OPEN is not seen (pages do not say when the file is read). Spot-check of classification (IDXFORMAT, ACUFH, IDXNAMETYPE, FILEMAXSIZE, FASTREAD, LOADONTOHEAP, NODESIZE, LSRECDELIM, RELRECDELIM, LSFILETERM, KEYCHECK, SPACEFILL, EXPANDTAB, INSERTNULL, LOCKTYPE, C$FORMAT, INTEROP, FILESUFFIX, CONVERTSTATUS): all match their pages. Comment refusal OK: no comment syntax in VC 2.3U2/8.0/11.0 format+example pages (amc), SE 4.0 SP2 fhcnfg, ED 11.0 local pages. IDXFORMAT"2" refusal matches HRCDRHCDIR3N comment. Lowering refusals reached by index_format_hrcdrhcdir3n (OPEN, SORT USING/GIVING, MERGE USING). zh/ja present, CJK spacing clean; todo Java item present. Merge with main: textual conflicts only in docs (compat README en/zh/ja rows, evidence README en/zh/ja) and reference/SHA256SUMS; no code conflicts; take main rows and re-add the extfh text to the 2.3U2 cell. Build/warnings not checked (no cargo here).
## Result

Done (1ef5ed692, branch t0416-idxformat-extfh):
- IDXFORMAT directive: taken with 0-255 (bare and "2" refused: "2" cannot be with ANS85, HRCDRHCDIR3N); "0"/"8" as without it; another format: OPEN, SORT/MERGE USING/GIVING of an indexed file refused at lowering (cobaltite-ir Lowerer::check_index_format). Programs without indexed files run. IDXFORMAT added to ANYWHERE (between programs ok; in a program refused as other setting changes).
- EXTFH/extfh.cfg: new crates/cobaltite-runtime/src/handler.rs, read from configuration::start (rule run.configuration = micro-focus; interp and native). Location: EXTFH, then UNIX $COBDIR/etc then cwd, Windows cwd then %COBDIR%\etc (SE 4.0 SP2 fhcnfg 6.1, VC 8.0 BKFHFHCNFGU002; 2.3 silent). 71 options of HRFLRHEXFH0P classified: 16 any value, 4 platform default, 6 never, 44 default only; unknown names, comment lines refused at start. Config IDXFORMAT other than 0/8 refuses OPEN/SORT open of an indexed file at run time (before the open), unless the program has IDXFORMAT (wins, HRFLRHEXFH15).
- Reference: 96 VC 2.3 U2 pages (reference/micro-focus/visual-cobol-2.3-u2-ja/, sources.tsv, README row, SHA256SUMS).
- Docs en/zh/ja: execution.md new section, options.md, option-effects.md, compatibility README (2.3U2 Reference cell), evidence/README.md; todo.md: Java does not read extfh.cfg yet.
- Tests: options.rs unit tests, mf_directives row, handler unit tests (3), interp index_format_hrcdrhcdir3n, cli compile cases extfh-idxformat-mf, -sort-mf, -given-mf, extfh-option-mf.
Open: Java translation does not read extfh.cfg (todo.md). Config refusal at OPEN is at run time (statements before it have run), like NOKEYCHECK.

## Notes for others
- 2026-12-25 03:13 pm: dispatched from T0401 tip b68e4de7b. T0403 follows from this tip (options.rs).
- 2026-12-25 03:48 pm: report received (1ef5ed692); review dispatched (key: run-time OPEN refusal vs refuse-before-run rule).
- 2026-12-25 03:58 pm: review must-fix 1-2 + minor sent back.
