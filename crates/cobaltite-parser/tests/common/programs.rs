//! Small programs with much of what makes COBOL hard to read.

/// All that the preprocessing does, and what depends on it.
pub const PREPROCESSED: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHANGED.
       AUTHOR. SOMEBODY, WHO IS
           HARD TO NAME.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           DECIMAL-POINT IS COMMA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SOME END-EXEC.
       01  A                            PIC 9(3)V99 VALUE 1,5.
       01  B                            PIC X(80) VALUE 'A TEXT WHICH GOES
      -    ' ON'.
           COPY MANY REPLACING ==:TAG:== BY ==WS==.
       01  OWN-RECORD.
           COPY SOME.
           05  LAST-ITEM                PIC Z.ZZ9,99.
           COPY MANY REPLACING ==:TAG:== BY ==OTHER==.
       77  C                            PIC 9.
\tEJECT
       PROCEDURE DIVISION.
           MOVE 1 TO A.
       FIRST-PART SECTION.
       P-1.
           IF A = 1 DISPLAY 'ONE', B, ELSE NEXT SENTENCE.
           MOVE WS-NAME TO OTHER-NAME.
           REPLACE ==XX== BY ==A, B== ==(YY)== BY ==C==.
           DISPLAY XX. DISPLAY XX UPON CONSOLE.
           MOVE (YY) TO C
           MOVE FUNCTION MAX (1, 2, C) TO C.
           PERFORM P-2 2 TIMES
           .
       P-2.
           REPLACE OFF.
           COPY SOME REPLACING ==05 SOME-ITEM PIC X(3)== BY ==DISPLAY A==
               ==05 SOME-OTHER PIC 9(3)== BY ==DISPLAY B==.
           EVALUATE TRUE WHEN A = 1 ADD 1 TO A WHEN OTHER
               PERFORM UNTIL A > 10 ADD 1 TO A END-PERFORM
           END-EVALUATE.
      $IF A DEFINED
           DISPLAY 'DEFINED'.
      $ELSE
           DISPLAY 'NOT DEFINED'.
      $END
       LAST-PART SECTION.
       P-3.
           MOVE 'SOME
      -    ' MORE' TO B.                                                ABCDEFGH
           EXEC CICS SEND TEXT FROM(B) LENGTH(80) END-EXEC
           STOP RUN.
       END PROGRAM CHANGED.
";

/// In free format, mostly.
pub const FREE: &str = "identification division.
program-id. changed.
data division.
working-storage section.
01 a pic 9(3). *> A number.
01 b. 05 c pic x. 88 d value 'y'. 05 e pic x(5) value 'it''s'.
procedure division.
main.
    move 1 to a. if d display 'a' else display \"b\" end-if.
    >>source format is fixed
       P-2.
           MOVE 2 TO A.
      * A comment.
       >>SOURCE FORMAT IS FREE
    perform main. *> Again.
p-3.
    call 'x' using by reference a, b on exception display 'no' end-call
    stop run.
";
