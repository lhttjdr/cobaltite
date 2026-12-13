      *> The Oracle communications area of Pro*COBOL. With COMP-5.
      *> Comes with Cobaltite, for when the file of Oracle is not there.
      *> Written after figure 8-3 of the Pro*COBOL Developer's Guide.
      *> The figure has PIC X(8) for ORASLNR. That is a mistake: it is a
      *> binary number in the text, and in the file of Oracle.
       01  ORACA.
           05  ORACAID                 PIC X(8).
           05  ORACABC                 PIC S9(9) COMP-5.
           05  ORACCHF                 PIC S9(9) COMP-5.
           05  ORADBGF                 PIC S9(9) COMP-5.
           05  ORAHCHF                 PIC S9(9) COMP-5.
           05  ORASTXTF                PIC S9(9) COMP-5.
           05  ORASTXT.
               49  ORASTXTL            PIC S9(4) COMP-5.
               49  ORASTXTC            PIC X(70).
           05  ORASFNM.
               49  ORASFNML            PIC S9(4) COMP-5.
               49  ORASFNMC            PIC X(70).
           05  ORASLNR                 PIC S9(9) COMP-5.
           05  ORAHOC                  PIC S9(9) COMP-5.
           05  ORAMOC                  PIC S9(9) COMP-5.
           05  ORACOC                  PIC S9(9) COMP-5.
           05  ORANOR                  PIC S9(9) COMP-5.
           05  ORANPR                  PIC S9(9) COMP-5.
           05  ORANEX                  PIC S9(9) COMP-5.
