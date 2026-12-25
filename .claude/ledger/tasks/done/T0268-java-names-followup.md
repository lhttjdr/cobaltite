---
id: T0268
title: "Names in the source encoding (Java follow-up): class-library names, dd_ set by the program, interpreter cross-checks"
owner: java-engineer
priority: high (Japanese names)
size: S
estimate_h: 1.0
actual_min: 24
progress: 100
state: merged
worktree: ../koopa-rs-t0268-java-names-followup
branch: t0268-java-names-followup
depends: [T0264, T0266]
claims: [crates/cobaltite-java (runtime class library, file mapping), crates/cobaltite-java/tests]
evidence: [T0266 Result Open, T0264 Result test names]
commits: [16d9f47e1]
updated: 2026-12-23 06:38
---

## Brief

After batch 212 (T0261, T0264, T0265, T0266) is merged:
1. Names the Java class library takes from data (respondsTo, implements, entryCallback) are still compared as raw bytes: decode strictly in the source encoding, as the interpreter does.
2. A dd_ variable the program sets (DISPLAY ... UPON ENVIRONMENT-NAME/VALUE) is not seen by Java's file mapping, which reads only the real environment: make it see program-set values, as the interpreter does.
3. Turn T0266's names tests into check_groups cross-checks against the interpreter (T0264's run_time_names_* tests), including the DBCS-literal CALL variant.
Tests name the manual pages; docs java.md and compatibility.md en/zh/ja.

## Time
- 2026-12-23 06:14 → 06:38 java-engineer (24 min)

## Log

- 2026-12-23 pm: created from T0266 Open.
- 2026-12-23 06:14 java-engineer: started in worktree t0268-java-names-followup (main 626fdc19d).
- 2026-12-23 06:33 java-engineer: implemented 1 (Objects.encoding + nameFromData for respondsTo/implements/Callback/entryCallback/SortedCollection messages; Callback "equal" in ASCII case), 2 (DISPLAY UPON ENVIRONMENT-NAME/VALUE and SET ENVIRONMENT -> Cobol.Environment; CobolFile.setVariable reads it first, value decoded in the opening program encoding via namesIn; nest.rs/data.rs walk Outside operands), 3 (names_in_source_encoding: check_groups cross-checks incl. DBCS CALL). names tests 10/10 on EC2; progress 75 (code, tests, docs done; full java suite, check, manual_pages pending).

- 2026-12-23 06:37 java-engineer: EC2: cargo check --workspace --tests 0 warnings; cobaltite-java 19 result lines, 436 passed 0 failed (names_in_source_encoding 10/10); cobaltite-rules manual_pages 2/2. Commit 16d9f47e1. progress 100.

## Result

Commit 16d9f47e1 on t0268-java-names-followup (from main 626fdc19d).

- 1 Class library: Cobol.Objects.encoding (set before INVOKE when a program of the run is not UTF-8) + nameFromData: "respondsTo", "implements", Callback/entryCallback "new", SortedCollection sort messages decoded strictly in the source encoding, error texts as the interpreter ("the name which T gives to \"respondsTo\": bytes X'81FD' ..."). Callback "equal" compares in ASCII case only (was Java equalsIgnoreCase on UTF-8 byte chars).
- 2 Environment: DISPLAY UPON ENVIRONMENT-NAME/VALUE and SET ENVIRONMENT (GnuCOBOL) were refused in Java; now Cobol.Environment (run unit; Windows keys upper case; NUL cut; GnuCOBOL trims). CobolFile.setVariable reads it before System.getenv; value decoded in the opening program's encoding (.namesIn on the file, KeyedFile override) and on UNIX checked against the JVM bytes (Cobol.toSystem, factored out of fileName). nest.rs and data.rs now walk Outside operands (they skipped them: nested programs would have had unshifted item ids). ACCEPT FROM ARGUMENT/ENVIRONMENT and DISPLAY UPON ARGUMENT-NUMBER/COMMAND-LINE stay refused ("not supported in Java: the arguments, ...").
- 3 tests/names_in_source_encoding.rs: check_groups cross-checks (with LC_ALL=C.UTF-8 via with_env) for CALL/CANCEL incl. DBCS literal variant, refused names, INVOKE, class-library names (new test names_which_the_class_library_takes_clbeha0m), ASSIGN in UTF-8, dd_/COBDATA set by the program (variables_which_the_program_sets_map_files_bkfhfhnameu002), SET ENVIRONMENT of GnuCOBOL. Shift_JIS/EUC-JP file names beyond ASCII stay pinned as Java refusals (JVM UTF-8). Runner resets Cobol.Environment and Objects.encoding per program.
- Docs: java.md (names section) and compatibility.md (row "Names which literals give": Java now does it, ◐ only for MCS CD names; Java row extended) en/zh/ja.
- Tests (EC2): check --workspace --tests 0 warnings; -p cobaltite-java 436 passed 0 failed; manual_pages 2/2.
- Open (not in claims):
  - Java checks the whole assigned name against the JVM bytes, before mapping: on a UTF-8 JVM a Shift_JIS program's ASSIGN "フォルダ/a.txt" is refused even when dd_フォルダ maps it to an ASCII path (refusal, not wrong).
  - Java keys program-set variables by decoded characters, the interpreter by bytes: two Shift_JIS byte sequences of one character (NEC/IBM duplicates) are one variable in Java, two in the interpreter.
  - Interpreter: "getMessage" of a Callback gives the UTF-8 bytes of the decoded name, not the program's bytes (Java mirrors it); component signal/socket/method names (components.rs name_in) are lossy UTF-8, not the source encoding.

## Notes for others
- 2026-12-23 pm note (from batch 212): docs/compatibility.md:708 row "Names which literals give" still says ◐ as Java does not yet; T0266 covers Java (row ~5283). Fix the row in en/zh/ja here.
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
- 2026-12-23 06:38 pm: verified 16d9f47e1; ready-to-merge (batch 213). Open items -> T0285.
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.
