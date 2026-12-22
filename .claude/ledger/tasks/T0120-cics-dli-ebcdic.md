---
id: T0120
title: "CICS and DL/I under CHARSET\"EBCDIC\" (set by DIALECT\"ENTCOBOL\"): check EBCDIC support, then lift or keep the refusal"
owner: runtime-engineer
state: ready-to-merge
priority: high
size: M
estimate_h: 2
actual_min: 35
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
commits: [c97066f0f, 72b0b2d3d]
updated: 2026-12-22 10:00
---

## Brief

User-approved follow-up of T0071: CICS and DL/I are refused under CHARSET"EBCDIC" today. First check whether Cobaltite's IBM dialect runs in EBCDIC end to end (data, EIB, BMS, DL/I PCBs); then lift the refusal where it does, with tests, and keep it with a precise message where it does not. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 09:19 → 09:41 (22 min) runtime-engineer
- 2026-12-22 09:50 → 09:56 (6 min) runtime-engineer (review fixes)
- 2026-12-22 09:44 → 09:48 (4 min) reviewer
- 2026-12-22 09:57 → 10:00 (3 min) reviewer

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 09:30 refusal found in cobaltite-ir/src/ebcdic.rs (End::Cics, End::Dli); CICS exec logic is shared in cobaltite-description/src/cics/exec; plan: convert names read and texts written centrally, refuse per command where characters flow otherwise
- 2026-12-22 09:35 IBM dialect checked: it runs in ASCII (storage.ebcdic only from MF CHARSET; cli help "characters are not EBCDIC"), so EBCDIC CICS is reachable only through CHARSET"EBCDIC" (DIALECT"ENTCOBOL" itself stays refused by COBFSTATCONV etc.)
- 2026-12-22 09:38 code: IR ebcdic.rs allow-list of 20 CICS commands + ADDRESS TCTUA refusal + precise EXEC DLI text; description cics exec converts names (name_in), puts_text, EIB put_text, ASSIGN described texts; eib::in_ebcdic (cics.commarea, non-ASCII transaction/terminal), LINK/XCTL to described programs refused (interp+native); dli Session::new refuses ims (covers CALL CBLTDLI)
- 2026-12-22 09:40 EC2: interp cics 59, cics_options 15, dli 14, ebcdic 12, options 24 all ok; rules manual_pages 2/2; cli compile 7/7 (224 programs incl. new cics-ebcdic-mf, no Skipped); workspace check 0 warnings
- 2026-12-22 09:41 commit c97066f0f; state review
- 2026-12-22 09:48 review (c97066f0f): FIXES NEEDED. Bug 1: cobaltite-description/src/cics/exec/time.rs:112 `separator` turns the DATESEP/TIMESEP byte of the program (EBCDIC) into a char as if ASCII, then puts_text converts ASCII->EBCDIC again: FORMATTIME ... DATESEP('-') gives X'79' ('`') instead of X'60', TIMESEP(':') gives X'A9' ('z'); silent wrong result in run and native; fix: to_ascii_bytes on that byte, test DATESEP('-') TIMESEP(':') under CHARSET"EBCDIC". Bug 2: RETURN at top level with options writes `EXEC CICS RETURN TRANSID(..) COMMAREA(..)` to the output (commands.rs:287 -> store.rs:227 `tells`), Area values via `quoted` of raw EBCDIC bytes: COMMAREA('in') of interp tests/cics.rs:238 becomes COMMAREA(X'8995'), spaces become '@@@@'; contradicts "writes to the output ... refused"; fix: convert Area values in `tells` with to_ascii_bytes under EBCDIC (or refuse), with a test. Test gaps (testing.md, each lifted command): XCTL, HANDLE ABEND, ENQ/DEQ, DELAY, GETMAIN INITIMG/FREEMAIN, PUSH/POP, HANDLE CONDITION, SYNCPOINT, RETURN TRANSID COMMAREA have no CHARSET"EBCDIC" test. Doubts: give_target passes Number/Bytes of cics.assign through given::give unchanged (numeric DISPLAY target gets ASCII digits; overlaps T0179); PF22 X'4A'/CLRPARTN X'6A' exist in EBCDIC DFHAID but stay without a byte; compatibility.md rows 4925/5059 (EXEC CICS run/native) do not mention the EBCDIC subset. Checked OK: EIBAID 437->37 matches DFHAID (ENTER 7D, PF3 F3, CLEAR 6D, PA1-3 6C/6E/6B, PF10-12 7A-7C, PF13-21 C1-C9, PF23 4B, PF24 4C); names via name_in; all EIB text fields via put_text; EIBFN/EIBRCODE/packed/binary untouched; COMMAREA between programs raw; ENQ/DEQ only LENGTH check; described LINK/XCTL refused in interp and native; native sets charset (native lib.rs:226) and shares exec code; docs en/zh/ja, CJK spacing ok; no vendor comparison; no Cargo change.

