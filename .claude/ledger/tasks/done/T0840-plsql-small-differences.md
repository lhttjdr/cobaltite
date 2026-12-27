---
id: T0840
title: PL/SQL interpreter - small differences from Oracle measured in T0783 (ORA-06550 list of 20, SYSDATE.X, CAST AS BOOLEAN into a text, CAST(TZ_OFFSET), direct CASTs beside operators)
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 41
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0783]
claims: []
commits: [c6e28c474]
---

## Brief

1. Oracle lists at most 20 ORA-06550 entries, we list all.
2. SYSDATE.X is PLS-00225 at Oracle, PLS-00201 here.
3. `:1 := CAST(x AS BOOLEAN)` into a text (23) and CAST(TZ_OFFSET(..) AS VARCHAR2) work at Oracle, PLS-00382 here.
4. 54 measured cases of a direct CAST beside operators, where Oracle rounds and we refuse: find the rule and carry it out.
Then the refusals named in the docs that programs use most: LENGTH, INSTR and || of a CLOB, math of binary numbers.

## Time

- 2026-12-27 14:38 → 14:44 procobol-engineer (share of one session with T0824)
- 2026-12-27 14:50 → 15:04 procobol-engineer (share of one session with T0824, T0841)
- 2026-12-27 15:32 → 15:37 procobol-engineer (share of one session with T0841)
- 2026-12-27 15:39 → 15:39 procobol-engineer
- 2026-12-27 16:11 → 17:12 procobol-engineer (box, shared T0824 T0840 T0841 T0846)

## Log

- 2026-12-27 14:34 pm: created.
- 2026-12-27 15:37 procobol-engineer: second return worked in, `patches/T0840-3.patch`; blocked, needs EC2.
- 2026-12-27 15:39 procobol-engineer: the two points of the last review worked in, `patches/T0840-3.patch` and `T0840-probe-3.sql` saved again; blocked, needs EC2. On the box: probe 3 first (both databases), its answers into the table; where Oracle gives the first argument at level 2, drop that refusal with its test and docs.
- 2026-12-27 17:12 Committed (c6e28c474). Probes 3 to 7 (patches/). Found on the box: Oracle computes the same CAST once (12.5, then 13), so twice, in a loop or with GOTO it is refused; TO_DATE gave a wrong minute above 59 (clamped) and wrong errors: now as measured, 111 rows. cases_of_plsql at both sets green.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Code first, not compiled or run, needs EC2: `patches/T0840-3.patch` on 0104b7374 (plsql crate with four new tables, evidence/plsql.md and interpreters.md in three languages; separate files from T0824-3 and T0841, any order).

- Point 1: the first 20 ORA-06550 entries, "Statement ignored" counted.
- Point 2: PLS-00225, PLS-00302 and the first two names of PLS-00201; 212 measured rows. Refused still: a name after the value of a call (`SYSDATE().X`, PLS-00487).
- Point 3: CAST to BOOLEAN straight into a text or number (293 rows), CASTs of texts by what gives them (261 rows). Refused still: such a CAST as an argument of UPPER or NVL, beside + or a comparison, and for an overloaded call.
- Point 4: OTHERS refused with a case; the level (2, the default, and 3) named in guide, evidence and comments. Beside a literal carried out: without effect it keeps the digits, any other rounds. Beside a variable, in NVL, NVL2, TO_NUMBER, into a parameter or outer variable: refused. Expected counts, from the tables, not run: (2897, 144, 22), and 603 refused of 1151 beside operators, and 2 more for NVL below.
- Second return, 1: the second argument of NVL whose first is not NULL, in the value of a function, a parameter or an outer variable, is refused where the text of the CAST is no number of 38 digits, or comes from a function of the program (not measured; it must not run for this). With a good number the first argument is given as before. In a host variable and a constructor nothing changes. The six rows are in the table, with `a / b` where levels differ; its head says what is left out (stored functions, those of packages and in SQL). Tests: casts_beside_operators_as_measured, casts_which_nvl_does_not_need.
- 2: "at each level" is gone from the guide. `patches/T0840-probe-3.sql` measures it at levels 0 to 3, and three NVL cases which are refused unmeasured. Not run.
- Last review: NVL beside `+ 1` and NVL in NVL into a host variable stay refused until probe 3 (now with both), said in message, evidence and guide, with a test; the guide quotes the message, which the same test checks.
- 3: the SQLWARN1 sentence is now in T0824-3.patch, which was saved again with only that added (three evidence files).
- Against the manual: at level 2 the value 12.5 of a CAST to INTEGER is carried out as Oracle gives it, though INTEGER is NUMBER(p,0). At level 0 and 1 Oracle gives 13, and the interpreter has no option for the level.
- The CLOB functions and math of binary numbers: T0842.
- To run: cobaltite-plsql (all); description oracle cases_of_plsql_by_oracle at both databases; rules manual_pages.

