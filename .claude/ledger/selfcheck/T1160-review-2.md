# T1160 part 2 (ce2758876): RETURN of study, design, code: words, not the mechanism

1. "a routine …, which Cobaltite executes only for a CALL of its name" is false for 33 of 80 names, refused by name too: 18 of OpenTP1 (opentp1.rs:414), 13 of the MQI (mq.rs:80), MFU_GET_FILE and MFUGETF. **PM: words true for every name: "a routine of the run-time system, which no pointer can call in Cobaltite" (`ONLY_CALLED`, services.rs); PGA-034 changes with it, that is meant.** If the name is one that is refused by name as well, the message must not suggest the CALL by name. Rows: one refused name of each of the three families. Correct the premise in studies/T1160.md, section 2.
2. The guide's first remedy (`CALL "MQCONN"`) fails in Java ("not supported in Java"; CBLDCRPC: no program), in compiled with [opentp1], and in run without a description. Say per family what it needs ([mq], [ims], [opentp1], a Pro*COBOL program, cobaltite test) and in which way it runs; try each as written (en, zh, ja).
3. PGA-160: Java is `no` (as LIB-051), not `read`.
4. program-names.md:7 "A source is affected only if …" lacks the new case (en, zh, ja).
5. json.md, run.program.routine-address (and not-given): `check --for run` or `compile`; --for java alone does not tell it. The guide: compile warns also where [[calls]] answers at the run.
6. Doubt: "A CALL of the pointer ends the run" where the pointer is set to another program later: "a CALL of this address".

Unit review (ae371b27aaa2fec2b), two small:
7. PGA-162 (IBM, GnuCOBOL unchanged) is `read` for compiled and Java: run it in all three ways.
8. PGA-160, Java: `no` with its words tested (see 3). The ID run.program.routine-address is tested for run, check, test; for compile and java only the text: test it or the guide says less.
