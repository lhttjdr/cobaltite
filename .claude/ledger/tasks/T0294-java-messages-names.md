---
id: T0294
title: "Java class-library messages show non-ASCII method names garbled (does not understand, Callback q(c.message)); Windows env keys by characters"
owner: java-engineer
priority: medium
size: XS
estimate_h: 0.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0294-java-messages
branch: t0294-java-messages
depends: [T0285]
claims: [cobaltite-java runtime class-library messages]
evidence: [tasks/T0285-component-names-callback-bytes.md Result (Open)]
updated: 2026-12-23
---

## Brief

From T0285 Open: messages of the Java class library built from method names (does not understand, Callback messages via q(c.message)) show non-ASCII names garbled: decode strictly in the source encoding for messages, equal to the interpreter's text. Also note/decide Windows env keys by characters in Java.

## Time

- 2026-12-23 09:11 → (open) java-engineer

## Log

- 2026-12-23 09:11 java-engineer: started in worktree koopa-rs-t0294-java-messages.
- 2026-12-23 09:14 java-engineer: cause: Cobol.Objects keeps method names as chars of UTF-8 and q() pasted them raw. Fix: q() decodes them strictly (textOfUtf8; a char > U+00FF or bad UTF-8 is an IllegalStateException, a runtime defect); 78 message sites that quoted method names by hand ("\"" + method + "\"") now use q(); checkAddresses decodes entered.name(). All 234 q() arguments checked: method/entry names or ASCII literals.
- 2026-12-23 09:16 java-engineer: test messages_show_japanese_method_names_clcalb06 (names_in_source_encoding.rs): does not understand "出金" (11.3.1), Callback "invoke" with "出金" (clcalb06), entryCallback "未定" (clentr09), Shift_JIS and EUC-JP, check() vs interpreter. Fails without the fix ("åºé"), passes with it. progress 60 (code+test done; full java run, docs, commit left).
- 2026-12-23 09:18 java-engineer: Windows env keys decided, no change: interp keys by text.to_uppercase() of the decoded name (runtime outside.rs:30), Java by toUpperCase(Locale.ROOT) of the characters (Cobol.java Environment.key): same full Unicode case mapping, and both see a two-code Shift_JIS char as one name on Windows.

- 2026-12-23 pm: created from T0285 Open.

## Result

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
