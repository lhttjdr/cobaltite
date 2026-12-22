      * Literals keep the codes of the source (T0273): in Shift_JIS
      * the sign 'nearly equal' is X'8790' (NEC row 13) and X'81E0'
      * (JIS X 0208), and the kanji U+7E8A X'ED40' (NEC-selected IBM
      * extension) and X'FA5C' (IBM extension). Each literal keeps its
      * own (SOURCE-ENCODING GUID-8D8BB85B, HRLHLHDBCS0ZU902): VALUE,
      * MOVE, ALL, 88, comparison, 78, DISPLAY, WRITE, a literal
      * continued from column 72, COPY and COPY REPLACING.
      * Run and compiled the same, the bytes in two-codes-mf.bytes.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWOCODES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "TWOCODES.TXT"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       78 K VALUE 'Å‡'.
       01 V PIC X(4) VALUE 'áêÅ‡'.
       01 W PIC X(2).
           88 IS-NEC VALUE 'áê'.
           88 IS-JIS VALUE 'Å‡'.
       01 A PIC X(4).
       01 G PIC X(4) VALUE 'Ì@˙\'.
       01 C PIC X(50) VALUE 'AáêBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB
      -    'Å‡C'.
           COPY TWOCODE1.
           COPY TWOCODE2 REPLACING ==:V:== BY =='Å‡'==.
       PROCEDURE DIVISION.
           DISPLAY V
           DISPLAY 'Å‡'
           MOVE 'áê' TO W
           IF IS-NEC DISPLAY 'NEC' END-IF
           IF IS-JIS DISPLAY 'JIS' END-IF
           IF W = 'Å‡' DISPLAY 'SAME' ELSE DISPLAY 'DIFFERENT'
           END-IF
           MOVE ALL 'Å‡' TO A
           DISPLAY A
           DISPLAY K
           DISPLAY G
           DISPLAY C
           DISPLAY D
           DISPLAY E
           OPEN OUTPUT F
           WRITE R FROM 'áê˙\Ì@'
           CLOSE F
           STOP RUN.