- 2026-12-22 09:56 review fixes commit 72b0b2d3d: time.rs separator read as ASCII first (DATESEP('-') now X'60'); store.rs tells quotes areas in ASCII (RETURN TRANSID COMMAREA output); give_target refuses cics.assign numbers into non-binary/packed items under EBCDIC (given::give untouched); PF22/CLRPARTN refusal text names EBCDIC; table-driven test charset_ebcdic_commands_as_in_ascii_hrcdrhcdir1t (XCTL, HANDLE ABEND, ENQ/DEQ, HANDLE CONDITION, PUSH/POP, DELAY, GETMAIN INITIMG/FREEMAIN, SYNCPOINT, RETURN TRANSID COMMAREA, FORMATTIME seps; ASCII == EBCDIC) and charset_ebcdic_assign_numbers_and_keys_hrcdrhcdir1t; compat EXEC CICS run/native rows en/zh/ja. EC2: cics 59, cics_options 17, dli 14, ebcdic 12, manual_pages 2/2, cli compile 7/7 no Skipped, check 0 warnings
- 2026-12-22 09:57 re-review (c97066f0f..72b0b2d3d): PASS. Bug 1 fixed (time.rs separator via to_ascii_bytes; test checks DATESEP('-') X'60', TIMESEP(':') X'7A' and same output as ASCII). Bug 2 fixed (store.rs tells converts Area and RIDFLD text with to_ascii_bytes, identity in ASCII; test RETURN TRANSID COMMAREA('wxyz') same in both). Table test charset_ebcdic_commands_as_in_ascii_hrcdrhcdir1t covers XCTL, HANDLE ABEND/ABEND/ASSIGN ABCODE, ENQ/DEQ LENGERR, PUSH/POP, DELAY, GETMAIN INITIMG/FREEMAIN, SYNCPOINT, RETURN, FORMATTIME, each ASCII and EBCDIC. cics.assign Number into non binary/packed refused only when ebcdic() (ASCII path unchanged), tested. PF22/CLRPARTN: only the message text grows a suffix, still refused at parse in ASCII as before (no other test asserted the old text), tested. compatibility rows run/native en/zh/ja and cics.md en/zh/ja updated. No new findings; native shares the changed code (not separately tested for these cases, acceptable).

## Result

IBM dialect: runs in ASCII; EBCDIC exists only through MF CHARSET"EBCDIC". Under it, EXEC CICS now runs for ABEND, ADDRESS (not TCTUA), ASKTIME, ASSIGN, DELAY, DEQ, ENQ, FORMATTIME, FREEMAIN, GETMAIN, HANDLE ABEND/AID/CONDITION, IGNORE CONDITION, LINK, POP/PUSH HANDLE, RETURN, SYNCPOINT, XCTL: EIB text fields, EIBAID (X'F3' PF3, X'7D' ENTER), ASSIGN/FORMATTIME texts in EBCDIC, names converted to ASCII; packed/binary fields and COMMAREA unchanged. Kept refused with precise messages: all other commands (files, TS/TD, terminal/BMS, START/RETRIEVE, LOAD, containers, spool, documents, web) and ADDRESS TCTUA at compile time; cics.commarea and non-ASCII transaction/terminal before start; LINK/XCTL to described programs; EXEC DLI and ims (also CALL CBLTDLI). Tests: cics_options charset_ebcdic_eib_hcomcmjclos027_apr_appendix_a, charset_ebcdic_refused_hrcdrhcdir1t; native cics-ebcdic-mf. Docs: cics.md (#charsetebcdic), dli.md, compatibility.md CHARSET paragraph, en/zh/ja.

Review round (72b0b2d3d): FORMATTIME separators, RETURN output in ASCII, cics.assign numbers only into binary/packed items, PF22/CLRPARTN refused (DFHAID X'4A'/X'6A' not taken), every lifted command tested ASCII == EBCDIC.

Open (follow-ups): converting description data (commarea, files, TS/TD, inputs, tctua) and output traces would lift the remaining commands; BMS/terminal need a 3270 EBCDIC stream; DL/I needs conversion of segments, SSAs and PCB status. Generic `calls` descriptions (CALL to described programs) are not EBCDIC-aware either (given::give copies ASCII), outside this task.

## Notes for others
