---
id: T0294
title: "Java class-library messages show non-ASCII method names garbled (does not understand, Callback q(c.message)); Windows env keys by characters"
owner: java-engineer
priority: medium
size: XS
estimate_h: 0.5
actual_min: 12
progress: 100
state: merged
worktree: ../koopa-rs-t0294-java-messages
branch: t0294-java-messages
depends: [T0285]
claims: [cobaltite-java runtime class-library messages]
commits: [7a0ac6a32]
evidence: [tasks/T0285-component-names-callback-bytes.md Result (Open)]
updated: 2026-12-23 09:23
---

## Brief

From T0285 Open: messages of the Java class library built from method names (does not understand, Callback messages via q(c.message)) show non-ASCII names garbled: decode strictly in the source encoding for messages, equal to the interpreter's text. Also note/decide Windows env keys by characters in Java.

## Time

- 2026-12-23 09:11 → 09:23 java-engineer (12 min)

## Log

- 2026-12-23 09:11 java-engineer: started in worktree koopa-rs-t0294-java-messages.
- 2026-12-23 09:14 java-engineer: cause: Cobol.Objects keeps method names as chars of UTF-8 and q() pasted them raw. Fix: q() decodes them strictly (textOfUtf8; a char > U+00FF or bad UTF-8 is an IllegalStateException, a runtime defect); 78 message sites that quoted method names by hand ("\"" + method + "\"") now use q(); checkAddresses decodes entered.name(). All 234 q() arguments checked: method/entry names or ASCII literals.
- 2026-12-23 09:16 java-engineer: test messages_show_japanese_method_names_clcalb06 (names_in_source_encoding.rs): does not understand "出金" (11.3.1), Callback "invoke" with "出金" (clcalb06), entryCallback "未定" (clentr09), Shift_JIS and EUC-JP, check() vs interpreter. Fails without the fix ("åºé"), passes with it. progress 60 (code+test done; full java run, docs, commit left).
- 2026-12-23 09:18 java-engineer: Windows env keys decided, no change: interp keys by text.to_uppercase() of the decoded name (runtime outside.rs:30), Java by toUpperCase(Locale.ROOT) of the characters (Cobol.java Environment.key): same full Unicode case mapping, and both see a two-code Shift_JIS char as one name on Windows.
- 2026-12-23 09:23 java-engineer: EC2: check --workspace --tests 0 warnings; -p cobaltite-java 22 binaries + interp run_time_names_in_source_encoding, objects: 544 passed 0 failed (24 test results). Committed 7a0ac6a32 on t0294-java-messages. state review.

- 2026-12-23 pm: created from T0285 Open.

## Result

Commit 7a0ac6a32 on t0294-java-messages (from main 2bffa4228).

- Cobol.Objects.q() decodes the chars-of-UTF-8 method names strictly (textOfUtf8) for messages; 78 hand-quoted method names in messages now go through q(); checkAddresses decodes entered.name(). Messages equal the interpreter byte for byte.
- Test messages_show_japanese_method_names_clcalb06 (names_in_source_encoding.rs): does not understand (11.3.1), Callback invoke (clcalb06), entryCallback invoke (clentr09), Shift_JIS and EUC-JP, check() vs interpreter; fails without the fix.
- Windows env keys: decided, no change (same Unicode uppercasing of characters as the interpreter, outside.rs:30).
- EC2: check 0 warnings; -p cobaltite-java + interp names/objects 544/544.
- Docs: java.md en/zh/ja (names section). compatibility.md unchanged (message text only).
- Open: data names (Arg.name, RETURNING given, BY VALUE parameter names) and class names reach Java messages the same way (texts.rs quoted() of the UTF-8 bytes) and show garbled when non-ASCII; fix is generator-side (quoted_text in objects.rs) plus a check of every use. Not done here: outside the brief (method names). Suggest a follow-up task.

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
- 2026-12-23 09:24 pm: 7a0ac6a32 verified; sent to rules-reviewer. Follow-up for data/class names: T0304.
- 2026-12-23 09:27 pm: review passed (merge), batch 218.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
