      * COMP-1 and COMP-2 in arithmetic and comparisons with ARITHMETIC"MF",
      * point UAR001 of the registry of behaviour no manual settles
      * (HRLHLPDF603S005): accepted with --unspecified UAR001=unguaranteed,
      * the register of 40 digits with the exact value of the item, and a
      * receiver rounded to the nearest binary number (HRLHLHDPF60R). Run and the
      * compiled program alike, with the warning.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLOATS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 F COMP-2 VALUE 0.1.
       01 G COMP-1 VALUE 1.5.
       01 D COMP-2.
       01 N PIC 9(3)V9(4).
       01 I PIC 9.
       PROCEDURE DIVISION.
           COMPUTE N = G * 3 + 0.25 DISPLAY N.
           IF G > 1.4 DISPLAY 'GT' END-IF.
           IF F > 0.1 DISPLAY 'ABOVE'.
           ADD 1 TO G DISPLAY G.
           COMPUTE D = F * 3 DISPLAY D.
           COMPUTE D = 1 / 4 DISPLAY D.
           COMPUTE I = G * 3 DISPLAY I.
           EVALUATE G WHEN 2.5 DISPLAY 'TWO AND A HALF' END-EVALUATE.
           STOP RUN.
