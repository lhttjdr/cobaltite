---
id: T0506
title: "plsql=database: text bind over 8191 chars silently cut when NLS_LANG differs from the database set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 70
state: running
worktree: ../koopa-rs-t0506-text-bind-cut
branch: t0506-text-bind-cut
depends: T0455
claims: crates/cobaltite-description sql/to_database.rs text binds, Java JDBC equivalent, tests, docs
---

## Brief

Wrong data, found by the T0455 re-review (tasks/T0455-plsql-char-bytes-charsets.md, Log): with plsql = "database", a text bind whose value exceeds the client bind (8191 characters of the client set; measured table in T0455 Options.text_bind) comes back cut without an error when NLS_LANG differs from the database set. Only CHARF binds get USQ051 (to_database.rs:1315). Apply the same registered point T0455 uses for the interpreter (USQ051 extended or USQ056), refused BEFORE the block on the database path (the cut leaves no trace there); measured = Oracle's cut with a warning. Java (JDBC) the same, or refused before running. Tests at the default and measured level against Oracle Free (oracle-test.sh, task slot, JA16SJIS container); docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0455 re-review.

- 2026-12-25 16:20 procobol-engineer: code + tests + docs written (oracle.rs Oracle::cut_given + Database::text_maybe_cut, to_database usq056_after, interpreted client_bind; Java Jdbc.textType/refuseCutGiven, clientBind/textBind/mayBeCut; tests a_text_bind_cut_usq056_with_the_database_t0506 (cli oracle), a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd (java sql), soundness check in the_size_of_a_text_bind_in_each_character_set_t0455; docs unspecified-behaviour, compatibility, evidence/sql en/zh/ja). EC2: check -p description,cli --features oracle --tests 0 warnings; check --workspace --tests 0 warnings; java --test sql 211/211; description --lib 54/54. oracle-test.sh (JA16SJIS) running. progress 70.
## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
