---
id: T0578
title: "Delete docs/todo.md: every open item becomes a ledger task, conclusions go to the docs, doc links fixed"
owner: docs-writer
priority: high
size: M
estimate_h: 3.5
actual_min: 21
progress: 100
started: 2026-12-25 23:14
state: merged
worktree: ../koopa-rs-t0578-retire-todo
branch: t0578-retire-todo
depends:
claims: docs/todo.md, docs/zh/todo.md, docs/ja/todo.md, AGENTS.md, README*.md, docs/** links to todo.md, tools/docs-split
commits: [3613e9ff6, 7ea5e6dc1]
updated: 2026-12-25 23:42
---

## Brief

User 2026-12-25: todo.md is abolished and is to be deleted; open work lives only in the ledger. Rules and agent definitions were changed by the PM the same day (.claude/rules/docs.md "Keeping docs current").

1. Go through all items of docs/todo.md (en; zh/ja mirror it). For each, one of:
   - covered by a ledger task (open or done) → note the id;
   - a conclusion or decision, not open work → move it into the proper doc (en/zh/ja), search record into docs/evidence/README.md if any;
   - open work with no task → a proposed task line for the PM (title, priority by .claude/rules/priorities.md, owner kind, evidence path). The PM creates the task files.
2. Write the mapping (item number and short title → task id or doc anchor) into Result first, (only in Result, no new file); T0579 uses it for the code and spec comments.
3. Delete docs/todo.md, docs/zh/todo.md, docs/ja/todo.md. Fix every link and mention of todo.md in docs/**, README*.md, AGENTS.md (lines 87-88: replace with the ledger rule) and tools/docs-split: point to the task id or the doc that now holds the point. `git grep -n 'todo\.md' -- docs README* AGENTS.md tools` must be empty at the end. Code, tests and diagram specs (crates/**, about 1500 references, mostly parser diagram specs) are T0579, not this task.
4. Items 39 and 40 ("待你决定") are decisions for the user: one plain question each for the PM; do not decide them.

Done: mapping in Result; files deleted; no dangling link (run the docs link check if one exists, and `cargo test -p cobaltite-rules --test manual_pages` on EC2); en/zh/ja; committed with the usual trailer, not red.

## Time

- 2026-12-25 23:14 → 23:32 docs-writer (18 min)
- 2026-12-25 23:32 → 23:34 docs-writer (2 min)
- 2026-12-25 23:41 → 23:42 docs-writer (1 min)

## Log

- 2026-12-25 pm: created after the user asked why todo.md and the board are kept in parallel; 22:20 user: abolish and delete. Waits for batch 272 (tips may edit todo.md); T0461 (claims docs/todo.md) will be merged over the deletion.
- 2026-12-25 23:16 docs-writer: started in worktree; docs/todo.md is English only (762 lines; no zh/ja copies exist); about 33 docs files per language plus README*, AGENTS.md, tools/docs-split mention todo.md.
- 2026-12-25 23:20 docs-writer: mapped every item to ledger ids (titles/briefs of tasks/ and done/); found stale points: OpenESQL DB choice (resolved T0063), COMP5/FORMAT (resolved T0069), MF 9.0 __unix/__windows (implemented), red-green tree (user decided 2026-12-22, T0113), COBSQL list (empty).
- 2026-12-25 23:27 docs-writer: 113 replacements in 68 files en/zh/ja (script with exact-once matching); docs/todo.md deleted; split.mjs manual_pages.rs patch taken out (it would refuse once T0579 edits that file). `git grep -n 'todo\.md' -- docs README* AGENTS.md tools` empty. Link check `node tools/docs-split/split.mjs --check`: 22 broken before, 20 non-todo after (all pre-existing zh/ja anchors), plus 1971 crates/** references to docs/todo.md (T0579). Commit 3613e9ff6. progress 90 (all brief steps but the EC2 run).
- 2026-12-25 23:31 docs-writer: no page ID added or removed, so manual_pages cannot change; still to run on EC2: `cargo test --locked -p cobaltite-rules --test manual_pages --test docs_contents`. Needs: box (stopped; not started, per brief).
- 2026-12-25 23:33 docs-writer: box up (PM); EC2 `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test docs_contents` → manual_pages 3/3, docs_contents 3/3; target/tmp removed; ec2.md line removed, box left up (others in use). progress 100.
- 2026-12-25 23:39 reviewer: 3613e9ff6 must-fix: (1) java.md:161 en/zh/ja:79 "(#40)" dangles (old todo item number) and Q39 decision with reason not stated (java.md:144/161); (2) $IF __unix/__windows claim in diagrams.md omits the refusal when the platform is unknown (micro_focus.rs platform_constants_not_known); (3) Java NIST counts moved into compatibility README without a test or date. Mapping sample 30+ items OK, AGENTS.md OK, no todo.md links, docs-split change safe. Details in reviewer report.
- 2026-12-25 23:45 reviewer: re-review 7ea5e6dc1 PASS: java.md T0007 decision+reason en/zh/ja, #40 gone from docs, diagrams.md $IF constants with both tests, NIST counts dated with T0590, mf-item7.tsv fixed, ledger README notes ea4d11447. Notes: Java refusal of plsql="interpreter" (CobolDatabase.java:452) has no test reaching it (pre-existing); CobolDatabase.java:446 "(#40)" is T0579's.

- 2026-12-25 23:42 docs-writer: review fixes (reviewer 23:39): java.md decision of 2026-12-25 + "#40"→T0007; diagrams.md MF $IF constants corrected, tests compiled_as_native_code and platform_constants_not_known named; compatibility README Java NIST counts dated (merge test 2026-12-25, 384/387/386, T0590); mf-item7.tsv:47. EC2 manual_pages 3/3, docs_contents 3/3. Commit 7ea5e6dc1. state review.

## Result

Commit 3613e9ff6 (branch t0578-retire-todo): docs/todo.md deleted (English only; zh/ja copies did not exist); every mention in docs/** en/zh/ja, README*.md, AGENTS.md, tools/docs-split replaced by a task id or the doc that holds the point. Tests (EC2, 23:33): `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test docs_contents` → 6/6 passed (manual_pages 3/3, docs_contents 3/3).

Conclusions moved into docs (en/zh/ja):
- PCW 1.1 class library: 76 parse, 98-message tally pinned by `class_library_refusals_pcw` → dialects/compatibility/oo-micro-focus.md (end of "run-time routines" bullets).
- ACUCOBOL-GT smaller grammar gaps (todo L265-273) → dialects/compatibility-notes/diagrams.md#acucobol-diagrams as a list.
- Java NIST translation counts 383/380/382 of 403/392/403 → dialects/compatibility/README.md#translating-to-java. No test asserts the counts (only that reports agree, nist.rs with COBALTITE_NIST_JAVA=1): missing test.
- Red-green tree: user decision 2026-12-22 (T0113) → ai/ai-loop.md.
- OpenESQL: no directive picks the database (T0063) and COMP5/FORMAT=TERMINAL refused (T0069) → execution/precompilers.md; its stale "Still open" list rewritten with task ids.
- MF 9.0 `$IF` constants now defined by the preprocessor (tests in cobaltite-interp/tests/micro_focus.rs:3885, 4435) → diagrams.md.
- docs/README.md: one line explaining `T####` ids (the ledger is local; public docs only name ids).

Mapping (line numbers of `git show ea4d11447:docs/todo.md`; task briefs that say "start with the todo entry" should take the text from there):
- L7-17 dynamic SQL by executing: T0003, T0004.
- L19-57 PCW class library: T0452; tally → oo-micro-focus.md.
- L59-65 Pro*COBOL intro: compatibility ◐ cells (no work item).
- L67-100 item 39 Java EXEC SQL: T0007 (decision Q39 below).
- L102-213 item 40 PL/SQL interpreter: T0008, T0475 (decision Q40 below).
- L215-217 COBSQL: list was empty; nothing open (compatibility README "COBSQL of Micro Focus").
- L225-228 NetCOBOL V13: T0009. L229 ISO 2023: T0010.
- L230-243 unreserved words: ACU T0553; GnuCOBOL AUTO/23 statements T0012; Hitachi: no open task (T0011 merged) → P2.
- L244-247 IBM 6.5: T0331. L248-252 ILE/RM/GnuCOBOL versions: RM T0014; ILE V6R1 marks and GnuCOBOL NEWS → P3.
- L253-254 GC NUMERIC SIGN: T0016. L255-258 diagrams of other dialects: T0018, T0439. L259-273 ACU gaps: T0019 (+ list → diagrams.md).
- L277-280 GC indented $ lines: T0457. L284-290 GC STRING receivers: T0458 (measurement in L284-288; evidence/README.md#mf-syntax-rule-violations-t0412 has the summary).
- L297 GC 32-bit: T0020. L298-312 GC -std rules and screens: T0021.
- L316-326 GC test-suite data: T0474 (first two bullets), T0022 (alias `*`). L328-332 GC reserved words, REMOVE, lower-case currency (cobc measurement only in L332): T0022.
- L336-338 Hitachi BY VALUE: T0459. L339-345 CICS containers: T0460.
- L349-361 desktop: T0025. L365-378 VS Code / LSP / publisher / kept memory: T0026. L379-393 red-green tree: decided no (T0113) → ai-loop.md.
- L401-403 zUnit/other unit tests: no task (T0027 merged; zUnit not started) → P4. L404-412 DAP debugger: not a task, only if the user asks (priorities.md 3); spec text stays in L404-412.
- L416-460 parse speed and the two user decisions: T0028.
- L468-475 Java NIST counts → compatibility README. L476-480 --debugging: T0371; --input CM/DB205A: T0461, T0573. L481-490 description without EXEC SQL, separate STOP, NC214M: T0461. L491-513 Cobol.Area: T0030. L514-517 Java EXTFH: T0572.
- L519-537 before publishing → P1 (Koopa attribution and trademark check are already rules: design.md, workflow.md).
- L541-543 MF XML Extensions: concluded in T0449 (stays refused until the copybook text is found; evidence/README.md) — no task.
- L545-552 MF strict gaps 19-22: T0489 (native), T0490 (managed); L547 GUID-0B8BD1F7 also T0566. L556-569 2.x and 16-18: T0488, T0487. L570-571 SE 4.0 SP1: T0491; Object COBOL 4.1 chapters after it → P5. L572-575 OC 4.1 syntax ◐: same P5.
- L579-582 MF run rules: semantic-rules.md (concluded). L588-593 functions: MF 13-15 concluded in T0038 (next lead → P6), Hitachi/ISO T0039.
- L594-647 RM/COBOL: group R T0465, groups A-G T0041.
- L650-653 national: PIC U T0336; COBOL2002 national/EUC T0466. L655-659 DYNAMIC LENGTH: T0466.
- L661-672 EXEC SQL Db2/HiRDB: T0043; SQLERRD(1) concluded T0473 (evidence/README.md), policy part T0537. L673 answers by host variables: T0467.
- L675-689 EXEC CICS refusals: conclusions in execution/cics.md; ED 11.0 commands and CCSID conversion T0467; LINK SYSID T0136.
- L691-693 OO Java classes: T0045. L695-696 IBM XML/JSON: T0046. L698-707 IBM record area: T0048, T0468. L709-713 GC MOVE non-digits: T0469. L715-718 fuzz_cobc files: T0050.
- L726 native OO: T0051. L727-731 native Windows: T0052. L732-738 native speed: T0053.
- L744 Db2 real: T0062. L745 OpenESQL rest: T0512, T0513, T0514, T0545, T0576, T0577, T0580. L746 SQL PL: T0067. L747 T-SQL: designed T0068, shelved (T0470 title). L748 DL/I abend DH: T0470. L749 IMS TM: T0064. L750 MQ: T0355, T0117, T0472; graph-export rest → P7. L751-752 XOPTS, EBCDIC: T0470. L753-755 OpenTP1: research T0066 merged, T0470; implementation → P8.
- L759-762 unspecified behaviour: T0375, T0376, T0366, T0367, T0369, T0370, T0379, T0444 (T0361 merged).

Proposed tasks for the PM (no files created):
- P1 medium, PM/user: "Before publishing: decide the built-in copybooks (36 vendor-declaration, 6 own text with vendor names; licence.rs classes) and clean the git history (filter-repo or fresh repo; files in todo L527-537)". Evidence: docs/evidence/README.md#nist-suite-and-copybooks-licence.
- P2 low, manual-researcher (blocked: product-only manual): "Hitachi COBOL2002 reserved words as names (標準仕様編 4.8)"; could be folded into T0039 (same manual). Evidence: evidence/README.md#netcobol-acu-hitachi-t0009.
- P3 low, grammar-engineer: "ILE: mark the grammar by V6R1 next to 7.3 (Appendix E p. 637, COMP-5); GnuCOBOL syntax versions by NEWS". Evidence: dialects/dialect-versions.md, T0555/T0557 Results.
- P4 low, manual-researcher then runtime: "IBM zUnit as far as its manuals tell". Evidence: execution/mfunit.md, T0027 Result.
- P5 low, grammar-engineer: "MF strict mode before 3.0: Object COBOL 4.1 chapters after SE 4.0 SP1 (T0491)". Evidence: dialects/compatibility-notes/diagrams.md#micro-focus-diagrams.
- P6 medium, manual-researcher: "MF intrinsic functions of levels 13-15: find a complete Studio EE 6.0 SP1 CHM or the Visual COBOL 1.0 Eclipse help jar". Evidence: evidence/micro-focus.md#mf-functions-13-15.
- P7 medium (AI-loop graph export), graph engineer: "CFG/DFD of MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION and the MQOD fields in the data flow". Evidence: evidence/cics-mq.md#ibm-mq-calls, T0149 Result.
- P8 high (user 2026-12-21 named OpenTP1 high), runtime-engineer: "OpenTP1: implement the split proposed in T0066 Result" (check first whether T0470 is meant to hold it).

Decisions for the user:
- Q39 (T0007): Should the blocks of the PL/SQL interpreter be brought to the Java runtime (pure Java, cross-checked), or stay refused in Java for good with the reason written in java.md?
- Q40 (T0008): Should the PL/SQL interpreter go on with its remaining lower-priority gaps, or stay at its present scope while the real-database mode is what is used? (Inside T0008, if it goes on: whether the interpreter should also give OCI's ORA-01405 for a padded CHAR host-table element, as the database path does; evidence/plsql.md#plsql-host-tables.)

Missing tests for claims in the touched docs: the Java NIST counts (above). Not run: link checks of crates/** (T0579).

## Notes for others
- 2026-12-25 23:14 pm: dispatched, worktree ../koopa-rs-t0578-retire-todo from origin/main ea4d11447.
- 2026-12-25 23:35 pm: 3613e9ff6 verified; tasks T0583-T0589 created from P1-P8 (P2 folded into T0039); Q39/Q40 answered by user (T0007 blocked/low, T0008 low; java.md should state the reason — reviewer to check). Review dispatched.
- 2026-12-25 23:40 pm: review must-fix 1-3 sent back; T0590 created for pinning the Java NIST counts; ledger README notes ea4d11447 for old todo citations.
- 2026-12-25 23:42 pm: 7ea5e6dc1 verified; re-review sent.
- 2026-12-25 23:43 pm: re-review PASS (abb4ee04db7a6dc33); ready-to-merge at 7ea5e6dc1 (batch 274).
- 2026-12-26 00:19 pm: merged in batch 274 (main 321bf9908).
