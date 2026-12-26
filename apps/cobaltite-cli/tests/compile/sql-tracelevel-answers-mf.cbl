      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TRACEANS.
      * T0637: with the answers of a description SET TRACELEVEL of
      * OpenESQL warns once that no trace is written, as with a
      * database (dkf1742952517148 of Visual COBOL 12.0), and SET
      * OPTION DATE changes what a PIC X host variable gets
      * (zao1742952516965 of Visual COBOL 12.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 D PIC X(10).
       PROCEDURE DIVISION.
           EXEC SQL SET TRACELEVEL 2 END-EXEC
           EXEC SQL SET TRACELEVEL 6 END-EXEC
           EXEC SQL SET OPTION DATE EUR END-EXEC
           EXEC SQL SELECT K INTO :D FROM T END-EXEC
           DISPLAY D
           STOP RUN.
