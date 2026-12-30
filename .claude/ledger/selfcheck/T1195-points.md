# T1195 review points: $SET between statements

From studies/T1195.md and selfcheck/T1195-matrix.tsv, by the author of the study, before the check of the study; its checker completes them. Rule: a directive with `$SET: Any` affects the compilation from its place on (HHBUCHCOMP08).

P1 Each line of the matrix which is no `none:` has a row: run, compiled, Java (executed), check, lint.
P2 REMAINDER at each place: before, between divisions, before and behind a DIVIDE, twice (2, then 1 again), at the end, in a copybook, in a contained program, between two programs, inside an IF or PERFORM. Values from the page: 3 -13 and 3 -01, by hand.
P3 REMAINDER: every reader takes the rule of the statement, none that of the program: ir/statements.rs 2275 and 2286 (the quotient with P, UAR025; COMP-5), interp (2), native (2), java (2). A search for `remainder_of_stored_quotient` shows none left on the program.
P4 REMAINDER: a contained program and the next program of the source start with what holds there; DIALECT and CBL lines before it.
P5 IBM, GnuCOBOL and RM: DIVIDE is unchanged; the size of the IR and the text of `cobaltite ir`.
P6 RETRYLOCK: two READs of one file, first without, then with, and the reverse; with and without FILE STATUS and a declarative; WITH LOCK, WITH NO LOCK, WAIT; relative, indexed, line sequential; a second program or file which holds the lock. Values: 9/068 or waiting, each in three ways.
P7 RETRYLOCK: the condition "without effect where three things come together" (retries_unless_rm, 2.3 Update 1 on) is still asked by file.
P8 RETRYLOCK: START, SORT and READ INTO through a declarative do not take the value of another READ.
P9 SWITCH-TYPE by decision 1: no switch in the program, uses only before, only behind, on both sides; SET, condition-name, EVALUATE; a contained and a called program with another type; CANCEL. What is refused is refused before anything runs, with the remedy tried.
P10 A point of the policy for the mixed case has its row at the default and at `unguaranteed`, and its search in docs/evidence.
P11 check and lint tell what run refuses (today the mixed RETRYLOCK is told by neither).
P12 Server Express: REMAINDER by release, `set` and `default` with `since` in directives/MF.toml: SX 2.0 to 5.1, NE and OC of the same levels only by their own books (which is not known is said); DIALECT lists which set it.
P13 No directive of COUNTS_BY_PLACE changes: rows MDR-480 to 506 stay green.
P14 told: directives.md 56 and 720, option-effects.md 866, design/mf-directives.md 24, 56, 57, 68, MDR-487, 490, 502; en, zh, ja.
P15 (check) Late directives: each of the 49 first-line and 19 never entries has its page; a never directive which changes nothing is a warning in every place of the source, also before the program; none which changes something is taken; the message tells the place, the page and what to do.
P16 (check) A late first-line directive which changes nothing ran without a word and stops now: told in the guide with an example.
P17 (design review 1) Server Express, default of REMAINDER: cyadir has "2" on the page of the directive, but the default of DIALECT is "ANS85" there, "various other Compiler directives are set by default", and its list has REMAINDER"1", as has that of DIALECT"MF", the default of the level-12 help (rhcdirb0, rhcdirb7, SE40SP2, SE51). DIVIDE of the same products (lrpdf8 of 2.0, lhpdf80e of 4.0 SP2) subtracts the product with identifier-3, which is "1". So "2" is not certain and no result may change by it; it would also stop programs with P in the quotient (UAR025). `Initial` is certain in all seven books.
P18 (design review 1) The guide lists EVERY form which runs late today and stops: selfcheck/T1195-logs/review1-late-today.log; missing: NOACU, NOILCUTPREFIX, NOILOPTIMIZEDATA, NOILSMARTLINKAGE, NOILSMARTSERIAL, NOILSMARTRESTRICT, NOILSTRINGLOAD, NOJVMDECIMAL, NOJVMTARGET, METHODDEFAULT"REFERENCE", NOMANAGED-FNC-PARAM-BY, NONUMPROC; before 3.0 NOCALLMCS, NOHOSTSIGNS, NOTRUNCALLNAME. zh and ja have the list too ("listed above" has nothing above it).
P19 (design review 1) SYNC: its only page is that of 12.0. In an older release a late NOSYNC changes nothing and no page says that it is late: it goes on there as today; `since."VC-12.0"`.
P20 (design review 1) "the pages of each edition from 2.1 to 12.0 agree": true of the editions which are here; say which (JAVAGEN*, JVMTARGET: 11.0 alone; COLLECTION, DISPLAYAT, RTNCODE-TYPE ...: 11.0 and 12.0). The word differs by edition: 2.3 has 初期 where 11.0 has 最初の行; the message quotes that of `page`.
P21 (design review 2, binding for the code) RUNTIME-ENCODING has more than one edition: GUID-12D27CD2 of ED 2.3, 2.3 U1, 2.3 U2 and VC 2.3 U2 has "$SET 初期" (without a colon, so a search for "$SET:" passes it over). It gets no `since."VC-11.0"`, but the plain entry. ILSTRINGLOAD has 12.0 en too ("$SET INITIAL"); 11.0 stays its first. MDR-625 has to read the line without the colon. No form of the two loses or gains a result: none of RUNTIME-ENCODING runs late today.
P22 (design review 2, binding for the code) Guide, en, zh, ja: NOCALLMCS and COMS85 run late up to 4.0, not 2.3 (tried at VC-3.0 and VC-4.0: both run today and stop then); the others of that line up to 2.3, COMP5-BYTE-ORDER"NATIVE" only up to 2.2 Update 2. The test which compares the list runs VC-3.0 and VC-4.0 too.