### Review of T0840-1.patch (2026-12-27 14:47): RETURNED

By reading only, on 0104b7374; nothing was built or run. Compared with the table and with the probe results of 14:45 (`patches/T0840-probe-1-cobaltite-oracle.txt`, the same at both databases).

1. **Wrong value with OTHERS (confirmed by the probe).** `R := TT(OTHERS => CAST('12.5' AS INTEGER))` for a record of two NUMBER fields gives 12.5 and 13 at Oracle, and '1e40' is ORA-06502. `constructed_value` (crates/cobaltite-plsql/src/composite.rs:490, called for OTHERS at :532 and :585) now says `Always` for each, so it gives 12.5 and 12.5 and takes 1e40. The parent commit refused it. Keep OTHERS refused (`Sometimes`), with a case. The varray at :585 was not measured.
2. **"Oracle does not round" holds only at PLSQL_OPTIMIZE_LEVEL 2 and 3.** At 0 and 1 the probe gives 13, and ORA-06502 for 1e40, for the host variable, the function and the constructor. Level 2 is the default, so carrying it out is right, but the guide, evidence/plsql.md (en, zh, ja) and the comments have to name the level. No doc or code of the repository names it now.

In order:
- The rest agrees with the table: 198 rows are carried out, 240 stay refused, 42 of them rounded at Oracle, so (2897, 240, 42) is what I count too.
- The probe confirms the CAST alone with other values (7.5, -12.5, 0.4), a host variable read again, functions of a package, stored functions and an associative array.
- Refusing parameters and outer variables is right: 13 inside and 12.5 after the call; an outer variable is 12.5 inside too once another subprogram was called.
- The refusals have cases, and the way out has one (13).

**For the 54, the probe now shows a pattern** at level 2 and 3:
- Operands without effect (`+ 0`, `- 0`, `* 1`, `/ 1`, also through N0 and N1, whose values are known) leave 12.5. Any other operand, such as `+ 1`, `* 2`, `+ 0.5`, rounds first.
- NVL(@, y) leaves 12.5 for a literal and rounds for the variable X. NVL(NULL, @), NVL2 and TO_NUMBER leave 12.5.
- So a literal operand other than those without effect can be carried out as rounded. Whether a variable has a known value is the optimizer's matter: keep that refused.

### Review of T0840-2.patch (2026-12-27): RETURNED, small

By reading only, on 0104b7374; nothing was built or run. The two returns of the first review are closed: OTHERS is refused with a case, and the level is named in guide, evidence (en, zh, ja) and comments.

The tables were compared with both probe outputs by a script (value, PLS number, column, name): casts-boolean 293, casts-texts 261, unknown-names 212 and casts-operators 1128 of 1145 rows agree, none differs. The other 17 operator rows (literal before the CAST, `+ 0.0`, a varray) were compared with the second probe by eye and agree. 599 refused follows from the rule of the test. ORA-06550 has 20 entries at 10 to 30 errors.

1. **A measured difference was left out of the table without a word (confirmed).** `RETURN NVL(N0, CAST('1e40' AS INTEGER))` and the same into a parameter OUT are ORA-06502 at Oracle at level 2 and 0 at level 3 (probe 1); the interpreter gives 0. The host variable and the constructor, 0 at both, are in the table; the two others are not, and neither are the four rows `NVL2(@, 1, 2)` of 1e40. Refuse it or write the difference down, with the rows, and say in the head of the file what was left out.
2. **"13 at each level" in the guide (three languages) was not measured.** `N := CAST('12.5' AS INTEGER); :HV := N;` is in casts-targets.txt at level 2 only; the probes of the levels do not have it. Measure it at 0, 1 and 3, or drop the words.
3. Stray line: "a compiled one at the block" in evidence/plsql.md (en, zh, ja; SQLWARN1 after a cut text) is not of this task, and no other patch here has it. Move it to the patch whose code and test carry it (T0824).

The level: right as it is. The manual (INTEGER is NUMBER(p,0)) and Oracle disagree; the evidence file already follows Oracle in such places and says so, and a difference from the real database counts as a defect of the interpreter. The guide tells the value, the levels, how to get 13, and where the block ends. For the PM: a database set to level 0 or 1 gives 13 where a run gives 12.5 with no warning. A registered point with a warning would tell it; not a condition of this review.

Not checked: the counts (2897, 144, 22), and whether it compiles (box).

### Review of T0840-3.patch (2026-12-27): RETURNED, two small points, no third review needed

Only what changed since T0840-2, by reading; nothing was built or run. The three points of the last review are closed: the six rows are in the table and equal to probe 1, "at each level" is gone, the SQLWARN1 sentence is in T0824-3.

