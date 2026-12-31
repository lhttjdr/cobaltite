# WBS — Cobaltite deliverable breakdown (PL, 2026-12-31 14:06)

This is the **work breakdown structure** of Cobaltite: the remaining work decomposed by **deliverable**, from the product down to work packages. It is maintained by the PL (`wbs-planner`); it is separate from the board. The board (`board.md`, the web board, `wake.py`, `progress.py`) says **where each card stands now** (flow state: todo / doing / blocked / merge-queue（确认中）/ done); this file says **what work exists, how it is divided, how large it is, what depends on what, and what is still to cut**. The shared key is the task id `T####`.

Snapshot: **237 open task files** in `tasks/` on 2026-12-31 (no state or gate changed by this file). Sum of `estimate_h` of these tasks: **679.2 h**; 22 tasks have no estimate yet (old low/medium tasks; shown as "—"). Ranges are used for every package not yet cut; nothing below is a promise of precision.

## 1. WBS dictionary

### 1.1 Numbering and levels (unlimited depth)

| Level | Form | Example | Meaning |
| --- | --- | --- | --- |
| 0 | Cobaltite | — | the product: a COBOL front end, analysis, execution, Java/native translation and the AI-loop feedback interfaces |
| 1 | letter A–K | `B` | subsystem = a deliverable domain (see §2) |
| 2 | letter.number | `B.1` | capability / feature area inside the subsystem |
| 3 | `T####` or `WBS-GAP-nn` | `T0955`, `WBS-GAP-01` | work package: a cut task (task file exists) or a package not yet cut |
| 4+ | `<parent>.<phase>` | `T1181.2` | sub-task of a work package: its phase (see 1.3); a slice cut inside a phase hangs under that phase (`split_at:`, default `design`) |

- **Grouping nodes** (letters and `B.1`-style areas) live in this file only; they have no task file and no state. A task file never carries a subsystem field; the subsystem of a task is its row in §3.
- **Work package** = a task (`T####`): has owner, board state, `estimate_h`, `depends`, claims, gates. It may be a leaf or a container (an epic with slices cut from it, e.g. T1181 → T1251 → T1291).
- **To-cut package** (`WBS-GAP-nn`): scope exists (a study, an epic with remaining slices) but no task file yet. The PM cuts it with `new-task.py` at the next planning round; it becomes `T####` with `parent:` = its epic and a row here in its place.
- **Parent edge**: a slice cut out of an epic carries `parent: T####` in its task frontmatter. Subsystem grouping (§3) is never written into task files. A slice cut in a phase carries `split_at: <phase key>` so the tree view hangs it under that phase sub-task; default `design`.
- **WBS-GAP** (ledger README): an epic (or study) with remaining scope and no open slice; listed in §6, cut at the next planning round.

### 1.2 Estimates

- `estimate_h` of a task is active agent hours, already multiplied by the calibration factor of its kind (`estimates.md`); it is the number the PM dispatches with.
- To-cut packages give a **range** or "not sized"; the range comes from the study. Where a task estimate contradicts its study (T1156: 6 h in the file, 25 h by the study; T0918: 4 h in the file, 14–20 h by the study) the study is the basis of the plan and the PM should correct the task estimate.
- A container task's `estimate_h` is the sum of its study's slices, not one dispatchable piece: T1240 15.5 h, T1183 11 h, T1199 13 h (39.5 h together). Each must be sliced before dispatch (§6, GAP-32).

### 1.3 Phases are sub-tasks, chosen by the content of the work package

