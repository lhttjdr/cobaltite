      $SET DEFAULTCALLS"1024"
      * The call convention 1024 (HHMXCHMIXL19), by DEFAULTCALLS
      * (HRCDRHCDIR2M): the item of RETURNING is the first parameter.
      * By a literal, a name in an item, a procedure pointer, an
      * entry point, and with a named convention (HRLHLHPDF205).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN1024.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 0 IS STD
           CALL-CONVENTION 1024 IS RMCALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC 9(5) VALUE 11.
       01 A PIC 9(3) VALUE 7.
       01 N PIC 9(3).
       01 NAM PIC X(8) VALUE 'SUB1024'.
       01 P PROCEDURE-POINTER.
       01 G.
         05 G1 PIC 9(3) VALUE 12.
         05 G2 PIC 9(3) VALUE 345.
       01 K PIC S9(5) COMP-3 VALUE -5.
       01 S PIC S9(9) COMP-5 VALUE 1.
       PROCEDURE DIVISION.
           MOVE 3 TO RETURN-CODE
           CALL 'SUB1024' USING A RETURNING R
           PERFORM SHOW-IT
           CALL NAM USING A GIVING R
           PERFORM SHOW-IT
           SET P TO ENTRY 'SUB1024'
           CALL P USING A RETURNING R
           PERFORM SHOW-IT
           CALL RMCALL 'SUB1024' USING A RETURNING R
           PERFORM SHOW-IT
           CALL 'PACKED1024' RETURNING K
           MOVE K TO N
           DISPLAY N
      * What comes after the item in its record can be used.
           CALL 'LONG1024' RETURNING G1
           DISPLAY G
           CALL STD 'STD0' RETURNING S
           MOVE S TO N
           DISPLAY N
           CALL 'ENT1024'
           MOVE 'ENT1024' TO NAM
           CALL NAM
           CALL 'NOTHING' USING R
               ON EXCEPTION DISPLAY 'not there'
           END-CALL
           STOP RUN.
       SHOW-IT.
           MOVE RETURN-CODE TO N
           DISPLAY R ' ' A ' ' N
           MOVE 11 TO R.
       END PROGRAM MAIN1024.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB1024.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LR PIC 9(5).
       01 LA PIC 9(3).
       PROCEDURE DIVISION USING LA RETURNING LR.
           DISPLAY LR ' ' LA
           MOVE 22 TO LR
           ADD 1 TO LA
           MOVE 9 TO RETURN-CODE
           GOBACK.
       END PROGRAM SUB1024.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PACKED1024.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LK PIC S9(5) COMP-3.
       PROCEDURE DIVISION RETURNING LK.
           SUBTRACT 1 FROM LK
           GOBACK.
           ENTRY 'ENT1024'.
           DISPLAY 'entry'
           GOBACK.
       END PROGRAM PACKED1024.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONG1024.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LG PIC 9(6).
       PROCEDURE DIVISION RETURNING LG.
           DISPLAY LG
           MOVE 678901 TO LG
           GOBACK.
       END PROGRAM LONG1024.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STD0.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 0 IS STD.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION STD RETURNING L.
           MOVE 42 TO L
           GOBACK.
       END PROGRAM STD0.
