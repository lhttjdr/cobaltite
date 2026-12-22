---
id: T0180
title: CHARSET"EBCDIC": lift the CICS LINK/XCTL refusal to described programs now that given converts; fix stale HRRTRHRTCF05 sentence
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 10
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0180-ebcdic-link-described
branch: t0180-ebcdic-link-described
depends: [T0179]
claims: [crates/cobaltite-description/src/cics/exec/eib.rs LINK/XCTL refusal, CICS described-program LINK/XCTL path, docs/{,zh/,ja/}{cics,compatibility}.md]
evidence: [tasks/T0179-calls-description-ebcdic.md Result/Open; review note: docs/compatibility.md:4216 says HRRTRHRTCF05 is not in the manuals here, but reference/micro-focus/*-ja/HRRTRHRTCF05.html exists]
commits: [294668bf7, 0a99c067b]
updated: 2026-12-22 10:21
---

## Brief

T0179 made given::give convert described values to EBCDIC; the T0120 refusal of CICS LINK/XCTL to a program known only from the description (eib.rs:~103) can now be lifted where the described program's COMMAREA/values are converted exactly. Lift it with tests (LINK and XCTL with COMMAREA, text and numbers, RETURN back), interp and native; keep refusing what still is not converted. Also correct docs/compatibility.md:4216 (en/zh/ja), which says HRRTRHRTCF05 is not in the manuals here.

## Time

- 2026-12-22 10:21 → 10:27 reviewer (6 min, review)
- 2026-12-22 10:13 → 10:21 runtime-engineer (8 min)
- 2026-12-22 10:24 → 10:26 runtime-engineer (2 min)

## Log

- 2026-12-22 10:16 removed eib::described_in_ebcdic and its uses (interp cics.rs program_for, native cics.rs program_for): LINK/XCTL to described programs run under EBCDIC; sets go through given::give (converted, non-ASCII refused before start by texts_in_ebcdic). Tests: cics_options charset_ebcdic_link_and_xctl_to_described_hrcdrhcdir1t (old ELSEPGM refusal assertion removed), cli compile cics-link-described-ebcdic-mf. Docs cics.md en/zh/ja, compatibility.md HRRTRHRTCF05 sentence en/zh/ja. EC2 run started. progress 70.

- 2026-12-22 10:20 EC2 green: check --workspace --tests 0 warnings; description lib 21; interp cics 59, cics_options 18, described 10, ebcdic 18; cli compile compiled_programs_do_what_run_does 1/1 (incl. cics-link-described-ebcdic-mf); rules manual_pages 2/2. Commit 294668bf7. progress 100.

- 2026-12-22 10:22 review (reviewer, read-only, a74c80c45..294668bf7): PASS. Path checked in run and native: name via name_in (converted, T0120); interp described.rs call_described / native cics.rs:370 described_link set only items inside the COMMAREA through given::give (texts converted, zoned EBCDIC, packed/binary as is), non-ASCII texts refused before start (given::texts_in_ebcdic); RETURN-CODE binary via give; EIBCALEN/LENGTH numbers unchanged; COMMAREA passed by reference, nothing copied in or out; missing -> PGMIDERR; CHANNEL name via name_in, containers commands still refused by cobaltite-ir ebcdic.rs CICS_IN_EBCDIC. No leftover described_in_ebcdic. Tests: cics_options charset_ebcdic_link_and_xctl_to_described_hrcdrhcdir1t (HRCDRHCDIR1T, SC34-7402-00), compile cics-link-described-ebcdic-mf; old refusal assertion removed. Docs cics.md #charsetebcdic and compatibility HRRTRHRTCF05 sentence en/zh/ja, CJK spacing ok. Minor wording only: compatibility.md EXEC CICS rows (run ~4931, native ~5065) still say only commands "whose characters are names and texts which CICS sets" run; LINK/XCTL to described programs now also put description values: could name it, not blocking.

- 2026-12-22 10:26 doc fix 0a99c067b: compatibility.md EXEC CICS run and native rows (en/zh/ja) name LINK/XCTL to described programs under EBCDIC; no page ID added, so no manual_pages run.

## Result

EXEC CICS LINK and XCTL to a program which only the description tells of now run under MF CHARSET"EBCDIC" (HRCDRHCDIR1T), in run and native: eib::described_in_ebcdic and its two uses removed; what the described program sets goes through given::give (T0179: texts converted, zoned digits EBCDIC, packed/binary as is, texts beyond ASCII refused before the run); a missing program is PGMIDERR as with ASCII. Nothing left unconverted on this path (names are converted to ASCII by name_in, T0120), so no remaining refusal. Tests: cics_options charset_ebcdic_link_and_xctl_to_described_hrcdrhcdir1t; cli compile cics-link-described-ebcdic-mf. Docs: cics.md (#charsetebcdic) en/zh/ja; compatibility.md COMMAND-LINE-LINKAGE note: HRRTRHRTCF05 is in reference/ (VC 3.0-11.0, ED 5.0-11.0, ja) and answers neither question, en/zh/ja.

## Notes for others
