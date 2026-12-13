      *> The character set descriptor area of HiRDB, except in 64-bit
      *> mode on UNIX.
      *> Comes with Cobaltite, for when there is no file for it.
      *> As in appendix E.2 of the HiRDB Version 10 UAP Development
      *> Guide. Use it with REPLACING 256 BY the number of variables.
       01 USQLCSNA.
          02 USQLCSNID    PIC X(8) VALUE 'SQLCSNA'.
          02 USQLCSNBC    PIC S9(9) COMP.
          02 USQLCVARN    PIC S9(4) COMP.
          02 USQLCVARD    PIC S9(4) COMP.
          02 USQLCSNN     PIC S9(4) COMP.
          02 USQLCSND     PIC S9(4) COMP.
          02 USQLCSNEX    PIC X(12).
          02 USQLCVAR     OCCURS 256 TIMES.
             03 USQLCSNX  PIC S9(4) COMP.
          02 USQLCSN      OCCURS 1 TIMES.
             03 USQLCSOL  PIC S9(4) COMP.
             03 USQLCSOC  PIC X(30).
             03 USQLCSNL  PIC S9(4) COMP.
             03 USQLCSNC  PIC X(30).
