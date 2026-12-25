---
id: T0058
title: "CICS: SYSIDERR for systems not described; WRITE with RBA/XRBA"
owner: runtime-engineer
state: merged
priority: high
size: M
estimate_h: 2
actual_min: 33
progress: 100
started: 2026-12-21 23:08
finished: 2026-12-21 23:50
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0058-cics-sysid-rba
branch: t0058-cics-sysid-rba
depends: [T0054]
claims:
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics.rs
  - crates/cobaltite-description/src/cics/**
  - docs/{,zh/,ja/}cics.md
  - docs/{,zh/,ja/}compatibility.md: CICS cells
  - docs/todo.md section "Execute more of COBOL": the CICS paragraph
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: [4c7796e3c, 4b5045c33, d65cd4d4b, d97270c8a]
updated: 2026-12-22 01:00
---

## Brief

Implementation part 1 of T0044 (split). The behaviour is established in docs/cics.md#five-options-of-enterprise-developer (worktree is based on branch t0054-cics-research, which has it) and in tasks/T0054-cics-gaps-research.md "Notes for others" items 1 and 2. Do:
1. SYSID (part a): a description list of other systems (e.g. `cics.systems`); a SYSID neither local nor listed raises SYSIDERR with the RESP2 per command (130 file control, 4 TS queues, 18 LINK; pages dfhp4_read, dfhp4_write, READQ/WRITEQ TS, dfhp4_link); missing LENGTH/KEYLENGTH with SYSID refused. A SYSID that IS listed stays refused in this task (function shipping is T0060), with a message saying so.
2. WRITE RBA/XRBA: description gives `new-rbas` per entry-sequenced file in WRITE order; WRITE beyond the list refused; INVREQ 59 for XRBA on a non-extended file; RBA on a key-sequenced file stays refused (dfhp4_write).
3. SEND MAP SET stays refused (T0054 item 4): make sure a test pins the refusal and names the pages checked (dfhp4_sendmap, SC33-0512-1 1991 p.189); add one if missing.
Not in this task: TOKEN (T0059), function shipping/DPL (T0060), container conversion (T0061, waiting for a user decision).
EC2: start of the Spot box is approved by the user for this round (2026-12-21); register in ../ec2.md; the box is probably already up. Done = tests naming the page IDs; description fields documented in docs/cics.md en/zh/ja; compatibility.md CICS cells if support changes; the todo.md CICS paragraph updated; `cargo check --locked --tests` no new warnings for touched crates; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 23:08 → 23:29 runtime-engineer (21 min)
- 2026-12-21 23:30 → 23:31 runtime-engineer (2 min)
- 2026-12-21 23:38 → 23:46 runtime-engineer (8 min)
- 2026-12-21 23:48 → 23:50 runtime-engineer (2 min)
- 2026-12-21 23:30 → 23:40 reviewer (10 min, review only)
- 2026-12-21 23:47 → 23:50 reviewer (3 min, re-review only)

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054), dispatched
- 2026-12-21 23:12 runtime-engineer: read brief, docs/cics.md five options, commands.rs/store.rs; checked the 5.3 API ref (dfhp4h00.pdf, re-fetched to scratchpad): SYSID LENGTH/KEYLENGTH rules per command (READ LENGTH always; READNEXT/READPREV/WRITE both; DELETE/STARTBR/RESETBR KEYLENGTH), SYSIDERR RESP2 per command (START: 1/2 only for routing/CHANNEL)
- 2026-12-21 23:16 runtime-engineer: PM correction (T0054 review) received; confirmed Figure 5 on page 913 of the PDF (printed p.899) with pdftotext -raw/-lineprinter: X'0C00' = name not that of TCTSE; EIBFN 0E (LINK) has no SYSIDERR row -> LINK + EIBRCODE refused, others set bytes 1-2 = 0C00
- 2026-12-21 23:22 runtime-engineer: code (description cics.rs systems/new-rbas, exec/commands.rs on_this_system/undefined_system/needs_lengths + EIBRCODE, exec/store.rs adds_at_end + ESDS rollback refusal), tests, docs en/zh/ja, todo.md; progress 90 (all brief steps written, tests pending)
- 2026-12-21 23:26 runtime-engineer: EC2: cargo check -p description -p interp --tests clean; cics tests 49/50 (expected output missed SYNCPOINT lines), fixed -> 50/50; cobaltite-description 21/21; cobaltite-rules manual_pages 2/2; cargo check --workspace --tests 0 warnings
- 2026-12-21 23:28 runtime-engineer: commit 4c7796e3c; EC2 line removed (T0006, T0037 still in use, box left up); progress 100 (brief steps 1-3 + PM corrections 1-3 done, tests green)
- 2026-12-21 23:31 runtime-engineer: PM extended claims to evidence.md (T0054 section only); added figure 5 check and CICS own conversion tables lines en/zh/ja; commit 4b5045c33 (docs only, no EC2)
- 2026-12-21 23:46 runtime-engineer: review fixes: LENGTH always with SYSID (READ/READNEXT/READPREV/WRITE/REWRITE; test pinned wrong behaviour fixed, REWRITE and READNEXT RBA cases added); LINK SYSIDERR byte 3 = EIBRESP (note of EIBRCODE), refusal dropped; forced SYSIDERR of another cause + EIBRCODE refused; ESDS ROLLBACK refusal now cites Recovery and Restart Guide 5.3 SC34-7424-00 (dfht2h00.pdf, "BDAM files and VSAM ESDS files": record cannot be removed, XFCLDEL exit or backout-failed), search in evidence.md; nits (must be less than; compatibility sources row). EC2: cics 50/50, description 21/21, manual_pages 2/2, workspace check 0 warnings. Commit d65cd4d4b. Native not run (same description code).
- 2026-12-21 23:50 runtime-engineer: re-review fix: doc comment of write_to_entry_sequenced_files cites Recovery and Restart Guide 5.3 SC34-7424-00 p.18; EC2 check -p cobaltite-interp --tests 0 warnings, manual_pages 2/2; commit d97270c8a

- 2026-12-21 23:40 reviewer: 4c7796e3c + 4b5045c33 mostly right (RESP2 130/4/18/0, EIBRCODE D0 + X'0C00', no 0E row for LINK, WRITE ESDS/new-rbas, SEND MAP SET test checked against dfhp4h00 text); one confirmed defect: needs_lengths misses LENGTH with SYSID for REWRITE and for READNEXT/READPREV/WRITE with RBA/XRBA/RRN (pages: "This option must be specified if SYSID is specified", unconditional), and a test pins the wrong case; fix before merge. Findings under Notes for others.
- 2026-12-21 23:50 reviewer: re-review of d65cd4d4b: all earlier findings fixed (LENGTH always with SYSID incl. REWRITE, asserted cases present in systems_which_are_not_defined; ESDS ROLLBACK reason verified in SC34-7424-00 p.18; LINK byte 3 = X'35'; forced SYSIDERR + EIBRCODE refused); one nit left: stale doc comment of write_to_entry_sequenced_files (tests/cics.rs:632). Ready to merge after that one-line fix, or as is if the PM accepts the nit.

- 2026-12-21 23:51 pm: review passed (T0058 tip d97270c8a, contains T0054 eb4fd618b); ready-to-merge together

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Commit 4c7796e3c on t0058-cics-sysid-rba (on top of T0054 eb4fd618b; merge both together).
- SYSID: `[[cics.systems]]` (name, 1-4 chars, not local, no duplicates). Name neither local nor listed -> SYSIDERR, RESP2 130 files / 4 READQ,WRITEQ TS / 18 LINK / 0 DELETEQ TS, TD, START, CANCEL; EIBRCODE bytes 1-2 X'0C00' (byte 0 D0 as before). Listed system refused (function shipping, T0060). Missing LENGTH/KEYLENGTH with SYSID of another system refused per command (dfhp4_read/readnext/readprev/write/delete/startbr/resetbr). LINK SYSIDERR in a program using EIBRCODE refused (no EIBFN 0E row).
- WRITE RBA/XRBA to entry-sequenced files: next address of `new-rbas` (validated: ascending, beyond records, < 2^32-1 unless extended, ESDS only), returned in RIDFLD; beyond list refused; XRBA on non-extended INVREQ 59; RBA on KSDS / RBA on extended refused; SYNCPOINT ROLLBACK of such a record in a recoverable file refused.
- SEND MAP SET: refusal test in tests/cics.rs refusals() now names APG 5.3 tables 51/52, dfhp4_sendmap, SC33-0512-1 (1991) p.189, HRRHCAPIAS03.
- Tests (EC2): -p cobaltite-interp --test cics 50/50 (new: systems_which_are_not_defined, write_to_entry_sequenced_files); -p cobaltite-description 21/21; -p cobaltite-rules --test manual_pages 2/2; cargo check --locked --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}cics.md (description fields, commands table, five options section incl. PM corrections 1-3: EIBRCODE of SYSIDERR, START RESP2, CICS own conversion tables, zh space before full-width quote); docs/todo.md CICS paragraph. compatibility.md unchanged (CICS cell is generic).
- Evidence: 4b5045c33 adds the Figure 5 check and CICS own conversion tables to docs/{,zh/,ja/}evidence.md#cics-five-options-of-enterprise-developer.
- Review fixes: d65cd4d4b (see log 23:46).
- Open: CICS TS 5.3 PDFs (now also SC34-7424-00 dfht2h00.pdf) into reference/ is the PM follow-up after T0033; cobaltite-native shares this code but its CICS tests were not run.

## Notes for others

- PM: evidence.md lines done in 4b5045c33.

Review of 4c7796e3c and 4b5045c33 (reviewer, 2026-12-21 23:40). Checked against the text of dfhp4h00.pdf (CICS TS 5.3 API reference SC34-7402-00) in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/ibm/ (dfhp4h00.txt; pdftotext -raw p.909-913). Read-only, no build.

Confirmed wrong (fix before merge):
1. crates/cobaltite-description/src/cics/exec/commands.rs `needs_lengths` (end of file): the pages require LENGTH with SYSID unconditionally, not only without RBA/XRBA/RRN. dfhp4_write LENGTH: "This option must be specified if SYSID is specified" (dfhp4h00.txt ≈44073), and the syntax diagram puts LENGTH in the SYSID branch; dfhp4_readnext and dfhp4_readprev LENGTH say the same (≈24005, ≈24685); dfhp4_rewrite LENGTH too (≈28692), and REWRITE falls to `_ => (false, false)`. Scenarios that execute (SYSIDERR) instead of being refused: `WRITE FILE('CUST') FROM(REC) RIDFLD(R) RRN SYSID('CICZ')` (pinned as accepted in tests/cics.rs systems_which_are_not_defined, the check after "// With RBA or RRN neither is needed"); `READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA SYSID('CICZ')`; `REWRITE FILE('CUST') FROM(REC) SYSID('CICZ')`. It also contradicts the commit's own docs for WRITE ("COBOL is not named, so it has to be there"). Fix: LENGTH required for READ, READNEXT, READPREV, WRITE, REWRITE whenever SYSID names another system; KEYLENGTH as now; turn that test into a refusal, add REWRITE and READNEXT RBA cases; correct the READNEXT/READPREV bullet in docs/{,zh/,ja/}cics.md ("LENGTH always, KEYLENGTH without RBA and RRN").

Doubts (do not block if answered):
2. SYNCPOINT ROLLBACK refusal of an ESDS WRITE (exec/store.rs `roll_back`): refusing is safe (the run ends, nothing further runs), but "no page tells what becomes of the address" rests on the API reference only. The CICS Recovery and Restart Guide 5.3 has a section on backout of ESDS writes (as far as I recall: VSAM cannot delete from an ESDS, so the record stays unless the XFCLDEL global user exit marks it logically deleted). Not checked here (guide not in reference/ or the scratchpad). Search it and record the result in evidence.md; if it confirms "stays / depends on a site exit", keep the refusal with that reason instead of "no page tells".
3. LINK + EIBRCODE refusal: justified (EIBFN 0E has no SYSIDERR row, byte 0 unknown), but inconsistent with the existing fallback in `Commands::ends` (`found.map_or((3, number as u8), ..)`: byte 3 = RESP for a condition without a row, from the EIBRCODE note "byte 3 of EIBRCODE has the same value as EIBRESP" for commands using EIBRESP/EIBRESP2). Under that reading LINK SYSIDERR would get byte 3 = X'35' and need no refusal. Pick one reading and state it in cics.md.
4. A SYSIDERR forced by `cics.conditions` skips `on_this_system` (needs_lengths, listed-system and LINK+EIBRCODE refusals). For a listed system (e.g. link out of service) EIBRCODE bytes 1-2 stay X'0000', which is no value of Figure 5 (X'08..' is "sysid is not available"), so a program reading EIBRCODE gets an invented value. Refuse that case when the program uses EIBRCODE, or let the description give bytes 1-2.
5. Not tested: cobaltite-native also calls `forced()`/`ends()` (crates/cobaltite-native/src/cics.rs:460), so the new SYSIDERR path changes native too; no native run. Only interp --test cics, cobaltite-description, manual_pages and workspace check ran.

Nits:
6. Description error "a new rba of LOG, which is not extended, is less than 4294967295" reads as a statement; "must be less than".
7. docs/compatibility.md sources row (line 470, "5.3 for DOCUMENT and WEB and the values of EIBFN") could add the EIBRCODE of SYSIDERR (figure 5 of 5.3), en/zh/ja.
8. 4b5045c33 touches docs/{,zh/,ja/}evidence.md outside the original claims; the log says the PM extended them, fine.

Checked and fine: RESP2 130 for READ, WRITE, REWRITE, DELETE, UNLOCK, STARTBR, READNEXT, READPREV, RESETBR, ENDBR; 4 for READQ TS and WRITEQ TS; none for DELETEQ TS, the TD commands and CANCEL; START RESP2 1/2 not about the name; LINK 18; EIBRCODE byte 0 X'D0' for EIBFN 04/06/08/0A/10 and bytes 1-2 X'0C00' "name not that of TCTSE" (p.899); KEYLENGTH rules of READ/DELETE/STARTBR/RESETBR; WRITE ESDS quotes, INVREQ 59, LENGERR after the write as for KSDS; new-rbas validation; SEND MAP SET test names APG 5.3 tables 51/52, dfhp4_sendmap, SC33-0512-1 p.189, HRRHCAPIAS03; both new tests have their own #[test] and page-ID doc comments and sit between complete functions (no stolen attribute); T0054 review items 1, 2, 5, 6 fixed in en/zh/ja (item 3, PDFs into reference/, is the PM follow-up); zh/ja CJK spacing and anchors fine; todo.md paragraph updated; no vendor-compiler comparison; no Cargo or Java changes.

Re-review of d65cd4d4b (reviewer, 2026-12-21 23:50), against the findings above:
- Finding 1 fixed: needs_lengths now gives LENGTH for READ, READNEXT, READPREV, WRITE (any RBA/XRBA/RRN) and REWRITE. The asserted cases do exist inside systems_which_are_not_defined (the count stays 50 because they are added to an existing test): WRITE RRN without LENGTH refused, READNEXT RBA without LENGTH refused, REWRITE without LENGTH refused, REWRITE with LENGTH → SYSIDERR 130, WRITE RRN with LENGTH → SYSIDERR. Docs en/zh/ja match.
- Doubt 2 answered: Recovery and Restart Guide 5.3 SC34-7424-00, "BDAM files and VSAM ESDS files", printed page 18 (text checked in scratchpad/rr/rr.txt:1349-1362): "CICS cannot remove new records added by the unit of work", XFCLDEL, otherwise backout-failed and shunted. The refusal is justified; message, cics.md en/zh/ja and evidence.md cite it.
- Doubt 3 answered: LINK SYSIDERR now gets byte 3 = EIBRESP X'35' through the existing no-row rule (`found_row` false for EIBFN 0E), asserted with X'000000350000'; refusal removed; docs say which reading is taken.
- Doubt 4 fixed: a SYSIDERR that is not for an undefined name (forced by `cics.conditions`, on a command with a row) is refused in `ends` when the program uses EIBRCODE, before RESP/EIBRCODE are set; both the refusal and the accepted case without EIBRCODE are asserted. A forced SYSIDERR still skips needs_lengths; acceptable, as the description dictates the outcome.
- Nits 6, 7 fixed (messages "must be less than"; compatibility sources row en/zh/ja).
Remaining nit: crates/cobaltite-interp/tests/cics.rs:632-633, doc comment of write_to_entry_sequenced_files, still says "No page tells what becomes of the address of a record which is rolled back, so that is refused". That now contradicts the docs, and the test that pins this refusal does not name SC34-7424-00 "BDAM files and VSAM ESDS files" (testing.md: the test names the manual page). A one-line comment change, no rerun needed beyond a check.
No other changes outside the claims (evidence.md and compatibility.md sources row as extended by the PM). Native still untested (as before).