- **Nothing that was measured to work is refused.** The rows `NVL(N0, @)` of X, W, 12.5, 7.5, 0.4 and -12.5 still give 0 in all four places (`fits(38, 0)` takes fractions), and so does 1e40 in a host variable and a constructor. `NVL(NULL, @)` does not come there. The four new `NVL2(@, 1, 2)` rows are refused as the other NVL2 rows were before, where Oracle gives 1 at level 2: known, and in the count of 603.
- **Each refusal has its test.** Too long: two rows and three forms; no number and a function of the program: `casts_which_nvl_does_not_need`. The last two have no rows, as they are not measured; `T0840-probe-3.sql` asks for them.

1. **A host variable is refused too, where the message and the docs say it is not (by reading).** `:1 := NVL(0, CAST('1e40' AS INTEGER)) + 1` and `NVL(NVL(0, CAST('1e40' AS INTEGER)), 1)`: `straight_casts` goes on with `Sometimes`, and NVL makes that `Unneeded`. The parent gave 1 and 0. It was not measured. Keep the kind of target through the operators, or measure it (add both to probe 3) and say it in message and evidence; with a test either way.
2. **The guide does not have this refusal.** It stops blocks which ran before, and has a message of its own ("with some settings Oracle converts it although it is not needed"), but only evidence/plsql.md tells it. One sentence with the message in interpreters.md (en, zh, ja).

After probe 3 the answers for "no number" and "a function of the block" go into the table; if Oracle gives the first argument at level 2, the refusal goes. Not checked: the counts and whether it compiles (box).

### Review of the late changes (2026-12-27 17:13): PASS, four points for after the push

By reading only: the reviewed patches on 0104b7374 against c6e28c474; nothing was built or run. No point has to stop the push.

1. **A text which fits its format is refused now (confirmed by reading; ran on main).** `TO_DATE('Jan  5 2024', 'Mon  DD YYYY')`, two blanks in both: the first blank of the format takes both of the text, the second finds none and sets `Before::Omitted` (convert.rs, `DItem::Literal`; each blank is an item of its own), so the one digit is "a number with fewer digits than its element ...". With `'Jan  32 2024'` the error is ORA-01861 where main gave ORA-01847. Only for two or more blanks in the format before a number. Wanted: a blank of the format after a blank of the text is not omitted; a test. Rare, and refused with a message, not a wrong value.
2. **Refusals of TO_DATE and TO_CHAR which no test reaches:** a sign without a digit with FX; a 0 with a sign in the time; a year 0 with a sign; no fit after a blank for the punctuation; fewer digits where the punctuation is left out; TO_CHAR of a text with a format; TO_CHAR of a national text. Only "punctuation after a blank" has one (two rows of the table).
3. **The guide (interpreters.md) does not name the refusals of TO_DATE**; evidence/plsql.md has two of them, in three languages. Fewer digits after a left out blank (`'Jan5 2024'` with `Mon DD YYYY`) ran on main; the refusal is right, as String-to-Date Conversion Rules allows leaving out only where all digits are there, but it stops such a block, so the guide should say so.
4. Doubt, not measured: a function with such a CAST which is called in a loop gives 12.5 here each time. Measured is only two calls one after the other (12.5 and 12.5, probe 7).

The four questions:
- **Tests:** none dropped. The old row of `cases_of_plsql` (14 and 12.5) was wrong, Oracle gives 14 and 13 (probe 6); the block is now a refused case, and its first half has 14.5. `the_value_of_a_cast_by_where_it_goes_as_measured` takes the function FR out of the blocks which do not call it, so these run with another text than the measured one; the comment says so, the counts (2897, 144, 22) are the same, and probe 7 supports it. The changes in json.rs, communication.rs and sql.rs correct inputs and an output, the checks stay.
- **CAST:** each block refused with "computes it once" was refused at 0104b7374 too (any such CAST which would be rounded). More is refused than has to be (X beside a literal is 12.5 at Oracle), which is safe.
- **"computes it once":** six blocks and a case reach it, five go on; the guide has it in en, zh and ja. GOTO was not measured; refused, right.
- **Values:** the 111 rows of dates-of-texts.txt equal probes 4 and 5, compared by a script; NVL into a host variable equals probe 3 at levels 1 to 3, the CASTs probes 6 and 7.

Java (T0841, T0846): `known_text` reads the bytes of a number in an area, under the same conditions as the other uses of `area_of`; the two new lines of OTHER_WORDS differ only in the name of the item. Nothing found.

## Notes for others
- 2026-12-27 14:37 pm: 384 of the refused direct CASTs are consistent (value not rounded) and can be carried out; the 54 only after the measurements listed in the verdict of T0825.
