# T1182, review 3: the design changed after the code review (uncommitted on 17d344aff), 2026-12-30
Verdict: **RETURN for words and sources only. The rules are right by the pages; no code and no expected output changes.**

Right
- GU and GN end parentage when they begin, that of P too, also when rejected: IMS13 p. 18 ("An unsuccessful GU or GN call cancels parentage"), p. 222. P with GE at a satisfied level still sets it. GNP, ISRT, REPL, DLET without success change none.
- The table has every status which exec.rs, call.rs and command.rs give for a DB PCB.
- CDL-175: no page has the case; `unsettled` and the known limit say so and call nothing right. CDL-176, 178, 179, 180 and the file without records: right.

To correct
1. Position "stays" (table; DLI-203, 207, 208): the rows cite only IMS13 p. 18, which speaks of parentage. The page is IMS/ESA 6 Messages and Codes GC26-8739-05, pp. 1020 (AC), 1021 (AH, AJ), 1022 (AK), 1023 (AM): "your position in the database is unchanged". For GL, V1, GP and AD I found no such sentence there: say `ours` for these, in the table and in the sources of the rows.
2. CDL-177: "for neither key length is it told" is wrong. With length one (APG) another first byte repositions; only with length zero (APR) is it not told. UCI056 stays right. design/cics-files-queues.md line 85 ("A refusal of UCI053 ... is given as it is") needs the exception: if one of the two lengths is not known, it is UCI056 (`after_zero`).
3. dli.md, last known limit: a GU or GN whose status the description forces keeps the parentage, against IMS13 p. 18. Say that and "not yet", as the CICS page does for a forced ILLOGIC.

Open for the PM: X'FF' put into RIDFLD later (CDL-146 READPREV, CDL-175 READNEXT) runs without a word though no page has it: one task for both.
Read only, one trial with `run` (executable of main); the new rows were not run by me.
