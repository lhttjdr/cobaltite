       IDENTIFICATION DIVISION.
       PROGRAM-ID. MESSAGES.
      * Native OO COBOL of Micro Focus: "errorMessage" of the
      * ExceptionManager of the class library in a compiled program,
      * which "looks in the file OOCOBOL.LNG" for a number below 10,000
      * (clexpt03 of the copy of Server Express 4.0 SP2): the messages
      * word for word those of oocobol.err of Personal COBOL for
      * Windows 1.1, and none for a number which it does not have, as
      * its exptnmgr.cbl gives; "querymessagefile", 0 for a file which
      * was not registered (clexpt05). 10000 ends the run, as the
      * messages from there on are in files which are not available.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           ExceptionManager IS CLASS "exptnmgr".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 LIBRARY-NAME PIC X(6) VALUE "mylibf".
       01 FILE-NAME PIC X(8) VALUE "err-file".
       PROCEDURE DIVISION.
           MOVE 1 TO N
           PERFORM UNTIL N > 3
               INVOKE ExceptionManager "errorMessage" USING N
                   RETURNING T
               INVOKE T "display"
               DISPLAY "|"
               ADD 1 TO N
           END-PERFORM
           MOVE 92 TO N
           INVOKE ExceptionManager "errorMessage" USING N RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           MOVE 0 TO N
           INVOKE ExceptionManager "errorMessage" USING N RETURNING T
           INVOKE T "size" RETURNING L
           DISPLAY L
           INVOKE ExceptionManager "querymessagefile" USING
               LIBRARY-NAME FILE-NAME RETURNING L
           DISPLAY L
           MOVE 10000 TO N
           INVOKE ExceptionManager "errorMessage" USING N RETURNING T
           STOP RUN.