调查/设计/实装/测试 are **not deliverable nodes** at the subsystem or capability level; they are the **sub-tasks of each work package** (real sub-task records `T####.1`, `T####.2`, … emitted by `wbs.py` into `wbs-nodes.tsv` from the task's `phases:` and tracked in `gates.tsv`). The board shows them as the phase columns of the WBS × phase matrix; the card's flow state stays generic (todo / doing / blocked / merge-queue / done).

One template is never forced on every work package: the WBS owner records the template that fits the content in the task frontmatter:

```yaml
kind: code | docs | ops | audit
phases: [study, design, code, unit]   # the ordered phase keys of the template
```

| `kind` | `phases` (gate step keys) | 中文 | Used for | Rule |
| --- | --- | --- | --- | --- |
| `code` | `[study, design, code, unit]` | 调查 / 设计 / 实装 / 测试 | behaviour-changing product code, rules, tests, refactors | default when `kind` is absent; a small task may skip study (`small:`) |
| `docs` | `[research, write, review]` | 研究 / 撰写 / 审校 | docs, evidence records, design-doc updates, manual research | no code/unit loops; docs tests and the review are the gate |
| `ops` | `[plan, do, verify]` | 计划 / 执行 / 验证 | releases, CI, publishing prep, repo/tooling setup, measurement harness | no design/code loops |
| `audit` | `[study, report]` | 调查 / 报告 | defect-discovery audits of finished work (findings only) | corrections are separate `code` tasks |

- **Which open tasks get which (2026-12-31, written into `kind:`/`phases:` of every open task file):**
  - `docs` (7): T0004, T0039, T0064, T0585, T0874, T1225, T1235 — manual research/trials whose deliverable is findings: T0004 (sql on practice programs), T0039 (Hitachi/ISO intrinsic functions), T0064 (IMS TM research), T0585 (zUnit manuals); docs/evidence work: T0874 (docs reorganized), T1225 (search records), T1235 (shared-storage design/history).
  - `ops` (4): T0583 (publishing prerequisites: built-in copybooks, git history), T0733 (releases/packages), T0734 (GitHub suite Linux, dependency alerts), T0735 (scale regression harness).
  - `audit` (4): T0898 (PL/SQL interpreter), T0902 (CICS and DL/I), T0904 (other dialects, objects, reports), T0918 (XML/JSON, threads, JVM).
  - `code` (222): every other open task, including all 46 that already have gate events (their four phases keep their history; a task past its study is not re-templated).
- **Switching rule**: a task with gate events on `study`/`design`/`code`/`unit` keeps `kind: code`. A task whose content changes kind after start is re-cut or returned to the PM, not silently switched. `split_at:` on a slice names a key of the parent's `phases:` (default `design`; for a `docs` parent use `write`, for `ops` `do`, for `audit` `report`).
- **Tooling**: `wbs.py` reads `phases:` and emits one sub-task row per phase key; `gates.tsv` stores that key in its step column (so `gate.py` must accept the phase keys registered here). Until `wbs.py` is updated, `wbs-nodes.tsv` is preliminary (four phases for every task).

### 1.4 Relation to the board

- Board state (todo/doing/blocked/merge-queue/done) is the PM's flow; gates are the task-work skill's loops; this WBS holds neither a state nor a gate record.
- A card is a work package in this tree; its row in §3 says the deliverable, kind, estimate, dependencies and note; the board says its flow state.
- A slice is cut here (§6 or a GAP row moved into a node) first, then as a task file (`parent:`, `kind:`, `phases:`).

## 2. The tree in one screen (level 1 and 2, counts and known hours)

```
0 Cobaltite
├─ A Compiler front-end — 16 tasks, 27.7 h, 3 no estimate
│  ├─ A.1 Lexer, copybooks & preprocessor — 3 tasks, 4.5 h
│  ├─ A.2 Parser & grammar specs (dialect syntax, diagrams, strict-mode marks) — 12 tasks, 23.2 h, 2 no estimate
│  └─ A.3 Parse performance — 1 task, 0.0 h, 1 no estimate
├─ B Dialect rules & compliance — 95 tasks, 308.5 h, 9 no estimate, 20 to-cut gaps
│  ├─ B.1 Micro Focus — statements, directives & run-time rules — 19 tasks, 51.4 h, 4 to-cut
│  ├─ B.2 Micro Focus — data descriptions, storage & layouts — 9 tasks, 45.5 h
│  ├─ B.3 Micro Focus — user functions (FUNCTION-ID) — 7 tasks, 53.5 h, 1 to-cut
│  ├─ B.4 Micro Focus — library routines, OO & prototypes — 6 tasks, 18.3 h
│  ├─ B.5 Pro*COBOL / Oracle / OpenESQL / Db2 / HiRDB — 14 tasks, 26.2 h, 3 no estimate, 4 to-cut
│  ├─ B.6 IBM Enterprise COBOL & z/OS — 8 tasks, 29.9 h, 1 no estimate
│  ├─ B.7 GnuCOBOL — 9 tasks, 9.3 h, 3 no estimate
│  ├─ B.8 Hitachi COBOL2002 — 5 tasks, 38.3 h, 1 no estimate, 11 to-cut
│  ├─ B.9 RM/COBOL, ACUCOBOL-GT, Fujitsu, BS2000 & ISO — 6 tasks, 10.2 h, 1 no estimate
│  └─ B.10 Rule data, settings & registered points — 12 tasks, 25.9 h
├─ C Semantics & analysis — 24 tasks, 78.5 h, 10 to-cut gaps
│  ├─ C.1 Check, lint & operation checks — 5 tasks, 16.5 h, 1 to-cut
│  ├─ C.2 Program names, identity, operands & subscripts — 7 tasks, 23.5 h
│  ├─ C.3 Shared storage, addresses & REDEFINES — 5 tasks, 21.5 h, 8 to-cut
│  └─ C.4 Data-flow graph (CFG/DFD) & unknown reporting — 7 tasks, 17.0 h, 1 to-cut
├─ D Execution — 42 tasks, 145.4 h
│  ├─ D.1 IR, interpreter & lowering core — 1 task, 1.0 h
│  ├─ D.2 Undefined data, record areas & storage marks — 6 tasks, 19.0 h
│  ├─ D.3 Files & record I/O — 7 tasks, 26.1 h
│  ├─ D.4 Screens & terminal I/O — 3 tasks, 20.0 h
│  ├─ D.5 CICS, DL/I & IMS — 11 tasks, 29.8 h
│  ├─ D.6 MQ & OpenTP1 — 7 tasks, 30.0 h
│  └─ D.7 Arithmetic, strings & conversion runtime — 7 tasks, 19.5 h
├─ E Java translation & pure-Java runtime — 32 tasks, 79.7 h, 4 no estimate
│  ├─ E.1 Java translator & code generation — 7 tasks, 15.0 h, 3 no estimate
│  └─ E.2 Java runtime parity — 25 tasks, 64.7 h, 1 no estimate
├─ F Native back-end — 3 tasks, 0.5 h, 2 no estimate
│  ├─ F.2 Windows native — 2 tasks, 0.5 h, 1 no estimate
│  └─ F.3 Native performance — 1 task, 0.0 h, 1 no estimate
├─ G AI-loop interfaces — 4 tasks, 4.7 h
│  ├─ G.1 Machine-readable output contracts (check/run/test JSON, written files) — 1 task, 1.0 h
│  ├─ G.3 Formatter — 1 task, 1.5 h
│  ├─ G.4 Linter rules & codes — 1 task, 1.5 h
│  └─ G.5 AI-loop drill & scale measurement — 1 task, 0.7 h
├─ H Diagnostics, errors & exit codes — 2 tasks, 3.0 h
│  ├─ H.1 Error positions & messages — 1 task, 1.0 h
│  └─ H.2 Exit statuses & run-time termination — 1 task, 2.0 h
├─ I Coverage, tests & quality — 10 tasks, 20.8 h, 1 no estimate, 1 to-cut gaps
│  ├─ I.1 Test infrastructure & harness — 3 tasks, 1.8 h, 1 no estimate
│  ├─ I.2 Coverage — 3 tasks, 9.0 h
│  └─ I.3 Audits of finished work — 4 tasks, 10.0 h, 1 to-cut
├─ J Docs & evidence — 3 tasks, 7.5 h
│  ├─ J.1 Documentation structure & rewrite — 2 tasks, 6.0 h
│  └─ J.2 Evidence records & point inventory — 1 task, 1.5 h
└─ K Product, release & platforms — 6 tasks, 3.0 h, 3 no estimate
   ├─ K.1 Releases, packaging & CI — 2 tasks, 2.0 h
   ├─ K.2 Desktop application — 2 tasks, 0.0 h, 2 no estimate
   ├─ K.3 Language server & VS Code — 1 task, 0.0 h, 1 no estimate
   └─ K.4 Publishing prerequisites — 1 task, 1.0 h
```

| Node | Subsystem / capability area | Open tasks | Est h (task files) | No estimate | To-cut gaps | Gaps est |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| **A** | Compiler front-end | 16 | 27.7 | 3 | 0 | see §6 |
| **B** | Dialect rules & compliance | 95 | 308.5 | 9 | 20 | see §6 |
| **C** | Semantics & analysis | 24 | 78.5 | 0 | 10 | see §6 |
| **D** | Execution | 42 | 145.4 | 0 | 0 | see §6 |
| **E** | Java translation & pure-Java runtime | 32 | 79.7 | 4 | 0 | see §6 |
| **F** | Native back-end | 3 | 0.5 | 2 | 0 | see §6 |
| **G** | AI-loop interfaces | 4 | 4.7 | 0 | 0 | see §6 |
| **H** | Diagnostics, errors & exit codes | 2 | 3.0 | 0 | 0 | see §6 |
| **I** | Coverage, tests & quality | 10 | 20.8 | 1 | 1 | see §6 |
| **J** | Docs & evidence | 3 | 7.5 | 0 | 0 | see §6 |
| **K** | Product, release & platforms | 6 | 3.0 | 3 | 0 | see §6 |
| **total** | | **237** | **679.2** | **22** | **31** | |

## 3. The deliverable tree (work packages by subsystem)

Each row: work package (task id), deliverable (short title from the task file), kind, board state at the snapshot, `estimate_h`, `depends`, and a note (parent epic if a slice, container warning, or cross-reference). "—" = none. State words are the raw task-file values (`review` is shown as the file has it; the board reads it as doing).

### A. Compiler front-end

Source text in, syntax tree out: lexer, copybooks, preprocessor, the grammars and their dialect/version marks, parse speed. Crates `cobaltite-core`, `cobaltite-copybooks`, `cobaltite-parser`, `cobaltite-grammars`, `cobaltite-kg`.

#### A.1 Lexer, copybooks & preprocessor

COPY/REPLACE and source-text handling shared by all dialects.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0457 | GnuCOBOL: indented $ directive lines in free format (now refused) as cobc does | code | todo | 1 h | — | — |
| T1167 | REPLACE and COPY REPLACING drop a comma at the ends of pseudo-text | code | todo | 2 h | T1166 | — |
| T1233 | ACUCOBOL-GT, RM/COBOL and Hitachi: tab characters are converted into spaces | code | todo | 1.5 h | T1089 | — |

#### A.2 Parser & grammar specs (dialect syntax, diagrams, strict-mode marks)

Grammar rules and dialect/version syntax marks, transcribed from the manuals and diagrams; strict-mode syntax.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0014 | RM/COBOL: mark the diagrams by version (7.5 to 11) | code | todo | — | — | — |
| T0019 | ACUCOBOL-GT: what the grammar lacks by the diagrams | code | todo | — | — | — |
| T0318 | Strict FUJITSU reports GOBACK (NetCOBOL has none); HITACHI GOBACK rules from the COBOL2002 standard vo… | code | todo | 0.8 h | T0310, T0316 (both edit Cobol.kg) | — |
| T0331 | IBM Enterprise COBOL 6.5: dialect IBM:6.5 and grammar marks (TYPEDEF, ::, OPTIONAL/OMITTED, JSON COUNT… | code | todo | 3.0 h | T0013 | — |
| T0439 | IBM Enterprise COBOL 3.1/3.3 and ACUCOBOL-GT 9.2.5-10.2 syntax diagrams | code | todo | 4.0 h | T0437 | — |
| T0553 | ACUCOBOL-GT: reserved and unreserved words as names, from Appendix B | code | todo | 0.7 h | T0011 | — |
| T0584 | ILE grammar marked by V6R1 next to 7.3; GnuCOBOL syntax versions by NEWS | code | todo | 3 h | — | — |
| T0586 | MF strict mode before 3.0: Object COBOL 4.1 chapters after SE 4.0 SP1 | code | todo | 3 h | T0491 | — |
| T0600 | BS2000 syntax chapter HRLHLHDSNI01 (B1) | code | todo | 6 h | T0592 | — |
| T0630 | Fujitsu strict mode accepts UNIT directly after the item of ACCEPT/DISPLAY | code | todo | 0.3 h | T0620 | — |
| T0642 | Micro Focus native: a paragraph RAISE., END-TRY. or END-SYNC. as the only such name is read as the man… | code | todo | 0.4 h | T0619 | — |
| T1018 | ACUCOBOL-GT: strict mode misses GOBACK GIVING H"nn"; H#nn and decimals after STOP RUN and EXIT PROGRAM… | code | todo | 2 h | T0884 | — |

#### A.3 Parse performance

Parse cost on nested SQL and large sources.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0028 | Nested SQL parse speed: balancers past limiters / one %balancing | code | todo | — | — | — |

### B. Dialect rules & compliance

What each vendor product runs, refuses or assumes: rule tables, strict modes, run-time behaviour, registered points. Crates `cobaltite-rules`, the dialect rule files and the semantics/IR code that reads them.

#### B.1 Micro Focus — statements, directives & run-time rules

Micro Focus statements, directives and run-time rules beyond data descriptions (CASE is in C.2, CHAIN here, threads, JSON/XML statements).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0664 | Micro Focus - numeric RETURNING items larger than the system area are accepted despite HRLHLHDPF602 | code | todo | 0.3 h | T0661 | — |
| T0714 | Micro Focus - UCA018 at unguaranteed in compiled programs and Java, where the warning can be printed | code | todo | 0.4 h | T0663 | — |
| T0747 | Micro Focus - SPZERO in compiled programs and in Java | code | todo | 1.2 h | — | — |
| T1093 | JSON: WRITE ... ADVANCING JSON-STATUS after a null that is not ignored; Java offset of an indicator in… | code | todo | 1 h | T0962 | — |
| T1131 | Micro Focus directive ODOOSVS - the count of a table changed by a statement | code | todo | 5 h | T1124 | parent T1124 |
| T1134 | Micro Focus - CHAIN is refused | code | merge-queue | 6 h | T0886 | parent T0886; epic/root: see §4 |
| T1152 | Micro Focus: EXEC of a text-name (STR-197, 198) | code | doing | 3 h | — | — |
| T1159 | MF program structure the pages forbid but which runs: the 31 STR rows found by T0917 | code | todo | 3 h | — | — |
| T1193 | Micro Focus: five valid forms refused | code | merge-queue | 6.5 h | — | — |
| T1195 | Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK | code | doing | 5 h | T1149, T1150 | — |
| T1203 | Micro Focus: a contained program with RETURNING is refused | code | doing | 2.5 h | — | — |
| T1214 | Micro Focus, XML PARSE with XMLSS: an empty attribute gives no ATTRIBUTE-CHARACTERS event | code | todo | 1 h | — | — |
| T1218 | Points settled by the search: function keys on at first on UNIX (H1), UFI055 (9/009), UFI027 (undeclar… | code | todo | 2 h | — | — |
| T1244 | XML/JSON GENERATE: COUNT IN with a subscript which the text itself moves is used unchecked; Java finds… | code | todo | 1 h | T1125 | — |
| T1278 | UCA037 (a CALL with a literal is checked against the prototype of that name) and URR048 (intra_process… | code | todo | 3 h | — | — |
| T1280 | NOBOUND before SSRANGE: up to 6.0 NOBOUND stays in effect, from 7.0 error 153 | code | doing | 1.5 h | — | — |
| T1281 | Undefined data with published results: size error without the phrase, a digit which is none, spaces in… | code | todo | 4 h | — | — |
| T1282 | RETRYLOCK by statement (cut out of T1195) | code | todo | 2 h | T1195 | parent T1195 |
| T1290 | T0918 slice 1: threads (THREAD-LOCAL-STORAGE, pointers, START/WAIT) | code | merge-queue | 3 h | T0918 | parent T0918 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-21 | T1134 S1j — Java parity for CHAIN (run-unit reset, main-ness, dynamic dispatch) (T1134) | 2.5–3.5 h (uncertain) | T1134 (merge-queue, 100%) | study names S1j without hours; wbs.md earlier ~8 h for S1j+S2+S3+S4 |
| WBS-GAP-22 | T1134 S2 — remaining USING forms and refusals (BY CONTENT/VALUE, OMITTED, ADDRESS OF, positions) (T1134) | 2.5 h | T1134 | three ways |
| WBS-GAP-23 | T1134 S3 — names and analysis (FOLD-CALL-NAME/CASE, semantics, check/lint/graph, LIB-052/ENTRY) (T1134) | 1.5 h | T1134 | — |
| WBS-GAP-24 | T1134 S4 — evidence records and open points (D2/D3 stay refused not yet) (T1134) | 0.5–1 h | T1134 | — |

#### B.2 Micro Focus — data descriptions, storage & layouts

Micro Focus data descriptions, storage, layouts and numeric item rules (ANY LENGTH, BIT usage, external floating point, forbidden data forms).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0804 | Micro Focus - USAGE BIT at level 14 in compiled programs | code | todo | 1.5 h | T0788, T0789 | — |
| T1145 | Micro Focus: ANY LENGTH (valid, refused today) | code | merge-queue | 2 h | T0048 | epic/root: see §4 |
| T1146 | Micro Focus: external floating-point items (valid, refused today) | code | doing | 6 h | — | — |
| T1147 | Data descriptions valid in run, refused compiled or in Java (STR-088, 134, 201, DAT-284, 310 and rows … | code | todo | 4 h | — | — |
| T1162 | Micro Focus: a CONSTANT passed BY REFERENCE | code | todo | 4 h | T1063 | parent T1063 |
| T1338 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1339 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1340 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1341 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1342 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1344 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1345 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1346 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1347 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1348 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1349 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1350 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1351 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1352 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1353 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1354 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1355 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1356 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1357 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1358 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1359 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1360 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1361 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1362 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1363 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1364 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1365 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1219 | Micro Focus: PIC 9P VALUE 10 compared with a literal gives the opposite of a published run | code | todo | 1 h | — | — |
| T1240 | Micro Focus: forbidden data forms, slices 5 to 17 | code | todo | 15.5 h | T1158 | parent T1158; container: slice before dispatch |
| T1276 | Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEF… | code | doing | 2 h | T1257 | — |

#### B.3 Micro Focus — user functions (FUNCTION-ID)

Micro Focus FUNCTION-ID user functions: recursion, conditions, EVALUATE, forms, prototypes.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1048 | Micro Focus user functions, part c: prototypes, functions in other sources, AS in REPOSITORY, OPTIONAL… | code | todo | 5 h | T1352 | — |
| T1144 | MF user functions: conditions and EVALUATE without points (T1144 slices 1+2) | code | doing | 4.5 h | T0966, T1126 | — |
| T1343 | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | code | todo | 3.5 h | — | parent T1145 |
| T1292 | MF user functions: EVALUATE and MOVE/arithmetic receivers (T1144 slices 5+6) | code | todo | 4 h | T1144 | parent T1144 |
| T1293 | MF user functions: EVALUATE subject frequency and matching WHEN objects (row 287 point) | code | todo | 2.5 h | T1144 | parent T1144 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-27 | T1047 MUF-170 — RECURSECHECK with a self-naming function (deferred) (T1047) | 0.5–1.5 h (uncertain) | T1352; browser evidence-search first | row MUF-170 |

#### B.4 Micro Focus — library routines, OO & prototypes

Micro Focus library routines and their registered points (UAR/UXJ/USQ), Object COBOL / class library, call prototypes.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0452 | PCW 1.1 class library: reduce the 98 refusals by cause (class init 25, REMAINDER 12, RETURNING address… | code | todo | 3 h | — | — |
| T0680 | Micro Focus - prototypes in compiled programs and Java (piece D) | code | todo | 0.8 h | T0679 | — |
| T0683 | Micro Focus - cblproto.cpy (piece H) | code | merge-queue | 0.5 h | T0679 | — |
| T1155 | Registered points that reach most programs: UAR012 (SQRT, MEAN), UXJ001, USQ081 | code | merge-queue | 4 h | — | epic/root: see §4 |
| T1216 | Object COBOL: the 23 points settled by the search run or raise their exception | code | todo | 5 h | — | — |
| T1288 | Exact functions over 39 digits (UAR012 follow-up D9) | code | todo | 5 h | T1155 | parent T1155 |

#### B.5 Pro*COBOL / Oracle / OpenESQL / Db2 / HiRDB

Pro*COBOL, Oracle database, OpenESQL (ODBC), Db2, HiRDB and the PL/SQL interpreter.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0004 | cobaltite sql on programs from practice | docs | blocked | — | — | — |
| T0008 | PL/SQL interpreter: remaining lower-priority gaps (item 40) | code | todo | — | T0007 | — |
| T0043 | EXEC SQL (Db2/HiRDB) still refused | code | todo | — | — | — |
| T0062 | Db2: run EXEC SQL against a real Db2 database | code | todo | 2 h | — | — |
| T0067 | Db2 SQL PL: an interpreter of its own | code | todo | 2 h | T0062 | — |
| T0467 | Description answers depending on host variables; CICS refusals list (ED 11.0 commands, container CCSID… | code | todo | 2 h | — | container: slice before dispatch |
| T0537 | Db2: SQLERRD(4)-(6) count as reads of (1)/(2); the Db2 SQLERRD(1) refusal does not go through the policy | code | todo | 1.5 h | T0473 | — |
| T0560 | OpenESQL [NOPLAN] with TARGETDB=POSTGRESQL: pages disagree, register as a USQ point | code | todo | 0.7 h | T0540 T0545 | — |
| T0955 | Pro*COBOL and OpenESQL - points which the vendors' examples settle or narrow | code | blocked | 4 h | T0951, T0911 | epic/root: see §4 |
| T1102 | OpenESQL - cursors after Db2 CONNECT RESET and RELEASE, and after HiRDB DISCONNECT | code | todo | 2 h | T1051 | — |
| T1154 | OpenESQL through ODBC in compiled programs | code | todo | 5 h | T0739 | — |
| T1277 | Pro*COBOL: a VARCHAR of level 49 with JUSTIFIED at its text is refused (not supported: A), though 12.1… | code | doing | 1.5 h | T1190 | — |
| T1284 | HiRDB: an SQLDA has data codes of its own (INTEGER 240, SMALLINT 244, VARCHAR 192), not 500, 496, 448 | code | todo | 3 h | T1250 | — |
| T1289 | T0955 slice 1: SELECT INTO host tables (USQ085, USQ086) | code | merge-queue | 2.5 h | T0955 | parent T0955 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-01 | T0955 slice 2 — SQLDA descriptor: cut name (USQ030), new CUR-VNAMEL point, new COUNT<0 point (T0955) | 4–5 h | T1289 (merge-queue) | L; design needed; part of T0955 total 9.5–12 h for slices 1–4 |
| WBS-GAP-02 | T0955 slice 3 — USQ089 values at unguaranteed (fewer rows / driver error) (T0955) | 2–2.5 h | T1289 | M |
| WBS-GAP-03 | T0955 slice 4 — texts: USQ038, USQ112, USQ027, USQ042 alias + evidence (T0955) | 1–1.5 h | — | S |
| WBS-GAP-04 | USQ053 — default COMP/BINARY conversion in Pro*COBOL (own study task) (T0955 D4(b), separate) | not sized; L/XL (≥6 h, uncertain) | Oracle round-trip trial + user decision on default conversion | needs study first; every such program would change bytes |

#### B.6 IBM Enterprise COBOL & z/OS

IBM Enterprise COBOL dialects and z/OS data forms (UTF-8 PIC U, XML/JSON DBCS, zUnit, arithmetic).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0046 | IBM XML/JSON: DBCS characters and z/OS XML System Services codes | code | todo | — | — | — |
| T0336 | IBM PIC U (UTF-8, CCSID 1208): layout, the three forms, MOVE/compare, U functions in interpreter, nati… | code | todo | 19.0 h | T0333 | — |
| T0585 | IBM zUnit as far as its manuals tell | docs | todo | 3 h | — | — |
| T0815 | IBM - words of METHOD-ID which the program does not carry out are ignored in run (as T0814 for Micro F… | code | todo | 0.4 h | T0814 | — |
| T1005 | ISO and IBM - USE procedures for the files of USING and GIVING | code | todo | 2 h | T0921 | — |
| T1100 | IBM - a program that reads an EXTERNAL record without a start value gets bytes 0 without a word | code | todo | 3 h | T1065 | — |
| T1234 | IBM: decimals of the product in DIVIDE ... REMAINDER where d > dmax | code | todo | 1.5 h | T1070 | — |
| T1239 | IBM: the remainder for a negative quotient with an unsigned identifier-3 is a point | code | todo | 1 h | T0377 | — |

#### B.7 GnuCOBOL

GnuCOBOL 3.2 grammar/behaviour differences measured with cobc.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0020 | GnuCOBOL record layouts on 32-bit | code | blocked | — | — | — |
| T0021 | GnuCOBOL -std=cobol85/acu/rm/gcos: check unknown rules only where needed | code | todo | — | — | — |
| T0022 | GnuCOBOL test suite: what is still reported | code | todo | — | — | — |
| T0442 | GC dialects: accept (expression) compared with characters as measured on cobc 3.2 | code | todo | 1.5 h | T0422 | — |
| T0458 | GnuCOBOL: STRING into edited/JUSTIFIED/binary receivers as measured on cobc | code | todo | 1.5 h | — | — |
| T0469 | GnuCOBOL MOVE of non-digit DISPLAY numbers, the rest | code | todo | 1.5 h | — | — |
| T0809 | GnuCOBOL - ASSIGN TO the name of another file of the program is accepted as a file name; cobc 3.2 refu… | code | todo | 0.4 h | T0779 | — |
| T0860 | GnuCOBOL - STOP RUN with a number is accepted by cobc and not executed here | code | todo | 0.4 h | T0599 | — |
| T1111 | GnuCOBOL: SET TO FALSE, WHEN NUMERIC and NUMERIC of a binary item are refused, cobc runs them | code | todo | 4 h | T0928 | — |

#### B.8 Hitachi COBOL2002

Hitachi COBOL2002 execution rules (slices of T0614/T1251/T1181) and national/OO forms.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0039 | Intrinsic functions of Hitachi COBOL2002 and ISO 2023/1985/2002/2014 | docs | blocked | — | — | — |
| T0466 | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | code | todo | 10 h | — | — |
| T0787 | GROUP-USAGE BIT is ignored for Hitachi and ISO 2002 | code | todo | 0.8 h | T0774 | — |
| T1181 | Hitachi execution: 9 slices after T1251 (arithmetic, lines, COMP, CALL, BY VALUE, line sequential, ACC… | code | blocked | 20.5 h | T0614, T1251 | epic/root: see §4 |
| T1251 | Hitachi: commits 7 to 13 of T0614 (file keys, display, HITACHI executes) | code | merge-queue | 7 h | T0614 | parent T1181 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-12 | T1181 slice 1 — Arithmetic: new Precision / run.arithmetic by tables 5-2 to 5-4 (T1181) | 4 h | T1251 lands | first and alone; HIT-205..224 |
| WBS-GAP-13 | T1181 slice 2 — Lines: ADVANCING, POSITIONING, PAGE, LINAGE, SAMENDIO/SAMAADV (T1181) | 2.5 h | T1251 | HIT-225..244 |
| WBS-GAP-14 | T1181 slice 3 — Binary: COMP/COMP-5/COMP-X order, -BigEndian,Bin, new Java little-endian WholeBinary (T1181) | 3 h | T1251 | HIT-245..264; Java parity |
| WBS-GAP-15 | T1181 slice 4 — CALL/CANCEL/names: program-names by H 353, RETURN-CODE, EXTERNAL, recursion (T1181) | 2 h | T1251; T1251 S2/S3 rows | HIT-265..284 |
| WBS-GAP-16 | T1181 slice 5 — BY VALUE receiving items, LENGTH OF, pointers, HITACHI64 pointer size 8 (T1181) | 2 h | slice 4 | HIT-285..304 |
| WBS-GAP-17 | T1181 slice 6 — LINE SEQUENTIAL (H 145–146 settled values; rest refused not yet) (T1181) | 2 h | T1251 | HIT-305..319 |
| WBS-GAP-18 | T1181 slice 7a — ACCEPT/DATE: run.accept, CBLDATE, CBLDAY; numeric ACCEPT refused not yet (T1181) | 2 h | T1251 | HIT-320..329 |
| WBS-GAP-19 | T1181 slice 7b — SORT/MERGE: missing file with FILE STATUS, after USE, folder 90, OPTIONAL (T1181) | 1.5 h | T1251 | HIT-330..339 |
| WBS-GAP-20 | T1181 slice 8 — Strings/functions/ODO: numeric functions after slice 1, ODO bounds, S pages (T1181) | 1.5 h | slice 1 | HIT-340..349 |
| WBS-GAP-25 | T1251 S2 — refused files and statuses (commits 9–10, FileStatuses) (T1251) | 2.5 h | T1251 lands | HIT-113..144; T1181 slices 2–7b need it |
| WBS-GAP-26 | T1251 S3 — end of file, SORT, remaining file values (commits 11–13) (T1251) | 2 h | T1251 lands | HIT-145..170, HIT-022 |

#### B.9 RM/COBOL, ACUCOBOL-GT, Fujitsu, BS2000 & ISO

RM/COBOL, ACUCOBOL-GT, Fujitsu NetCOBOL, BS2000 and ISO standard details.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0041 | RM/COBOL: statements lowering refuses (groups A–G) | code | todo | — | T0040 | — |
| T0465 | RM group R rules: arithmetic, comp-5, display numbers, accept, pointers, EXTERNAL fill, file rules, pr… | code | todo | 4 h | — | — |
| T0625 | OCCURS with SYNC on an item of odd length: element stride apart from the item length (RM/COBOL LR 12 p… | code | todo | 1.2 h | T0596 | — |
| T0857 | RM/COBOL - ACCEPT, DISPLAY, CONTROL and pop-up windows, CRT STATUS conversion (R6b) | code | todo | 2.5 h | T0599 | — |
| T1204 | RM/COBOL: INSPECT with TRAILING | code | todo | 1.5 h | — | parent T1085 |
| T1231 | ISO:1985: MOVE and INTO between alphabetic and numeric are not refused | code | todo | 1 h | T0948 | — |

#### B.10 Rule data, settings & registered points

Rule data platform: rules-as-data, UB module, option defaults and settings, registered-point inventory and policy.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0366 | UB module: national and data (UNC, UDT) | code | todo | 3.0 h | T0359 | — |
| T0367 | UB module: files, CALL, copybooks (UFI, UCA, UCB) | code | todo | 2.0 h | T0359 | — |
| T0375 | UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED | code | todo | 8.0 h | T0360 | — |
| T0379 | UB: inventory and migrate the remaining ~140 'no page tells' OO refusals | code | todo | 3.0 h | T0363 | — |
| T0444 | UB SQL follow-up 2: USQ012/014/015/048/050 and inventory siblings (rest of former T0380 scope) | code | todo | 2.0 h | T0380 | — |
| T0494 | UB: UAR009-011 run-time undefined results under the policy (Rust, Java, native) | code | todo | 2 h | T0361 | — |
| T0699 | Rules as data - lists in the docs generated from the data (step 14) | code | todo | 0.4 h | T0690 | — |
| T0700 | Rules as data - options of IBM and GnuCOBOL, Pro*COBOL releases in the same format (step 15) | code | todo | 0.5 h | T0690 | — |
| T0741 | Small refusals of valid settings: acu_library, ansi_input_mode, SRCFORMAT(EXTEND), currency symbols F … | code | todo | 1.2 h | — | — |
| T0742 | Three points to confirm: EXTERNAL length in Java, currency default of IBM and GnuCOBOL, reference modi… | code | todo | 0.6 h | — | — |
| T0771 | The platform and the folder of the build settable in cobaltite.toml and on the command line | code | todo | 1.2 h | T0761, T0768 | — |
| T1224 | Points settled by the search: UDI035 INITCALL, UDI027 EARLY-RELEASE; narrowed UDI076, 077, 033, 068, 0… | code | todo | 2 h | — | — |

### C. Semantics & analysis

Static answers about a program: names, operand places, shared storage, checks, lint and the CFG/DFD data-flow graph that feeds the indexer. Crates `cobaltite-semantics`, `cobaltite-graph`, `cobaltite-lint`.

#### C.1 Check, lint & operation checks

Check and refusal operations shared by run/compiled/Java (`checks-of-operations`, check --for).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1125 | Root 1: one list of checks for each operation in ir, matched without _ by run, compiled and Java | code | blocked | 7 h | T1122, T0941, T0942 | epic/root: see §4 |
| T1178 | check does not name a mistake in a data entry that comes from a copybook | code | doing | 2 h | T1171 | — |
| T1213 | check, lint and analyze read debugging lines as comments even WITH DEBUGGING MODE (MF, IBM, GC) | code | doing | 2 h | — | — |
| T1247 | check --for: java is missing in refused_by when another file of the folder cannot be parsed | code | todo | 1 h | — | — |
| T1262 | check tells DAT001 falsely for a table whose bytes an item behind it shows after the count changes (OD… | code | doing | 4.5 h | T1187 | parent T1187 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-29 | T1125 slices 5–9 — compiled expression order, Java STRING/UNSTRING, GC parameter H5, Java one list of places, Java names item (studies/T1125.md §8) | 2–8 h (re-check; item 6 likely overtaken by T1188) | after T1125 closes | uncertain; check against main before cutting |

#### C.2 Program names, identity, operands & subscripts

Program names and linkage identity (CASE/UCA082, which file/program is loaded), subscripts and operands.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1150 | Micro Focus CASE: the default by level and platform, with the guide | code | doing | 3 h | T0997, T1149, T1223 | parent T1223 |
| T1223 | Points settled by the search: UCA082 (CASE, unquoted PROGRAM-ID as written), UCA052 (CBL_READ_FILE fla… | code | doing | 7 h | T1149 | epic/root: see §4 |
| T1242 | A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics | code | review | 3 h | T1196 | — |
| T1265 | Micro Focus: which programs are loaded: AA.cbl holding BB beside BB.cbl holding AA calls the wrong pro… | code | todo | 3 h | T1223 | parent T1223 |
| T1266 | GnuCOBOL: run does not find a contained program in other letters, the index does (IDX-032); check by L… | code | todo | 1.5 h | T1236 | — |
| T1275 | Calls between dialects: RETURN-CODE after a program whose header has RETURNING, called without it | code | todo | 4 h | T1227 | — |
| T1286 | T1223 slice 3: CASE-aware program names | code | doing | 2 h | T1223 | parent T1223 |

#### C.3 Shared storage, addresses & REDEFINES

Shared storage, SAME AREA/REDEFINES overlap, addresses given away (`design/shared-storage.md`).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1139 | Lint and graph follow storage given away (CALL, PERFORM, INVOKE, ADDRESS OF) exactly | code | blocked | 6 h | T1017, T1268 | parent T1017; epic/root: see §4 |
| T1140 | SET ADDRESS OF an item of LINKAGE that has REDEFINES (IBM, Micro Focus) | code | doing | 3.5 h | T0886 | parent T0886 |
| T1156 | One answer for shared storage: slices 3 to 8 of design/shared-storage.md | code | blocked | 6 h | T1127, T1126 | epic/root: see §4 |
| T1220 | Micro Focus: SET between indexes that overlap by a byte runs without URR061 and gives the opposite of … | code | todo | 1.5 h | T1127 | — |
| T1287 | T1156 slice 2a: shared-storage rest, first slice | code | merge-queue | 4.5 h | T1156 | parent T1156 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-05 | T1156 slice 2b — SET on shared storage, MF/IBM (10 rows, SHS-019, 080–085, 090) (T1156) | 3 h | T1287 (merge-queue) | closes T1220; with T1287 forms study task A (4.5 h) |
| WBS-GAP-06 | T1156 slice 2c — GC INSPECT/LEADING + T1085 part 1 (17 rows, SHS-014, 017, 018, 072–078, 094–099) (T1156) | 3 h | PM D3 decision (as cobc) | absorbs T1085 part 1; T1085 then closes with T1204 |
| WBS-GAP-07 | T1156 task C (slices 3+5) — READ INTO place/name + ACCEPT/EIB level 1 (T1156) | 3.5 h | — | SHS-021–023, 037–039, 054 |
| WBS-GAP-08 | T1156 task D (slice 4) — level 0 + SAME AREA check/graph (DFL-279) (T1156) | 4 h | after T1126 claims are free | SHS-024–026, 028, 031–036; root of E and G |
| WBS-GAP-09 | T1156 task E (slice 6) — level 1 modules + list test + GC zoned MOVE (T1156) | 3 h | task D (slice 4) | SHS-040–042, 046–053, 057 |
| WBS-GAP-10 | T1156 task F (slice 7) — level 2 reach.rs + Java askers (T1156) | 5 h | task E | SHS-027, 043–045 |
| WBS-GAP-11 | T1156 task G (slice 8) — remarks + DAT010 by bytes (T1156) | 2 h | task D | SHS-029, 030 |
| WBS-GAP-30 | T1139 S2 graph storage given away (4 h) and S3 longer LINKAGE item (2 h, only if evidence-search settles) (T1139) | 4 + 2 h (conditional) | T1139 (S1), T1268 | S2 after T1268; S3 needs browser search first |

#### C.4 Data-flow graph (CFG/DFD) & unknown reporting

CFG/DFD data-flow graph: reads/writes, edges, and honest `unknown` for places without an answer.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0617 | MQ graph: split PropDesc (MQPD) and the MQCHARV Name parameter; field-subpage IDs | code | todo | 1.5 h | T0602 | — |
| T1180 | Lint and graph take the lengths of MQI and DL/I calls from the table of T1141 | code | todo | 1.5 h | T1141 | parent T1141 |
| T1238 | Graph: with OpenESQL and a missing copybook the graph has a table COPY | code | todo | 1 h | — | — |
| T1245 | Graph: the order of evaluation of a section used as a function in FROM, BY and UNTIL of PERFORM VARYING | code | todo | 2.5 h | T1196 | — |
| T1267 | Findings and graph: level 66, BINARY-LONG, COMP-6 not known by their usage | code | todo | 2.5 h | T1256 | — |
| T1268 | Graph: every place of the grammar without an answer is told as unknown: form (slice 4 of T1187) | code | doing | 7 h | T1187 | parent T1187 |
| T1285 | Graph: CBL_READ_FILE with the literal flags 128 does not write the buffer | code | doing | 1 h | T1269, T1236 | — |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-28 | T1123 graph slices 7, 8, 10, 11 — CICS RETURN below CALL (1.5), screen entry clauses (1), FASTINIT first element (1), GC/RM lines (2.5) (studies/T1123.md §3) | 6 h | — | no open task covers them (T1123 and T1187 merged) |

### D. Execution

Execution of the program: IR lowering, interpreter, files, screens, CICS/DLI, MQ/OpenTP1, numeric/string runtime. Crates `cobaltite-ir`, `cobaltite-interp`, `cobaltite-runtime`, `cobaltite-description`, `cobaltite-mcs`.

#### D.1 IR, interpreter & lowering core

IR lowering and interpreter core shared by all ways.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1241 | A division by zero in a subscript: run does ON SIZE ERROR, compiled and Java stop, cobc crashes | code | todo | 1 h | — | — |

#### D.2 Undefined data, record areas & storage marks

Undefined bytes, record areas and storage marks on undefined data.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1184 | IBM: a kept address stops at the READ which leaves bytes undefined; a recursive caller shows them in s… | code | doing | 3.5 h | T0048 | parent T0048 |
| T1185 | IBM: the rest after a shorter record of a file with one length is undefined too | code | todo | 1.5 h | T1184 | parent T0048 |
| T1186 | The record area after a failed READ (IBM, Micro Focus) | code | todo | 3.5 h | T1184, T1197 | parent T0048 |
| T1228 | Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT … | code | todo | 4 h | T0048 | — |
| T1263 | RETURN from an SD with several record lengths gives undefined bytes (892739616, status 0): IBM, Micro … | code | todo | 2.5 h | T1228, T1230 | — |
| T1273 | WRITE and REWRITE of a record shorter than the area: undefined bytes behind it go into the file withou… | code | todo | 4 h | T1217, T1125 | — |

#### D.3 Files & record I/O

File handling: sequential/relative/indexed files, record length, WRITE/READ semantics, file-name mapping.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0504 | MF file-name mapping: manual-silent refusals as registered points (policy plumbing in files.rs) | code | merge-queue | 7 h | T0243, T0499 | — |
| T0696 | Micro Focus - read real RM/COBOL indexed files (split e) | code | todo | 3.6 h | T0695 | — |
| T0702 | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | code | doing | 5 h | T0676 | — |
| T1209 | Two SELECTs of one run on an indexed file lose the first REWRITE without a word (IBM, ISO:1985; GC as … | code | doing | 2 h | T0702 | — |
| T1217 | Micro Focus: a plain record sequential file with mixed WRITEs gets x"0A" before a record written witho… | code | doing | 2 h | — | — |
| T1254 | WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", … | code | doing | 5 h | T0948 | — |
| T1259 | Micro Focus: EXTERNAL file on a device, records of 4 and 8 bytes: a compiled program writes 4 bytes wh… | code | todo | 1.5 h | T1217 | — |

#### D.4 Screens & terminal I/O

Screen sections, ACCEPT/DISPLAY screens, cursor and keys.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0381 | GC screens: run the remaining measured cases (ACCEPT OMITTED, numeric-edited typing, BLANK WHEN ZERO+U… | code | todo | 2.0 h | T0365 | — |
| T1198 | Micro Focus screens: a field behind the last line, CURSOR in no field, $SET RM and XOPEN | code | todo | 5 h | T1197 | parent T0900 |
| T1199 | Screens: the rest of the audit (slices 5 to 8) | code | todo | 13 h | T1198 | parent T0900; container: slice before dispatch |

#### D.5 CICS, DL/I & IMS

CICS commands/containers/queues and DL/I (IMS DB/TM) execution.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0064 | IMS TM: message queues and MFS for programs that use DL/I | docs | todo | 2 h | — | — |
| T0136 | CICS LINK SYSID as a DPL server (program runs on a described remote system) | code | todo | 0.8 h | T0060 | — |
| T0460 | CICS: container put into its own current channel; program linked to first that puts the container again | code | todo | 1.5 h | — | container: slice before dispatch |
| T0470 | Subsystems: DL/I abend DH to HANDLE ABEND, CBL XOPTS without CICS, EXEC CICS/DLI under CHARSET EBCDIC … | code | todo | 3 h | — | — |
| T0593 | CICS DOCUMENT SYMBOLLIST unescape at kanji bytes in ISO-2022-JP; compiled case for UCI001/UCI002 | code | todo | 1.5 h | T0581 | — |
| T1182 | CICS and DL/I: long TS queue names stop, updates of DL/I give DJ, a generic browse loses records | code | doing | 4.5 h | — | parent T0902 |
| T1183 | CICS and DL/I: the rest of the audit (slices 3, 5 to 9) | code | todo | 11 h | T1182 | parent T0902; container: slice before dispatch |
| T1206 | DL/I: GU, CHKP and ROLB into a too short area are refused after the commit or rollback; CHNG ignores a… | code | todo | 1.5 h | T1141 | parent T1141 |
| T1229 | DL/I: HDAM roots are sorted by key on reading, the guide and IMS13 p. 15 say the order of the records | code | todo | 1 h | T1182 | — |
| T1252 | CICS: X'FF' put into RIDFLD during a browse runs without a word (CDL-146, CDL-175): register it as an … | code | todo | 1.5 h | T1182 | — |
| T1274 | IBM CICS program with a GLOBAL DFHCOMMAREA panics | code | todo | 1.5 h | T1203 | — |

#### D.6 MQ & OpenTP1

IBM MQ (MQI) and Hitachi OpenTP1 execution.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0117 | MQ step 3: mode "interpreter": Cobaltite's own MQI after the IBM MQ manuals, checked against a real qu… | code | todo | 6 h | T0115, T0116 | — |
| T0355 | MQ mock mode: the 12 calls by the IBM MQ 9.4 pages (code part of T0345) | code | todo | 6.0 h | T0345 | — |
| T0472 | MQ: MQCNO versions 2-5, MQOD and MQPMO later versions | code | todo | 1.5 h | — | — |
| T0613 | OpenTP1 in compiled programs | code | merge-queue | 3 h | T0589 | — |
| T0615 | OpenTP1: DML | code | todo | 6 h | T0589 | — |
| T1179 | OpenTP1: a call needs known bytes only where it reads them | code | todo | 4 h | T1141, T0614 | parent T1141 |
| T1207 | MQI: only the bytes a CALL names must be known | code | todo | 3.5 h | T1141 | parent T1141 |

#### D.7 Arithmetic, strings & conversion runtime

Numeric precision, COMP-5/COMP-X conversions, INSPECT/STRING/UNSTRING and MOVE conversion functions.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1085 | INSPECT: GnuCOBOL LEADING ... AFTER with another phrase counts one less; RM/COBOL 12 TRAILING missing | code | blocked | 2 h | T1054 | epic/root: see §4 |
| T1168 | GnuCOBOL: a counter of INSPECT, STRING, UNSTRING which is too small | code | todo | 4 h | T1133 | — |
| T1246 | GnuCOBOL: operands of INSPECT, UNSTRING and STRING that an earlier one moves (in-turn) | code | todo | 3 h | T1125 | — |
| T1253 | GnuCOBOL: PIC X(n) COMP-5 is a number (cobc adds the pair of CORRESPONDING); we skip it | code | doing | 2 h | T1143, T1270 | — |
| T1270 | GnuCOBOL: SUBTRACT, ADD, SET DOWN BY and SUBTRACT CORRESPONDING on an unsigned COMP-5 item which goes … | code | doing | 3 h | — | — |
| T1272 | TRUNC"ACU" and HOST-NUMMOVE do not reach the implicit moves of INITIALIZE REPLACING, UNSTRING INTO, PE… | code | todo | 4 h | T1254 | — |
| T1283 | GnuCOBOL: NOT ON SIZE ERROR alone stores the cut result in every arithmetic statement (second slice of… | code | todo | 1.5 h | T1270 | parent T1270 |

### E. Java translation & pure-Java runtime

Translation of COBOL to Java and the pure-Java runtime that keeps parity with `run` and compiled programs. Crates `cobaltite-java`, `cobaltite-plsql`.

#### E.1 Java translator & code generation

Java translator and generated-code quality/errors.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0030 | Java: fewer numbers in Cobol.Area (set-before-use analysis) | code | todo | — | T0029 | — |
| T0045 | OO COBOL: Java classes, NEW USING, recursive programs with pointers | code | todo | — | — | — |
| T0055 | Java: CALL passes objects, not copied text | code | todo | — | — | — |
| T0371 | Java translation of programs run with --debugging (End::Debug inside statements) | code | todo | 6.0 h | T0029 | — |
| T0654 | Java - Micro Focus call convention 1024 (RETURNING as the first parameter) | code | todo | 0.7 h | T0595 | — |
| T0671 | Java - INVOKE in find_sharing, keeps_given after an early return, speed of recursive programs | code | todo | 0.3 h | T0661 | — |
| T0943 | Java does not compile or stops where run goes on, names no item in messages, does not tell assumed rules | code | todo | 8 h | T0887 | — |

#### E.2 Java runtime parity

Pure-Java runtime parity: files, SQL/PLSQL, CICS/DLI, OO, functions, screens, data forms.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0007 | Java: run the PL/SQL interpreter blocks (last NOT_YET of item 39) | code | blocked | — | — | — |
| T0296 | Java: SQLROWIDGET with the default runtime context | code | todo | 1.0 h | T0023 | — |
| T0329 | Java: unknown SQL marks as marker characters checked on the raw area (names the group, stops where the… | code | todo | 7.0 h | T0326 | — |
| T0502 | Java: MF 3.2 file-name mapping (now refused at translation) | code | todo | 2 h | T0243, T0499 | — |
| T0514 | Java: OpenESQL over JDBC (now refused as not in Java yet) | code | todo | 4 h | T0513 | — |
| T0572 | Java and EXTFH: does JVM COBOL read extfh.cfg? Research, then do it or refuse at the place | code | todo | 1.5 h | T0461 | — |
| T0573 | Java: communication module programs (CM101M, DB205A refused at translation); ENTRY points and OO metho… | code | todo | 3 h | T0461 | — |
| T0612 | OpenTP1 in Java (pure Java, cross-checked) | code | todo | 3 h | T0589 | — |
| T0726 | Java - mathematical functions for Micro Focus and the other intrinsic functions that run has | code | todo | 2 h | — | — |
| T0727 | Java - items after an OCCURS DEPENDING ON table, tables with one in them, signed counters | code | todo | 2 h | — | — |
| T0728 | Java - EXEC CICS and DL/I with a description of the input: size and split | code | todo | 0.7 h | — | — |
| T0738 | Java at a JA16SJIS database - cursor variables with CHAR beside other types, LONG columns, CALL with a… | code | todo | 1 h | — | — |
| T0740 | Java - programs with GEN-SQLCA; INITIALIZE REPLACING BY an item of a table under FASTINIT | code | todo | 0.6 h | — | — |
| T0748 | Java - items of class NCHAR (PIC N, USAGE NCHAR, JAPANESE) under the directive NCHAR of Micro Focus | code | todo | 2.5 h | — | — |
| T0750 | Java - XML PARSE | code | todo | 1.2 h | T0725 | — |
| T0751 | Java - NOT ON EXCEPTION of DISPLAY for GnuCOBOL | code | todo | 0.2 h | T0725 | — |
| T0790 | Micro Focus - USAGE BIT at level 14, part 4: Java | code | todo | 1.5 h | T0789 | — |
| T1050 | Java: SORT of a table, SORT-RETURN and some forms of ODOSLIDE and DEPENDING ON are refused | code | todo | 5 h | T0980 | — |
| T1135 | Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines) | code | review | 4 h | T1009, T1017 | — |
| T1210 | Java: ASSIGN TO " " makes a file named with a space, run refuses it (IBM, MF; GC: status 31) | code | todo | 0.5 h | — | — |
| T1232 | Java: a CALL uses the bytes of its arguments, and the rest of the record only as far as the program ca… | code | doing | 2 h | T0048 | — |
| T1243 | Java: a parameter never named: OCCURS UNBOUNDED (javac refuses), USING beyond the storage at its addre… | code | todo | 2 h | T1215, T1232 | — |
| T1255 | Java: items of USAGE DISPLAY-1 and numbers of USAGE NATIONAL are refused | code | todo | 7 h | T0948 | — |
| T1291 | T1251 S1j: Java signed DISPLAY sign-in-front under URR070 | code | todo | 2 h | T1251 | parent T1251 |
| T1294 | MF user functions in Java: recursion and function calls | code | todo | 9 h | T1352 | parent T1047 |

### F. Native back-end

LLVM native compilation and the Windows build. Crates `cobaltite-llvm`, `cobaltite-native`.

#### F.2 Windows native

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0052 | Native on Windows: linker C runtime, .exe, NIST compiled on Windows | code | todo | — | — | — |
| T1092 | Windows: warnings on locks show paths with the prefix \?\ | code | todo | 0.5 h | T1037 | — |

#### F.3 Native performance

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0053 | Native speed: division and PERFORM in the code | code | todo | — | — | — |

### G. AI-loop interfaces

The interfaces an AI agent uses as feedback: JSON documents and exit codes of check/run/test, the incremental CFG/DFD export, the formatter and lint catalogue, and the rehearsal of the whole loop. Crates `apps/cobaltite-cli`, `cobaltite-lint` (codes).

#### G.1 Machine-readable output contracts (check/run/test JSON, written files)

Contracts of machine-readable output and files commands write.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0949 | Files a command writes - what the review of T0926 left | code | todo | 1 h | T0926 | — |

#### G.3 Formatter

Formatter: layout of valid programs.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1237 | format leaves valid programs unformatted: EXEC SQL INCLUDE LOBM.cpy, REPLACE OFF. behind END-IF withou… | code | todo | 1.5 h | — | — |

#### G.4 Linter rules & codes

Lint rules and their codes.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1071 | Lint: MOVE or COMPUTE without ROUNDED from floating point to an item with decimals | code | todo | 1.5 h | T1003 | — |

#### G.5 AI-loop drill & scale measurement

AI-loop drill and scale regression measurement.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0735 | Time and memory on large sources: a repeatable measurement with limits | ops | todo | 0.7 h | — | — |

### H. Diagnostics, errors & exit codes

Messages, places and exit statuses where programs stop.

#### H.1 Error positions & messages

Error positions and place 0:0.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1035 | run: the place 0:0 when a program ends at the end of its text and its RETURN-CODE does not fit RETURNING | code | todo | 1 h | T0953 | — |

#### H.2 Exit statuses & run-time termination

Exit status of a program ended by the run-time system.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1279 | Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3 | code | doing | 2 h | — | — |

### I. Coverage, tests & quality

Test infrastructure, coverage, and audits of finished work. Tests are the external design; coverage feeds the AI loop.

#### I.1 Test infrastructure & harness

Test harnesses and count pins (fuzz, NIST/Java counts, refusal tests).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0050 | fuzz_cobc: random programs with files | code | todo | — | — | — |
| T0590 | Pin the Java NIST counts quoted in the compatibility README by a test | code | todo | 1 h | T0578 | — |
| T0591 | Test that reaches the Java refusal of plsql = "interpreter" (CobolDatabase.java:452) | code | todo | 0.75 h | T0578 T0579 | — |

#### I.2 Coverage

Coverage engine and reports (LCOV, JaCoCo mapping, Cobertura).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1221 | coverage jacoco tells branches, paragraphs and copies wrongly | code | merge-queue | 3 h | T1189 | epic/root: see §4 |
| T1248 | coverage jacoco: copies, contained programs and hash in the line map | code | todo | 3 h | T1221 | parent T1221 |
| T1249 | coverage: unknown statements, branches and procedures in the file and all report formats | code | todo | 3 h | T1221 | parent T1221 |

#### I.3 Audits of finished work

Audits of finished work (defect discovery only; corrections are separate code tasks).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0898 | Audit of finished work - PL/SQL interpreter | audit | todo | 2 h | — | — |
| T0902 | Audit of finished work - CICS and DL/I | audit | todo | 2 h | — | epic/root: see §4 |
| T0904 | Audit of finished work - Other dialects, objects and reports | audit | todo | 2 h | — | — |
| T0918 | Audit of finished work - XML and JSON, threads, JVM COBOL | audit | blocked | 4 h | T0889 | epic/root: see §4 |

| WP | To cut: deliverable (covers) | Est | Depends | Notes |
| --- | --- | --- | --- | --- |
| WBS-GAP-31 | T0918 slices 2–6 — JSON clauses (2.5–3.5), XML + PREXML (2.5–3.5), JVM class/unit forms (2.5–3.5), JVM non-class statements (2.5–3.5), JVM ordinary statements (2–3) (T0918) | 12–17 h (uncertain) | T1125 (checks overlap); T1290 landed slice 1 | row grouping condition could raise JVM hours several-fold |

### J. Docs & evidence

User, design and evidence documentation, kept current in en/zh/ja.

#### J.1 Documentation structure & rewrite

Docs structure, splits, history cleanup in docs.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0874 | Docs reorganised - user docs apart from design and evidence, long pages split, the long paragraphs bro… | docs | todo | 5.0 h | T0717, T0718, T0873 | — |
| T1235 | design/shared-storage.md describes the state before slices 1a, 1b (State, sections 2 and 12); history … | docs | todo | 1 h | T1127 | — |

#### J.2 Evidence records & point inventory

Evidence search records and registered-point inventory text.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T1225 | The search records of the 609 points go to docs/evidence and to the `searched` text of each point | docs | todo | 1.5 h | — | — |

### K. Product, release & platforms

Release, packaging, desktop/language-server products and publishing prerequisites.

#### K.1 Releases, packaging & CI

CLI version/release/package and CI.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0733 | Releases of the command: version numbers, change list, packages for Windows and Linux | ops | todo | 1.5 h | T0703 | — |
| T0734 | GitHub - full suite on Linux beside Windows; dependency alerts | ops | todo | 0.5 h | T0703 | — |

#### K.2 Desktop application

Tauri desktop application.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0003 | Desktop app: try the dynamic-SQL picture in the window | code | blocked | — | — | — |
| T0025 | Desktop application: bundle, macOS, options in the window, screens | code | blocked | — | — | — |

#### K.3 Language server & VS Code

Language server and VS Code extension.

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0026 | VS Code extension and LSP on Linux and macOS; memory of kept parse | code | todo | — | — | — |

#### K.4 Publishing prerequisites

Publishing prerequisites (built-in copybooks licence, git history).

| WP | Deliverable | Kind | State | Est | Depends | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| T0583 | Before publishing: decide the built-in copybooks and clean the git history | ops | todo | 1 h | — | — |


## 4. Epics, slices cut and remaining scope

Only the epics/roots that have open children or uncut remaining scope are listed. Full slices are in §3; to-cut packages in §6.

| Epic / root | Scope left | Cut slices open (or in work) | To-cut packages | Est left | Notes |
| --- | --- | --- | --- | --- | --- |
| T0918 audit: XML/JSON, threads, JVM | XML/JSON clauses, XML files PREXML, JVM COBOL forms (167 diagrams, 1,707 forms at start) | T1290 threads (merge-queue) | GAP-31 (slices 2–6) | 12–17 h (uncertain) | T0918 blocked; study says 4 h estimate is refuted; slice 2–3 depend on T1125 overlap; JVM row grouping may raise hours |
| T0955 Pro*COBOL/OpenESQL points settled by examples | SQLDA descriptors (USQ030, new CUR-VNAMEL, COUNT<0), USQ089 values, texts, USQ053 | T1289 slice 1 SELECT INTO host tables (merge-queue) | GAP-01, GAP-02, GAP-03, GAP-04 (USQ053 own task) | 7.5–9 h + USQ053 (not sized) | T0955 blocked; slices 1–4 total 9.5–12 h; USQ053 needs Oracle round-trip trial + user decision |
| T1156 shared storage (design/shared-storage.md) | slices 2b, 2c, 3, 4, 6, 7, 8 (~25 h total by study) | T1287 slice 2a (merge-queue) | GAP-05..GAP-11; GAP-30 (T1139 S2/S3 is analysis side) | 23.5 h | task estimate_h 6 h contradicts study (25 h; check says S/6 too small); chain D→E→F and D→G |
| T1181 Hitachi execution: 9 slices | arithmetic, lines, binary/COMP, CALL, BY VALUE, line sequential, ACCEPT/DATE, SORT/MERGE, strings | — (T1251 and T1291 are cut; T1181 itself is the container) | GAP-12..GAP-20 | 20.5 h | needs T1251 (merge-queue) lands; slices 1,2,3 first; slice 1 alone first; slices 2–7b hit rows of T1251 S2/S3 |
| T1251 Hitachi execution lines 7+8 (S1) | S2 refused files/statuses, S3 end of file/SORT | T1291 S1j Java signed DISPLAY (todo); T1251 merge-queue | GAP-25 (S2 2.5 h), GAP-26 (S3 2 h) | 4.5 h | D7: S2/S3 separate tasks later; T1181 needs them for rows 2–7b |
| T1134 MF CHAIN (S1) | Java parity (S1j), S2 USING forms, S3 names/analysis, S4 evidence | T1134 merge-queue 100% (S1) | GAP-21, GAP-22, GAP-23, GAP-24 | ~7–8.5 h | S1j hours uncertain (2.5–3.5) |
| T1144 MF user functions: conditions/EVALUATE | receivers, points | T1144 merge-queue; T1292 (4 h), T1293 (2.5 h) todo | — (row 293 waits T1354, T1362) | 6.5 h | its limits MUF-274, 278, 281, 282, 299 are in T1355, T1339, T1338/T1353/T1358, T1358, T1341 |
| T1047 MF user functions part b: recursion | cut 2026-12-31 | T1340, T1344, T1350, T1351, T1352; Java T1294 (9 h, to be cut before dispatch); T1048 (5 h) | GAP-27 MUF-170 (0.5–1.5 h) | 19.5 h + 14 h + GAP-27 | T1352 needs T1339: the example of the manual has `parm1 * factorial (parm1 - 1)` with parm1 in LINKAGE |
| T1155 points with reach (UAR012/UXJ001/USQ081) | exact functions over 39 digits | T1155 merge-queue; T1288 (5 h) todo | — | 5 h | T1288 after T1155 |
| T1145 MF ANY LENGTH | cut 2026-12-31 | T1343, T1356, T1357, T1360, T1365 | — | 18.5 h | T1365 begins with the browser search |
| T1158 MF forbidden data forms | slices 5–17 | T1158 merged; T1240 container (15.5 h) | cut T1240 into 13 slices (GAP-32) | 15.5 h | T1240 depends T1158; slices each own task |
| T1141 lengths of MQ/DLI/OpenTP1 | slices B, 3, 4 and found items | T1141 merged; T1179 (4 h), T1180 (1.5 h), T1206 (1.5 h), T1207 (3.5 h) | — | 10.5 h | all four children of T1141 |
| T0048 IBM record area | slices 2, 3, 4 and Java follow-ups | T0048 merged; T1184 (doing), T1185, T1186; T1228, T1232, T1263 | — | 3.5 + 1.5 + 3.5 + 4 + 2 + 2.5 h | T1184/1185/1186 slices 3/2/4 |
| T0902 audit CICS and DL/I | slices 3, 5–9 | T0902 todo (audit); T1182 (doing, slices 1,2,4); T1183 container (11 h) | cut T1183 into slices (GAP-32) | 11 h | T1182 and T1183 are slices of the T0902 audit study |
| T0900 audit screens | slices 2–8 | T0900 merged; T1198 (5 h), T1199 container (13 h) | cut T1199 into slices (GAP-32) | 18 h | T1198/T1199 slices of T0900; T1199 depends T1198 |
| T1123/T1187 data-flow graph reads/writes | slices 7, 8, 10, 11 of studies/T1123.md; DFL known lines | T1123 merged (1–3), T1187 merged (4,5,6,9); T1268 (doing, unknown form), T1262 (doing), T1285 | GAP-28 (6 h) | 6 h | no open task covers slices 7,8,10,11 |
| T1125 Root 1: one list of checks | slices 1–4 (T1125, blocked 80%); slices 5–9 | T1125 blocked; T1244, T1246 follow-ups depending on T1125 | GAP-29 (2–8 h, re-check) | 2–8 h + T1125 remainder | T1125 waits T1268; study says slices 1–4 = 7 h then root closes; slice 6 likely overtaken by T1188 |
| T1139 lint/graph storage given away | S1 in T1139 (blocked 32%); S2 graph 4 h; S3 longer LINKAGE 2 h (conditional) | T1139 blocked | GAP-30 | 4 + 2 h conditional | waits T1268; S3 needs browser evidence-search |
| T1221 coverage jacoco | slice b (T1248), slice c (T1249) | T1221 merge-queue 98%; T1248 (3 h), T1249 (3 h) | — | 6 h | T1248/T1249 are slices b,c of T1221 |
| T1223 CASE / points UCA082, UCA052, UCA021 | slice 4 dead readings (2 h) and rest in T1223 (doing 92%) | T1269 merged (1a+1b); T1286 (doing, slice 3); T1265 (todo, slice 2c); T1150 (review, parent T1223) | — (study slice 4 remains inside T1223) | 2 h + T1223 remainder | T1150 and T1265 wait T1223 |
| T1195 MF $SET between statements etc. | RETRYLOCK by statement | T1195 doing 80%; T1282 (2 h) | — | 2 h | T1282 cut out of T1195 |
| T1270 GC COMP-5 below zero | NOT ON SIZE ERROR slice | T1270 doing; T1253 doing (related); T1283 (1.5 h) | — | 1.5 h | T1283 is second slice of T1270 |
| T1142 MF user functions slice 2 | cut 2026-12-31 | T1341, T1346, T1348, T1354, T1355, T1361 to T1364 | — | 33.5 h | T1361 to T1364 need the browser search |
| T1143 MF user functions slice 3 | cut 2026-12-31 | T1338, T1342, T1345, T1347, T1349, T1353, T1358, T1359 | — | 31 h | slices 3 and 4 had no task before: T1338 |
| T1085 INSPECT GC/RM | GC part moves to T1156 2c; RM part T1204 | T1085 blocked; T1204 (1.5 h, parent T1085) | GAP-06 absorbs T1085 part 1 | 1.5 h | T1085 closes with T1204 and T1156 2c (study D6) |

## 5. Parent-child edges (task files)

Written with the PL's WBS pass 2026-12-31 into the task frontmatter (`parent: T####`); no state, gate or other field was touched. Existing edges are kept. Total 39 open tasks carry a `parent:` edge.

| Child | Parent | Relation (source in the task brief) | New? |
| --- | --- | --- | --- |
| T1150 | T1223 | existing (slice 3 of T0997, attached to T1223 by PM) | existing |
| T1251 | T1181 | existing (T1251 is the first cut of the Hitachi rest) | existing |
| T1262 | T1187 | existing (check DAT001 behind a table; slice of T1187) | existing |
| T1286 | T1223 | existing (third slice of T1223: CASE-aware program names) | existing |
| T1287 | T1156 | existing (first slice of T1156, 2a) | existing |
| T1288 | T1155 | existing (from T1155 study D9/R1: exact functions over 39 digits) | existing |
| T1289 | T0955 | existing (first slice of T0955, USQ085/086) | existing |
| T1290 | T0918 | existing (first slice of T0918: threads) | existing |
| T1291 | T1251 | existing (T1251 S1j: Java signed DISPLAY under URR070) | existing |
| T1292 | T1144 | existing (slices 5+6 of studies/T1144.md) | existing |
| T1293 | T1144 | existing (slice 3 part of studies/T1144.md, row 287) | existing |
| T1294 | T1047 | existing (slice S3 of studies/T1047.md: Java functions) | existing |
| T1131 | T1124 | Slice F of T1124, split off | new |
| T1134 | T0886 | Cut out of T0886: the statement CHAIN | new |
| T1139 | T1017 | Taken out of T1017: lint/graph follow storage given away | new |
| T1140 | T0886 | Taken out of T0886: SET ADDRESS OF a redefining LINKAGE item | new |
| T1162 | T1063 | Study: studies/T1063.md section 10 (CONSTANT BY REFERENCE) | new |
| T1179 | T1141 | Slice 3 of studies/T1141.md (OpenTP1 known bytes) | new |
| T1180 | T1141 | Slice 4 of studies/T1141.md (MQ/DL/I lint and graph lengths) | new |
| T1182 | T0902 | Slices 1, 2 and 4 of studies/T0902.md (CICS/DL/I audit) | new |
| T1183 | T0902 | Slices 3 and 5 to 9 of studies/T0902.md (CICS/DL/I audit) | new |
| T1184 | T0048 | Slice 3 of studies/T0048.md (kept address, recursive caller) | new |
| T1185 | T0048 | Slice 2 of studies/T0048.md (shorter record, one length) | new |
| T1186 | T0048 | Slice 4 of studies/T0048.md (record area after failed READ) | new |
| T1198 | T0900 | Slices 2, 3 and 4 of studies/T0900.md (MF screens) | new |
| T1199 | T0900 | Slices 5 to 8 of studies/T0900.md (screens rest) | new |
| T1338 | T1145 | cut 2026-12-31 | new |
| T1339 | T1145 | cut 2026-12-31 | new |
| T1340 | T1145 | cut 2026-12-31 | new |
| T1341 | T1145 | cut 2026-12-31 | new |
| T1342 | T1145 | cut 2026-12-31 | new |
| T1343 | T1145 | cut 2026-12-31 | new |
| T1344 | T1145 | cut 2026-12-31 | new |
| T1345 | T1145 | cut 2026-12-31 | new |
| T1346 | T1145 | cut 2026-12-31 | new |
| T1347 | T1145 | cut 2026-12-31 | new |
| T1348 | T1145 | cut 2026-12-31 | new |
| T1349 | T1145 | cut 2026-12-31 | new |
| T1350 | T1145 | cut 2026-12-31 | new |
| T1351 | T1145 | cut 2026-12-31 | new |
| T1352 | T1145 | cut 2026-12-31 | new |
| T1353 | T1145 | cut 2026-12-31 | new |
| T1354 | T1145 | cut 2026-12-31 | new |
| T1355 | T1145 | cut 2026-12-31 | new |
| T1356 | T1145 | cut 2026-12-31 | new |
| T1357 | T1145 | cut 2026-12-31 | new |
| T1358 | T1145 | cut 2026-12-31 | new |
| T1359 | T1145 | cut 2026-12-31 | new |
| T1360 | T1145 | cut 2026-12-31 | new |
| T1361 | T1145 | cut 2026-12-31 | new |
| T1362 | T1145 | cut 2026-12-31 | new |
| T1363 | T1145 | cut 2026-12-31 | new |
| T1364 | T1145 | cut 2026-12-31 | new |
| T1365 | T1145 | cut 2026-12-31 | new |
| T1204 | T1085 | studies/T1085.md, part RM (INSPECT TRAILING) | new |
| T1206 | T1141 | Decision 3 of studies/T1141.md and Found beside it (DL/I) | new |
| T1207 | T1141 | Slice B of studies/T1141.md (MQI known bytes) | new |
| T1240 | T1158 | Slices 5 to 17 of studies/T1158.md (MF forbidden data forms) | new |
| T1248 | T1221 | Slice b of T1221 (coverage jacoco copies/contained/hash) | new |
| T1249 | T1221 | Slice c of T1221 (coverage unknown statements/branches) | new |
| T1265 | T1223 | slice 2c of T1223 (which programs are loaded) | new |
| T1268 | T1187 | slice 4 of T1187 (graph places without an answer told as unknown) | new |
| T1282 | T1195 | cut out of T1195 (RETRYLOCK by statement) | new |
| T1283 | T1270 | second slice of T1270 (GC NOT ON SIZE ERROR) | new |

## 6. WBS-GAP list and what the PM should cut first

A WBS-GAP is scope with a study or an epic behind it and no open task file. The order below is the PL's cut order: priority (`priority.md`), whether the dependency is landing now, and whether the slice closes a blocked epic or a user-visible gap. "Est" is the study's range; "uncertain" marks a guess.

| Cut order | ID | Node | Package (covers) | Est | Depends | Notes |
| ---: | --- | --- | --- | --- | --- | --- |
| 1 | WBS-GAP-01 | B.5 | T0955 slice 2 — SQLDA descriptor: cut name (USQ030), new CUR-VNAMEL point, new COUNT<0 point (T0955) | 4–5 h | T1289 (merge-queue) | L; design needed; part of T0955 total 9.5–12 h for slices 1–4 |
| 2 | WBS-GAP-05 | C.3 | T1156 slice 2b — SET on shared storage, MF/IBM (10 rows, SHS-019, 080–085, 090) (T1156) | 3 h | T1287 (merge-queue) | closes T1220; with T1287 forms study task A (4.5 h) |
| 3 | WBS-GAP-06 | C.3 | T1156 slice 2c — GC INSPECT/LEADING + T1085 part 1 (17 rows, SHS-014, 017, 018, 072–078, 094–099) (T1156) | 3 h | PM D3 decision (as cobc) | absorbs T1085 part 1; T1085 then closes with T1204 |
| 4 | WBS-GAP-21 | B.1 | T1134 S1j — Java parity for CHAIN (run-unit reset, main-ness, dynamic dispatch) (T1134) | 2.5–3.5 h (uncertain) | T1134 (merge-queue, 100%) | study names S1j without hours; wbs.md earlier ~8 h for S1j+S2+S3+S4 |
| 5 | WBS-GAP-22 | B.1 | T1134 S2 — remaining USING forms and refusals (BY CONTENT/VALUE, OMITTED, ADDRESS OF, positions) (T1134) | 2.5 h | T1134 | three ways |
| 6 | WBS-GAP-12 | B.8 | T1181 slice 1 — Arithmetic: new Precision / run.arithmetic by tables 5-2 to 5-4 (T1181) | 4 h | T1251 lands | first and alone; HIT-205..224 |
| 7 | WBS-GAP-25 | B.8 | T1251 S2 — refused files and statuses (commits 9–10, FileStatuses) (T1251) | 2.5 h | T1251 lands | HIT-113..144; T1181 slices 2–7b need it |
| 8 | WBS-GAP-26 | B.8 | T1251 S3 — end of file, SORT, remaining file values (commits 11–13) (T1251) | 2 h | T1251 lands | HIT-145..170, HIT-022 |
| 9 | WBS-GAP-28 | C.4 | T1123 graph slices 7, 8, 10, 11 — CICS RETURN below CALL (1.5), screen entry clauses (1), FASTINIT first element (1), GC/RM lines (2.5) (studies/T1123.md §3) | 6 h | — | no open task covers them (T1123 and T1187 merged) |
| 10 | WBS-GAP-07 | C.3 | T1156 task C (slices 3+5) — READ INTO place/name + ACCEPT/EIB level 1 (T1156) | 3.5 h | — | SHS-021–023, 037–039, 054 |
| 11 | WBS-GAP-08 | C.3 | T1156 task D (slice 4) — level 0 + SAME AREA check/graph (DFL-279) (T1156) | 4 h | after T1126 claims are free | SHS-024–026, 028, 031–036; root of E and G |
| 12 | WBS-GAP-02 | B.5 | T0955 slice 3 — USQ089 values at unguaranteed (fewer rows / driver error) (T0955) | 2–2.5 h | T1289 | M |
| 13 | WBS-GAP-03 | B.5 | T0955 slice 4 — texts: USQ038, USQ112, USQ027, USQ042 alias + evidence (T0955) | 1–1.5 h | — | S |
| 14 | WBS-GAP-13 | B.8 | T1181 slice 2 — Lines: ADVANCING, POSITIONING, PAGE, LINAGE, SAMENDIO/SAMAADV (T1181) | 2.5 h | T1251 | HIT-225..244 |
| 15 | WBS-GAP-14 | B.8 | T1181 slice 3 — Binary: COMP/COMP-5/COMP-X order, -BigEndian,Bin, new Java little-endian WholeBinary (T1181) | 3 h | T1251 | HIT-245..264; Java parity |
| 16 | WBS-GAP-09 | C.3 | T1156 task E (slice 6) — level 1 modules + list test + GC zoned MOVE (T1156) | 3 h | task D (slice 4) | SHS-040–042, 046–053, 057 |
| 17 | WBS-GAP-11 | C.3 | T1156 task G (slice 8) — remarks + DAT010 by bytes (T1156) | 2 h | task D | SHS-029, 030 |
| 18 | WBS-GAP-23 | B.1 | T1134 S3 — names and analysis (FOLD-CALL-NAME/CASE, semantics, check/lint/graph, LIB-052/ENTRY) (T1134) | 1.5 h | T1134 | — |
| 19 | WBS-GAP-24 | B.1 | T1134 S4 — evidence records and open points (D2/D3 stay refused not yet) (T1134) | 0.5–1 h | T1134 | — |
| 20 | WBS-GAP-27 | B.3 | T1047 MUF-170 — RECURSECHECK with a self-naming function (deferred) (T1047) | 0.5–1.5 h (uncertain) | T1352; browser evidence-search first | row MUF-170 |
| 21 | WBS-GAP-30 | C.3 | T1139 S2 graph storage given away (4 h) and S3 longer LINKAGE item (2 h, only if evidence-search settles) (T1139) | 4 + 2 h (conditional) | T1139 (S1), T1268 | S2 after T1268; S3 needs browser search first |
| 22 | WBS-GAP-29 | C.1 | T1125 slices 5–9 — compiled expression order, Java STRING/UNSTRING, GC parameter H5, Java one list of places, Java names item (studies/T1125.md §8) | 2–8 h (re-check; item 6 likely overtaken by T1188) | after T1125 closes | uncertain; check against main before cutting |
| 23 | WBS-GAP-31 | I.3 | T0918 slices 2–6 — JSON clauses (2.5–3.5), XML + PREXML (2.5–3.5), JVM class/unit forms (2.5–3.5), JVM non-class statements (2.5–3.5), JVM ordinary statements (2–3) (T0918) | 12–17 h (uncertain) | T1125 (checks overlap); T1290 landed slice 1 | row grouping condition could raise JVM hours several-fold |
| 24 | WBS-GAP-04 | B.5 | USQ053 — default COMP/BINARY conversion in Pro*COBOL (own study task) (T0955 D4(b), separate) | not sized; L/XL (≥6 h, uncertain) | Oracle round-trip trial + user decision on default conversion | needs study first; every such program would change bytes |
| 25 | WBS-GAP-15 | B.8 | T1181 slice 4 — CALL/CANCEL/names: program-names by H 353, RETURN-CODE, EXTERNAL, recursion (T1181) | 2 h | T1251; T1251 S2/S3 rows | HIT-265..284 |
| 26 | WBS-GAP-16 | B.8 | T1181 slice 5 — BY VALUE receiving items, LENGTH OF, pointers, HITACHI64 pointer size 8 (T1181) | 2 h | slice 4 | HIT-285..304 |
| 27 | WBS-GAP-17 | B.8 | T1181 slice 6 — LINE SEQUENTIAL (H 145–146 settled values; rest refused not yet) (T1181) | 2 h | T1251 | HIT-305..319 |
| 28 | WBS-GAP-18 | B.8 | T1181 slice 7a — ACCEPT/DATE: run.accept, CBLDATE, CBLDAY; numeric ACCEPT refused not yet (T1181) | 2 h | T1251 | HIT-320..329 |
| 29 | WBS-GAP-19 | B.8 | T1181 slice 7b — SORT/MERGE: missing file with FILE STATUS, after USE, folder 90, OPTIONAL (T1181) | 1.5 h | T1251 | HIT-330..339 |
| 30 | WBS-GAP-10 | C.3 | T1156 task F (slice 7) — level 2 reach.rs + Java askers (T1156) | 5 h | task E | SHS-027, 043–045 |
| 31 | WBS-GAP-20 | B.8 | T1181 slice 8 — Strings/functions/ODO: numeric functions after slice 1, ODO bounds, S pages (T1181) | 1.5 h | slice 1 | HIT-340..349 |

| Structural gap | Scope | Est | Why |
| --- | --- | --- | --- |
| WBS-GAP-32 | Slice three container tasks before dispatch: T1240 (13 slices of T1158), T1183 (slices 3, 5–9 of T0902), T1199 (slices 5–8 of T0900) | 39.5 h in 3 containers (15.5 + 11 + 13) | each is larger than the 12 h limit; one whole is never dispatched |

No gap in G.2 (incremental index contract): no open task, the contract is rehearsed by `tools/ai-loop/drill.py`; a finding becomes a task. T1157 (BLANK WHEN ZERO panic) is merged, not a gap. Open low-priority research tasks (T0039, T0585, T0004, T0064) are tasks with `kind: docs`, not gaps.

## 7. Next 2–3 sprint windows (plan of work packages, cut order and critical path)

The ledger's windows are dynamic: a window takes whatever has passed loops 0–3, carry-over first, in `score.py` order, at most ~15 tasks, ~4–6 h (`README.md`, "Dynamic batches"; skill `schedule`). The plan below therefore gives **what to cut and start now**, **which packages should be through first**, and **the chains that decide the dates**, not a fixed batch list. At this snapshot: 12 merge-queue, 25 doing, 3 review, 13 blocked, 184 todo.

### 7.1 The critical paths from the tree

| Chain | Path (what must land before the next) | Remaining est | Why critical |
| --- | --- | --- | --- |
| A. Micro Focus user functions | T1144 → T1339 → (T1340 → T1344), T1350, T1351 → T1352 → T1294 (9 h) and T1048 (5 h); beside it T1338, T1341 to T1343, T1345 to T1349 | 105 h in 28 tasks + T1292, T1293, T1294, T1048 | nearly all change user_functions.rs, so their code goes one after the other (`after:`); studies and designs run in parallel |
| B. Pro*COBOL top priority | T1289 (merge-queue) → GAP-01 → GAP-02 → GAP-03; GAP-04 USQ053 needs an Oracle round-trip trial and a user decision | 7.5–9 h + USQ053 | top priority side (Pro*COBOL); T0955 is blocked on the next slice; USQ053 decision blocks scope, start the trial now |
| C. Hitachi | T1251 (merge-queue) → T1291 (2 h), GAP-25 (2.5 h), GAP-26 (2 h), GAP-12 slice 1 (4 h) → GAP-13..GAP-20 | 4.5 + 20.5 h | T1181 is XL 20.5 h blocked on T1251; slices 2–7b rows need T1251 S2/S3 |
| D. Shared storage | T1287 (merge-queue) → GAP-05 (2b) and GAP-06 (2c); then GAP-08 (D) → GAP-09 (E) → GAP-10 (F), GAP-08 → GAP-11 (G); GAP-07 (C) free | 23.5 h | T1156 is blocked on its next slice; task file estimate 6 h is wrong (study 25 h); GAP-05 closes T1220 |
| E. Graph / indexer | T1268 (doing, code submitted) → T1139 (blocked 32%) → GAP-30; T1268 → T1139; GAP-28 6 h has no task | 6 + 6 h + T1139 remainder | T1139 waits T1268; GAP-28 slices 7/8/10/11 have no owner and the indexer (priority 1) sees them |
| F. CHAIN and ANY LENGTH | T1134 (merge-queue) → GAP-21 S1j → GAP-22 S2 → GAP-23 S3 → GAP-24 S4; ANY LENGTH: T1343, T1356, T1357, T1360, T1365 | 7–8.5 h + 18.5 h | high; T1294 and Java parity wait on Java work |
| G. Pull to Java parity | T1135 (review), T1291 (from T1251), T1294 (from T1047), T1243/T1255 etc. | see E.2 rows (64.7 h) | 25 open tasks in E.2; the largest subsystem backlog after B.1/B.3 |

### 7.2 Window W1 (next, ~4–6 h, ≤15 tasks) — what to cut and start now

1. **Cut now** (study/design without the pool): WBS-GAP-01 (T0955 slice 2, 4–5 h), WBS-GAP-05 (T1156 slice 2b, 3 h), WBS-GAP-06 (T1156 slice 2c, 3 h), WBS-GAP-21 (T1134 S1j, 2.5–3.5 h), WBS-GAP-22 (T1134 S2, 2.5 h), WBS-GAP-25 (T1251 S2, 2.5 h), WBS-GAP-26 (T1251 S3, 2 h), WBS-GAP-12 (T1181 slice 1, 4 h — its design may start as soon as T1251 passes, which is in merge-queue now), WBS-GAP-28 (T1123 graph slices 7/8/10/11, 6 h — no task today).
2. **Take in W1** (through loops 0–3 first, carry-over first, score order): the 12 merge-queue cards (T0504, T0613, T0683, T1134, T1145, T1155, T1193, T1221, T1251, T1287, T1289, T1290) and whichever high `doing` tasks close loops 0–3 first (T1223, T1217, T1213, T1268, T1254, T1146, T1152, T1140, T1195, T1203, T1262, T1286, T1270, T1253, T1276, T1277, T1279, T1280, T1144, T1182, T1184 ...). The tree says: **T1268 first** (it unblocks T1139), then the MF high fixes whose slices are already cut.
3. **Cut but do not dispatch yet**: T1240/T1183/T1199 into their study slices (GAP-32; 39.5 h); a container is never dispatched whole.
4. **Decision needed in W1**: USQ053 (GAP-04) — the Oracle round-trip trial and the user decision on default COMP/BINARY conversion; start the trial because it blocks the Pro*COBOL epic scope.

### 7.3 Window W2 (next + ~4–6 h)

- Finish the chains started in W1: GAP-02 and GAP-03 (T0955 slices 3, 4, 2–2.5 + 1–1.5 h), GAP-07 (T1156 task C, 3.5 h), GAP-08 (T1156 task D, 4 h), GAP-13/GAP-14 (T1181 slices 2, 3, 2.5 + 3 h), GAP-09/GAP-11 (T1156 E, G, 3 + 2 h), GAP-23/GAP-24 (T1134 S3, S4), GAP-27 (MUF-170 after the browser search).
- User functions and ANY LENGTH in the order of their ids: T1338, T1339, T1340 to a study first, then T1341 to T1352; T1292/T1293 after T1144; T1294 after T1352.
- T0918 slices 2–3 (JSON 2.5–3.5 h; XML+PREXML 2.5–3.5 h) only after T1125, whose register/check list they overlap; T1125's own slices 5–9 (GAP-29) after T1125 closes and re-checked against main.

### 7.4 Window W3 (next + ~8–12 h)

- T1181 slices 4, 5, 8 (2 + 2 + 1.5 h) and 6/7a/7b (2 + 2 + 1.5 h); T1156 task E→F (3 + 5 h) and G; T1156 2c result fed into T1085 closure; GAP-10 T1156 F and GAP-30 T1139 S2 after T1139.
- Medium containers T1240 (forbidden data, 15.5 h), T1183 (CICS/DL/I, 11 h), T1199 (screens, 13 h) sliced and started as capacity allows; Java parity rows (E.2) and T0918 slices 4–6 (JVM) after T1125 and the audit pattern is proven.
- Do not start new medium work while more than ~5 tasks wait for a push (ledger rule) or while in work is above 40; W1–W3 above are sized to keep the pool as the bottleneck, not the agents.

### 7.5 What is uncertain

- **T0918 JVM slices 4–6** (12–17 h): if rows cannot group 4–10 forms each, the study says hours rise several-fold. T1240 slice boundaries come from studies that themselves say "each slice becomes its own task"; the exact cut is the PM's at `new-task.py` time.
- **T1134 S1j** has no hour figure in the study; 2.5–3.5 h is inferred from the old wbs.md sum (~8 h for S1j+S2+S3+S4). **T1156** study total 25 h vs task file 6 h; **T0918** study 14–20 h vs task file 4 h — correct the task estimates.
- **T1125 slices 5–9** were partly overtaken by later tasks (T1188 Java STRING/UNSTRING, T1126/T1118/T1137 Java checks); re-read against main before cutting. **T1204** (RM INSPECT TRAILING) and **T1085** share studies/T1085.md; T1085 closes when T1204 and GAP-06 land.
- Estimates of old low/medium tasks without `estimate_h` (22 open tasks) are unknown ("—"); they are not in any total above.

## 8. Maintenance

- A new slice: cut it from its epic in §6 (or move the GAP row into §3), create the task file with `parent:`, `kind:`, `phases:`; rerun `wbs.py`.
- A task finishes or is dropped: its row stays until the epic closes; when every slice of a package is done, remove the node or mark it done in §4.
- The tree is checked at each planning round against `tasks/` (237 open files at this snapshot): every open task has exactly one §3 row; every open package with remaining scope has either a cut task or a WBS-GAP row.
- The PL does not change `state:`, gates, claims or agent work; only `parent:`, `kind:`, `phases:` and this file.
