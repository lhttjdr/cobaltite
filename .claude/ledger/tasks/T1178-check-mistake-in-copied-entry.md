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
progress: 30
actual_min: 34
updated: 2026-12-31 14:36
kind: code
phases: [study, design, code, unit]
---

## Brief

`01 N` / `COPY PART.` with PART.cpy `PIC X(20) VALU "A".` (also `PIX X(20).`, `PIC X(20) OCURS 5.`): `check` of the program says only `uncertain: the length of N is not known`, status 0, at the line of the program. `run` refuses with the place in the copybook (`PART.cpy:1:16: not understood: "A"`). Goal: `check` and `lint` tell the same as `run`, an error at the copybook's line, with the program beside it; the same for a mistake written in the program itself. The AI loop reads `check --json`: today it learns nothing of the mistake.

Study first: where run gets its message, which entries are only unknown to our grammar (they must not become errors), what the open projects then show.
Evidence: studies/T1171-points-1.md, point 3.

## Time

- 2026-12-31 14:02 → 14:36 task-investigator (34 min)

## Log

- 2026-12-31 14:02 task-investigator: started study; read README, T1171 study and points, T1178 brief. Reproduced with `target/debug/cobaltite` (Dec 30 12:41): check/lint uncertain at CUST.cbl:5:1 status 0; run/java/compile `not understood: "A"` at PART.cpy:1:16 plus length + no-storage at use; check --json one warning check.layout.length. `check --for run` merges run's two errors and withholds uses.
- 2026-12-31 14:20 task-investigator: read code: semantics `syntax::not_understood` (syntax.rs:606) + `layout.rs:217`; IR `lower.rs:1594-1600` and `prototypes.rs:39-45` report every `NotUnderstood` (except SQL-only text) as `not understood: {text}{advice}` at the first token, positioned by token resource (the copybook). Scan of open projects (kello 2130, apac 1056) and NIST (459) running for entry-level `unknown`.
- 2026-12-31 14:26 task-investigator: compare_cobc over 36 GnuCOBOL `.at` files: skipped text in valid compiles is statements only; no data entry except programs cobc rejects (`REDEFINES X(1)`). `--names`: no `part of this entry was not understood` among 1255 programs cobc compiles. Open-project scan so far: no data-entry unknown in valid files (only fixed file read as FREE).
- 2026-12-31 14:29 task-investigator: writing `studies/T1178.md` (progress 70%, basis: question, places, affected, assumptions done).
- 2026-12-31 14:36 task-investigator: study written `studies/T1178.md` (99 lines: pages HRLHLHCOMP02, today + places, neighbours T1171/T1193/T1213, affected only check/lint/--for, assumptions 1-10, cut 1 slice 2 h, decisions 1-7). Open projects: entry-level `unknown` only in damaged/mistaken files (WS.WS, POSREB, OINV08, crp9104 `PIC 9(17 )`, utisplan/cxp020t-novo as FREE artifact); NIST only placeholders; GnuCOBOL compiles only statements. gate.py submit T1178 study. progress 30% (study submitted; waiting gate review).
- 2026-12-31 14:38 pm: study PM decisions: (1) scope entries only (dataDescriptionEntry/constantEntry); (2) reuse run's words `not understood: {text}{advice}` with new ID `check.syntax.not-understood`; (3) program-beside convention as recommended (text PART.cpy:1:16, program via JSON copy/time and consequence line); (4) keep the uncertain consequence line beside the new error (two lines, status 1); (5) unread COPY beside inline mistake: new error stays Sure; (6) entries need no is_only_text filter, keep the function where it is (no move; T1193 not affected); (7) rows STR 331-350 registered.
