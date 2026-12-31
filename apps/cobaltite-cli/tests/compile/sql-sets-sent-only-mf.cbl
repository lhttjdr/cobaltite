      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLSENTSET.
      * An answer which sets an item where no parameter of the call gives
      * a value back is refused (iaq1742951816041 of Visual COBOL 12.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP-5 VALUE 4.
       01 IA PIC S9(4) COMP-5 VALUE 1.
       01 IB PIC S9(4) COMP-5 VALUE -1.
       PROCEDURE DIVISION.
           DISPLAY 'BEFORE'
           EXEC SQL CALL P(:N:IA, :N:IB IN) END-EXEC
           DISPLAY N IA IB
           STOP RUN.
