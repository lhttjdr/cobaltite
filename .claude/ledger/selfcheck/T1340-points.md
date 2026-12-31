P1 Is each use of an unset LOCAL-STORAGE item told and never stopped by the new mark (DISPLAY, MOVE, group DISPLAY/WRITE with FILLER, IF against SPACES, ADD to binary), with output and exit status as on main, while zoned and packed numbers keep error 163 (z.cbl, l1.cbl)?
P2 Are the bytes unchanged, DEFAULTBYTE and INIT-BY-TYPE included (`lower.rs cleared` untouched), and do IBM, GnuCOBOL and Hitachi programs with the section get no mark at all?
P3 Are the marks set at every activation in run and compiled: the first program of the run, a first call, an inner recursive call, a call after CANCEL, with storage used again from `spare`; and is the outer activation left alone?
P4 Does every statement which stores into the item take the mark (T1228's list and P17: receivers which are read first, SORT of a table, RETURN, ACCEPT on a screen, READ INTO, EXEC SQL INTO, EXEC CICS INTO, library routines, ADDRESS OF and a MOVE through a pointer)?
P5 Is CALL/INVOKE BY REFERENCE no use (the vendor examples nyj1742953333578, kpn1742952481535 give no warning), and do BY CONTENT and BY VALUE tell?
P6 Do CALL, STRING INTO and group receivers with these marks neither stop nor warn wrongly (k3, k4 stop today for ACCEPT marks; the new cause must not)?
P7 Do items with VALUE (own or of a group), object references, and REDEFINES or RENAMES over them get no mark; OCCURS with and without VALUE, DEPENDING ON?
P8 Is the warning once for each place with the same words and count in run and compiled, and is its text true for this cause (LOCAL-STORAGE, HRLHLHCPRO01U052, not READ or ACCEPT)?
P9 Does a program which carries no marks today and now does keep its results (MOVE of undefined bytes, `carries_marks`, a called program, `not_first`/`can_return`)?
P10 Does the design say the cost: what a program with the section now looks at for each operation, and how it is measured?
P11 Does the guide (en, zh, ja) say what is told, that DEFAULTBYTE does not reach the section, how to silence it (VALUE, INITIALIZE with its FILLER rule), that Java does not tell it yet, with tested examples; do three_ways and results_of_run list what differs?
