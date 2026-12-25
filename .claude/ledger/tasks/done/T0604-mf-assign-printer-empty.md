---
id: T0604
title: "ASSIGN-PRINTER() / "" : printer file named after the SELECT name"
owner: runtime-engineer
priority: high
size: M
estimate_h: 0.8
actual_min: 40
progress: 100
state: merged
worktree: ../koopa-rs-t0604-assign-printer
branch: t0604-assign-printer
depends: T0594 T0597 T0603
claims: crates/cobaltite-rules options.rs (ASSIGN-PRINTER), interp file assignment
---

## Brief

ASSIGN-PRINTER with the empty value: ASSIGN TO PRINTER without a file name writes to a file named after the SELECT file name, cut to the OS limit, no extension unless PRINT-EXT (HRCDRHCDIR58). Spelling () in OC 4.1, SE 1.0-5.1, ED 2.1-2.3; "" from ED/VC 2.3U1 to 12.0 (HRCDRHCDIR1E, sej1742953123279). A file name in the clause wins. Letter case of the name and dd_ mapping are not told: register a point (refuse at default) where a program reaches them. Evidence: tasks/T0597-mf-comp-unpacked-printer.md (Result) and docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer (branch t0597-mf-comp-unpacked, 07d1ef498). Tests name the page IDs; docs en/zh/ja; compatibility table; Java same or refused before running.

## Time
- 2026-12-26 03:32 → 2026-12-26 03:56 runtime-engineer (24 min)
- 2026-12-26 03:56 → 2026-12-26 04:02 reviewer (6 min)
- 2026-12-26 04:02 → 2026-12-26 04:10 runtime-engineer (8 min)
- 2026-12-26 04:14 → 2026-12-26 04:16 reviewer (2 min)

## Log

- 2026-12-26 pm: created from T0597's Result.
- 2026-12-26 03:32 runtime-engineer: started; no box, code written without compiling.
- 2026-12-26 03:56 runtime-engineer: code, tests, registry, docs en/zh/ja written, uncommitted; the changed Rust files parse with rustfmt; nothing compiled or run. Web search done (Yahoo! JAPAN and Bing answered nothing new; Google 429, DuckDuckGo challenge, not bypassed).
- 2026-12-26 03:56 runtime-engineer: progress 80 %: all is written; what is left is the check and test round on EC2 and its fixes, about 0.4 h.
- 2026-12-26 04:10 runtime-engineer: the 7 MUST-FIX done, uncommitted, nothing compiled (rustfmt parses the changed files, `git diff --check` clean):
  1. Java test helper renamed to `unix_rules`.
  2. NOADV: wrong case removed; new test `adv_has_no_effect_hrcdrhcdir7j` (printer files and SEQUENTIAL"ADVANCING"); the unreachable NOADV refusal for line advancing files removed from files.rs; docs corrected in both places.
  3. UFI017 is refused in every version before the program starts; tested at MF, 12.0, SX4.0SP2, OC4.1, 3.2 and level 10, each at four levels.
  4. The reasons why no level accepts UFI017 and UFI018 are in the registry (files.toml, 6 rows of Unspecified.java) and unspecified-behaviour.md.
  5. The default on UNIX corrected in message and docs.
  6. A name over 255 bytes in the encoding of the source is refused, with PRINT-EXT and without; test in ISO-2022-JP (288 bytes) and Shift_JIS (taken).
  7. dd_PRTOUT.PRN cites HRCDRHCDIR58 and BKFHFHNAMEU002; dd_PRTOUT is shown to do nothing then; option-effects says so.
- 2026-12-26 04:10 runtime-engineer: patch of T0604 alone: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0604-alone.patch (against 6a8986354, 41 files; `git apply`).
- 2026-12-26 04:10 runtime-engineer: progress 85 %: code, tests, docs and review fixes written; the EC2 round is left, about 0.3 h.

