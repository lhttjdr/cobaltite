---
id: T0304
title: "Java: non-ASCII data and class names in messages (argument, RETURNING, BY VALUE names; class names)"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0304-java-data-names
branch: t0304-java-data-names
depends: T0294
claims: crates/cobaltite-java/src/objects.rs (quoted/quoted_text), Java runtime message sites, crates/cobaltite-java/tests/names_in_source_encoding.rs, docs/java.md en/zh/ja
evidence: T0294 Result/Open (tasks/T0294-java-messages-names.md): data names come from quoted() of their UTF-8 bytes in objects.rs and show garbled in Java messages
updated: 2026-12-23 09:52
---

## Brief

Same defect as T0294, for data names (argument names, RETURNING item names, BY VALUE parameter names) and possibly class names in Java messages. Fix on the generator side (quoted_text) after checking every use of those strings; messages byte-equal with the interpreter; Shift_JIS and EUC-JP tests compared with the interpreter; docs en/zh/ja. Branch from main after T0294 merges.

## Time
- 2026-12-23 09:28 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0294 Open.
- 2026-12-23 09:28 java-engineer: started; read T0294 Result/Open.
- 2026-12-23 09:52 java-engineer: generator objects.rs: data names (Arg, RETURNING given, BY VALUE, textFor parameter, conforming, fitted, send target) and refusal texts via quoted_text; Cobol.java: Kind.shown() decodes class file names at 17 message sites, textOfUtf8 for entered.name() (11140) and count(); test messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007 (5 cases x SJIS/EUC). EC2 run next. progress 60 (code+test written, not run; docs left).

## Result

## Notes for others
- 2026-12-23 09:27 pm: dispatched from t0294-java-messages 7a0ac6a32 (T0294 review passed; not yet in main).
