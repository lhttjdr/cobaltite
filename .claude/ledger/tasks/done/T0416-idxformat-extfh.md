---
id: T0416
title: "MF: IDXFORMAT"3" refused without indexed files; extfh.cfg / $EXTFH not read and nothing says so"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 67
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0416-idxformat-extfh
branch: t0416-idxformat-extfh
depends: T0401 (options.rs)
commits: [1ef5ed692, d6c8077f9, 88b76f0f7]
claims: crates/cobaltite-rules/src/options.rs (IDXFORMAT), file handler config reading, tests, docs (en/zh/ja), reference/ pages
---

## Brief

(1) IDXFORMAT"3" is refused even in a program with no indexed file, while "0" is accepted; Cobaltite writes neither format. Refuse only where an indexed file is opened (with the page), accept otherwise; test both. (2) $EXTFH / extfh.cfg is never read and nothing says so (a file with an MF header opens with status 39). Download the 2.3 file-handler configuration pages into reference/ (README row + SHA256SUMS), then either read the options that matter (IDXFORMAT, …) or refuse/warn explicitly when a configuration is given that Cobaltite does not apply. Decide with pages; record the search.

## Time
- 2026-12-25 03:14 → 03:48 runtime-engineer (34 min)
- 2026-12-25 03:48 → 03:58 reviewer (10 min)
- 2026-12-25 03:58 → 04:17 runtime-engineer (19 min)
- 2026-12-25 04:17 → 04:21 reviewer (4 min)

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

- 2026-12-25 03:58 reviewer: REVIEW 1ef5ed692 → CHANGES REQUIRED (2 must-fix, 2 minor). (1) MUST: config IDXFORMAT≠0/8 is refused at OPEN/sort_open at run time (interp files.rs:271, sorting.rs:113, native cbl_open/sort_open), so earlier statements run; extfh-idxformat-mf.shows even pins BEFORE + written SEQ file; SORT ... GIVING F runs the whole input phase first. A static check is possible: interp start() (lib.rs ~197) already holds all lowered programs and refuses EXEC SQL/CICS by scanning operations right after configuration::start; after handler::start scan Operation::Open/SortUsing/SortGiving of indexed files without index_format_given (tag is ignored anyway, so decidable); native cbl_start has meta.files shapes (add an opened flag or refuse any indexed file). Then fix the test to !BEFORE. (2) MUST: 2.3U2 BKFHFHCNFGS008 (in the downloaded set) lists six more extfh.cfg options (MAXSTRIPEDIGITS def 2, MAXSTRIPEFILES def 16, MAXSTRIPESIZE def 1GB, STRIPE-x, STRIPENAMETYPE def 0, STRIPING def OFF; case-insensitive, examples Striping=on in S009). handler.rs refuses them as "no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)" — false message, and the unit test uses MAXSTRIPEDIGITS as the example non-option; STRIPING=OFF (default) refused against the default-only policy; docs say 71 options. Classify them (STRIPE-x Not; others default only, case-insensitive) and fix test/docs en/zh/ja. (3) minor: reference/SHA256SUMS line of visual-cobol-2.3-u2-ja/sources.tsv stale (file got 80+ rows appended; sha256sum -c FAILED). (4) minor/doubt: HRFLRHEXFH15 says IDXFORMAT 17-21 cannot be under [XFH-DEFAULT] (accepted, refused only at OPEN); UNIX COBDIR with several paths joined as one path (silently misses); EXTFH set by the program itself before its first OPEN is not seen (pages do not say when the file is read). Spot-check of classification (IDXFORMAT, ACUFH, IDXNAMETYPE, FILEMAXSIZE, FASTREAD, LOADONTOHEAP, NODESIZE, LSRECDELIM, RELRECDELIM, LSFILETERM, KEYCHECK, SPACEFILL, EXPANDTAB, INSERTNULL, LOCKTYPE, C$FORMAT, INTEROP, FILESUFFIX, CONVERTSTATUS): all match their pages. Comment refusal OK: no comment syntax in VC 2.3U2/8.0/11.0 format+example pages (amc), SE 4.0 SP2 fhcnfg, ED 11.0 local pages. IDXFORMAT"2" refusal matches HRCDRHCDIR3N comment. Lowering refusals reached by index_format_hrcdrhcdir3n (OPEN, SORT USING/GIVING, MERGE USING). zh/ja present, CJK spacing clean; todo Java item present. Merge with main: textual conflicts only in docs (compat README en/zh/ja rows, evidence README en/zh/ja) and reference/SHA256SUMS; no code conflicts; take main rows and re-add the extfh text to the 2.3U2 cell. Build/warnings not checked (no cargo here).
- 2026-12-25 04:00 runtime-engineer: merged main (d6c8077f9; text conflicts only, extfh text re-added to the 2.3U2 cells).
- 2026-12-25 04:08 runtime-engineer: rework coded: run-time OPEN checks reverted (keyed.rs, interp files.rs/sorting.rs, native back to b68e4de7b); IR Keyed::is_opened set at check_index_format (OPEN, SORT/MERGE USING, GIVING), OR-ed in llvm emit for EXTERNAL/GLOBAL; interp start() and native cbl_start refuse before the first statement (Failure::Input / end_before, same text, least file name). handler.rs: 6 striping options (BKFHFHCNFGS008, any case; STRIPE-x refused, others default only), IDXFORMAT 17-21 under [XFH-DEFAULT] refused (HRFLRHEXFH15), option before the first tag refused, COBDIR with several paths refused on UNIX (:) too and on unknown platform (; or : not after a drive letter). SHA256SUMS sources.tsv line recomputed (sha256sum -c of all 1899 vc23 lines OK). Docs en/zh/ja: 77 options, striping row, start-time refusal; evidence bullet.
- 2026-12-25 04:16 runtime-engineer: EC2: check --workspace --tests 0 warnings; rules all binaries ok (lib 78, manual_pages 3, mf_directives 4); runtime handler 3/3 (one test line lacked a tag, fixed); interp mf_run_time_directives 9/9, micro_focus 171/171; cli compile compiled_programs_do_what_run_does 1/1 (with new case extfh-idxformat-none-mf). Commit 88b76f0f7.
- 2026-12-25 04:21 reviewer: RE-REVIEW d6c8077f9..88b76f0f7 → PASS. (1) Config IDXFORMAT≠0/8 refused at start: interp start() scans Open/SortUsing/SortGiving of keyed files with keys right after configuration::start (which runs handler::start), inside the reads_configuration block; native cbl_start uses Shape::refused_by_handler with Keyed::is_opened set in check_index_format (OPEN, SORT/MERGE USING/GIVING), OR-ed into EXTERNAL groups and GLOBAL owners (emit.rs opened()); all OPEN-time checks removed (interp files.rs/sorting.rs, native cbl_open/sort_open, keyed.rs); compile cases now !BEFORE; new extfh-idxformat-none-mf (indexed declared, never opened) expects SEQ and !IDXFORMAT. (2) Striping: STRIPE-<digits> refused, five at defaults only, names and values case-insensitive, unit-tested (STRIPE-X as no option; MAXFILES now the non-option example). (3) IDXFORMAT 17-21 under [XFH-DEFAULT] refused (all five tested, 16 accepted). Option before first tag: GUID-040699E3 (2.3U2) describes options only as added to sections; no page places untagged options, so the 'no page tells' refusal fits refuse-unknown. COBDIR with several paths: BKFHFHCNFGU002 (8.0 ja) names $COBDIR/etc/extfh.cfg and %COBDIR%\etc\extfh.cfg as one folder; searching each path would be a guess, so refusal is right; UNIX ':' and the unknown-platform drive-letter rule are tested. SHA256SUMS line updated. Docs en/zh/ja '77 options', CJK spacing ok. Doubts (not blocking): (a) EXTERNAL file declared in A without IDXFORMAT, opened only in B which has IDXFORMAT: native keeps index_format_given of the first declaring program's shape (refuses), interp uses B's own file (runs), so the two differ; (b) no compile case for the GLOBAL/EXTERNAL is_opened propagation. Build/tests not rerun (no cargo here).
## Result

