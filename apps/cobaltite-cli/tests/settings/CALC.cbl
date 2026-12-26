      * 金額計算。TRUNC、IBMCOMP、RTNCODE-SIZE"2" の下での
      * COMP と COMP-5 の違いを結果に残す。
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WORK-CUT PIC S9(4) COMP.
       01 WORK-FULL PIC S9(4) COMP-5.
       01 SYNC-GROUP.
          05 FILLER PIC X.
          05 FILLER PIC S9(5) COMP SYNC.
       LINKAGE SECTION.
           COPY ITEM REPLACING ==:P:== BY ==L==.
           COPY RESULT REPLACING ==:P:== BY ==L==.
       PROCEDURE DIVISION USING L-ITEM L-RESULT.
           COMPUTE L-AMOUNT = L-QTY * L-PRICE.
           COMPUTE L-TAX ROUNDED = L-AMOUNT * 0.08.
      * COMP は 4 桁で切り捨て、COMP-5 はバイトに入る値を保つ。
           COMPUTE WORK-CUT = L-QTY * 5.
           MOVE WORK-CUT TO L-CUT.
           COMPUTE WORK-FULL = L-QTY + 8000.
           MOVE WORK-FULL TO L-FULL.
      * ON SIZE ERROR があれば COMP-5 も桁数で判定する。
           COMPUTE WORK-FULL = L-QTY + 8000
               ON SIZE ERROR MOVE "超過" TO L-LIMIT
               NOT ON SIZE ERROR MOVE "範囲" TO L-LIMIT
           END-COMPUTE.
           MOVE LENGTH OF SYNC-GROUP TO L-LEN.
           COMPUTE RETURN-CODE = L-QTY + 10000.
           GOBACK.
