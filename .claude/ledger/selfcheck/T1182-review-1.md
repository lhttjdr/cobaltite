# T1182 design (4b9de3779), review 1: both parts RETURN; decisions of the PM in bold
Merge T1141 0398a602c first.
**A rule for all points here: refused only where the result is not certain. A program whose result every reading gives goes on.**
CICS
C1 CDL-011 (SESSIONERR "the others X'00'"): APR p. 895 note 2, figure 6 (p. 899) has 08 or 0C xx. Same question as SYSIDERR (commands.rs:126 refuses a program that uses EIBRCODE): **same answer**; SYSBUSY for ALLOCATE (figure 7) too.
C2 NOTFND inside a browse: CICS/MVS 2.1.2 p. 95: "you must include a RESETBR command to reset, or an ENDBR command to terminate, the browse." Decide CDL-145 with it (**the older manual counts, as CICS TS is silent**); rows for READNEXT and READPREV after NOTFND on a file that is not empty, key unchanged and changed. A stop only where the page forbids going on; what today's programs see is told.
C3 UCI055 (GTEQ in an ESDS browse): **only where no record begins at the address: with a record there GTEQ and EQUAL give the same, it goes on; address 0 likewise.** UCI053 as it is.
C4 docs/execution/cics.md:368 (EIBRSRCE) in the list of texts to change.
C5 CDL-002, 011 to 013: `run` = yes means seen by hand.
DL/I
D1 UDL005 (F with L): **only for `here`;** with `last` and with `first` the result is certain. DLI-146.
D2 P or SETPARENT with a GE below its level: parentage stays (IMS13 p. 222); today GNP gives GP: a row and the guide.
D3 DLI-151: L overrides FIRST at HDAM, PHDAM roots and dependents only (p. 28); decide HIDAM, PHIDAM, HISAM, DEDB roots.
D4 GNP with an SSA at or above the parent: IMS13 p. 19, "satisfied by the current position at that level", else GE: name it, a row (CUST(=002) NOTE, CUST(=001) NOTE).
D5 Self-check line on Tree::new.
Web search for UCI053, UCI055, UDL005: a researcher does it now, its result comes to you.
HDAM order: task T1229.