Done (1ef5ed692, branch t0416-idxformat-extfh):
- IDXFORMAT directive: taken with 0-255 (bare and "2" refused: "2" cannot be with ANS85, HRCDRHCDIR3N); "0"/"8" as without it; another format: OPEN, SORT/MERGE USING/GIVING of an indexed file refused at lowering (cobaltite-ir Lowerer::check_index_format). Programs without indexed files run. IDXFORMAT added to ANYWHERE (between programs ok; in a program refused as other setting changes).
- EXTFH/extfh.cfg: crates/cobaltite-runtime/src/handler.rs, read from configuration::start (rule run.configuration = micro-focus; interp and native). Location: EXTFH, then UNIX $COBDIR/etc then cwd, Windows cwd then %COBDIR%\etc (SE 4.0 SP2 fhcnfg 6.1, VC 8.0 BKFHFHCNFGU002; 2.3 silent); COBDIR with several paths refused. 71 options of HRFLRHEXFH0P (16 any value, 4 platform default, 6 never, 44 default only) + 6 striping (BKFHFHCNFGS008, any case: STRIPE-x never, 5 default only); unknown names, comment lines, options before the first tag, IDXFORMAT 17-21 under [XFH-DEFAULT] refused at start. Config IDXFORMAT other than 0/8: a run with an OPEN, SORT/MERGE USING or GIVING of an indexed file is refused at its start, before the first statement (interp start, native cbl_start), unless the program has IDXFORMAT (wins, HRFLRHEXFH15). Review rework in 88b76f0f7.
- Reference: 96 VC 2.3 U2 pages (reference/micro-focus/visual-cobol-2.3-u2-ja/, sources.tsv, README row, SHA256SUMS).
- Docs en/zh/ja: execution.md new section, options.md, option-effects.md, compatibility README (2.3U2 Reference cell), evidence/README.md; todo.md: Java does not read extfh.cfg yet.
- Tests: options.rs unit tests, mf_directives row, handler unit tests (3), interp index_format_hrcdrhcdir3n, cli compile cases extfh-idxformat-mf, -sort-mf, -given-mf, extfh-option-mf.
Open: Java translation does not read extfh.cfg (todo.md). EXTFH set by the program itself (setenv at run time) is not seen: the file is read at run start; the pages do not say when it is read.

## Notes for others
- 2026-12-25 03:13 pm: dispatched from T0401 tip b68e4de7b. T0403 follows from this tip (options.rs).
- 2026-12-25 03:48 pm: report received (1ef5ed692); review dispatched (key: run-time OPEN refusal vs refuse-before-run rule).
- 2026-12-25 03:58 pm: review must-fix 1-2 + minor sent back.
- 2026-12-25 04:17 pm: fixes 88b76f0f7 received; quick re-review dispatched.
- 2026-12-25 04:22 pm: quick re-review passed on 88b76f0f7; ready-to-merge. Non-blocking doubts (EXTERNAL file IDXFORMAT across programs; no compile case for GLOBAL/EXTERNAL propagation) noted for a follow-up.
- 2026-12-25 04:49 pm: merged in batch 247 (main a5d096140), pushed.
