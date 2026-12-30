# T1182, round 2: CICS 36233a7d0, DL/I 68119d5d9: RETURN, few lines
1. UCI056: CICS TS is not silent: APR p. 457 (READNEXT), 467-468 (READPREV), APG pp. 596, 598: a changed RIDFLD repositions the browse; none makes an exception for NOTFND; ILLOGIC ends it (p. 463), NOTFND not (p. 466). Goes on: the next command's RIDFLD (current length) differs from the one that failed and from the identifier held; KEYLENGTH(0) with GTEQ. Stops: RIDFLD unchanged; set back to the identifier held; X'FF', READNEXT, READPREV; the failed command changed the key length and the next gives none; a failed RESETBR with other GENERIC, length, EQUAL/GTEQ where that changes the result. Correct `is_lost`, CDL-148, 149, 153, the change table, the sentence "says nothing against it".
2. CDL-018: SYSBUSY of ALLOCATE only (note 3, p. 899), not RECEIVE; self-check line 28.
3. DLI-172 names rows that do not exist (CDL-030, 080; before DLI-120, 170): search for other wrong replacements.
4. DLI-177, second half (GNP with CUST = 001): p. 19 speaks of levels above the parent: keep today's result as an `unsettled` row.
5. The result of the web search (studies/points-web/T1182.md) for UCI053, UCI055, UDL005 goes in when it is there.
CICS is submitted alone and coded after its own pass.
