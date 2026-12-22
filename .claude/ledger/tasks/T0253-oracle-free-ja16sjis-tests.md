---
id: T0253
title: "JA16SJIS Oracle Free container for tests, and byte-preservation tests"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0253-oracle-ja16sjis
branch: t0253-oracle-ja16sjis
depends: []
claims: [tools/oracle-db.sh, tools/oracle-test.sh, apps/cobaltite-cli/tests/oracle-sjis (new)]
evidence: [oracle/docker-images dockerfiles/23.26.0 Containerfile.free, ORACLE_CHARACTERSET]
commits: []
updated: 2026-12-23 04:20
started: 2026-12-23 04:20
---

## Brief

From the T0251 research: build Oracle Free from oracle/docker-images (Containerfile.free, public RPM) with ORACLE_CHARACTERSET=JA16SJIS as an option of tools/oracle-db.sh (the gvenzl image has no charset option), cached on the box so later rounds reuse it if possible. Add Oracle tests (skipped without the JA16SJIS database) that two-code characters keep their bytes: ≒ X'8790' / X'81E0', X'ED40' / X'FA5C', for insert/select through Pro*COBOL host variables; until T0252 lands they must show T0249's refusal, after T0252 the bytes unchanged. Check the licence of the image sources before copying anything. Box time ~1 h with a 10-15 GB image: under the user's rule (start the box when work is blocked on tests).

## Time

## Log

- 2026-12-23 pm: created from the T0251 split.

## Result

## Notes for others
- 2026-12-23 04:20 pm: dispatched.
