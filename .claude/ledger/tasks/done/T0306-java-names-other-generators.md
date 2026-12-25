---
id: T0306
title: "Java: non-ASCII data-names in messages of the other generator files (pointers, calls, strings, unknown, undefined, unit, functions, areas, stored, files)"
owner: java-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0306-java-names-rest
branch: t0306-java-names-rest
depends: T0304
claims: crates/cobaltite-java/src/{pointers,calls,strings,unknown,undefined,unit,functions,areas,stored,files}.rs; crates/cobaltite-java/tests/names_in_source_encoding.rs; docs/java.md en/zh/ja
evidence: T0304 Result/Open (tasks/T0304-java-messages-data-names.md lists each line)
updated: 2026-12-23 10:01
commits: [8ff1a554f]
---

## Brief

Same fix as T0304 (quoted_text for names that only go into messages) in the other generator files T0304 lists. Do not switch SQL parameter names or EXTERNAL keys: they are matched against other generated strings. Also check whether the class name the class library returns to the program has the interpreter's bytes in Shift_JIS. Messages byte-equal with the interpreter; Shift_JIS and EUC-JP tests; docs en/zh/ja; 0 warnings; committed, never red. Started from T0304's tip d4f7b7954 (in review).

## Time
- 2026-12-23 09:44 → 10:01 java-engineer (17 min)

## Log

- 2026-12-23 pm: created from T0304 Open; dispatched from t0304-java-data-names d4f7b7954.
- 2026-12-23 09:58 java-engineer: 30 sites in 10 files switched to quoted_text (each Java use read: messages/null checks only); kept bytes: EXTERNAL keys (areas 573 key, files 236), undefined owner (compared in Cobol.forget), unit routine name (ASCII). Extra message texts switched: calls 526/879, unit 24. nameForPeople compares textOfUtf8(word).toLowerCase with shown() (PM note). Merged T0304 tip c6b1093fb (ff). Tests: messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007, class_names_for_people_are_compared_as_characters_clbase06 pass on EC2. Found: EXTERNAL size mismatch in Java shows ExceptionInInitializerError, not the message (case dropped, reported). className bytes = UTF-8 in Shift_JIS in both interp and Java (equal, check() passes) -> defect of both, reported. progress 85 (code+tests+docs done; full -p cobaltite-java and commit left).

## Result

Commit 8ff1a554f on t0306-java-names-rest (on T0304 tip c6b1093fb, merged ff).

- 30 sites in pointers, calls, strings, unknown, undefined, unit, functions, areas, stored, files now quoted_text: every Java use read (Cobol.fitted/addressIn/addressShared/Addresses.free/within/called/argumentAt/pointerBytes, split/before/count/tally/replacing/convert/known/knownBool/putDigits, used/readTo/checking/shortRead, CobolUnit.sayZ, Cobol.external record and program): messages only. Also message texts calls 526, 879, 1026, unit 24, files 569.
- Kept as bytes (compared): EXTERNAL keys (areas 573 key, files 236), undefined owner (Cobol.forget compares), file-name named() (files 402), sql/procedures untouched.
- nameForPeople (Cobol.java): textOfUtf8(word).toLowerCase(ROOT) vs kind.shown() (PM note 2). T0304's two lines untouched.
- Tests (names_in_source_encoding.rs): messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007 (SET UP BY HRLHLHPDFC03, CALL NULL procedure-pointer, INSPECT signed), class_names_for_people_are_compared_as_characters_clbase06 (class 口座Α / file 口座α; refusal for 口座); Shift_JIS + EUC-JP, check() vs interpreter.
- EC2: check --workspace --tests 0 warnings; -p cobaltite-java 21 binaries ok.
- Docs: java.md en/zh/ja. compatibility.md unchanged (message text only).
- Open 1 (class name bytes): className / description / display give the file name as its UTF-8 bytes in a Shift_JIS or EUC-JP program, in the interpreter (name_for_people -> new_characters(name.into_bytes()), write_out(text.as_bytes())) and equally in Java. Java = interpreter, so cross-check passes, but both are wrong for a non-UTF-8 source: should be the bytes of the CLASS-CONTROL literal in the source encoding. Fix belongs to cobaltite-interp (and native), with Java following; suggest a task.
- Open 2: an EXTERNAL record which a later program describes longer fails in Java with ExceptionInInitializerError (thrown in the static initializer), not the message "the EXTERNAL record ... has n bytes in ..."; the case was dropped from the test. Suggest a task (Java runtime/runner: unwrap the cause).
- Not tested by a program: the unknown/undefined tracking sites (IBM or main programs with parameters), unit.rs (unit test runner), pointerBytes/fitted (address overflow); changed by the same rule.

## Notes for others
- 2026-12-23 09:47 pm: from T0304 review: merge T0304 new tip before commit; also fix nameForPeople ~12989 toLowerCase on bytes.
- 2026-12-23 10:02 pm: 8ff1a554f verified; sent to rules-reviewer. Class names in source encoding -> T0311; Java EXTERNAL longer record ExceptionInInitializerError -> T0312.
- 2026-12-23 10:05 pm: review passed (10:02-10:04); ready-to-merge. Test gap (27 of 30 sites without program tests) -> T0312.
- 2026-12-23 10:19 pm: merged in batch 219 (main 2e8dcc4ae, 2931/0).
