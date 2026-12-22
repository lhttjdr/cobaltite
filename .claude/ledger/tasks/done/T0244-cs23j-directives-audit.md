---
id: T0244
title: "Directive profile audit (details kept locally)"
owner: manual-researcher
priority: high (user 2026-12-23)
size: M
estimate_h: 0.8
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0244-cs23j-directives
branch: t0244-cs23j-directives
depends: []
claims: [none in the repo]
evidence: [kept outside the repo]
commits: []
updated: 2026-12-23 03:05
finished: 2026-12-23 03:02
started: 2026-12-23 02:56
---

## Brief

Audit a set of MF directives for a COBOL Server release. The list is confidential to the user and kept outside the repo: C:/Users/lhttjdr/.cobaltite/local-profile.md. Results go to C:/Users/lhttjdr/.cobaltite/audit-T0244.md, never into the repo. Follow-ups are proposed as generic product work with page IDs.

## Time
- 2026-12-23 02:56 → 03:02 manual-researcher (6 min)

## Log

- 2026-12-23 pm: created from the user's notes (kept outside the repo); dispatched.

- 2026-12-23 02:56 manual-researcher: started; per the coordinator's rule change no repo files edited, nothing committed.
- 2026-12-23 03:02 manual-researcher: audit done (progress 100%: every item of the brief checked against the ED 2.3 ja pages and the code); results kept outside the repo.

## Result
Audit done; results kept outside the repo. No commits, no repo changes, no build or run.
Proposed product work (generic):
- MF P64 runs refused: execute RTNCODE-SIZE"8" (RETURN-CODE PIC S9(18) COMP, 8 bytes; HRCDRHCDIR5S, HRCDRHCDIR92 of ED 2.3: cob64 sets P64, which sets RTNCODE-SIZE"8", INTLEVEL"5", FCD3), then allow runs with P64. Size M-L.
- cobol.dir, $COBDIR/etc/cobopt and USE/DIRECTIVES files are read as UTF-8 only (cobaltite-rules/src/directives.rs); read them in the --encoding of the sources. Size S.
- cobol.dir: a directive the compiler rejects is skipped and compilation continues (HHBUCHCOMP09 of ED 2.3); Cobaltite refuses the program. Decide and document. Size S.
- Directive parameters in single quotes (as from cob -C text) are parsed but no test covers them (cycomp, cycobc of SE 4.0 SP2 ja). Size S.
- Confirmation needs a run on the next box round; commands are in the outside file (PM has the path).

## Notes for others
- 2026-12-23 03:05 pm: verified (outside file present, repo untouched); closed. Follow-ups T0246, T0247.
