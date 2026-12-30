# T1141 slice A design (7378135ac), review 1: RETURN; decisions of the PM in bold
1. Unknown bytes BEHIND the item (Micro Focus, CBL_ALLOC_MEM): programs that end with status 0 today would stop: GHU then `DLET … A(1:3)`; ISRT with LL 9 and A(1:4) (stop is right: five unknown bytes are sent); function in 2 bytes (AD today); SSA in 8 (AJ). Rows for both sides, a line in the guide. **DLET asks for no bytes of its area: its result does not depend on them as long as DA is not there; say so as a limit. The others stop, told as changed results; AD and AJ stay where the bytes are not needed to tell them.**
2. Missing I/O area: step 6 (refused before the effect) against known limits; GU, GN of the I/O PCB without an area give QC, QD, AL today and go on. **These go on: the area is asked for only when a message is there.** A row for each status.
3. A segment with LL 0 or 1: no rule; V1, AM (PROCOPT=G), REPL `NOTE*N` blank today: define it, and where the next segment begins; LL longer than the area while the rest is unknown.
4. "Each byte is asked for once" is not true (step 5 and 7 read the SSA): say what the number in the warning is; DLI-114, a row with an accepted SSA.
5. DLI-066: IMS10 216, not 215.
6. AIBREASN after X'900': ours or a known limit, with a row (after GE).
7. DLET with OMITTED: **as without an area: refused, told (it deletes today).**
8. Self-check line on T1182's table; row ids: T1141 001 to 119, T1182 120 to 179 (corrected in row-ids.md).
