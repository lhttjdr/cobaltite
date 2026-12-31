       IDENTIFICATION DIVISION.
       PROGRAM-ID. COERCM.
      * MOVE of the pointer from ADDRESS EIB to ADDRESS OF a record
      * (HRLHLHPDFA02 of Enterprise Developer 2.1), with a coercion too
      * (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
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
           MOVE PE TO ADDRESS OF MY-EIB
           DISPLAY MY-TRNID
           MOVE PE AS KIND2 TO ADDRESS OF OTHER
           MOVE O-TRNID TO W
           DISPLAY W
           EXEC CICS RETURN END-EXEC.
