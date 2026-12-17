       IDENTIFICATION DIVISION.
       PROGRAM-ID. EVENTS.
      * Native OO COBOL of Micro Focus: event of the class library in a
      * compiled program (clevnt00 of the copy of Server Express 4.0
      * SP2). "withObjectEventId" (clevnt05), "getId" (clevnt02),
      * "getObject" (clevnt03) and "setId" (clevnt04), with an object
      * and with null, and "finalize" of Base (clbase0u). "new" ends
      * the run, as the pages tell the object and id of an event only
      * when "withObjectEventId" makes it.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Event IS CLASS "event".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E OBJECT REFERENCE.
       01 F OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N OBJECT REFERENCE.
       01 K PIC 9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 X PIC X(6) VALUE "banana".
       PROCEDURE DIVISION.
           MOVE 6 TO L
           INVOKE CharacterArray "withLengthValue" USING L X
               RETURNING S
           MOVE 42 TO K
           INVOKE Event "withObjectEventId" USING S K RETURNING E
           INVOKE E "getId" RETURNING K
           DISPLAY K
           INVOKE E "getObject" RETURNING T
           IF T = S
               DISPLAY "same"
           END-IF
           INVOKE T "display"
           DISPLAY "|"
           MOVE 9 TO K
           INVOKE E "setId" USING K
           MOVE 0 TO K
           INVOKE E "getId" RETURNING K
           DISPLAY K
           INVOKE Event "withObjectEventId" USING N K RETURNING F
           INVOKE F "getObject" RETURNING T
           IF T = NULL
               DISPLAY "null"
           END-IF
           INVOKE E "finalize" RETURNING E
           IF E = NULL
               DISPLAY "gone"
           END-IF
           INVOKE Event "new" RETURNING E
           STOP RUN.