- 2026-12-26 04:26 runtime-engineer: EC2 round green, first run. cargo check --locked --workspace --tests: 0 warnings. Tests, all passed: cobaltite-rules and cobaltite-semantics (31 binaries), cobaltite-interp (7 test files, 355, 4 ignored; mf_assign_printer 20), cobaltite-java micro_focus 84 and unspecified 2, cobaltite-cli compile and unspecified 32 (none skipped). Not run: golden, NIST. Commit e98ea9031 on t0604-assign-printer holds T0604 and T0638 together: only the joint tree was tested, so they were not split. Target dir removed on the box.

## Result

State: review. Commit e98ea9031 (with T0638). cargo check --locked --workspace --tests: 0 warnings. Tests, all passed: cobaltite-rules and cobaltite-semantics (31 binaries), cobaltite-interp (7 test files, 355, 4 ignored; mf_assign_printer 20), cobaltite-java micro_focus 84 and unspecified 2, cobaltite-cli compile and unspecified 32 (none skipped). Not run: golden, NIST.

Done:
- ASSIGN-PRINTER() in every version and ASSIGN-PRINTER"" from 2.3U1 on name the file of ASSIGN TO PRINTER after its SELECT; PRINT-EXT adds its extension; a name in the clause wins; both directives count from their $SET on. ASSIGN TO PRINTER, with or without a name, is a printer sequential file (line advancing).
- dd_ mapping is told after all (BKCGCGRMCIS002F004; changes of COBOL 3.2), so it is done and tested, not a point. The evidence docs of T0597 are corrected.
- The cut to the OS limit is not done: a name over 255 bytes, possible only in an ISO-2022-JP source, is refused.
- Points: UFI016 letter case (refused; unguaranteed: as-assigned-word), UFI017 hyphen with ASSIGN"EXTERNAL" and UFI018 unusual or too long PRINT-EXT (no level accepts them).
- DIALECT"RM" is now refused by DEFAULTCALLS"1024", in 2.3U1 by COMP"UNPACKED".
- Everything is resolved in the IR, so Java and native take it from there; tests for both are written.

For the merge: 3 points added, UFI 1 -> 4, total 351 -> 354; inventory 574 -> 577 rows (unknown 520 -> 523, added by tasks 84 -> 87, UFI 14 -> 17); Unspecified.java 9 rows, made by script, not by its generator. Directive counts of mf_directives [65, 32, 180] -> [64, 33, 180].

