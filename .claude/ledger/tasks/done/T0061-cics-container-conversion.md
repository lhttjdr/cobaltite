---
id: T0061
title: "CICS: container data conversion, the parts that need no tables"
owner: runtime-engineer
state: merged
priority: high
size: S
estimate_h: 1
actual_min: 40
progress: 100
started: 2026-12-22 02:07
finished: 2026-12-22 02:42
worktree: ../koopa-rs-t0061-cics-container-conv
branch: t0061-cics-container-conv
depends: [T0059]
claims: [CICS container data conversion in interp/runtime, docs cics.md containers section]
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics*
  - docs/{,zh/,ja/}cics.md
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: [82696b083, 021d08bb2]
updated: 2026-12-22 03:02
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 5: CONVERTST(NOCONVERT) with CCSID; FROMCODEPAGE/INTOCODEPAGE as IANA names to CCSID (dfht8kn pages); 1200/1201/1202 transforms. Table conversions stay refused (dfhp3_dcprep). User decision 2026-12-22 00:08: the CCSID of the region is configured in the description (a setting such as `cics.local-ccsid`); when it is not set, any conversion that needs it is refused with a message naming the setting. Document it in cics.md en/zh/ja.

## Time
- 2026-12-22 02:07 → 02:42 runtime-engineer (35 min)
- 2026-12-22 02:57 → 03:02 runtime-engineer (5 min)

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

- 2026-12-22 00:08 pm: unblocked by the user's decision (region CCSID from the description); depends on T0059 (same files)

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from T0060 tip 92b693e55 (T0060 in review)

- 2026-12-22 02:07 runtime-engineer: started; worktree created from 92b693e55 (time line and this entry written late: first write failed)
- 2026-12-22 02:35 runtime-engineer: implemented FROMCODEPAGE/INTOCODEPAGE (IANA names from Intercomm Guide 5.3 ch.35 dfht8kn, case-insensitive per IANA registry; digits = CCSID), CONVERTST(NOCONVERT)=734, CODEPAGEERR 1/3, BIT data returned with CCSIDERR/CODEPAGEERR 3, INVREQ 2/5; 1201/1202 byte order not documented (searched, see evidence.md#cics-container-conversion) so 1200-family conversions stay refused. Tests code_pages_of_containers, containers_not_converted; compile case cics-codepage-ibm (new files outside claims). Docs cics.md en/zh/ja, compatibility EXEC CICS rows (T0060 in review, not running), evidence.md en/zh/ja, todo.md CICS item. progress 70 (code+docs done, tests not yet run)

- 2026-12-22 02:42 runtime-engineer: EC2: interp --test cics 57/57, description 21/21, rules manual_pages 2/2 (cited_pages_are_tested ok), cli compile compiled_programs_do_what_run_does 1/1 (not skipped; cics-codepage-ibm run output checked), check --workspace --tests 0 warnings. Commit 82696b083. progress 100 (all brief items done or refused with search record)

- 2026-12-22 02:56 reviewer: APPROVED 82696b083 (read-only, no cargo). All RESP/RESP2 checked against APR 5.3 pp.284-288/428-431 (CCSIDERR 3, CODEPAGEERR 1/3, INVREQ 2/5/34 match); NOCONVERT 734 in cvda.txt; IANA table checked row by row against ICG 5.3 ch.35 (pdftotext -raw), no mismatch. Doubts, non-blocking: (a) GET INTOCODEPAGE/CONVERTST without channel gives INVREQ 4 via channel_there while PUT FROMCODEPAGE without channel is refused: inconsistent, untested; (b) digit code pages (and FROMCCSID, pre-existing) take any number, no range check (CCSIDERR/CODEPAGEERR 1), so FROMCODEPAGE('99999') then INTOCODEPAGE('99999') returns data; (c) IANA registry page cited but not saved under reference/ (evidence rule 3).

- 2026-12-22 03:02 runtime-engineer: review follow-ups. (a) PUT FROMCODEPAGE without channel and no current channel now INVREQ 4, like GET INTOCODEPAGE/CONVERTST (RESP2 4 is the general one; DATATYPE+FROMCCSID refused, 1 or 2 not said). (b) CCSID range 1-65535 (container pages give none; taken from HOSTCODEPAGE text, DOCUMENT CREATE p.174, WEB OPEN p.780): FROMCCSID/INTOCCSID outside -> CCSIDERR 1, digit code page outside -> CODEPAGEERR 1. (c) IANA page saved to reference/iana/character-sets.xhtml (see Notes). Test containers_without_a_channel_and_ccsids_out_of_range. EC2: interp cics 58/58, manual_pages 2/2, check --workspace --tests 0 warnings; native code untouched (shared executor), compile not rerun. Commit 021d08bb2

## Result

- Commits 82696b083 and 021d08bb2 (review follow-ups a-c) on t0061-cics-container-conv (on top of T0060 92b693e55).
- Done: FROMCODEPAGE/INTOCODEPAGE (IANA names of Intercomm Guide 5.3 ch.35 dfht8kn, case-insensitive per IANA registry, digits = CCSID; unknown = CODEPAGEERR 1, with BIT = INVREQ 34); CONVERTST(NOCONVERT) 734 (no region CCSID needed; other CVDA INVREQ 5; with INTO* refused); BIT + INTOCCSID/INTOCODEPAGE returns data then CCSIDERR/CODEPAGEERR 3 (refused if LENGERR too); INTOCCSID/FROMCCSID without channel INVREQ 2 (FROMCODEPAGE refused). Region CCSID = existing `cics.ccsid` of the description, refused when unset (user decision).
- Still refused: any conversion to another CCSID (CICS tables / z/OS image not given); 1200/1201/1202 transforms, as no page searched gives the byte order of 1201 and 1202 (record: docs/evidence.md#cics-container-conversion).
- Tests: code_pages_of_containers, containers_not_converted (interp/tests/cics.rs); compile case apps/cobaltite-cli/tests/compile/cics-codepage-ibm.{cbl,toml,args} (new files outside claims, like T0060 did).
- Docs: cics.md en/zh/ja (#conversion-of-containers, table rows, storage bullet, five options), compatibility.md EXEC CICS run/native rows en/zh/ja, evidence.md en/zh/ja (new section), todo.md CICS item (outside claims; T0060 in review, not running).

## Notes for others

- 2026-12-22 04:08 pm: review approved; small follow-ups (a) INVREQ without channel GET/PUT consistency, (b) CCSID/code page range check, (c) save IANA registry. Author asked to do them now for batch 191.
- 2026-12-22 03:02 runtime-engineer → PM: please register in reference/README.md and SHA256SUMS: `reference/iana/character-sets.xhtml` (main checkout), IANA "Character Sets" registry (Last Updated 2026-10-02), fetched 2026-12-22 from https://www.iana.org/assignments/character-sets/character-sets.xhtml (redirects to /assignments/character-sets), 127309 bytes, SHA-256 ecbd3f84bcf47fadc3be2f7aeed81d6c8fe32c37142b209ee9d7291333dab848. Cited for case-insensitive charset names (docs/cics.md#conversion-of-containers).

- 2026-12-22 04:40 pm: follow-ups 021d08bb2 checked by PM (INVREQ 4 consistency, CCSID range 1-65535 as inference from HOSTCODEPAGE pp.174/780, IANA saved). Ready.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
