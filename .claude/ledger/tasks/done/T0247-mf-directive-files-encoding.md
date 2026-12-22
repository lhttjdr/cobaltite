---
id: T0247
title: "MF directive files: source encoding, rejected cobol.dir directives, single-quoted parameters"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 24
progress: 100
state: merged
worktree: ../koopa-rs-t0247-mf-directive-files
branch: t0247-mf-directive-files
depends: [T0242]
claims: [crates/cobaltite-rules/src/directives.rs, crates/cobaltite-rules/tests/mf_directives.rs, docs/semantic-rules.md, docs/evidence.md]
evidence: [HHBUCHCOMP09 (ED 2.3 ja: cobol.dir rejection skipped; VC 3.0-11.0, ED 3.0-11.0 ja: compilation ends, no cobol.dir exception); cycobc 10.2.6.2.1/10.2.6.2.3 (SE 4.0 SP2 ja); HRCDRHCDIR0X (VC 11.0: parameters in "" or ()); HHBUCHCOMP0A (VC 8.0); cycomp (SE 4.0 SP2 ja)]
commits: [de2b08b74]
updated: 2026-12-23 04:36
started: 2026-12-23 04:08
finished: 2026-12-23 04:36
---

## Brief

Three small directive-file items in cobaltite-rules/src/directives.rs:
1. cobol.dir, $COBDIR/etc/cobopt and USE/DIRECTIVES files are read as UTF-8 only; read them in the --encoding of the sources (Shift_JIS, EUC-JP), with tests.
2. HHBUCHCOMP09 (ED 2.3) says a directive in cobol.dir that the compiler rejects is skipped and compilation continues; Cobaltite refuses the program. Research the page and neighbours (manual-researcher step inside the task is fine), then implement or document why not, with a test.
3. Directive parameters in single quotes (OOCTRL'-W' style, cycomp/cycobc) are parsed but untested: add tests.
Start after T0242 is committed (it changes Directives::gather). Docs en/zh/ja.

## Time
- 2026-12-23 04:08 → 04:20 runtime-engineer (12 min)
- 2026-12-23 04:21 → 04:23 runtime-engineer (3 min)
- 2026-12-23 04:26 → 04:27 runtime-engineer (3 min)
- 2026-12-23 04:32 → 04:36 runtime-engineer (4 min)
- 2026-12-23 04:24 → 04:26 reviewer (2 min)

## Log