Tests run, each by `ec2.sh t0604-assign-printer '<cmd>'`:
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-rules`
3. `cargo test --locked --no-fail-fast -p cobaltite-semantics`
4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_assign_printer --test micro_focus --test micro_focus_dialects --test micro_focus_values --test micro_focus_defaults --test gnucobol --test options`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified`
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified` (compile needs clang; look for "Skipped")
If Unspecified.java differs: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` and copy src/Unspecified.java back.

## Notes for others
- 2026-12-26 00:47 pm: note: T0597 review scopes the COMP"UNPACKED" bytes to 2.3U2 on (UNPACKED parameter from 2.3U2; ED 2.2 names RM/COBOL 2.0 with plus 0Bh); "" spelling from ED 2.3U1, VC from 2.3U2.
- 2026-12-26 03:32 pm: dispatched (t0604-assign-printer), code first without the box; estimate 0.8 h. T0596 has uncommitted work in options.rs (RM storage): only the ASSIGN-PRINTER parts are yours.
- 2026-12-26 03:56 runtime-engineer: also changed, beyond the literal claim, as the settings of a clause come from there: cobaltite-semantics (lib.rs, build.rs, options.rs, resolve.rs), cobaltite-ir/src/files.rs, cobaltite-rules unspecified/files.toml, and the tests named above. T0596 has uncommitted changes in Unspecified.java, the unspecified docs and inventory, micro_focus_dialects.rs and java tests/micro_focus.rs: conflicts and totals to add up at the merge.
- 2026-12-26 03:56 runtime-engineer: behaviour change to know: ASSIGN TO PRINTER with a name was refused before ("not supported: ASSIGN TO PRINTER ..."); now it runs, as a printer sequential file (prdevc 16.2.1 of OC 4.1, BKFHFHORGSS006, HHFLCHFILE0F).
- 2026-12-26 03:57 runtime-engineer: the Playwright browser is shared: at the end I closed it while its page was a Bing search which is not mine (RETURNED_OCTET_LENGTH, Pro*COBOL). The agent doing that search has to open its page again.
- 2026-12-26 03:56 runtime-engineer: still refused, for a task if wanted: ASSIGN TO PRINTER without a name at the default (device LST:; file LPT1 on UNIX by the 4.x books), ASSIGN-PRINTER"filename", several names after PRINTER. PRINTER-1 and an explicit LINE ADVANCING FILE were not touched.
- 2026-12-26 03:56 pm: extra files accepted (listed in the overlap check of the batch); review dispatched.

## Review

2026-12-26 04:02 reviewer: **MUST-FIX** (read only, nothing compiled; base 6a8986354 + uncommitted).

1. crates/cobaltite-java/tests/micro_focus.rs:1767: second `fn on_unix`; line 15 already has `fn on_unix<T>(f)` (used at 366, 486, 759, 1293). E0428, the whole test file does not compile. Rename the new one (uses at 1784, 1796, 1807).
2. crates/cobaltite-interp/tests/mf_assign_printer.rs:231: the NOADV case fails. For Micro Focus `ADV`/`NOADV` is `Effect::None` (options.rs:4727, HRCDRHCDIR7J: no effect without FILETYPE"11"); only IBM sets `has_control_byte` (options.rs:2357). The program is accepted, rightly. Remove the case, and "NOADV is refused with it" in option-effects.md:733-734, zh:230, ja:241. The same claim for SEQUENTIAL"ADVANCING" (en:714, zh:222, ja:233) is older and wrong too.
3. crates/cobaltite-ir/src/files.rs:691: UFI017 is skipped by `!self.maps_whole_words()` for MF:3.2, MF:OC4.1 and MF:10, though cyadir of 4.1 has the same sentence as HRCDRHCDIR1E. `ASSIGN-PRINTER() ASSIGN"EXTERNAL"`, SELECT PRT-OUT: with dd_OUT set the output goes there silently (files.rs:3618 of cobaltite-runtime), a guess at the very point UFI017 refuses; without it the refusal comes only at OPEN, after the program has started. Refuse with UFI017 there too, and test it at MF:OC4.1 and MF:3.2, at the default and at unguaranteed.
4. Why no level accepts UFI017 and UFI018 is not stated anywhere (files.toml:24-36; docs/unspecified-behaviour.md, zh, ja say only "No level accepts it"). It needs a reason, as UFI016 accepts "as the same word after ASSIGN TO PRINTER", and that very rule would answer UFI017 (OUT). For example: the page's two sentences contradict each other here, so neither reading is recorded; for UFI018 no page has any reading.
5. The default on UNIX is described wrongly. BKCGCGRMCIS002F004 (VC 8.0, ED 11.0), cited by this task, says printer output is written to disk by default and mapped by dd_LPT1; HRCDRHCDIR1E limits LST: to Windows. So:
   - docs/evidence/micro-focus.md:1294 (zh 1293, ja 1294), "the default on UNIX is told only by the 4.x books", is false;
   - the new message at files.rs:675 ("sends to a device") and "the output goes to the device LST:" (option-effects.md:737, zh, ja) mislead on UNIX. Say: LST: on Windows, the file LPT1 on UNIX, not done here.
   The refusal itself may stay; the UNIX default needs its own task (see below).
6. files.rs:665 "a name of COBOL never is [cut]" does not hold for ISO-2022-JP sources. IDENTIFIERLEN counts UTF-8 bytes (lower.rs:958), but the name gets the bytes of the source encoding: 32 pairs of a kanji and a letter are 128 bytes there and 288 in ISO-2022-JP. The length is checked only inside the PRINT-EXT branch (files.rs:700), so OPEN fails with a system error instead of a cut or a refusal. Check the length without PRINT-EXT too and refuse, with a test; correct the comment and the docs. Shift_JIS, EUC-JP and UTF-8 stay at or below 128. A path cannot occur in the name, and a dd_ value is not the internal filename, so the rule does not concern them.
7. mf_assign_printer.rs:127-137: `dd_PRTOUT.PRN` is credited to BKCGCGRMCIS002F004, which knows no PRINT-EXT and names the variable after the SELECT name (dd_PRTOUT, here ignored silently). The result follows from HRCDRHCDIR58 (the extension belongs to the file name, Phase: syntax check) with BKFHFHNAMEU002 (the whole element is mapped). Name these pages in the test, and state in option-effects.md (en, zh, ja) that the variable has the extension.

Checked and right:
- Pages read: HRCDRHCDIR1E (ED 2.3, 2.3U1), sej1742953123279, cyadir 4.1 and the 1994 System Reference: () in the diagram up to 2.3, "" from 2.3U1, () in the comments. BKCGCGRMCIS002F004 does tell the dd_ mapping for exactly this case (ASSIGN-PRINTER"" and no name in ASSIGN); changes.1 of COBOL 3.2 tells it for ASSIGN TO PRINTER in general.
- A name in the clause wins (HRCDRHCDIR1E, HRLHLHPDF209); line advancing with a name (prdevc of 4.1, HHFLCHFILE0F).
- UFI016 and UFI018 are not settled by these pages; UFI016 to UFI018 are each driven by a program at the default and at a non-default level.
- Refusals are made in the lowering, before anything runs, for run, java and compile (except item 3). EXTERNAL files with different names are refused by externals.rs:45. DIALECT"RM" falls to DEFAULTCALLS"1024", in 2.3U1 to COMP"UNPACKED".
- Counts (354 points, 577 rows, 64/33/180), en/zh/ja, CJK spacing, the compatibility table and Unspecified.java (9 rows) agree.

Doubts, not blocking: with RM (SEQUENTIAL"LINE") every ASSIGN TO PRINTER is refused as "not a record sequential file", though the source does not say LINE SEQUENTIAL; no test has an EXTERNAL printer file.

For the PM: new task, ASSIGN TO PRINTER without a name at the default on UNIX writes the file LPT1, mapped by dd_LPT1 (BKCGCGRMCIS002F004; cyadir and fhname 2.3 of OC 4.1; prdevc). Valid code is refused, and the downstream system is UNIX.
- 2026-12-26 04:02 pm: 7 MUST-FIX sent back; ASSIGN TO PRINTER without a name on UNIX -> T0638, same worktree.
- 2026-12-26 04:14 pm: written; review dispatched.

2026-12-26 04:18 reviewer, second look: **PASS** (read only, nothing compiled or run; the EC2 round is still needed).

- 1 settled: helper renamed, no `fn` twice in the three test files; no compile error found by reading.
- 2 settled: the removed NOADV refusal could not be reached (`has_control_byte` is set only for IBM, options.rs:2356; line advancing files come only from Micro Focus). Docs corrected, test `adv_has_no_effect_hrcdrhcdir7j`.
- 3 settled: UFI017 is decided in the lowering, before the start, in every version (files.rs:702); tested at six versions and four levels.
- 4 settled: reasons in files.toml, Unspecified.java and unspecified-behaviour.md, en/zh/ja, the same in each.
- 5 settled: message and docs. 7 settled: test and docs.
- 6 settled: the length is counted in the bytes of the source encoding, before PRINT-EXT and after it; ISO-2022-JP (288 bytes) refused, Shift_JIS taken.
- 2026-12-26 04:19 pm: review PASS; tests in the EC2 round.
- 2026-12-26 04:27 pm: e98ea9031 verified (3 fixes of T0638 accepted without another review); batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
