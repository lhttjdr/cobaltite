       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSINCH.
      * Items of an ANSI descriptor without DATA and with
      * NATIONAL_CHARACTER 2 keep a value from the database in
      * characters: LENGTH is "In characters for NCHAR", and so are
      * RETURNED_LENGTH and the INDICATOR of a cut value (Pro*COBOL
      * Programmer's Guide 10.2, 10-12, 4-20). Four characters of
      * three bytes in AL32UTF8, the set of NLS_LANG and of the
      * database (ansinchar.database), in an NVARCHAR2 column (1, 2)
      * and a VARCHAR2 column (3, 4), whose bytes come as they are:
      * LENGTH 3 cuts them to three characters, INDICATOR 4, and
      * LENGTH 4 takes them whole. The items are set, not described:
      * JDBC has no OCTET_LENGTH (ansinat.cbl). The same with the
      * answers of ansinchar.toml (T0561).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 DYN PIC X(60) VALUE
           "SELECT N, N, V, V FROM CBL_ANC".
       01 T1 PIC S9(9) COMP VALUE 1.
       01 L3 PIC S9(9) COMP VALUE 3.
       01 L4 PIC S9(9) COMP VALUE 4.
       01 NAT PIC S9(9) COMP VALUE 2.
       01 J PIC S9(9) COMP.
       01 X PIC X(12).
       01 IND PIC S9(4) COMP.
       01 RL PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_ANC';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_ANC (N NVARCHAR2(10),
             V VARCHAR2(30)) END-EXEC.
           EXEC SQL INSERT INTO CBL_ANC VALUES (
             UNISTR('\3042\3044\3046\3048'),
             UNISTR('\3042\3044\3046\3048')) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL PREPARE S1 FROM :DYN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' COUNT = 4 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 TYPE = :T1,
             LENGTH = :L3, NATIONAL_CHARACTER = :NAT END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T1,
             LENGTH = :L4, NATIONAL_CHARACTER = :NAT END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 3 TYPE = :T1,
             LENGTH = :L3, NATIONAL_CHARACTER = :NAT END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 4 TYPE = :T1,
             LENGTH = :L4, NATIONAL_CHARACTER = :NAT END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'out' END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "SQLWARN1 " SQLWARN1.
           PERFORM SHOW-ITEM VARYING J FROM 1 BY 1 UNTIL J > 4.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2
             :RL = RETURNED_LENGTH END-EXEC.
           MOVE RL TO SHOWN-N.
           DISPLAY "RETURNED 2" SHOWN-N.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 4
             :RL = RETURNED_LENGTH END-EXEC.
           MOVE RL TO SHOWN-N.
           DISPLAY "RETURNED 4" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL DROP TABLE CBL_ANC END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-ITEM.
           MOVE ALL "*" TO X.
           EXEC SQL GET DESCRIPTOR 'out' VALUE :J
             :X = DATA, :IND = INDICATOR END-EXEC.
           MOVE IND TO SHOWN-N.
           EVALUATE TRUE
             WHEN X = X"E38182E38184E38186202020"
               DISPLAY "THREE CHARACTERS" SHOWN-N
             WHEN X = X"E38182E38184E38186E38188"
               DISPLAY "FOUR CHARACTERS" SHOWN-N
             WHEN OTHER
               DISPLAY "OTHER" SHOWN-N
           END-EVALUATE.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
