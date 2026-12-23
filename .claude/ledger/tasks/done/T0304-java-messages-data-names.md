---
id: T0304
title: "Java: non-ASCII data and class names in messages (argument, RETURNING, BY VALUE names; class names)"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
state: merged
worktree: ../koopa-rs-t0304-java-data-names
branch: t0304-java-data-names
depends: T0294
claims: crates/cobaltite-java/src/objects.rs (quoted/quoted_text), Java runtime message sites, crates/cobaltite-java/tests/names_in_source_encoding.rs, docs/java.md en/zh/ja
evidence: T0294 Result/Open (tasks/T0294-java-messages-names.md): data names come from quoted() of their UTF-8 bytes in objects.rs and show garbled in Java messages
commits: [d4f7b7954, c6b1093fb]
finished: 2026-12-23 09:53
updated: 2026-12-23 09:53
---

## Brief

Same defect as T0294, for data names (argument names, RETURNING item names, BY VALUE parameter names) and possibly class names in Java messages. Fix on the generator side (quoted_text) after checking every use of those strings; messages byte-equal with the interpreter; Shift_JIS and EUC-JP tests compared with the interpreter; docs en/zh/ja. Branch from main after T0294 merges.

## Time
- 2026-12-23 09:28 → 09:43 java-engineer (15 min)
- 2026-12-23 09:47 → 09:53 java-engineer (6 min)

## Log

- 2026-12-23 pm: created from T0294 Open.
- 2026-12-23 09:28 java-engineer: started; read T0294 Result/Open.
- 2026-12-23 09:3x java-engineer (stamp corrected: written before 09:42, first stamped 09:52 by mistake): generator objects.rs: data names (Arg, RETURNING given, BY VALUE, textFor parameter, conforming, fitted, send target) and refusal texts via quoted_text; Cobol.java: Kind.shown() decodes class file names at 17 message sites, textOfUtf8 for entered.name() (11140) and count(); test messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007 (5 cases x SJIS/EUC). EC2 run next. progress 60 (code+test written, not run; docs left).
- 2026-12-23 09:42 java-engineer: EC2: new test fails without the fix ("becomes" with garbled 依存), passes with it; check --workspace --tests 0 warnings; -p cobaltite-java 21 binaries all ok (448 tests incl. 15 names), manual_pages ok. Docs java.md en/zh/ja. Commit d4f7b7954. progress 100 (brief steps all done).
- 2026-12-23 09:48 java-engineer: review handback: sendToClass (extended().name) and handlerFor (classes.get(k).name) now .shown(); two cases added to the test (class extension 追加 of 口座, 17.3; handler for the class object of 口座 and subclass 支店, 20.2.2).
- 2026-12-23 09:53 java-engineer: EC2: new cases fail without the fix (extension message shows garbled 口座), pass with it; check --workspace --tests 0 warnings; -p cobaltite-java 21/21 binaries ok, 448 tests. Commit c6b1093fb. progress 100.

## Result

Commits d4f7b7954 and c6b1093fb (review fixes: sendToClass, handlerFor) on t0304-java-data-names (from T0294 tip 7a0ac6a32); tip c6b1093fb.

- Generator (objects.rs): data-names reaching Java only as message text are now written as their characters (encoded::quoted_text): INVOKE argument names (Arg), RETURNING item of INVOKE (given), the invoked object item (send), parameters for textFor, BY VALUE names and RETURNING name of entered methods/programs, conforming (SET with class), fitted; also the three refusal texts objects.rs throws. Every Java use was checked: only messages and null checks, no comparison.
- Class files: Kind.name stays chars-of-UTF-8 (register() compares it with charsOfUtf8 of a CALL name; nameForPeople gives its bytes to program data), so Kind.shown() (textOfUtf8) is used at the 17 message sites, className(), ownMethod() (message-only), find()'s byName. textOfUtf8(entered.name()) at "gives back ... which is not described as" and in count().
- Test messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007 (names_in_source_encoding.rs): becomes with null (clbase04), INVOKE RETURNING, Callback BY VALUE parameter, Callback RETURNING vs method RETURNING, class 口座 does not understand (11.3.1); Shift_JIS and EUC-JP, check() vs interpreter; fails without the fix.
- EC2: check --workspace --tests 0 warnings; -p cobaltite-java all 21 binaries ok; manual_pages ok.
- Docs: java.md en/zh/ja (names section). compatibility.md unchanged (message text only).
- Open (same defect, other generator modules, outside this brief's claims): data names still emitted with texts::quoted() of UTF-8 bytes into message-only arguments in pointers.rs (173, 206, 284, 306, 334), calls.rs (559, 667, 1026, 1205), strings.rs (248, 271, 308, 397, 513), unknown.rs (58, 71, 141), undefined.rs (66, 270, 277), unit.rs (42), functions.rs (109), areas.rs (730), stored.rs (294), files.rs (569). Each needs its Java use checked before switching. Not to switch alone: sql.rs/procedures.rs parameter names and areas.rs/files.rs EXTERNAL keys (matched against other generated strings). Not checked: whether nameForPeople's bytes (class file as UTF-8 to program data) equal the interpreter's in Shift_JIS. Suggest a follow-up task.

## Notes for others
- 2026-12-23 09:27 pm: dispatched from t0294-java-messages 7a0ac6a32 (T0294 review passed; not yet in main).
- 2026-12-23 09:44 pm: d4f7b7954 verified; sent to rules-reviewer. Other generator files -> T0306.
- 2026-12-23 09:47 pm: review handed back (reviewer 09:42-09:46): sendToClass ~12063 and handlerFor ~11483 still raw bytes -> .shown() + test. nameForPeople lowercase doubt -> T0306.
- 2026-12-23 09:54 pm: c6b1093fb verified by PM: diff is exactly the two .shown() lines the review named + 2 test cases; ready-to-merge, batch 219.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
