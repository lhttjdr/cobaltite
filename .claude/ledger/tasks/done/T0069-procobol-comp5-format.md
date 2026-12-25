---
id: T0069
title: "Pro*COBOL options COMP5 and FORMAT: accept or refuse"
owner: manual-researcher
state: merged
priority: high
size: S
estimate_h: 0.5
actual_min: 27
progress: 100
started: 2026-12-21 23:51
finished: 2026-12-22 00:05
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0069-procobol-comp5-format
branch: t0069-procobol-comp5-format
depends: []
claims:
  - docs/evidence.md
  - docs/input.md
evidence:
  - "Pro*COBOL Programmer's Guide 26 (ja), precompiler options, GUID-B0794F03-C488-4F87-92D2-6B4BEF74EBFB: FORMAT={ANSI|TERMINAL|VARIABLE}; COMP5 left to the platform manual"
  - "Pro*COBOL 26 ja, operating-system-dependencies.html: COMP5 reverses the byte order of binary data; see the platform manual"
commits: [169738de2, 6f9d5e934, 8112ec8f3]
updated: 2026-12-22 01:00
---

## Brief

Today COMP5 and FORMAT are refused, as is every option not in the options table of docs/input.md ("A database for Pro*COBOL", around line 1063; refusal rule around line 1097). Find out, from the Pro*COBOL guides of all versions in reference/oracle (and the Getting Started for Windows, which may describe COMP5 for Micro Focus), whether each changes what a program sees when Cobaltite executes EXEC SQL directly (no precompiled COBOL is generated):
- FORMAT: how it maps to Cobaltite's source format (--format, format of [source]) and what happens when both are given;
- COMP5: whether it changes anything visible, such as the byte order of the SQLDA in dynamic SQL method 4.
Done: conclusion with page IDs in docs/input.md (en/zh/ja), search record in docs/evidence.md, and a proposal to the PM (accept as no-op, accept with an effect, or keep refused with the page); the todo.md item "The options COMP5 and FORMAT of Pro*COBOL" then moves to input.md.

### PM additions (2026-12-21 23:50)

Claims are shared with the other research tasks running now (T0063, T0066, T0069, T0070): in each claimed doc write only a section or table row of your own, in en/zh/ja, and do not reflow others; the merge keeps all. A separate session will add a link line for a new docs/precompilers.md to input.md and compatibility.md: leave such a line alone. Estimate re-sized by the PM to the new research bounds (estimates.md). No EC2. Commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; if a doc cites page IDs in compatibility.md, say so under Notes for others (manual_pages runs at merge). Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 00:05 → 2026-12-22 00:13 reviewer (8 min)
- 2026-12-21 23:51 → 2026-12-22 00:05 manual-researcher (14 min)
- 2026-12-22 00:14 → 2026-12-22 00:19 manual-researcher (4 min)
- 2026-12-22 00:47 → 2026-12-22 00:48 manual-researcher (1 min)

## Log

- 2026-12-21 23:45 PM: entered on the user's request of 2026-12-21

- 2026-12-21 23:50 pm: dispatched by the PM (handed over by the other session)

- 2026-12-21 23:51 manual-researcher: started; reading reference/oracle and docs/input.md

