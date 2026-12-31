---
id: T1277
title: "Pro*COBOL: a VARCHAR of level 49 with JUSTIFIED at its text is refused (not supported: A), though 12.1 allows the clause"
short: "Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒"
state: merge-queue
batch: 309
priority: high
size: S
estimate_h: 1.5
sprint: 306
depends: [T1190]
claims: []
progress: 100
updated: 2027-01-01 01:32
kind: code
branch: t1277
commits: [df3da80a33, d459b2115b]
phases: [study, design, code, unit]
---

## Brief

PHV-429, t1193-forms 4ff2227fe. Valid from 12.1; before it the refusal of T1190 with its remedy. check says nothing of it today.

## Time
- 2026-12-31 13:18 → 13:26 task-investigator (8 min)
- 2026-12-31 13:27 → 13:56 feasibility-checker (29 min)
- 2026-12-31 21:16 → 22:22 internal-designer (66 min)
- 2026-12-31 22:28 → 22:54 internal-designer, return 1 (26 min)
- 2026-12-31 22:57 → 23:17 internal-designer, return 2 (20 min)
- 2026-12-31 23:18 → 23:20 internal-designer, return 3
- 2026-12-31 23:21 → 01:03 procobol-engineer (about 87 min, the pause of 00:35 to 00:51 left out; 43 of them the first check waited for the pool)
- 2027-01-01 01:10 → 01:18 procobol-engineer, return 1 of the code

## Log
- 2026-12-31 13:26 task-investigator: study written, studies/T1277.md (84 lines). Today (binary 12-30 12:41, older than T1190): level-49 VARCHAR=YES + JUST at the text gives `not supported: A` in run, compiled, Java at 11.2/12.1/default; plain check silent, `check --for run` tells it; IR `varchar()` sql.rs:3200 accepts only `Kind::Text`; semantics `values_of_group` pro_cobol.rs:204 exempts the VARCHAR from T1190's rule. Same shape in `varying_var` sql.rs:3376 (`EXEC SQL VAR G IS VARCHAR` + JUST text gives USQ054). Cut S1 level-49 only 1–1.5 h; S2 VAR group 0.5–1 h. Needs PM: row ids (PHV range beyond 442), message/scope decisions. Progress 10 % : loop 0 study written.

- 2026-12-31 13:56 feasibility-checker: VERDICT PASS for S1. Worktree bf24e61ef (clean; all touched files identical to origin/main, T1190 22c2410ce ancestor). Assumptions §6: 1, 2, 3, 6 proved by reading to their end (lower.rs:766,964 stops lowering on semantics refusal so IR says nothing; sql.rs:3200 arms; description/sql.rs:7585-7593, 7808-7850, 5918-5956; CobolSql.java:14813-14820, 15100-15103, 12744-12772) and Db2 main binary gives `not supported: A`; 4's parenthetical refuted: analyze of valid level-49 VARCHAR on main binary shows USES statement->A (write) and DEFINES_INTO A-T, no USES to A-L (hostfd.rs:421 is the HOSTFD cursor pass, not the graph); conclusion holds (analyze ignores program.refused; program syntax identical in 11.2 and 12.1); 5 no page, PM decided, note implicit VARCHAR is a host variable so 12.1 release note applies; 7 out of scope (S2 to found.md); 8 base verified; 9 PHV-137 inference unchanged. Trial patch (values_of_group returns children when a level-49 child has own justifiedClause; varchar accepts RightText when self.oracle.is_some()) + 6 cases (12.1/1.8/unversioned INTO, 11.2 PCB-00214 message, WHERE full and length-limited, Db2 gate, PIC N) queued via pool-run any but no place on either machine for 29 min (8 long prechecks/tests holding all 8 places); stopped by pid and reverted, worktree clean bf24e61ef, so composition run is open, not proved. Designer notes: guide test hard-codes 6 fenced blocks of sqlca.md JUSTIFIED section (host_variable_cases.rs blocks()/guide(), three languages equal); a new example block needs guide() updated, and block[1] stays the message; guide sentence line 205 "unless the group is one value (a VARCHAR...)" is false after T1277 and must be narrowed; group_allowed is_varchar hint sql.rs:1712 is not reached for RightText under S1; varying_var:3376 untouched. Size: 1.5-2 h (guide harness change + rows 443-460), S holds.

