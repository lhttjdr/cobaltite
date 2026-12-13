      *> The SQL descriptor area of HiRDB, in 64-bit mode on
      *> UNIX.
      *> Comes with Cobaltite, for when there is no file for it.
      *> As in appendix B.2 of the HiRDB Version 10 UAP Development
      *> Guide. Use it with REPLACING 256 BY the number of variables.
       01 USQLDA.
          02 USQLDAID           PIC X(8) VALUE 'SQLDA'.
          02 USQLDABC           PIC S9(18) COMP.
          02 USQLN              PIC S9(4) COMP.
          02 USQLD              PIC S9(4) COMP.
          02 FILLER             PIC X(4).
          02 USQLVAR            OCCURS 256 TIMES.
             03 USQLTYPE        PIC S9(4) COMP.
             03 FILLER          REDEFINES USQLTYPE.
                04 USQLDIM      PIC X(1).
                04 USQLCOD      PIC X(1).
             03 USQLXDIM        PIC S9(4) COMP VALUE IS 1.
             03 USQLATTR.
                04 USQLLEN      PIC S9(4) COMP.
                04 FILLER       REDEFINES USQLLEN.
                   05 USQLPRCSN PIC X(1).
                   05 USQLSCALE PIC X(1).
                04 USQLSYS      PIC S9(4) COMP.
             03 FILLER          REDEFINES USQLATTR.
                04 USQLLOBLEN   PIC S9(9) COMP.
             03 USQLDATA        USAGE IS ADDRESS.
             03 USQLIND         USAGE IS ADDRESS.