- 2026-12-23 pm: created from T0244 Result.
- 2026-12-23 04:08 runtime-engineer: started; read directives.rs, callers of Directives::gather (cli main.rs:824 after --encoding is set; cobaltite-project lib.rs:453 cached without the encoding in its key).
- 2026-12-23 04:12 runtime-engineer: research item 2. SE 4.0 SP2 ja cycobc 10.2.6.2.1 and ED 2.3 ja HHBUCHCOMP09: cobol.dir rejection → compilation continues. VC 3.0–11.0 and ED 3.0/4.0/6.0/8.0/10.0/11.0 ja HHBUCHCOMP09 (fetched, 14 pages into reference/ with README row and SHA256SUMS lines): rejection in a directives file ends compilation, no cobol.dir exception. ED 2.1/2.2/2.2U1/U2 not online (404). Decision: keep refusing at every level; skipping at levels ≤18 needs options.rs (T0246) to tell compiler rejections from Cobaltite refusals and the outside lines to say which came from cobol.dir.
- 2026-12-23 04:14 runtime-engineer: research item 3. No manual has a directive parameter in single quotes (HRCDRHCDIR0X VC 11.0: "" or (); HHBUCHCOMP0A VC 8.0 and cycomp SE 4.0 SP2: also = on the cob command line; cycobc single quotes are the shell's around -C text / COBOPT, already tested by options_of_cob). Grep of all reference/micro-focus pages: only JavaScript matches. So the right test pins refusal, not acceptance.
- 2026-12-23 04:18 runtime-engineer: implemented (uncommitted). directives.rs: read()/text_of() decode by cobaltite_core::util::source_encoding (UTF-8 strict as before, other encodings refuse bytes that decode to U+FFFD; BOM kept as before); USE'x'/DIRECTIVES'x' refused with HRCDRHCDIR0X; tests files_in_the_encoding_of_the_sources (Shift_JIS, EUC-JP, cross and UTF-8 errors), names_of_files_in_single_quotes_hrcdrhcdir0x; existing files_of_directives switched to USE"mine.dir". mf_directives.rs: rejected_directive_of_cobol_dir_hhbuchcomp09 (gather + Settings::apply at MF:SX4.0SP2, 2.3, 3.0, 11.0, MF). Docs: evidence.md en/zh/ja section mf-directive-files. Outside claims, unclaimed: reference/README.md (1 row), reference/SHA256SUMS (14 lines appended). Progress 80% (code+docs done, EC2 test and commit open).
- 2026-12-23 04:23 runtime-engineer: PM extended claims (input.md, compatibility.md, cobaltite-project lib.rs). Single quotes re-checked: cyadir of OC 4.1, SE 2.0, 2.2 SP1 say "quotation marks (\" \")"; no page takes apostrophes for directive parameters, so the USE'x' refusal stays, its message now names the pages searched; no further refusals (OOCTRL'-W' is a separate PM research task). Added bullets to docs/{,zh/,ja/}input.md and compatibility.md. cobaltite-project outside_directives: key has the encoding (settings.encoding, else process), thread encoding set around gather and restored; test cobol_dir_by_the_encoding_hhbuchcomp09 in src/cache.rs. Progress 85% (all edits done; EC2 test and commit open).
- 2026-12-23 04:26 reviewer: pre-review done (no confirmed bug; 1 minor guard, 1 doc doubt), see Result/Review.

- 2026-12-23 04:27 runtime-engineer: review fixes. lib.rs: thread encoding restored by a drop guard (Back), no ? on the restore. ED 2.x pages are at /manuals/ED21/html/ (not /Eclipse/): HHBUCHCOMP09 of ED 2.1, 2.2, 2.2U1, 2.2U2 fetched (all say compilation continues), into reference/ with SHA256SUMS lines and the README row; evidence.md en/zh/ja Not-found bullet now only Net Express 5.1-6.0. EC2 list adds -p cobaltite-rules --test manual_pages.

- 2026-12-23 04:36 runtime-engineer: EC2 (i-0baa484a0b50b4ea6): -p cobaltite-rules --lib directives 15/15; --test mf_directives 3/3; --test manual_pages 2/2; -p cobaltite-project all binaries 37+1+1+0 passed (incl. cobol_dir_by_the_encoding_hhbuchcomp09); cargo check --workspace --tests: 0 warnings, 0 errors. target/tmp deleted. Committed de2b08b74. Progress 100%.

## Result

Commit de2b08b74 in t0247-mf-directive-files; tests green (see log 04:36).

- directives.rs: files of directives and `$COBDIR/etc/cobopt` read in `--encoding`; bytes that are no characters → error naming the file; `USE'x'` / `DIRECTIVES'x'` refused (no manual has single-quoted parameters).
- cobol.dir rejection (HHBUCHCOMP09): kept as a refusal at every level, documented with the version split; test pins it.
- Tests to run: `cargo test --locked -p cobaltite-rules --lib directives` and `cargo test --locked -p cobaltite-rules --test mf_directives`, then `cargo check --locked --workspace --tests`.
- Docs: docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md (#mf-directive-files); reference/README.md, reference/SHA256SUMS.
- Also: docs/{,zh/,ja/}input.md and compatibility.md bullets; cobaltite-project lib.rs (encoding in the outside_directives key) with test cobol_dir_by_the_encoding_hhbuchcomp09 (src/cache.rs). Extra EC2 run: cargo test --locked -p cobaltite-project --lib cobol_dir_by_the_encoding; cargo test --locked -p cobaltite-rules --test manual_pages.

### Review (2026-12-23 04:26, reviewer, pre-review of the uncommitted diff vs main c10451df3; not built)

Verdict: no confirmed bug; ready for the EC2 test round, two small fixes advised.

1. (minor) crates/cobaltite-project/src/lib.rs:457-461: the thread encoding is set and restored without a drop guard. If gather panics, the backend worker survives it (catch_unwind, cobaltite-backend/src/lib.rs:131 and :439) with the settings' encoding left as its own. Harm is small, since session.rs:61/:286 set the encoding again before each read, but other jobs on that thread do not. Use a guard, as `without_cache` (cache.rs) does. Also, `set_thread_source_encoding(before)?` at :461 could drop `found`. It cannot fail (`before` was already accepted), so `let _ =` or a guard is clearer.
2. (doc doubt) docs/evidence.md "Not found" bullet: it lists `ED23` among the URLs that answer 404, yet the 2.3 page is in reference/ (enterprise-developer-2.3-ja/HHBUCHCOMP09.html). Say where 2.3 came from, or drop ED23 from the 404 list; same in zh/ja.
3. (doubt, not a bug) text_of refuses a GB18030 file that has the real character U+FFFD (0x8431A437). This is documented in the comment, and refusing is conservative.

Checked and fine:
- Parallel threads: the encoding is thread-local and is in the cache key, so threads keep their own.
- Other gather callers:
  - CLI main.rs:824 runs after --encoding has set the process encoding (main.rs:658);
  - backend/LSP go through outside_directives;
  - index_cache key_of hashes the settings, encoding included;
  - tests use ASCII files, which read the same as UTF-8 did.
- Nothing silently goes back to UTF-8: `$SET USE"x"` read during the parse uses the parse thread's encoding.
- No #[test] stolen: the three new tests each have their own, and nothing was inserted between an attribute and its function.
- The test of every MF level parses: "MF:2.3" and "MF:SX4.0SP2" are in MICRO_FOCUS_PRODUCTS.
- The Shift_JIS and EUC-JP byte cases decode as the tests expect, and the error texts match the format strings.
- HHBUCHCOMP09 wording confirmed: ED 2.3 continues; ED 3.0 and VC 11.0 end compilation.
- The 14 SHA256SUMS lines match the files in the main checkout. The reference/ files are gitignored, so they are absent in the worktree; the row format matches its neighbours.
- Docs:
  - input.md and compatibility.md say the same in en, zh and ja;
  - the CJK spacing check of the added lines finds nothing;
  - the evidence.md section exists in all three languages;
  - the word "downstream" does not appear;
  - no vendor-compiler comparison is added.
- Before commit, still run `cargo test -p cobaltite-rules --test manual_pages`, because HRCDRHCDIR0X and HHBUCHCOMP09 are newly cited.

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
- 2026-12-23 04:20 runtime-engineer → PM: (1) docs/input.md (en/zh/ja, after the list "The directives count in the order…") and docs/compatibility.md ("Files of directives and the options of cob", ~line 3372) need a bullet: files of directives and cobopt are read in --encoding, bytes that are no characters are an error; a file name in single quotes is refused (HRCDRHCDIR0X); a cobol.dir directive the compiler rejects is refused at every level (HHBUCHCOMP09; evidence.md#mf-directive-files). Both files are claimed by T0246/T0251; add at merge or extend my claims. (2) crates/cobaltite-project/src/lib.rs directives_key (outside_directives cache) does not include the encoding; since gather now decodes by source_encoding(), the key should include settings.encoding and the thread encoding should be set before gather. Unclaimed; extend claims if wanted. (3) Follow-ups after T0246: refuse MF directive parameters in single quotes in options.rs `settings` (OOCTRL'-W'); skipping cobol.dir rejections at levels ≤18 (SE 4.0 SP2, ED 2.x, COBOL Server 2.3J-era) needs options.rs to mark compiler rejections and Directives to mark cobol.dir lines.
- 2026-12-23 04:23 runtime-engineer → PM: Notes (1) and (2) of 04:20 done after the claim extension; (3) only the options.rs single-quote item moves to the PM's research task, the cobol.dir skip follow-up stays.
- 2026-12-23 04:37 pm: verified de2b08b74 (trailer, clean, no ledger files); ready-to-merge.
- 2026-12-23 05:07 pm: merged in batch 210 (main 08dd8b250, 2721 passed, golden full, NIST same, oracle 30/30, vendor char_bytes 7/7).
