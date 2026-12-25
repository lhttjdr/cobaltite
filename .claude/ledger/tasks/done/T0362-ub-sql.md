---
id: T0362
title: "UB module: EXEC SQL (USQ), measured on Oracle Free where possible"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 85
progress: 100
started: 2026-12-24 07:00
updated: 2026-12-24 10:32
state: merged
worktree: ../koopa-rs-t0362-ub-sql
branch: t0362-ub-sql
commits: a22423133 9e59e8ece
depends: T0359
claims: see item 4 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 4 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → 07:25 procobol-engineer (25 min)
- 2026-12-24 09:27 → 10:00 procobol-engineer (33 min)
- 2026-12-24 10:05 → 10:32 procobol-engineer (27 min)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:12 procobol-engineer: started. Read design, module, 50 USQ rows. No transport of the policy to run time exists yet (T0359 did static only): plan Sql::unspecified (levels other than refuse of the USQ points, resolved at lowering from Rules::unspecified, serde default) -> description decide(code, s); Java reads it from the statement JSON. Classified: points SQL (SQLLIB/precompiler), ORACLE (database answers, measurable: USQ006/007/008/013), IBM (USQ029), MF OpenESQL (USQ033/044/046/047); duplicates merged (009-011 -> 001-003, 040 -> 039, 042 -> 038); not points: 016/021/022/023/024/025/026/036/045/049 (user gives encoding or description, implementation limit, user decision). CobolSql.java is also in T0357 claims; T0357 worktree has no change there and the brief allows it.
- 2026-12-24 07:25 procobol-engineer: code, tests, docs written (uncommitted, untested; no box). 27 points USQ001-USQ047 in crates/cobaltite-rules/unspecified/sql.toml (19 SQL, 3 ORACLE = USQ006/007/008 measurable, 4 MF, 1 IBM); USQ013 changed to SQL (SQLLIB decides what the program gets). Transport: cobaltite-runtime Sql::unspecified (serde default, no skip: bincode in native), filled by cobaltite-ir sql_levels(&rules.unspecified); cobaltite-description decide()/refused_at() (old text + " (registry text)", as T0364 and the coordinator's note of 07:2x ask), 31 places in sql.rs, lob.rs, lob/database.rs, to_database.rs; IR static USQ044/046/047; Java CobolSql.java Statement.unspecified + Executing.refusedAt at the same 29 runtime places; Unspecified.java shipped with SQL programs (lib.rs runtime(), tests/sql.rs, tests/descriptions.rs, apps nist.rs RUNTIME_NAMES 11). Tests: new crates/cobaltite-rules/tests/unspecified_sql.rs (scopes, refused at every level); cases.rs (interp + Java): with_unspecified/unspecified_text helpers, rules.unspecified in model_with, new lob_points_no_manual_settles (USQ001-004, 006-008 at refuse, USQ004 measured/unguaranteed, USQ007 measured), code checks added for USQ017/027/028/029/032/033/035/044/046/047, exact-match test at the Db2 cursor (USQ029) updated. Docs: unspecified-behaviour.md en/zh/ja (27 table rows, section "Points of EXEC SQL" with the Oracle Free measurement list), evidence.md en/zh/ja (section separating what T0362 read: 26 13.4.14, 13.4.17, 13.4.19, 5.3.3 and phrase search 8.0.5-26, from pages carried over unchecked). compatibility.md: no change (refusals stay refusals). progress 80 (code+tests+docs done; EC2 run, Unspecified.java regeneration, commit left).
- 2026-12-24 07:25 procobol-engineer: not moved (open): USQ014/015 (CALL "SQLROWIDGET" carries no Sql, needs the policy at SQLLIB CALLs in interp/native), USQ012 (nls.rs decoder), USQ048 (COMP5 refused while options are read; semantics build.rs outside claims), USQ050 (cobaltite-semantics cobsql.rs outside claims). Siblings not in the inventory ("says it must be, but not what happens": SQLROWIDGET with unallocated context/ROWID, LOB of an ended transaction, row not locked) left for a follow-up.
- 2026-12-24 07:25 procobol-engineer: an auto-mode block stopped a first evidence.md text which stated pages as checked that I had not read; rewritten to say what was read and what was carried over; sql.toml `searched` likewise names only 10.2 pages (carried over) and the 26 sections read.

- 2026-12-24 10:00 procobol-engineer: EC2 run. Fixes: cobaltite-ir read the policy as self.rules.unspecified (RunRules has none) -> self.program.settings.rules.unspecified; USQ047 test used :GROUPS (G OCCURS -> the "table in a table" refusal) -> own item DEEPT with a table in a subgroup; cli oracle Java tests failed 28/79 + picn-variable because the shipped Unspecified.java had `public static void main` and oracle.rs picks the class with main -> generator (crates/cobaltite-java/tests/unspecified.rs) now emits package-private printAll(), the test drives it via a test-only UnspecifiedCheck class, and asserts no main in the file; Unspecified.java regenerated. Results: check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings; rules unspecified 14/14, unspecified_sql 2/2, manual_pages 3/3; interp sql 153/153; description+ir lib 37+13; java sql 176/176, descriptions 2/2, unspecified 2/2; cli compile 14/14; Oracle Free (flock, KEEP): description --features oracle 46+13, cli oracle 10/10, oracle_sjis 6/6. Not run: NIST (no SQL in NIST; RUNTIME_NAMES only filters). Commit a22423133. progress 95 (USQ006/007/008 measurements wait for values+code, open items in the 07:25 line).
- 2026-12-24 10:32 procobol-engineer: review fixes (coordinator 10:0x). (1) tests pinning the code at each place, cases.rs so interp+Java: USQ005 (lob_points), USQ030/031 (oracle_method_4), USQ037/038 x2/039 x2/041/043 (new ansi_points_no_manual_settles), USQ034 by code (cases.rs + compile.rs), USQ017 for releases 2000/2300/2500/108; DB copies of USQ001-003 as oracle-refused programs lob-write-first-twice/next-no-first/next-offset (run, compiled, Java). USQ013: probed on Oracle Free 23ai (sqlplus): INSERT..SELECT RETURNING -> ORA-03049; MERGE..RETURNING of no row runs, ROWCOUNT 0, var unchanged; UPDATE/DELETE of no row end NOT FOUND first; grammar does not take MERGE RETURNING ("not understood") -> place unreachable -> USQ013 [retired] in sql.toml, place reports a defect of Cobaltite (Rust+Java). (2) decide_at returns Result; unknown level -> "<code>: the statement carries the level ..., a defect of Cobaltite" (Rust+Java), unit test unknown_level_of_a_statement_is_a_defect. (3) CobolSql/CobolDescription/CobolDatabase/Unspecified reserved in calls.rs and data.rs (CobolSql was not reserved either), test runtime_classes_of_sql_are_reserved_in_java. (4) docs en/zh/ja: USQ018-020 = same point as USQ017 (USQ017 what: 20 to 25); counts 26 / SQL 18; USQ013 retirement paragraph; evidence.md. Tests: check --workspace --tests and cli+description --features oracle --tests 0 warnings; rules 14+2+3; interp sql 154/154; java sql 178/178, descriptions 2, unspecified 2; description lib 38; cli compile a_block 1/1; Oracle (flock): cli oracle 10/10 (refused 33 programs), description oracle 47+13 (run before USQ013 retirement; change there is in an unreachable arm). Seen, not mine: warning FILE_TIME_LAG unused in apps/cobaltite-cli/src/index_cache.rs in the non-test build with --features oracle. Commit 9e59e8ece.
### EC2 commands (ready for box; worktree t0362-ub-sql)
1. `ec2.sh t0362-ub-sql 'COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified'` then copy crates/cobaltite-java/src/Unspecified.java back (generated; conflicts with other area tasks are regenerated at merge).
2. `ec2.sh t0362-ub-sql 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
3. `ec2.sh t0362-ub-sql 'cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
4. `ec2.sh t0362-ub-sql 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -p cobaltite-description -p cobaltite-ir 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
5. `ec2.sh t0362-ub-sql 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test descriptions --test unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
6. `ec2.sh t0362-ub-sql 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile sql 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
7. Oracle: `ec2.sh t0362-ub-sql 'flock /tmp/cobaltite-oracle.lock env COBALTITE_ORACLE=... cargo test --locked --no-fail-fast -p cobaltite-cli --features oracle --test oracle 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` (oracle-refused .why files use contains; COBALTITE_ORACLE as tools/oracle-test.sh sets it).
Measurements for later (need `values` and code first): USQ006, USQ007, USQ008 on Oracle Database Free (see docs/unspecified-behaviour.md, "Points of EXEC SQL").

## Result

Committed a22423133 9e59e8ece in t0362-ub-sql (tests green, Log 10:00 and 10:32). 26 USQ points (USQ013 retired: unreachable, measured on Oracle Free) moved onto the registry and resolver in Rust (interpreter, compiled) and Java; default refuse; Unspecified.java no longer has a main (it ships with SQL programs). USQ006/007/008 measurable on Oracle Free (measurements listed, not yet taken). Open: USQ012, 014, 015, 048, 050 and the uninventoried siblings (Log). Every place has a test pinning its code. commits: a22423133 9e59e8ece.

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:25 procobol-engineer: PM: claims overlap. crates/cobaltite-java/** is claimed by T0029 (running) and CobolSql.java by T0357 (blocked); I edited CobolSql.java (additive: Sql.unspecified, Executing.refusedAt, 29 refusal sites), crates/cobaltite-java/src/lib.rs (runtime() ships Unspecified for SQL), tests/sql.rs, tests/descriptions.rs, as the brief's claims list them; CobolDatabase.java untouched. Also outside the listed claims: crates/cobaltite-runtime/src/sql.rs (Sql::unspecified field), crates/cobaltite-interp/tests/sql/cases.rs (tests), apps/cobaltite-cli/tests/nist.rs (RUNTIME_NAMES), docs. "Unspecified" is not a reserved Java class name (calls.rs/data.rs), as CobolSql is not either.
- 2026-12-24 07:25 procobol-engineer: state blocked = ready for box; no commit until the EC2 run is green.
- 2026-12-24 07:43 pm: ready for box (uncommitted). blocked: needs box.
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 10:00 procobol-engineer: other UB area tasks (T0360, T0363, T0364, T0365, T0368): the generator of Unspecified.java (crates/cobaltite-java/tests/unspecified.rs) now emits printAll() instead of main; regenerate Unspecified.java after merging a22423133. Any translated program that ships Unspecified.java broke the "class with main" pick in apps/cobaltite-cli/tests/oracle.rs before this.
- 2026-12-24 10:01 pm: verified a22423133; review dispatched. Open items -> T0380.
- 2026-12-24 10:05 pm: review: must-fix 10 points without place test (+USQ034 by code, USQ001-003 db copies); expect->error; reserve Unspecified class name; doc rows. Sent back.
- 2026-12-24 10:32 procobol-engineer: T0380: USQ013 is retired (no place reaches RETURNING of no row today). When MERGE ... RETURNING is parsed, Oracle Free 23ai runs it with no row and no error (ROWCOUNT 0, variable unchanged): it then needs a new code, and a refusal before the database runs the statement (today the arm in to_database.rs / CobolSql.java would only say "a defect of Cobaltite" after the statement ran).
- 2026-12-24 10:33 pm: fixes 9e59e8ece verified -> ready-to-merge (USQ013 retired: unreachable, checked on Oracle Free).
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
