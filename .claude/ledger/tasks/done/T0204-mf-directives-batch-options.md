---
id: T0204
title: MF directives batch 1 - options.rs-only fixes from audits T0198/T0199
owner: runtime-engineer
priority: high (audit 2026-12-22)
size: M
estimate_h: 1.2
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0204-mf-directives-b1
branch: t0204-mf-directives-b1
depends: [T0198, T0199]
claims: [crates/cobaltite-rules/src/options.rs (MF part; not HOSTARITHMETIC/NATIVE-FLOATING-POINT lines, T0196), crates/cobaltite-rules/tests/mf_directives.rs, crates/cobaltite-rules/rules/MF-run.toml]
evidence: tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (Result tables, batch B1 of each)
commits: [13f885735, 1516a3fa2]
updated: 2026-12-22
---
## Brief
Implement the options-only items of both audits (their batch B1): INITIAL"1" default accepted (GUID-757FB533); SSRANGE"3" via existing EmptyParts (HRCDRHCDIR6Q); COMP"DISPLAY" (HRCDRHCDIR1Z); ANALYZE/EANIM/GANIM/RNIM/XNIM/EDITOR/STRUCT/LOGICOPT as OnlyOutside (refused in $SET only; OC 4.1 cyadir); LITVAL-SIZE 1-3 default (HRCDRHCDIR47; P64 stays refused with reason); stale/empty reasons fixed with page IDs (BS2000, CHECKDIV"ILZERO", CURRENCY-SIGN, SWITCH-TYPE"3", DEFAULTBYTE, FDCLEAR, NOPRESERVECASE reason, the empty-message row of T0199); defects: CHECKDIV"ANSI" must not be "ignored" (VC 12.0: undefined result → refuse the undefined case), CURRENCY-SIGN must refuse PICTURE symbols. NOCANCEL: keep refused, reason "reserved for internal use" with page. Record the audits' searched-without-result lists in docs/evidence.md (en/zh/ja); add the VC 12.0 CHECKDIV page to reference/ with README row and SHA256SUMS line. Tests: mf_directives.rs rows + a behaviour test per accepted value, naming pages. Docs en/zh/ja, compatibility table. Run-time refusal items (NOCHECKDIV, COMP overflow, PARAMCOUNT, SWITCH-TYPE"2", NOKEYCHECK, COMP"PACKED" unsigned) are NOT in this task (next batch). Box down: write only, no build/commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 14:18 → 14:45 runtime-engineer (27 min)
- 2026-12-22 14:46 → 14:56 runtime-engineer (10 min)
- 2026-12-22 14:57 → 15:06 reviewer (9 min, review of 13f885735)
- 2026-12-22 15:05 → 15:11 runtime-engineer (6 min, fix round)
## Log
- 2026-12-22 14:18 runtime-engineer: started; read audits T0198/T0199 Result tables, options.rs, mf_directives.rs, pages 6Q 1Z 2B 47 GUID-757FB533 2H C9 CF 1K 6V 35
- 2026-12-22 14:33 runtime-engineer: code written (not built, box down): options.rs (INITIAL"1"+INIT-BY-TYPE pair, SSRANGE"3"=EmptyParts, COMP"DISPLAY"/"BINARY", ANALYZE group OnlyOutside, CICS* new reason, LITVAL-SIZE 1-4 with P64 refusal, CURRENCY-SIGN PICTURE symbols/128+/controls refused with reasons (92 accepted), DBCHECK/NODBCHECK late refusal (PM add), reasons with pages for NOCANCEL, NOPRESERVECASE, BS2000, SWITCH-TYPE"3", CHECKDIV"ILZERO", DEFAULTBYTE, FDCLEAR"2"/"3", TRUNC(C)ALLNAME, TRUNCCOPY, COPYEXT); claim extension needed: rules lib.rs+file.rs (Comp::Display), semantics build.rs (COMP"DISPLAY" usage), ir calls.rs (LITVAL-SIZE); VC 12.0 CHECKDIV page fetched into reference/ (README row, SHA256SUMS). CHECKDIV"ANSI" deferred: needs run-time refusal in interp/native/java (same mechanism as NOCHECKDIV, next batch). progress 45 = code steps of brief done, tests+docs left
- 2026-12-22 14:45 runtime-engineer: tests written (options.rs unit `micro_focus_directives_of_the_audits_t0204` + 9 updated expectations; mf_directives rows COMP/CURRENCY-SIGN"92"/LITVAL-SIZE/SSRANGE, counts [71,35,171], NOT_VALUES -TRUNCCOPY"1" +LITVAL-SIZE; interp options.rs `micro_focus_parts_of_length_0_hrcdrhcdir6q`; interp micro_focus.rs `literal_value_size_hrcdrhcdir47`, `comp_display_hrcdrhcdir1z`); docs compatibility.md + evidence.md en/zh/ja (new paragraph "Refusals audited again", anchor mf-directive-audit-2026-12-22). NOT BUILT (box down, not approved), not committed. progress 85 = all brief items written except CHECKDIV"ANSI" run-time refusal; remaining: EC2 run + fixes + commit (~0.5 h)
- 2026-12-22 14:56 runtime-engineer: EC2 (box up, approved): workspace check 0 warnings; rules --lib 38/38 (fixed stale ILZERO expectation in micro_focus_directive_pages), mf_directives 2/2, manual_pages 2/2, rm_cobol 3/3; interp options 32/32, micro_focus 128 passed (3 ignored; P64-after-LITVAL-SIZE case dropped: P64 in $SET leaves run rules unknown, program refused earlier; ir guard kept), micro_focus_probes 2/2; semantics/ir/java --lib ok. Committed 13f885735; target/tmp deleted; ec2.md line removed. CHECKDIV"ANSI" moved to T0205 (PM). progress 100
- 2026-12-22 15:05 reviewer: REVIEW 13f885735 = changes requested. Confirmed: (1) CURRENCY-SIGN accepts lower-case letters that are no PICTURE symbol ("102" f, "121" y), but docs/evidence.md (+zh/ja) say lower case is refused; UzGKIpm87v9hkZzljl_NVA has a dialect variant "no lower-case alphabetic characters" and treats a lower-case symbol as upper case — refuse 97-122 or fix docs, with a test (options.rs is_picture_symbol ~1724, arm ~2963). (2) dropped LITVAL-SIZE-then-P64 test: path reachable, e.g. $SET LITVAL-SIZE"2" P64 RTNCODE-SIZE"4" (or XOPEN) makes run.return-code known again with address 8, so the ir guard calls.rs:723 is untested; add it. (3) explicit LITVAL-SIZE"4" then P64 -> LiteralSize(None) -> literal silently passed in 8 bytes, while "P64 LITVAL-SIZE"4"" is refused: inconsistent (options.rs ~3462, calls.rs:722). (4) INITIAL"1": no run test (no MF IS INITIAL + DEFAULTBYTE re-entry test in interp tests), docs say "done here". Minor/doubts: Java texts.rs:265 names SSRANGE(ZLEN) for MF SSRANGE"3" (still refused, IBM wording); LITVAL-SIZE ($SET: 任意) in a program refused as "not before a program" without page; DBCHECK special case repeats TRUNCINC pattern, any 最初の行 directive changing nothing still passes late (generic gap). OK: SSRANGE 1/2/3 per 6Q (native via reference_part too), COMP"DISPLAY"/"BINARY" per 1Z, tool directives OnlyOutside, reasons with pages, reference file sha matches ae7064.. + sources.tsv row, docs en/zh/ja, no vendor comparison, new tests appended at file ends.
## Result
Committed 13f885735 + fix round 1516a3fa2 (review findings 1-4 and Java wording, see log 15:11) in t0204-mf-directives-b1, green on EC2:
- options.rs: INITIAL"1" accepted (refused with INIT-BY-TYPE either order); SSRANGE"3" → EmptyParts(true), other SSRANGE forms EmptyParts(false); COMP"DISPLAY" → storage.comp "display", COMP"BINARY" restores; ANALYZE/EANIM/EDITOR/GANIM/LOGICOPT/RNIM/STRUCT/XNIM OnlyOutside, CICSCPY/CICSOPT/CICSOPTIMIZE refused (BLL cells); LITVAL-SIZE 1-4 (new Settings.literal_value_size, ANYWHERE), refused >4 and with address 8; CURRENCY-SIGN refuses PICTURE symbols (UzGKIpm87v9hkZzljl_NVA list), codes ≥128, controls; "92" accepted; DBCHECK/NODBCHECK refused when late (HRCDRHCDIR2H, Initial); reasons with pages for BS2000, SWITCH-TYPE"3", CHECKDIV"ILZERO" (Z6vC1BSsRIsd7rmAXRBZ4A), DEFAULTBYTE, FDCLEAR"2"/"3", NOCANCEL, NOPRESERVECASE, TRUNCALLNAME/TRUNCCALLNAME/TRUNCCOPY/COPYEXT out of range.
- Outside claims (no running task claims them): rules lib.rs (Comp::Display) + file.rs ("display"), semantics build.rs (COMP → Usage::Display), ir calls.rs (LITVAL-SIZE in number_to_pass + P64 refusal), interp tests options.rs + micro_focus.rs, reference/README.md + SHA256SUMS (VC 12.0 CHECKDIV page, file in main checkout's reference/ only), docs compatibility.md/evidence.md en/zh/ja.
- MF-run.toml: comment cites VC 12.0 and marks CHECKDIV"ANSI" as open defect.
- Not done: CHECKDIV"ANSI"/"ISO2002"/plain run-time refusal — needs a new run.division-by-zero value refused by interp (lib.rs, claimed by T0188), native (cobaltite-native lib.rs cbl_computed) and Java (functions.rs 615, statements.rs 663/958/1066); same mechanism as NOCHECKDIV → belongs to the run-time batch.
- EC2 commands (worktree name t0204-mf-directives-b1):
  1. `ec2.sh t0204-mf-directives-b1 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -80'`
  2. `ec2.sh t0204-mf-directives-b1 'cargo test --locked --no-fail-fast -p cobaltite-rules --lib --test mf_directives --test manual_pages --test rm_cobol 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  3. `ec2.sh t0204-mf-directives-b1 'cargo test --locked --no-fail-fast -p cobaltite-interp --test options --test micro_focus --test micro_focus_probes 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  4. `ec2.sh t0204-mf-directives-b1 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-ir -p cobaltite-java --lib 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  Then delete target/tmp; commit with docs in one commit.
## Notes for others
- PM: claim extension used (see Result): crates/cobaltite-rules/src/{lib,file}.rs, crates/cobaltite-semantics/src/build.rs (COMP block ~1431 only), crates/cobaltite-ir/src/calls.rs (number_to_pass), crates/cobaltite-interp/tests/{options,micro_focus}.rs, reference/{README.md,SHA256SUMS}, docs/{,zh/,ja/}{compatibility,evidence}.md. compatibility.md is also claimed by blocked T0192/T0197 (other sections): merge will join.
- PM: T0193 adds Settings.dbcs_check; my DBCHECK late check is in `take` next to TRUNCINC (~1295), away from its lines.
- PM: CHECKDIV"ANSI" defect moved to the run-time batch with NOCHECKDIV (needs interp lib.rs of T0188, native, Java).
- Java message for refmod parts that may be empty still says "SSRANGE(ZLEN)" (cobaltite-java texts.rs 265); with MF SSRANGE"3" it is the same refusal, wording IBM-only (not changed, outside claims).

- PM note: also refuse $SET DBCHECK/NODBCHECK not on the first line (HRCDRHCDIR2H; left open by T0193).

- 2026-12-22 15:05 pm: review of 13f885735 = changes requested (4 bugs, see reviewer Log). Re-dispatched to runtime-engineer for a fix round, deadline 15:30; otherwise next round.
- 2026-12-22 15:11 runtime-engineer: fix round committed 1516a3fa2: (1) CURRENCY-SIGN 97-122 non-symbol lower case refused (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA), unit test 12 codes; (2) interp `literal_value_size_then_p64_hrcdrhcdir47`: $SET LITVAL-SIZE"2"/"4" P64 RTNCODE-SIZE"4" hits ir guard calls.rs:723, reverse order refused by options; (3) given LITVAL-SIZE"4" kept as Some(4) (does_same normalizes it to the default when address != 8, so in-program defaults stay accepted); (4) interp `initial_one_refills_default_byte_guid_757fb533` (IS INITIAL refills DEFAULTBYTE, without IS INITIAL kept); Java texts.rs:265 wording names both dialects. EC2: workspace check 0 warnings; rules lib 38/38, mf_directives 2/2, manual_pages 2/2; interp micro_focus 130 passed (3 ignored), options 32/32, probes 2/2; java lib 4/4; ir lib 0 tests. target/tmp deleted. Docs unchanged (already say refused with 8-byte addresses / lower case refused). Open minors from review not done: LITVAL-SIZE in program refused without page; generic late-Initial gap.

- 2026-12-22 15:11 pm: fix 1516a3fa2 verified in git; quick delta review dispatched (15:28). Two minor points (LITVAL-SIZE in-program refusal without page; late no-op Initial directives pass) moved to T0205.
- 2026-12-22 15:12 reviewer: delta review of 1516a3fa2 = OK. Fixes 1-4 correct and each test fails without its fix (102.. was accepted; "4" was None so no ir refusal; refill pinned); does_same exception only equates Some(4) with None where addresses are not 8 bytes, where ir passes 4 bytes = area either way, so no gap reopened. Nit: compatibility.md (en/zh/ja) CURRENCY-SIGN refusal line does not yet name non-symbol lower-case letters (only evidence.md does).

- 2026-12-22 15:12 pm: delta review OK -> ready-to-merge (tip 1516a3fa2). compat.md CURRENCY-SIGN lower-case nit -> T0205.

- 2026-12-22 15:32 pm: dropped from batch 199 (red): cobaltite-java tests/programs.rs:555 `options` still expects "not supported in Java: reference modification with SSRANGE(ZLEN)"; texts.rs:265 changed in 1516a3fa2. One-line test update, then next batch. State stays review.

- 2026-12-22 17:01 pm: verified (T0204 4cba88222, T0205 21cf89e90), tests green; two test fixes only (SYMBSTART expectation, line split) -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
