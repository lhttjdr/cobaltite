# T1141 slice A review points: DL/I asks only for the bytes it uses

Rule: CALL 'CBLTDLI' and 'AIBTDLI' ask for the bytes which the page tells the program to fill, and only those; only what is written becomes known; every check comes before the first effect; run and compiled. From studies/T1141.md, section 2 and "Feasibility, second check". IMS13 = SC19-3647-01, IMS10 = SC18-9698-01.

P1 Each line of the table has a row with exactly the input known (goes on) and one with one byte less (refused with the name of the item), for both kinds of marks: undefined (IBM, READ of a shorter record) and not known (MF, `CBL_ALLOC_MEM`).
P2 PURG: text and MODNAME are checked before `purge_message`. With an express PCB and an unknown byte, or a wrong LL, nothing is printed before the refusal. CHKP with `messages`: the ID is checked before the commit prints.
P3 ISRT and REPL of several segments: the place of the second follows from the length of the first; a segment of variable length first needs its 2 bytes; REPL with command code N needs only the length of that segment; all are checked before `insert` and `replace`. Which status comes without the area being asked for (AJ, AC, AK, DJ)?
P4 SSA: name and blank in a longer item whose rest is unknown; command codes; `Q` and its letter; a value as long as the field in the DBD; two tests; the concatenated key of C. Nothing behind `)` is asked for, and an unknown byte within is refused, not taken for AJ.
P5 DLET: is the area asked for (IMS13 8 calls it input), and for which held segment after a path call?
P6 CHKP symbolic and XRST: the first length is not asked for ("no longer used"), each area length is (4 bytes, IMS13 40, 78), the areas are not.
P7 AIB: AIBID, AIBLEN, AIBRSNM1, and AIBOALEN with an area but not for XRST; AIBSFUNC and the reserved fields unknown go on. Written: only 48-51, 64-71, 76-79, also where the PCB name is not found (0x104).
P8 Written: GU into a longer area leaves the bytes behind the segment as they were; GE, QC and QD leave the whole area. With `mask` narrowed, are all fields which GU puts into the I/O PCB known, and level, segment, key length and key in the DB PCB?
P9 The accessor has names in run and compiled (`cbl_dli_call` gets none today) and says the same words. It is not `sent`, which panics in a CALL (native/dli.rs, `command: None`). EXEC DLI gives what it gave.
P10 The check is left out only where DL/I is executed here: not without `[ims]`, with `[[calls]]` for the name, with a program or ENTRY of that name, or in CICS. Literal and name in an item, small letters. `can_call_routine` has both names, else a compiled literal is never asked.
P11 The count before the function: unknown is refused in both ways, not evaluated. BY CONTENT, `R1(1:9)`, a table element, an item in LINKAGE, two arguments in one record.
P12 A forced status (`[[ims.status]]`) needs the function and 8 bytes of each SSA, not the area.
P13 MQI and OpenTP1 give what they gave, as do lint and graph; T1206 (areas too short) is not touched. T1182: the row for REPL again after REPL is in the task which comes second.
P14 Told: dli.md, native.md:350 and 516, mf-library-memory.md, and the guide, in en, zh, ja: programs which stopped at the CALL go on, the bytes behind a segment stay unknown, PURG with a wrong LL no longer sends first; the example runs in a test.
P15 (missed before, found in design review 1) An argument reaches to the end of its record, the look before the CALL today only to the end of the item. Which programs run today and stop with the rule: `DLET … A(1:3)`, ISRT of `A(1:4)` with LL 9, a function or SSA in an item shorter than what is read, with unknown bytes behind it (MF)? Each has a row and stands in the guide.
P16 (missed before) A call without its I/O area which ends with a status today (GU, GN of the I/O PCB: QC, QD, AL): does the new order refuse it?