- 2026-12-21 23:55 manual-researcher: Programmer's Guides 8.0.5–26 (PDF text) and 26 ja HTML: COMP5 in no options table, only notes (GUID-AFBB4EE2, GUID-1DC74BAF, GUID-BD97527B, GUID-55C667BD, GUID-2A80FF01); FORMAT {ANSI|TERMINAL} to 10.2, +VARIABLE from 11.1 (GUID-B054DAC4, GUID-776F3ADD, GUID-B871F7A4)
- 2026-12-21 23:58 manual-researcher: Getting Started Windows 8.1.6 A73024-01 2-3, 10.2 A96113-04 2-2, ja E05651-01 build.htm#sthref64: COMP-5=yes|no in pcbcfg.cfg; YES converts "potential host variables" (undefined), NO "ignores COMP-5 host variables"; 8.1.5 A67993-01 (web) ships comp5=yes; README 11.1 bugs 453141, 470161, 707568, 804021; RN 12.2/23 bug 14708769
- 2026-12-21 23:59 manual-researcher: code check: method-4 INTEGER (3) buffers read big-endian (crates/cobaltite-description/src/sql.rs:2849, 2940), COMP-5 is native order with little-endian rules -> note for PM
- 2026-12-22 00:04 manual-researcher: commit 169738de2 (docs/input.md #### COMP5 and FORMAT, docs/evidence.md #procobol-comp5-format, en/zh/ja); progress 100% by the brief's steps (research, input.md, evidence.md, proposal); todo.md not in claims, left to PM

- 2026-12-22 00:13 reviewer: verdict: quotes and page IDs check out; COMP5 refusal justified; FORMAT proposal needs two fixes before implementation (IRECLEN default 80 and the absent-FORMAT=ANSI case), small citation slips; INTEGER (3) byte order is a real defect. Findings under Notes for others.

- 2026-12-22 00:18 manual-researcher: review fixes 1, 3-6 in 6f9d5e934 (en/zh/ja): VARIABLE needs IRECLEN; IRECLEN pages 1.8 ch6, 8.0.5 7-25, 9.2 14-25, 10.2 14-19 (not 14-18: the entry starts after the 14-18 footer), 11.1 14-20, 26 GUID-251BA944; ORECLEN default 80 GUID-0CB1B401 vs the IRECLEN=300 example (open); TERMINAL 8.0.5 3-2 vs 8.1.5 2-12; SPARC quotes split; GS 9.0.1 A90168-01 and 9.2 A96113-01 (2-3), PG 9.0 A89865-01, 9.2 A96109-01 added; SQLDA claim marked untested; finding 2 stated as two readings for the user; todo.md item deleted

- 2026-12-22 00:48 manual-researcher: user decisions of 2026-12-22 applied in 8112ec8f3 (en/zh/ja): absent FORMAT = ANSI (EXEC SQL past column 72 refused; VARIABLE/FREE source without FORMAT=VARIABLE refused); IRECLEN > ORECLEN refused, IRECLEN=300 example noted as a contradiction

- 2026-12-22 00:48 pm: review passed; ready-to-merge (batch 188 rerun)

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Decisions round (8112ec8f3): extra tests to pin: absent FORMAT with --format VARIABLE or FREE and --sql oracle refused (GUID-B054DAC4); EXEC SQL text past column 72 in FIXED refused (GUID-776F3ADD); IRECLEN=300 without ORECLEN refused (GUID-251BA944, GUID-0CB1B401).

Review round (6f9d5e934): IRECLEN proposal added (accept as documented, default 80, not inline, any positive integer, text past IRECLEN refused; IRECLEN > ORECLEN open). Tests to pin additionally: IRECLEN in EXEC ORACLE OPTION refused (GUID-251BA944); text after column IRECLEN refused (GUID-251BA944); FORMAT=VARIABLE with IRECLEN=300 reads to column 250 and refuses after (Cobaltite limit, compatibility.md VARIABLE).

Commit 169738de2 in t0069-procobol-comp5-format (docs only, no code, no tests run).

Conclusion and proposal:
- COMP5: keep refused, both values. Only the Getting Started for Windows describes it; YES converts COMP (and COMP-4, README 11.1 bug 453141) items that are "potential host variables" to COMP-5, which no manual defines; NO "ignores COMP-5 host variables", undescribed. Message should cite GS 10.2 A96113-04 2-2 and 26 GUID-AFBB4EE2.
- FORMAT (proposal, not done): ANSI accept with FIXED, refuse with another --format; VARIABLE (from 11.1) accept as VARIABLE (set when no format given, refuse with another, refuse before 11.1, refuse text after column 250); TERMINAL refuse (1.8 vs 9.2+ describe it differently; Cobaltite reads no TERMINAL); inline (EXEC ORACLE OPTION) refuse, "Cannot be entered inline" (GUID-B054DAC4).
- Tests to pin: in crates/cobaltite-interp/tests/sql/cases.rs precompiler_options (or a new comp5_and_format): COMP5=YES and COMP5=NO refused, naming A96113-04 2-2 and GUID-AFBB4EE2; FORMAT=TERMINAL refused (GUID-776F3ADD); FORMAT in EXEC ORACLE OPTION refused (GUID-B054DAC4); if the proposal is taken: FORMAT=ANSI with --format FIXED runs, with VARIABLE refused; FORMAT=VARIABLE sets VARIABLE, refused with --sql oracle:10.2 (11.1, 14-17) and with --format FREE (GUID-B871F7A4). apps/cobaltite-cli/tests/input.rs precompiler_options for the project setting.

Open: PM decision on the FORMAT proposal; IRECLEN would need its own decision; todo.md item "The options COMP5 and FORMAT of Pro*COBOL" to be moved/deleted (not in claims).

## Notes for others
- To PM: todo.md item "The options COMP5 and FORMAT of Pro*COBOL" can be deleted (conclusion now in docs/input.md #### COMP5 and FORMAT); if the FORMAT proposal is taken, a new implementation task (claims: crates/cobaltite-rules/src/oracle.rs, cli option parsing, cases.rs). No compatibility.md change, so no manual_pages impact.
- To PM (possible defect, separate task): method-4 buffers of external datatype INTEGER (3) are read as big-endian COMP (crates/cobaltite-description/src/sql.rs:2849 and 2940), but the guides say to declare them COMP5 on byte-swapped platforms (Table 11-2; 26 GUID-55C667BD), and with little-endian rules COMP-5 is stored in machine order, so such a buffer would be read byte-swapped. Needs a check and a test (refuse or read by the buffer's USAGE).
- Review 2026-12-22 (reviewer), commit 169738de2. Most severe first.
  1. FORMAT proposal, VARIABLE row (docs/input.md:1146): "accept, refuse past column 250" is not stated by any page. IRECLEN defaults to 80, "the record length of the input file" (10.2, 14-18; same in 11.1/26), and the 253-column B area is promised only "with the FORMAT=VARIABLE IRECLEN=300 options" (GUID-B871F7A4; 11.1, 5-16). IRECLEN is not an accepted option today, so FORMAT=VARIABLE always runs with IRECLEN=80: a line with EXEC SQL text in columns 81-250 would be executed although no page says Pro*COBOL reads past column 80 then. Before implementing: refuse text past column 80 (IRECLEN) with FORMAT=VARIABLE, or decide IRECLEN in the same task. Also: 250 is Cobaltite's VARIABLE limit (compatibility.md:999), not the page's 253; say so in the row instead of implying the page states it.
  2. FORMAT proposal, ANSI row: ANSI is the default, but the proposal does not say whether "refuse with another format" applies when FORMAT is absent. Applied to the default, every --sql oracle run with --format VARIABLE/FREE is refused (behaviour change); applied only to an explicit FORMAT=ANSI, the default case executes EXEC SQL past column 72 that GUID-776F3ADD / 10.2 2-8 put in area B "columns 12 through 72". The PM must decide this before the implementation task.
  3. TERMINAL row: the split is not 1.8 vs "9.2 to 26". 8.0.5 (Coding Areas: "columns 1 through 6 are omitted, making column 7 the left-most column") agrees with 1.8; the "can begin in column 1 ... or column 1 can be the indicator area" text starts with 8.1.5 (also 8.1.6, 9.0, 10.2). The refusal stands (the newer text is itself an either/or); fix the version range in en/zh/ja.
  4. Citation slip: the quote "is not supported on SPARC Solaris 64 bit Computers" is in the options page (26, GUID-AFBB4EE2; PDF options note), not GUID-2A80FF01, whose text is "The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers". Table 11-2 of 26 adds "(Use COMP, not COMP5, on SPARC Solaris 64 bit platforms)".
  5. Evidence completeness: reference/oracle also has Getting Started for Windows 9.0 and 9.2 (both describe COMP-5= yes|no the same way, 9.2 with "MERANT Micro Focus COBOL") and Programmer's Guides 9.0 and 9.2; evidence.md lists neither. Add them (conclusion unchanged).
  6. Unpinned claim: "sqlda5.cob (COMP-5) and sqlda.cob (COMP) give the same values" (input.md:1138) has no test: no test or .cbl in the tree declares a COMP-5 SQLDA. Add a method-4 case with a COMP-5 SQLDA, or drop the sentence.
- INTEGER (3) side remark: real defect (code reading). crates/cobaltite-description/src/sql.rs:2814/2886/3007 define binary = Repr::WholeBinary (big-endian, number.rs:58-60), used for INTEGER buffers (2849, 2940) and the 4-byte indicators. Under MF rules (byte-order little-endian, MF-run.toml:205) a buffer declared PIC S9(9) COMP-5 as Table 11-2 says for byte-swapped platforms (10.2 11-11/11-12; 26 GUID-55C667BD), holding 1, is stored 01 00 00 00 and read as 16777216. Fix direction: read INTEGER (and indicator) buffers in the run rules' byte order (Repr::Native { is_little: rules.is_little_endian }), refuse when byte-order is unknown; "read by the buffer's USAGE" is not possible from an SQLADR address and is not what SQLLIB does. tests/oracle/method4.cbl, method4for.cbl, ansifor.cbl use COMP buffers with type 3 and would need COMP-5 buffers (or a big-endian dialect) under the fix. Doubt: the same reasoning suggests a COMP SQLDA on a little-endian platform is misread by real SQLLIB (the guide's "use COMP5 instead of COMP when declaring a SQLDA", 10.2 11-3), so reading SQLDA fields by their USAGE may be forgiving; worth a decision in the same task.
- Confirmed correct: GS 10.2 A96113-04 2-2 and 8.1.6 2-3 quotes; 10.2 notes on 14-7 (before Table 14-2), A-2, 11-3, Table 11-2; FORMAT syntax {ANSI|TERMINAL} 8.0.5-10.2 and +VARIABLE from 11.1 (14-17); 11.1 5-16 and 26 5.7 quotes; "Cannot be entered inline" (10.2 14-16, 11.1, 26); 1.8 Supplement ch1 and 1.8 Precompilers guide ch06 quotes; README 11.1 bugs 453141/470161/707568/804021; RN bug 14708769. COMP5 refusal is justified by a real gap. zh/ja match en; CJK spacing fine; only the new sections touched; no vendor-compiler comparison; no compatibility.md change needed for a refusal that stays.
