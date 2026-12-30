# Points of T1182 (from the check of the study, 2026-12-30; pages and trials: studies/T0902.md, "Feasibility")
P1 V1: is only the name of a TS queue cut to 8 bytes (WRITEQ, READQ, DELETEQ with QNAME, from a literal and an item), and is a too long EIBTRNID, EIBTRMID or EIBDS still refused by `put_text`? What does a name of DBCS characters give whose 8th byte is half a character?
P2 V1: does `START TRANSID('ABCD') QUEUE('QQ')` put ABCD into EIBRSRCE (APR p. 904), and do WRITEQ TS QUEUE and RETRIEVE stay as they are?
P3 W24: has `RETURN_CODES` each row of pp. 895-897 for 04 and 18, EOC of RECEIVE as byte 1 = X'20', and does EOC of RECEIVE MAP (18) stay byte 2 = X'08'?
P4 W1: does GHU, REPL, REPL, DLET give blanks three times and a second DLET DJ, while EXEC DLI GU, REPL, REPL still gives DJ for the second (HLPI p. 61), though both use `replace`?
P5 W1: GHU, REPL with a changed key (DA), REPL corrected: what does it give and by which page? The same after V1 and AJ, after a path GHU with D and N, and with a GN or ISRT on the same PCB between (no longer held) or on another PCB (held).
P6 W2: a table of F, L, none x RULES first, last, here x no key, key not unique, unique key, for the calls and for FIRST and LAST of EXEC DLI. What does F with RULES=LAST, the default, do: which point, and is it told in the guide?
P7 W2: does F or L on a parent of the ISRT (`ILLNESS*L`, `TREATMNT*F`, IMS13 p. 219) still choose the parent, does each level of a path insert take its own code, and what happens at an HDAM root with an equal key?
P8 W3: is `here` in `insert` unchanged, and does no row, guide line or comment claim that HERE is right?
P9 W4: GP only after an ISRT that inserted (not II, GE, AM); a dependent at any level of the parent keeps parentage; the parent itself or a root inserted ends it; parentage set with P or SETPARENT is answered with IMS13 p. 222.
P10 W9: which field of `Browse` holds the whole identifier, and is it right after STARTBR before the first READNEXT, after ENDFILE, after RESETBR, after the held record was deleted, and with SET and a remote file?
P11 V6, W10: a table of KEYLENGTH (none, below 0, 0, current, shorter, longer, full, above full) x RIDFLD changed or not x GTEQ or EQUAL, for READNEXT; for READPREV of a generic browse INVREQ 24 or 26, never the stop of today.
P12 W10: after KEYLENGTH(0) the current key length is zero (APR pp. 459-460) or one (APG pp. 595-597): which point decides when byte 1 of RIDFLD changes or KEYLENGTH(1) follows, and does the plain STARTBR KEYLENGTH(0) GENERIC GTEQ with READNEXT to the end still run?
P13 W11: does STARTBR RBA with 0, an address of a record and X'FF' still run, is NOTFND given at another one, also for XRBA, RESETBR and RIDFLD changed in the browse; what does an explicit GTEQ do, and does RRDS keep GTEQ as its default?
P14 W12 to W14: X'FF' then READNEXT is NOTFND 80 but at the end of a browse still ENDFILE 90; X'FF' then READPREV gives the last record; READ RRN GTEQ of a number that is there still reads it; 41 only for READPREV.
P15 Does the guide (cics.md, dli.md, in en, zh, ja) tell each change of "Affected" with old, new and what to do, are "A browse starts at the first address from RIDFLD on without EQUAL" and the tests `relative_records` and `entry_sequenced_files` corrected by the page, and do the rows run compiled too?
Added by the design review (missed before):
P16 CICS: a condition whose further bytes of EIBRCODE the page demands (SESSIONERR, p. 899 figure 6: never 0000; SYSBUSY of ALLOCATE, figure 7): is it refused as SYSIDERR is (commands.rs:126), or does a row call zeros right?
P17 CICS: what does READNEXT or READPREV do after NOTFND inside a browse, without RESETBR (CICS/MVS p. 95: RESETBR or ENDBR is a must)?
P18 DL/I: GU or GN with P (SETPARENT) which ends with GE below the level of P: does the parentage stay (IMS13 p. 222), and does GNP then work?
P19 DL/I: for which roots do F and L of ISRT count (IMS13 p. 28: HDAM and PHDAM roots and dependents, not HIDAM)? Is F with L refused where RULES gives the same place for both readings?
P20 DL/I: GNP with a search argument at or above the parent, after P and an ISRT elsewhere: IMS13 p. 19 asks for the current position at that level.
Added by the code review, round 1 (missed before):
P21 DL/I: does a GU or GN which is rejected (AC, AJ, AK, AM, GL) end the parentage, also that of P (IMS13 p. 18 "An unsuccessful GU or GN call cancels parentage", p. 222), as it ends the hold now?
P22 CICS: what does READNEXT give with RIDFLD changed to X'FF' in the middle of a browse, for each kind of file: which page (APR p. 466 speaks only of READNEXT right after STARTBR; APG p. 596: cannot be used for repositioning; CICS/MVS p. 80: ILLOGIC), and is the browse there afterwards?
P23 CICS: an entry-sequenced file without records: does the guide tell a program which tests NOTFND after STARTBR at 0 that it gets ILLOGIC now?