## Code review, round 1 (rules-reviewer): PAUSED 2026-12-30 at the wish of the user. NO VERDICT, nothing in gates.tsv. By reading; nothing built.

Points so far:
P23 (would return the code) JVMCLASSPATH, one of the three entries beyond the design: `since."VC-11.0"` first-line, and before it "no page here says that they stand first, and they are taken" (guide, NOJVMCLASSPATH). GUID-1DEEB8CC of ED 2.3, 2.3 U1, 2.3 U2 and VC 2.3 U2 is here and says in its comment "この指令は、$SET 文では使用できません": it cannot be in $SET there. So `never` at 2.3 to 2.3 U2, first-line from 11.0; which holds between them is a question for the design. set-words.py reads only the word behind "$SET:", so set-words.tsv has 11.0 alone and MDR-625 is green all the same.
P24 (to be looked at, same cause) Pages which say the same in a sentence, found by a search over reference/micro-focus: DOTNET (HRCDRHCDIRCR), ILGEN (HRCDRHCDIRBL), JVMGEN (GUID-A042F670); LIST (HRCDRHCDIR43) and PRINT (HRCDRHCDIR57) only with some of their destinations. Not looked at: what the table does with each in $SET, and whether NO of them runs without the warning. The claim "2,927 lines, no line differs" does not cover them.

Read and without a finding so far:
- ILCLR: "INITIAL" in 2.1 to 2.3 U2, 最初の行 in 11.0: the entry is right. ILINCREMENTALBUILD: No in 2.3 to 2.3 U2, なし in 11.0: right.
- SYNC: one page here, 12.0 en, Initial. CALLMCS and COMS85: 初期 on each page of 2.1 to 4.0.
- REMAINDER: asked by settings_at of the DIVIDE in one place; interp, llvm with native, and java take the field of the operation; none asks the rules of the program any more. The two native signatures agree with their declarations in emit.rs.
- SWITCH-TYPE: both places which use a switch ask switch_kind; the program has the kind of its first use.
- RETRYLOCK: no change of its code in the diff. `never` in general in settings.rs; INTLEVEL and ARITHMETIC keep their ways.

Not read yet:
- selfcheck/T1195-logs/review-code1-sweep.log: which late forms run today on main at seven releases, against the list of the guide (the output was not looked at; its values of MF.toml are taken by a rough search).
- the programs of directive_cases.txt (MDR-487 to 628) and their expected values; the lists of the guide in zh and ja against en.
- cyadir of Server Express against `since."SX-2.0"` and LEVEL-11, and that Net Express does not get it; the pages of the other 68 entries (sampled only).
- the hashes of options_dump, which are not written yet; code-check.log.
