---
id: T0350
title: "Java at JA16SJIS: exact bytes on the remaining paths (RETURNING INTO, OUT binds, host tables, LONG, cursor variables) and sending via CAST_TO_VARCHAR2"
owner: java-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0350-java-sjis-paths
branch: t0350-java-sjis-paths
depends: [T0337, T0344]
claims: [crates/cobaltite-java/runtime (CobolDatabase, CobolSql), apps/cobaltite-cli/tests/oracle_sjis.rs]
evidence: tasks/T0337-java-ja16sjis-raw-fetch.md (Result, Open)
updated: 2026-12-23
---

## Brief

T0337 made CHAR/VARCHAR2 fetches exact at JA16SJIS. Still characters: RETURNING INTO, OUT binds, host tables of blocks, LONG columns, cursor variables (a lone first byte at the end of a text is not seen there). Sending through CAST_TO_VARCHAR2(?) is not done (six invalid-* sends stay refused; check CHAR vs VARCHAR2 bind semantics with PICX first). sjiscut needs NULL for a lone first byte on a PICX-aware send path. Split if over 3.5 h.

## Time

## Log

- 2026-12-23 pm: created from T0337 Open.

## Result

## Notes for others
- 2026-12-23 17:00 pm: add from T0337: without orai18n.jar, ojdbc11 23.26.4 fails a second logon in the same JVM at JA16SJIS (ORA-17056). raw-forupdate works around it by connecting DB2 later; document it and refuse or explain it clearly in Java (test pinning it), do not leave it hidden by test order.
- 2026-12-23 17:16 pm: also fix docs/evidence.md ~3021 (ja16sjis-round-trip, en/zh/ja): invalid-4182/invalid-82 are no longer in JAVA_NOT_YET since T0337.
