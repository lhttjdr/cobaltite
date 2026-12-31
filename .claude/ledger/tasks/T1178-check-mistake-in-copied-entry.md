---
id: T1178
title: check does not name a mistake in a data entry that comes from a copybook
short: check：COPY 进来的条目写错只报“不确定”
state: doing
priority: high
size: M
estimate_h: 2
sprint: 306
depends: [T1171]
claims: []
progress: 0
updated: 2026-12-30 13:02
kind: code
phases: [study, design, code, unit]
---

## Brief

`01 N` / `COPY PART.` with PART.cpy `PIC X(20) VALU "A".` (also `PIX X(20).`, `PIC X(20) OCURS 5.`): `check` of the program says only `uncertain: the length of N is not known`, status 0, at the line of the program. `run` refuses with the place in the copybook (`PART.cpy:1:16: not understood: "A"`). Goal: `check` and `lint` tell the same as `run`, an error at the copybook's line, with the program beside it; the same for a mistake written in the program itself. The AI loop reads `check --json`: today it learns nothing of the mistake.

Study first: where run gets its message, which entries are only unknown to our grammar (they must not become errors), what the open projects then show.
Evidence: studies/T1171-points-1.md, point 3.
