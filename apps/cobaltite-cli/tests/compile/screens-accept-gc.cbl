      * ACCEPT on the screen by the rules of GnuCOBOL, with the keys of
      * the description. The statements are cases of the groups s, n
      * and e, h and x of tools/screens/cases.txt which type: the keys
      * which edit, the clauses of ACCEPT, numbers, CRT STATUS and
      * CURSOR IS, and an ACCEPT without a place once the screen is
      * used. The bars of the cases, which stop to look at the screen,
      * are left out of the keys.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TYPED.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CRT STATUS IS ST
           CURSOR IS P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE 'vwxyz'.
       01 N PIC 9(5) VALUE 12345.
       01 ST PIC 9(4).
       01 K PIC 9(4).
       01 P PIC 9(4) VALUE 0205.
       PROCEDURE DIVISION.
      * s2
           ACCEPT A AT 0203. DISPLAY '[' A ']' ST P UPON SYSERR.
      * s5
           MOVE 'vw' TO A.
           ACCEPT A AT 0303 WITH UPDATE. DISPLAY '[' A ']' UPON SYSERR.
      * s9, s10, s12
           MOVE 'vwxyz' TO A.
           ACCEPT A AT 0403 WITH REQUIRED.
           DISPLAY '[' A ']' UPON SYSERR.
           ACCEPT A AT 0503 WITH FULL. DISPLAY '[' A ']' UPON SYSERR.
           ACCEPT A AT 0603 WITH PROMPT CHARACTER IS '*'.
           DISPLAY '[' A ']' UPON SYSERR.
      * s14, s15
           ACCEPT A AT 0703 WITH LOWER HIGHLIGHT FOREGROUND-COLOR 3.
           DISPLAY '[' A ']' UPON SYSERR.
           ACCEPT A AT 0803 WITH SIZE 3. DISPLAY '[' A ']' UPON SYSERR.
      * n9
           ACCEPT N AT 0903. DISPLAY '[' N ']' UPON SYSERR.
      * e10: BackTab ends it, as CRT STATUS and ESCAPE KEY tell.
           ACCEPT A AT 1003. ACCEPT K FROM ESCAPE KEY.
           DISPLAY '[' A ']' ST K UPON SYSERR.
      * h1: CURSOR IS where the cursor starts and ends.
           MOVE 'vwxyz' TO A.
           ACCEPT A AT 0203 UPDATE. DISPLAY '[' A ']' P UPON SYSERR.
      * x10, s18
           DISPLAY 'abcdef' AT 1201. ACCEPT A AT 1205.
           DISPLAY 'z' AT 0000.
           DISPLAY 'x' AT 1304. ACCEPT A. DISPLAY '[' A ']' UPON SYSERR.
           STOP RUN.
