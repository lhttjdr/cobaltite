       IDENTIFICATION DIVISION.
       PROGRAM-ID. COERC.
      * A coercion behind the pointer from ADDRESS EIB, with a typedef
      * called TYPE2 and one called KIND2 (USAGE,
      * orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TYPE2 TYPEDEF PIC X(12).
       01 KIND2 TYPEDEF PIC X(12).
       01 PE POINTER.
       01 W PIC X(4).
       LINKAGE SECTION.
       01 MY-EIB.
          05 FILLER PIC X(8).
          05 MY-TRNID PIC X(4).
       01 OTHER.
          05 FILLER PIC X(8).
          05 O-TRNID PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ADDRESS EIB(PE) END-EXEC
           SET ADDRESS OF MY-EIB TO PE AS TYPE2
           DISPLAY MY-TRNID
           SET ADDRESS OF OTHER TO PE AS KIND2
           MOVE O-TRNID TO W
           DISPLAY W
           EXEC CICS RETURN END-EXEC.
