---
id: T1069
title: MF - OCCURS UNBOUNDED
short: OCCURS UNBOUNDED
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded
branch: t1069-occurs-unbounded
depends: [T1049]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 60 (code, rows and docs written; nothing compiled or run)
batch: 295
---

## Brief

Rows 190 and 191 of the table of tables and SORT (tasks/T1049-*.md): valid by the page but refused, since the record length is known only at run time. Do it for run, compiled and Java, or say precisely what is not yet.

## Cases

`design/cases/tables-sort.tsv` of the worktree: TABLE-190, 191 (now run and compiled; Java `no`) and TABLE-454 to 492, each with page and version; the programs are in `apps/cobaltite-cli/tests/table_cases.txt`. Pages: HRLHLHPDF40F (3.0 to 12.0), GUID-4336DCA4 (syntax; not in 2.3), GUID-EE81BF4C (ALLOCATE), GUID-B0078DBA (JSON PARSE), HRCDRHCDIR6Q (SSRANGE), Enterprise COBOL 6.5 LR pp. 208-210, 321, 324, 330, 360, 394, 547 and PG p. 96, cobc 3.2 measured.

## Log

- 2026-12-29 11:08 Code, rows, docs (en, zh, ja) and design written on 881366b63, not committed, not compiled: no machine. Table laid out with the most occurrences that fit 999,999,998 bytes; counts and storage are checked as for any DEPENDING ON.
- To do with a machine: `cargo check --workspace --tests`; table_cases; cobaltite-rules (regenerate `options_dump/hashes.tsv` for the new rule `types.unbounded-receiver`); semantics, ir; three_ways; json; precheck. Then commit.
- Not settled for Micro Focus: a receiver with the number of occurrences in it (page: maximum length, which does not exist). Refused without a point; to register one, the web search is still missing.

## Time

- 2026-12-29 10:58 → 2026-12-29 11:09 runtime-engineer
- 2026-12-29 11:11 → (open) runtime-engineer

## Result

## Notes for others

- 2026-12-29, web search for the receiver with the DEPENDING ON item inside done (WebSearch/WebFetch, no browser; samples too): silent for Micro Focus. HRLHLHPDF40F and `umc1742952254256` (VC 12.0 en) allow the reference and give "the maximum length", which UNBOUNDED does not have. The point can be registered: refused by default; the only value with a source is IBM's actual length (`unguaranteed` for Micro Focus). Record: `docs/evidence/README.md#mf-unbounded-receiver` on branch t0997-mf-research; it replaces "Not searched yet: the web" of your section.

## Review 1 (RETURN)

Verdicts: T1069 RETURN (3 points), T0987 round 2 RETURN (2 small points), T1029 round 2 PASS, T1039 round 3 (1c0b92299) PASS. All by reading; I did not compile or run any of the four. Each still needs its compile and test counts. "Old binary" below is `target/debug/cobaltite` of the main checkout. No project file changed.

**T1069: RETURN** (/home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded; Java and guide entry not counted)
1. **Wrong result without a word: OLDINDEX.** crates/cobaltite-ir/src/lower.rs:1466 refuses an index of 2 bytes only when `occurs.max` is over 65535. For UNBOUNDED `max` is `None`, so nothing is refused.
   - Failing program: `$SET OLDINDEX`, `E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N INDEXED BY I`, N = 70000, `SET I TO N`, `DISPLAY E(I)`.
   - `I` should become 4464, and another occurrence is shown. The old binary cuts the index this way with a fixed table of 60000.
   - HRCDRHCDIR4P: at most 65535 occurrences by index. RM sets OLDINDEX too. Refuse it or check at run time, with a row.
2. **Three refusals without a test at their place** (no row, no test found):
   - `CALL ... RETURNING` of such a group, crates/cobaltite-ir/src/calls.rs:734.
   - `USE FOR DEBUGGING ON` such a group, crates/cobaltite-ir/src/debugging.rs:202.
   - "has another such table in it", crates/cobaltite-semantics/src/layout.rs:131. TABLE-480 has only the table inside another one.
3. **MF receiver with the count in it (TABLE-460) is refused before the search is finished.** docs/evidence/README.md says "Not searched yet: the web". Finish the search, then decide whether it becomes a registered unspecified point.

Notes:
- Storage that ends early is compared in run and compiled, for a parameter (TABLE-470, 471) and for an address. The address message has a general interpreter test (pointers.rs:93), but no row has it with UNBOUNDED. Add one with SET ADDRESS OF and one with storage from ALLOCATE that is too short.
- Versions agree with the pages: MF from 3.0; IBM not in 4.2. The 5.1.1 manual has the word; I did not read its rules.
- IBM INITIALIZE refused: supported by p. 360 (6.5).
- `options_dump/hashes.tsv` is still to be regenerated, by the author's log.

**T0987, round 2: RETURN, small** (t0987.patch). Both points of round 1 are answered: every sender to RETURN-CODE is compared or refused, and the warning and the group refusal are tested. ACCEPT, STRING, UNSTRING and INSPECT of RETURN-CODE and its comparison with characters were refused already (old binary).
1. **`CALL ... USING BY CONTENT RETURN-CODE` without a platform is neither refused nor told.** crates/cobaltite-ir/src/calls.rs:970 refuses only BY REFERENCE; the next branch copies 4 bytes. Missed before.
   - With `S9(9) COMP` in the called program and big-endian rules, it gets 7 where P64 gives the high bytes, 0 (your MDR-531 for BY REFERENCE). On little-endian both give the same.
   - With `S9(18)` the run stops at the parameter's end, without naming P64. Refuse it as BY REFERENCE, with a test.
2. **The guide omits programs which now stop:** `MOVE` to RETURN-CODE of characters which can be more than 31 (`PIC X(80)`) or of a character function (`FUNCTION TRIM(X)`). Only design/mf-p64.md and MDR-557 say so. Add them to docs/using/directives.md:551 (en, zh, ja) with the remedy.

Note: `cut_comp_5` is applied before the temporary for functions; run the function case in compiled too. MDR-556 has only an interpreter test, and Java has four of its senders.

**T1029, round 2: PASS** (t1029.patch, on top of T0987). TLK-027 tests the count item behind its own table with ODOSLIDE and ODOOSVS, used and unused. The guide tells the old result and the other text in en, zh and ja.

**T1039, round 3: PASS** (1c0b92299)
- `no_longer_open` / `noLongerOpen` is the only place which removes an open cursor. I searched both languages: 4 callers each, the same ones (settled CLOSE, CLOSE, failed OPEN, error of a row fetched ahead).
- A statement prepared again meanwhile is not released (`stale`).
- The returned case is tested with COMMIT and ROLLBACK, MODE=ORACLE and ANSI, each also without the option, and with PREPARE before the CLOSE. PST-360 and PST-361 cover the database.
- PST-332 to 361 are in an ignored test which needs Oracle: the count must come from a run with the database.
- Note: the row in docs/using/input/databases.md:469 (en, zh, ja) names tests up to PST347; add PST360 and PST361.

Proposed line for cases.md: "A limit asked from the greatest number of occurrences: what does it do where there is none (UNBOUNDED)?"