- 2026-12-31 22:20 internal-designer: design written (page section, PHV-429 split, PHV-443 to 459, docs.patch in selfcheck/T1277-logs). Found beyond the study: (1) the clause has to be asked behind each value, not by returning the items of level 49 from values_of_group: `:G` which holds the VARCHAR would run at 11.2 (PHV-449); (2) varchar() of ir is called for a group with a type of VAR too, so RightText needs `external_for` none, else `VAR A IS CHARF(7)` runs at 11.2 (PHV-452); (3) the remedy of T1190 leaves the length as it was (456-literal: text "AB", length 5), so the text of a VARCHAR gets its own remedy, a second group moved whole: a departure from PM decision 2 in the words of the remedy only. Trials: main of 21:52 (today.log), model and remedies in three ways and dialects (rule-against-rows.log).

- 2026-12-31 22:54 internal-designer: return 1 answered. The missing dimensions: what stands beside the VARCHAR in its group, where a table stands, the kind of the length. One remedy for every group instead of MOVE: the group the SQL names described again with REDEFINES (Programmer's Guide 11.2, 2-13), also for T1190's item of a group (PHV-425, 429, 431, 440; new row 460). MOVE item by item, as the PM wrote, was tried: it stops at a number without a value (MF, IBM).

- 2026-12-31 23:10 internal-designer: return 2 answered. The message writes no entry any more; the guide has four ways by where the group stands, each looked up at IBM (6.4 LR p. 225, 226, 229) and Micro Focus (HRLHLHPDF40K, 40F), rows PHV-456 and 460 to 463 (461 to 463 entered in row-ids.md). ways.log: 21 programs, three dialects, three ways.

- 2026-12-31 23:19 internal-designer: return 3 answered: the message names the group of the SQL and REDEFINES (cause: making the message general, as advised at return 2, took away the name of the group); IBM p. 229 was the page of the PDF, printed 201.

- 2026-12-31 23:22 procobol-engineer: batch308 (6433c349e0) merged into t1277 (8a369b97eb), docs.patch applied without conflict; writing code and cases.

- 2026-12-31 23:41 procobol-engineer: code (pro_cobol.rs, ir/sql.rs), 66 cases, graph test, hostjust49.cbl, rows and docs written, uncommitted in the worktree; docs tests green (11/11, local). A gap of the design list found: point 4 names not a text which is a number (PIC X(5) COMP-5 JUST) nor OCCURS at one of the two items; both are refused without the clause too, so by the sentence of point 4 no PCB-00214; page and PHV-454 say it now, to be looked at in the review. The first cargo check waits for a place in the pool since 23:22; tests after 00:05.

- 2027-01-01 00:20 procobol-engineer: host_variable_cases: 197 cases, 828 runs green (run, compiled, Java, check, lint). Red: the graph test; the program of PHV-447 did not read A-L and A-T behind the SELECT, so the graph has no DEFINES_INTO (the design measured one that does): the program and the words of PHV-458 corrected, not the expected result. Oracle run queued.

- 2027-01-01 01:03 procobol-engineer: df3da80a33. Oracle: 12 of 12 (hostjust49 by run, compiled, Java); precheck against 6433c349e0 ok; proof whole. The 11 changed results of the precheck are of commits before this branch.

- 2027-01-01 01:18 procobol-engineer: return 1 answered in d459b2115b: USAGE INDEX and SQL-CONTEXT as a length (P21), cases at 11.2 for PIC A and BINARY-SHORT (P22); PHV-454 whole: 20 cases, 58 runs green; precheck against df3da80a33 ok.

## Notes for others

- PM: row ids for T1277 (PHV 420–442 are T1190's); decisions in studies/T1277.md §8 (scope S1 vs +VAR group, 11.2 message wording, Pro*COBOL-only gate).
- `docs/evidence/README.md` record of the T1277 search and `docs/evidence/sql.md` level-49 finding to be added by the designer.
- 2026-12-31 13:28 pm: study PM decisions: (1) scope S1 level-49 implicit VARCHAR only; S2 EXEC SQL VAR group to found.md; (2) reuse T1190 said_of_justified for `A-T OF A`; (3) RightText accepted for Pro*COBOL only; (4) rows PHV 443-460 registered; (5) guide sentence + short example en/zh/ja; (6) 1.8/unversioned valid as T1190 decided.

## Result

- Feasibility check: **PASS** (designer can start S1, level-49 implicit VARCHAR with JUSTIFIED text).
- Proved by reading and existing tests: PCB-00214 at 8.0.5–11.2 through semantics (same route as PHV-429-two-items; lowering stops before IR, so no `not supported`); 12.1/unversioned/1.8 pass IR `varchar()` with `RightText` gated on `self.oracle.is_some()`, runtime `give_as` maps RightText→Text for oracle and Varying paths read/write bytes [0..length]; Java maps RIGHT_TEXT in `giveAs`; Db2/OpenESQL/HiRDB stay `not supported: A`.
- Refuted pointer: study §6 item 4's "graph has USES to length and text" is wrong (graph on main: USES statement→A write, DEFINES_INTO A-T; `hostfd.rs:421` is not the graph). Conclusion unchanged; designer writes the corrected graph row.
- Open: a compiled/run/Java/check/lint trial of the composition was queued but got no pool place in 29 min; worktree reverted clean at bf24e61ef. Assumption 5 rests on PM decision (no page).
- Missing from study for design: `host_variable_cases.rs` `guide()`/`blocks()` destructures exactly six fenced blocks of `docs/{,zh/,ja/}using/input/sqlca.md` "Host variables with JUSTIFIED", and compares the three languages; adding the PM's short example block requires updating `guide()` and keeping block 1 the message; guide sentence line 205 must be narrowed for a VARCHAR with JUSTIFIED at its text/length.
- Size: 1.5 h plausible; 1.5–2 h with the guide harness change and PHV 443–460 rows/cases.
- 2026-12-31 16:02 pm: study passed; next: design (rows PHV 443 to 460). Not given out now: more than 5 tasks wait for their push (README, Convergence).
- 2026-12-31 22:26 pm: remedy words as the designer proposes (move the whole second group before and after).
- 2026-12-31 22:54 pm: REDEFINES as the one remedy: yes, for T1190's words too.
- 2026-12-31 22:57 pm: second return; the message names the cause and points to the guide, no ready-made declaration any more.
- 2026-12-31 23:18 pm: cause of return 3: the PM's advice to make the message general lost the name of the group; it names the group and the clause again.

### Code (procobol-engineer)

- Where it stands: all committed in t1277 (df3da80a33, on batch308 6433c349e0); nothing uncommitted; next: code review.
- Affected: no program which ran stops: such a VARCHAR was refused in every release. From 12.1 on, in 1.8 and without a version it runs; from 8.0.5 to 11.2 PCB-00214 in the place of "not supported: A". The message for an item with JUSTIFIED in a group has other words. docs/using/input/sqlca.md, "Host variables with JUSTIFIED" (en, zh, ja), example tested by PHV-456.
- For the review: beyond the list of point 4 of the design, a text which is a number (PIC X(5) COMP-5 JUST) and OCCURS at one of the two items get no PCB-00214; page and PHV-454 changed. PHV-458 names the reads behind the SELECT. The controls are by reading, no build was made with a condition dropped.
