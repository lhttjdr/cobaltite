      * 品目を行順編成ファイルから索引ファイルへ登録し、
      * コード順と名前順に一覧を書く。
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOAD.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ITEM-IN ASSIGN TO ITEMIN
               ORGANIZATION LINE SEQUENTIAL.
           SELECT ITEM-MASTER ASSIGN TO ITEMMST
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY M-CODE
               ALTERNATE RECORD KEY M-NAME WITH DUPLICATES
               FILE STATUS STAT.
           SELECT ITEM-LIST ASSIGN TO ITEMLST
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD ITEM-IN.
       01 I-ITEM.
          05 I-CODE PIC X(4).
          05 I-NAME PIC X(12).
          05 I-QTY PIC 9(5).
          05 I-PRICE PIC 9(7).
       FD ITEM-MASTER.
           COPY ITEM REPLACING ==:P:== BY ==M==.
       FD ITEM-LIST.
       01 LIST-LINE PIC X(40).
       WORKING-STORAGE SECTION.
       01 STAT PIC XX.
       01 AT-END PIC X VALUE "N".
       01 AREA-NOW PIC X(3).
       01 SHOWN-AMOUNT PIC Z(8)9.
       01 SHOWN-CODE PIC 9(4).
           COPY ITEM REPLACING ==:P:== BY ==W==.
           COPY RESULT REPLACING ==:P:== BY ==W==.
       PROCEDURE DIVISION.
           OPEN INPUT ITEM-IN OUTPUT ITEM-MASTER.
           PERFORM UNTIL AT-END = "Y"
               READ ITEM-IN
                   AT END MOVE "Y" TO AT-END
                   NOT AT END PERFORM 登録処理
               END-READ
           END-PERFORM.
           CLOSE ITEM-IN ITEM-MASTER.
           DISPLAY "LENGTH " W-LEN.
           OPEN I-O ITEM-MASTER OUTPUT ITEM-LIST.
           MOVE "A002" TO M-CODE.
           READ ITEM-MASTER.
           SET M-STOPPED TO TRUE.
           REWRITE M-ITEM.
           MOVE "A002" TO M-CODE.
           START ITEM-MASTER KEY IS NOT LESS THAN M-CODE.
           PERFORM 表示処理.
           MOVE LOW-VALUES TO M-NAME.
           START ITEM-MASTER KEY IS NOT LESS THAN M-NAME.
           PERFORM 表示処理.
           CLOSE ITEM-MASTER ITEM-LIST.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       登録処理.
           MOVE I-CODE TO W-CODE.
           MOVE I-NAME TO W-NAME.
           MOVE I-QTY TO W-QTY.
           MOVE I-PRICE TO W-PRICE.
           SET W-VALID TO TRUE.
           CALL "CALC" USING W-ITEM W-RESULT.
           MOVE RETURN-CODE TO SHOWN-CODE.
           MOVE W-ITEM TO M-ITEM.
           WRITE M-ITEM
               INVALID KEY DISPLAY W-CODE " " STAT " 重複"
               NOT INVALID KEY PERFORM 結果表示
           END-WRITE.
       結果表示.
      * FDCLEAR"1" と DEFAULTBYTE"0": WRITE の後は X"00"
           IF M-ITEM = LOW-VALUES
               MOVE "LOW" TO AREA-NOW
           ELSE
               MOVE "OLD" TO AREA-NOW
           END-IF.
           MOVE W-AMOUNT TO SHOWN-AMOUNT.
           DISPLAY W-CODE " " W-NAME SHOWN-AMOUNT " " W-TAX " "
               W-CUT " " W-FULL " " W-LIMIT " " SHOWN-CODE " "
               AREA-NOW.
       表示処理.
           MOVE "N" TO AT-END.
           PERFORM UNTIL AT-END = "Y"
               READ ITEM-MASTER NEXT
                   AT END MOVE "Y" TO AT-END
                   NOT AT END PERFORM 一行出力
               END-READ
           END-PERFORM.
       一行出力.
      * 前の WRITE で X"00" になっているので、空白を入れてから。
           MOVE SPACES TO LIST-LINE.
           STRING M-CODE DELIMITED BY SIZE
               " " DELIMITED BY SIZE
               M-NAME DELIMITED BY SPACE
               " " DELIMITED BY SIZE
               M-STATE DELIMITED BY SIZE
               INTO LIST-LINE.
           WRITE LIST-LINE.
