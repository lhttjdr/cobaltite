      * SPACEFILL=OFF in the file handler configuration file, which is
      * taken only with its default, ON (HRFLRHEXFH1Z): the run is
      * refused before its first statement; Striping=OFF, its default in
      * any case, is taken (BKFHFHCNFGS008); compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTFHOPT.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           STOP RUN.
