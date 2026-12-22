---
id: T0120
title: "CICS and DL/I under CHARSET\"EBCDIC\" (set by DIALECT\"ENTCOBOL\"): check EBCDIC support, then lift or keep the refusal"
owner: runtime-engineer
state: review
priority: high
size: M
estimate_h: 2
actual_min: 22
progress: 100
started: 2026-12-22 09:19
finished: 2026-12-22 09:41
worktree: ../koopa-rs-t0120-cics-ebcdic
branch: t0120-cics-ebcdic
depends: [T0119, T0171, T0174]
claims: [CICS/DLI CHARSET"EBCDIC" refusal in cobaltite-interp/ir/native, docs cics.md]
  - crates/cobaltite-interp/src/cics.rs (charset check only)
  - crates/cobaltite-interp/src/dli.rs (charset check only)
  - docs/{,zh/,ja/}cics.md, dli.md
  - crates/cobaltite-ir/src/ebcdic.rs (CICS/DLI entries)
  - crates/cobaltite-description/src/cics/exec.rs, exec/eib.rs, exec/control.rs (charset conversion of names and texts)
  - crates/cobaltite-native/src/cics.rs (charset check only)
  - crates/cobaltite-description/src/dli/exec.rs (Session::new charset check)
  - apps/cobaltite-cli/tests/compile/cics-ebcdic-mf.*
  - docs/{,zh/,ja/}compatibility.md (CHARSET"EBCDIC" paragraph)
evidence: []
commits: [c97066f0f]
updated: 2026-12-22 09:41
---

## Brief

User-approved follow-up of T0071: CICS and DL/I are refused under CHARSET"EBCDIC" today. First check whether Cobaltite's IBM dialect runs in EBCDIC end to end (data, EIB, BMS, DL/I PCBs); then lift the refusal where it does, with tests, and keep it with a precise message where it does not. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 09:19 → 09:41 (22 min) runtime-engineer

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 09:30 refusal found in cobaltite-ir/src/ebcdic.rs (End::Cics, End::Dli); CICS exec logic is shared in cobaltite-description/src/cics/exec; plan: convert names read and texts written centrally, refuse per command where characters flow otherwise
- 2026-12-22 09:35 IBM dialect checked: it runs in ASCII (storage.ebcdic only from MF CHARSET; cli help "characters are not EBCDIC"), so EBCDIC CICS is reachable only through CHARSET"EBCDIC" (DIALECT"ENTCOBOL" itself stays refused by COBFSTATCONV etc.)
- 2026-12-22 09:38 code: IR ebcdic.rs allow-list of 20 CICS commands + ADDRESS TCTUA refusal + precise EXEC DLI text; description cics exec converts names (name_in), puts_text, EIB put_text, ASSIGN described texts; eib::in_ebcdic (cics.commarea, non-ASCII transaction/terminal), LINK/XCTL to described programs refused (interp+native); dli Session::new refuses ims (covers CALL CBLTDLI)
- 2026-12-22 09:40 EC2: interp cics 59, cics_options 15, dli 14, ebcdic 12, options 24 all ok; rules manual_pages 2/2; cli compile 7/7 (224 programs incl. new cics-ebcdic-mf, no Skipped); workspace check 0 warnings
- 2026-12-22 09:41 commit c97066f0f; state review

## Result

IBM dialect: runs in ASCII; EBCDIC exists only through MF CHARSET"EBCDIC". Under it, EXEC CICS now runs for ABEND, ADDRESS (not TCTUA), ASKTIME, ASSIGN, DELAY, DEQ, ENQ, FORMATTIME, FREEMAIN, GETMAIN, HANDLE ABEND/AID/CONDITION, IGNORE CONDITION, LINK, POP/PUSH HANDLE, RETURN, SYNCPOINT, XCTL: EIB text fields, EIBAID (X'F3' PF3, X'7D' ENTER), ASSIGN/FORMATTIME texts in EBCDIC, names converted to ASCII; packed/binary fields and COMMAREA unchanged. Kept refused with precise messages: all other commands (files, TS/TD, terminal/BMS, START/RETRIEVE, LOAD, containers, spool, documents, web) and ADDRESS TCTUA at compile time; cics.commarea and non-ASCII transaction/terminal before start; LINK/XCTL to described programs; EXEC DLI and ims (also CALL CBLTDLI). Tests: cics_options charset_ebcdic_eib_hcomcmjclos027_apr_appendix_a, charset_ebcdic_refused_hrcdrhcdir1t; native cics-ebcdic-mf. Docs: cics.md (#charsetebcdic), dli.md, compatibility.md CHARSET paragraph, en/zh/ja.

Open (follow-ups): converting description data (commarea, files, TS/TD, inputs, tctua) and output traces would lift the remaining commands; BMS/terminal need a 3270 EBCDIC stream; DL/I needs conversion of segments, SSAs and PCB status. Generic `calls` descriptions (CALL to described programs) are not EBCDIC-aware either (given::give copies ASCII), outside this task.

## Notes for others
