---
id: T0964
title: Micro Focus - registered points which vendor examples settle or narrow
short: MF 示例已说明的未定点
state: merged
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-oldcopy298
branch: oldcopy298
depends: [T1163]
claims: [crates/cobaltite-rules/unspecified, crates/cobaltite-rules/directives/MF.toml, crates/cobaltite-grammars/src/dialects.rs, crates/cobaltite-parser/src, crates/cobaltite-core/src/trees.rs, crates/cobaltite-semantics/src/pro_cobol.rs, crates/cobaltite-semantics/src/resolve.rs, design/mf-oldcopy.md, design/cases/mf-oldcopy.tsv, docs/using/copybooks.md]
progress: 100
batch: 297
updated: 2026-12-30 05:28
---

## Brief

OLDCOPY (UDI031, HRLHLHEXAM06); 32767 + 1 in S9(4) COMP-1 of RM source gives -32768 (URR002, Upgrading to VC for VS 10.0 p. 113), we stop; the results of HRCDRHCDIR8R with 7.7 + 1 (UAR001: 9 8 / 8 8 / 8 7), refused by default today; DE-EDIT"1" (UDI033, HP system-reference-2-35); 9(13) BINARY(5) (UDT046, a community thread: decide whether it counts as evidence, see evidence.md); USQ089 (BKDBDBESQLS028); UDI077 (sources disagree). Execute what is settled by default, with the page in the test; narrow the text of the others. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Log
- 2026-12-30 03:15 grammar-engineer: code review round 2 corrected in cd6b47fd6: takes_entry by the first two words of the member before its replacements; OLC-101 with both programs.
- 2026-12-30 03:02 grammar-engineer: code review 1 and the point of the design corrected in 749849422 (oldcopy298): remedies by what the copybook begins with and by the phrases of the COPY and those around it, rows OLC-099 to 101 (100 and 101 are behind the range of row-ids.md), guide in three languages. Precheck ok.
- 2026-12-30 02:43 grammar-engineer: slice 1 committed, 39f6cf077 in oldcopy298 (T1163's 2a5dd1862 merged in 0f28c6d80); precheck against main: all 7 steps ok.
- 2026-12-30 01:43 grammar-engineer: code of slice 1 (OLDCOPY) started from the passed design, on a05e0c86f of T1163.
- 2026-12-30 internal-designer: design review 2: a COPY not applied is left to T1163, which has to be merged first; for 01 against 77 the reading goes past the end of the copybook; rows OLC-039, 095 to 098.
- 2026-12-30 internal-designer: PM decision: host variables without OLDCOPY are T1165; the page has them in a section of their own, the slice marks the COPY which OLDCOPY did (`replaces_entry`).
- 2026-12-30 internal-designer: the ten points of t0964-design-review1.md done. The stage is now behind Replacing (matching on the library text), R10 (order) dropped, R1 to R11 each with what to write, host variables by one function copied_at, rows OLC-062 to 094. Tried with the older main binary: `01 X COPY PICM.`, `01 P COPY ELEM REPLACING ==01 OLD== BY == ==.` and `COPY ELEM REPLACING ==01 OLD== BY ==01 NEW==.` as host variables are not refused today without OLDCOPY; the design closes it. Report groups stay not yet (PM brief), with a reason.
- 2026-12-30 00:28 internal-designer: design of slice 1 written: design/mf-oldcopy.md, design/cases/mf-oldcopy.tsv (OLC-001 to 061, all no-test), search record docs/evidence/micro-focus.md#mf-oldcopy; IBM GC28-6394-6 in reference/ibm, README, SHA256SUMS and the S3 backup. Report groups stay as not yet. Found beside it: `01 X PIC X(4) COPY NOTHERE.` (missing copybook, no OLDCOPY) tells the problem and then runs, rc 0, with run, check, compile and java.
- 2026-12-30 PM: slice 1 is `01 name COPY` and `77 name COPY`; with REDEFINES refused until a page is found (decision a). 3 h. Design next.
- 2026-12-29 PM: decisions on studies/T0964.md: slice 1 is OLDCOPY, for 77 and REDEFINES too by IBM GC26-3857-3; a forum thread is no evidence (UDT046 stays); UDI077 stays registered with a corrected text; COMP-1 goes with T0857; UAR012, UXJ001, USQ081 are T1155.

- 2026-12-29 08:43 manual-researcher: reading of the registered points (table only, no code).
- 2026-12-29 08:59 manual-researcher: table written under Result; 1517 pages of VC 12.0 added to reference/.

## Time

- 2026-12-29 08:43 → 08:59 manual-researcher
- 2026-12-30 00:08 → 00:28 internal-designer
- 2026-12-30 00:30 → 00:47 internal-designer (rework; a pause by the usage limit in it)
- 2026-12-30 01:43 → 2026-12-30 02:43 grammar-engineer (60 min, with the correction of T1163 in it)

## Result

**Slice 1, OLDCOPY (39f6cf077 in oldcopy298)**

- Rows OLC-001 to 098 but 072 and 073 (T1165) have tests: 123 programs in source_cases.json (run; compiled and Java; check, lint and analyze), 7 tests in old_copy.rs, and guide_copybooks.rs runs the example and each of the 12 rows of the guide's table, before and after. The three with SQL which run (OLC-038, 071) are run only with `run`; compiled and Java stay `read` where a row has only such.
- OLC-039 and 095 get T1163's message; OLC-096 has R6 alone.
- Results of run: nothing changes beside T1163's.

Design changed while coding, to be read again (design/mf-oldcopy.md):
1. Step 1: `Start` is handed on by CopyInclude right behind the COPY statement and not put on the stack: a directive on the first line of the member ($SET, $IF, ++INCLUDE) came before it, and the stage did nothing (OLC-056, 080, 081).
2. `native_binaries` keeps asking the first token of the clause: `copied_at` of the entry would have changed COMP5 of `01 X COPY M.` without OLDCOPY.
3. The lists of DIALECT have NOOLDCOPY from level 12 on; those of level 11 for MF and IBM do not name it, and leave it.
4. "To be changed with the code" is replaced by "Tests".
5. options.md: the table of directives refused whole had no `USE`, which the list of the tests has; it is in now, 25.

Found beside it, not changed:
- `check`: `DEPENDING ON N OF G` is told as "G, the number of occurrences, must not be between …" (uncertain), a false finding on valid code, without OLDCOPY too (count_items.rs; named as known in source_cases.rs, OLC-022).
- `check` reads debugging lines as comments WITH DEBUGGING MODE too, so it says "not defined" of an item in one, exit status 1 (OLC-082).

## Result of the reading (manual-researcher)

**Counts** (batch293, 319 points of scope MF or RM): settled 14 (6 by manuals, 8 of the class library by the 1996 source), narrowed 31 (19 and 12), skipped 54 (batch 294: files, JSON, ACCEPT, library routines, giving and returning, locking and file tuners), still open 220. The open ones are of two kinds: compared with the 12.0 page without an answer (directives, OpenESQL, DISPLAY, XML, calls, USE, VALUE, USAGE), or not read again because no ordinary program meets them (bit data, BASIS, the window syntax, convention 1024, RM/COBOL, run-time tuners, SymbolTable and Filename).
IDs without an edition are Visual COBOL 12.0. "Today" is the older main binary; try the newest build first.

### Settled, with a refusal of valid programs today (in this order)

| Point | Page | What the program should do | Who is hit |
|---|---|---|---|
| UAR012 | Returned Values of SQRT qah1742952186436, MEAN smh1742952184402, LOG ylg1742952184056, ANNUITY mks1742952180891 and 17 more: "Floating-point format is used for numeric non-integer results"; the same words in 21 pages of ED 2.1, VC 11.0, SX 5.1 WP2 and NX 5.1 WP1 (lhpdf702 and later), and in OC 4.1 and SX 2.0 | Give the result as a floating-point number, not one of 40 digits; an integer result stays exact. Storing it follows UAR001. Not told: single or double precision (double is the reading), and EXP, whose page lacks the sentence. MEAN is "defined as the sum ... divided by the number". The registry says that no page tells it: correct `searched` | Every program with FUNCTION SQRT, MEAN, LOG, SIN, ANNUITY and the like; refused before the run at every level |
| UXJ001 | XMLPARSE acp1742952205058 and XML PARSE gla1742952204957: "When XMLPARSE"XMLSS" is set or when running under .NET COBOL, XML entities are converted to the single character ... generating a single event"; VC 11.0 in English (6j9vftl~HW1NQE2_I_161A) also has "or" (JVM) | One CONTENT-CHARACTERS (or attribute) event with the character in the text. The Japanese pages of 3.0 to 11.0 have "and": the later English page wins; for levels before 11.0 decide whether the point stays | XML PARSE of any document with `&amp;`, `&lt;` or `&apos;` with the default XMLSS |
| USQ081 | Indicator Variables vid1742952468034: "the warning flag sqlwarn1 ... is set and the indicator variable is set to the size of the data contained in the database"; the same in dbhost.htm of SX 5.1 WP2, NX 3.0 to 5.1, SX 2.0 | Indicator = length of the value in the column. Not told: characters or bytes for other than ASCII, and a length above 32767 | OpenESQL programs which read a longer column into PIC X with an indicator |
| USQ085 | SELECT INTO ahi1742952516498 ("more rows ... than the statement in the application is able to accept") and Host Arrays lld1742952467952 ("returns the number of rows defined in the array, and an SQLCODE message is issued") | Fill the tables; SQLCODE +1, SQLSTATE 21000, SQLWARN4 W; CHECKSINGLETON -811, NOCHECKSINGLETON 0 / 00000 / space, ANSI92ENTRY -1 | SELECT INTO host tables with more rows than elements |
| UDI031 | COPY cmh1742952254017 (OLDCOPY: "the data-name preceding the COPY statement replaces the corresponding data-name in the text-name") and the example zzo1742953059363; HRLHLHEXAM06 of ED 2.1 to 11.0 | `01 PRODUCT-CODE COPY COPYPROD.` gives 01 PRODUCT-CODE with the items below PROD-CD; PROD-CD is not known | Old OS/VS sources with the directive OLDCOPY |
| UDI077 | DISPSIGN gwe1742953112886: SEP "always formatted with a leading separate sign"; ROCKET "leading or trailing ..., depending on the data definition" | SEP: the sign in front, also for SIGN TRAILING SEPARATE. The words of the Cumulative Changes (p. 28) fit ROCKET | Programs with DISPSIGN"SEP"; few |

### Settled by the class-library source of 1996 (Personal COBOL 1.1; pages and expected results in examples/micro-focus.tsv)

UOO011 (the new handler replaces the old), UOO029 (identity of intrinsic data compares bytes), UOO070 (first byte set, the rest kept), UOO080 (exception 12), UOO083 (exception 10), UOO086 (0, or the end), UOO116 (size of an object reference), UOO130 (a CharacterArray of size 0). Who: OO COBOL with these methods. Evidence only where SE 4.0 SP2 is silent.

### Narrowed

| Point | Page | What is told, what stays open | Who is hit |
|---|---|---|---|
| UXJ016 | ing1742952209674: COMP-1 as PICTURE -9.9(8)E+99, COMP-2 -9.9(17)E+99, "as if they were moved" | A value which these digits hold exactly (1.5) can run; rounding of the others is open | XML GENERATE with COMP-1 or COMP-2 |
| UXJ004 | ing1742952209674: of a value of only spaces "one space remains" | An item of spaces is told; an element with nothing in it is not | XML GENERATE |
| UXJ019 | ing1742952209674: index items "as if ... COMP-5 PICTURE S9(9)" | Points to numeric; the class for SUPPRESS is not named | few |
| USQ089 | wyi1742952484157 ("SQLERRD(3) ... the number of rows actually fetched"), BKDBDBESQLS028 | Rows and SQLERRD(3) told; SQLCODE of the last short FETCH open | every array FETCH loop: high |
| UAR001 | FP-ROUNDING cwc1742953133893, HRCDRHCDIR8R | 7.7 + 1: 9 8 / 8 8 / 8 7; other digits open (T0993) | COMP-1, COMP-2; also the store of UAR012 |
| UAR006 | DIVIDE svo1742952402234: for the remainder "truncation (not rounding)" | FP-ROUNDING "all receiving fields are rounded": two rules; the one for the remainder is the more special | few |
| UAR007 | CHECKDIV ygc1742952957065, HRLHLHPDF60T | NOT ON SIZE ERROR not executed after a size error; ACOS alone open | few |
| UDI038 | LITVAL-SIZE mmv1742953129579 and awc1742952400451: 4 bytes; CALL iaq1742951816041: the size of a pointer | The pages disagree for 64 bits. A callee with 4 bytes or fewer reads the same; an 8-byte callee with a literal stays open | CALL ... BY VALUE literal |
| USC015 | DISPLAY qmo1742952236007: SIZE repeats a figurative constant "that has no special effect"; SPACE has one | SPACE still clears to the end of the screen; not said in one sentence | screens with DISPLAY SPACE ... SIZE |
| USC038 | study: DISPLAY SPACES UPON CRT keeps the attributes | other ways of clearing | windows |
| UDI033 | DE-EDIT voo1742953134838 | 1: 30456, 2: 00034; other pictures open (T0993) | DE-EDIT"1" |
| UDI034 | FASTCALL nfe1742952957145: "always assumes that it is not a main program" | what EXIT PROGRAM does in the first program | few |
| UDI035 | INITCALL zyp1742953132228: called "before any procedural code is executed" | whether again at a second CALL | few |
| UDI030, UDI021, UDI019 | OUTDD otm1742953132578 and the study; SIGN-FIXUP; RM kqr1742952256478 | OUTDD opened at the first DISPLAY; BEEP presumes RM"ANSI" | OUTDD: batch jobs |
| UDT046 | bbu1742952254820; community thread 20793 | a value which fits is kept; overflow open. The thread is not a manual and does not count as evidence | BINARY (n) |
| UDT047, UDT048 | VALUE dtw1742952255520 | differences of two offsets can be used; NEXT of a table is behind its first element; LENGTH OF a table open | level 78 |
| UOO004, 007, 026, 037, 049, 060, 071, 075, 077, 084, 087, 101 | 1996 source, study | in the study | OO COBOL |

### Still open and common, so candidates for an `unguaranteed` value (today refused at every level)

- UAR002: DISPLAY of -5 or 1.5. DISPLAY says that a numeric literal "must be an unsigned integer" and "This restriction can be ignored", not what is shown; no example in the new pages, SX 4.0 SP2, NX 5.1 or the community pages.
- UAR004: a power with a fraction as exponent. The 12.0 pages tell the method for .NET only (ILEXPONENTIATION vmh1742952208291).
- UDT060: Class Condition and ZEROLENGTHFALSE ego1742953133019 still contradict each other.

### Beside the points

- For T0940: with LINE ADVANCING FILE, "AFTER ADVANCING 1 LINE" is the default (rdi1742952335634 of VC 13.0).

## Notes for others

## Notes for others (pm, 2026-12-29 05:39)
Second round of T0950: all rows in ~/.cobaltite/patches/examples/micro-focus.tsv (column 7 = expected result); list of the 12.0 pages in visual-cobol-12.0-pages.lst beside it. Pages cited by a test must be mirrored to reference/ first. First UFI007 (an overlong line continues in the next READ, HRLHLHCPRO01U912), UFI002, UCB001, UXJ002, then the 17 class-library points.
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.

## Review 1 (RETURN)

T0964 slice 1 (OLDCOPY), c1fe031fa: **RETURN**. By reading, plus trials in `/tmp/claude-1000/s/124976812947/scratchpad/rv` with the equivalent `REPLACING ==01 OLD== BY == ==`. OLDCOPY itself cannot run yet; compiled and Java not tried.
1. **Pro\*COBOL accepts something unknown silently.** "Nothing behind the parser knows of it" is wrong. `resolve.rs::in_copybook_of_copy` and `pro_cobol.rs::refuse_host_variables_in_copybooks` test the first token of the entry, which is now `01 P` of the program. `pc.cbl` (`01 P COPY "ELEM.CPY" …`, `INTO :P`, `--sql oracle`): no refusal. `pc2.cbl` (plain COPY, `:OLD`): refused, GUID-0499C071. Needs a design part and rows for :P elementary and group; OLC-038 uses no host variable.
2. **R10 refuses what the cited page seems to settle.** cmh1742952254017, General Rules for Format 1: matching is on "library text-words", so `OLD PIC X(5)` matches before the name changes. "No page tells which of the two comes first" and the evidence record do not hold as written. Either run result `a` (the second order then goes) or quote why this rule does not decide. OLC-053 and OLC-055 follow.
3. **Levels other than 01 and 77: claim without a page.** GC28-6394-6 p. 315 says "only COPY is replaced" of options 1-5 and 10 only. `05 G COPY` is none of them, and cmh1742952254017 says "the entire entry" without a level. OLC-029 cites those options for `05 G COPY PICM.`, which would run without a word. Decide it as `ours` with a reason, or as UDI031. No row has `05 P COPY` with a member that begins with 05 (today a bare "not understood").
4. **No refusal names a remedy.** R1-R10 have only `<why>`, and "what to write instead" is left to the guide's author: give the text for each. The one remedy shown has a needless `$SET NOOLDCOPY` (by step 1, COPY after a period is untouched) and fits only a member whose first entry is `01 OLD.`, not `01 OLD PIC …`.
5. **R7 is untrue for `==01 OLD== BY == ==`** (OLC-053): the copybook does begin with an entry; REPLACING removed it. This is the usual migration form, so it needs its own text.
6. **R8, 01 against 77 with an elementary member**: level kept or taken from the member, the item is the same. Run it, or say which reading differs.
7. **R2**: p. 408 gives `01 name COPY` of a report group the same rule as option 1. "Not yet" has no reason, which `design/README.md` asks for.
8. **DISJOINING … JOINING is a guess for the coder**: "JOINING needs no comparison", but this form goes through `phrases_for_joining` (LEADING/TRAILING phrases), not `RenameNames`. Say which path it takes. Also give the start state of `RenameNames` (`expected`, not only the level).
9. **Missing rows**: SUPPRESS; literal name; OF/IN library; SUFFIXING, JOINING, DISJOINING; PREFIXING on an outer COPY; SELECT, FD, SD and RD with COPY (cited in OLC-029, not in it); member starting with `$SET SOURCEFORMAT"FREE"` in a fixed program; `$IF` around the first entry; debugging line first. Trials of SUPPRESS, literal, FREE and a D line gave the right result.
10. **Rows**: OLC-022 expects 17, but `DISPLAY LENGTH OF` shows 000000017. OLC-018 cites cmh1742952254017 for "compared as numbers", which it does not say: `ours`.
Holds: **OLC-008 is right** (FD, WRITE, READ: 00042; layout P 10, F 0, N 5). Both IBM scans, zzo1742953059363 and HRCDRHCDIR90 say what is claimed, apart from point 3. Refusing REDEFINES (R4) follows the PM's decision. Size is fine, no cut needed.

## Review 2 (RETURN)

T0964 slice 1, round 2, state 537dad15a: **RETURN**, for point 1; 2 is small. By reading, plus trials with the existing binary in `/tmp/claude-1000/s/880630107846/scratchpad/rv`. OLDCOPY itself cannot run yet; compile not tried.
1. **With OLDCOPY, a program refused today would run (rc 0) when its COPY is not applied.** Step 1 says "a member which is not found has no marks", so `OldCopy` judges nothing, although R1 to R6 do not need the member. The same holds for every other `return false` in `handle_copy_statement` (recursion, forbidden operand).
   - Trial without the directive: `01 X PIC X(4) COPY "NOTHERE.CPY".` tells "Missing copybook", then prints RAN, rc 0 (`miss.cbl`); `05 X PIC X(4) COPY …` does the same (`lvl.cbl`). `java` also ends with 0.
   - The missing-copybook case is new in this round: in c1fe031fa R1 to R5 came before the file was looked for.
   - **Missed before:** without `--preprocess`, `tokens.rs` returns before all these stages, so there is no `OldCopy`. `01 X PIC X(4) COPY "VAL.CPY".` prints RAN, rc 0, with no message (`val.cbl`).
   - Today the refusal at the directive stops all of these, so "the others are refused at the statement" is not true yet. Needed: an unapplied COPY in an entry with a level under OLDCOPY stops run, compile and java, with and without preprocessing. Add rows for a missing member with R1 and R6, a recursion, and no preprocessing.
2. **R10, a guess for the coder:** step 5 stops at `End`, then "reads on" for 01 against 77. Say whether that goes past `End`. With `01 X COPY M.`, M only `77 OLD.`, and `05 F PIC X(5).` behind it in the program, stopping at `End` lets an unsettled case run without a word. Add the row.

**Your question on "applied before the refusal": no gap found once the refusal is in `unclear`.** I followed another message of that channel (a bad `$IF`): run, java and ir give an error, rc 1; `check --json --for run,compile,java` also gives the error, rc 1; check, layout, uses, flow, lint and parse show the warning. Project runs use `executing: true` with the same parser. `format` never preprocesses. By reading only: compile, test, and analyze (`told` carries the warnings).
**The stage behind `Replacing` holds:** the marks travel like `ReplacementData`; prefixes of an outer COPY and the order of General Rules for Format 1 come out right.
**537dad15a holds:** `replaces_entry` limits the host-variable refusal to OLDCOPY entries; OLC-072 and 073 as `defect` fit the table rules. The ten points of round 1 are answered.
Outside the task: the same run with rc 0 after a missing copybook, without OLDCOPY (already in the task log).

## Review 3 (RETURN)

T0964 slice 1 (OLDCOPY), 39f6cf077: **RETURN**. The mechanism holds; four texts tell the user something wrong. Points 1 to 3 are gaps in the design too, so they go back there. By reading, plus the printed remedies tried with main's older binary (`/tmp/claude-1000/s/880630107846/scratchpad/t0964cr`). OLDCOPY itself was not run by me.
1. **PREFIXING, SUFFIXING, JOINING: a defect, not only a limit.** `old_copy.rs` `refusal()`: R1, R2, R3 and R5 (R6 too) print `REPLACING ==05 ZZOLD== BY == ==`, a name the copybook does not have. Tried: "not understood". REPLACING beside PREFIXING: "Could not parse". R11 also says REPLACING there. The same holds inside a copybook whose outer COPY has the phrase.
   The worktree has an uncommitted correction (`other_names`, OLC-099, guide in three languages). By reading it covers this point; it needs a design pass, tests and a commit.
2. **R1, R2, R3, R5, R6 when the member begins with a level and FILLER, or a level alone** (not in the correction). `of_member` is `None`, so only NOOLDCOPY is told. `05 X COPY F05.` with `05 FILLER PIC X(5).`: following that gives "not understood" (tried). It needs R11's words about the level-number and FILLER, and a row.
3. **R8 with REPLACING names a phrase that may not exist.** `01 X COPY PICM REPLACING ==X(5)== BY ==X(6)==.` with member `PIC X(5).`: the message says "leave out the phrase which takes the level-number and the data-name away", but there is none. The same with REPLACING on an outer COPY. Only OLC-053, where the phrase exists, is tested. Add a row.
4. **`docs/ja/using/copybooks.md:274` and `:324` say the reverse.** 「最初の記述項が `01 name COPY member` … に置き換わり」 and 「最後の列が記述項に置き換わります」 read as "is replaced by" (the ja docs use it so in `input/README.md:1676`). `option-effects.md` in ja is right.
5. **Small, guide in all three languages:** "Everywhere else `COPY` is as without the directive" contradicts the table's first row: `05 X COPY PICM.` is refused with OLDCOPY and runs without it. Say "outside data description entries".
**No fault found in:** programs without OLDCOPY (no marks, one item read ahead); stage order, nested marks, SOURCEFORMAT, `$IF`; R1 to R11 each reached by a test in run, compiled and Java; UDI031 at the default and both other levels; `copied_at` / `replaces_entry`; the core change; check, lint, graph. The five design changes made while coding are sound.
**Doubt, not a reason for the return:** OLC-036 says "each release", its test takes 8.
Outside the slice: nothing new.
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
