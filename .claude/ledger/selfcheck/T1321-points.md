# T1321, S1: review points (feasibility-checker, 2026-12-31; study section 9)

P1 Is the condition ("each entry starts anew") one function, used for `Based::unlinked` and, if the PM puts them in, for RETURN-CODE and SORT-RETURN (Xrrec, Xrthr: `R 0007 S 0006` today, 0 and 0 by Enterprise COBOL 6.4 LR p. 18)? If they are left out, which task has them, and does no sentence of design and guide say that the registers of these programs are right?
P2 Does the condition ask for IBM (`Pointers::Ibm`), so that Micro Focus with STICKY-LINKAGE (Mplain, CALLS-950, 951, 994) and GnuCOBOL do not change? Is a row red when that part is dropped?
P3 `CBL THREAD` then `NOTHREAD` (Xnothr) keeps the address; THREAD from the project file or command line acts as in the source. Is THREAD out of `IBM_WITHOUT_EFFECT`, and in the dump of the settings?
P4 Two PERFORMs of one entry (Xperf), SET at each entry (Xeach), and a pointer in WORKING-STORAGE that brings the address back at the second entry (Xptr) run as today: status 0, in run, compiled and Java?
P5 The record without a test of NULL (Irecbare): the second entry ends with status 3 and "A is used, but it has no address", in all three ways with the same words, after the output of the first call?
P6 REDEFINES of the record (Ired), ALLOCATE (Ialloc), LOCAL-STORAGE (Irecls), an address in the own WORKING-STORAGE (Iownrec), GLOBAL with a contained program (Iglob, Inrec, refused by p. 102 but run today): a row each or the reason?
P7 A parameter with SET ADDRESS OF it in a RECURSIVE program (Iparam) still has the address of its argument at each call; a parameter the call leaves out is not changed by this task?
P8 Methods: only `run` and the graph have them (compiled and Java refuse the classes). Do the rows say so, and is there none with "yes" for compiled or Java? A method with a BY VALUE parameter whose address is set is T1328: is it not touched, and not claimed right?
P9 A recursive CALL or INVOKE while the first is active, with addresses (Iactive, Xmself), is refused as today, before the pointer of the outer one is changed?
P10 Graph: `keeps_link` (`graph/src/again.rs:100`) for RECURSIVE, THREAD and a method: no REACHES from the SET of the first call into the second, but the one within a call stays; Iplain, CANCEL and INITIAL do not change. By `is_recursive` of one place, not a third search for the word?
P11 Java: on the tree with T1135 as merged, does every IBM program of `a/` which Java runs today still run? Is the refusal at `java/src/lib.rs:677`, whose words name Micro Focus, never met by an IBM program?
P12 CALLS-1925 and the two IBM lines of `design/calls.md` (270, 271): is "after CANCEL" corrected to: a dynamic CALL starts anew (Idyn, Iitem), after a static CALL the CANCEL does nothing (Icanc, LR p. 327), each with a row that ran?
P13 Guide in en, zh, ja: THREAD first, as sites set it for all programs; the message, and the remedy (SET at each entry, or pass the record), tried as written?
