      $SET CASE
      * CALC の単体テスト
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY "mfunit.cpy".
           COPY ITEM REPLACING ==:P:== BY ==W==.
           COPY RESULT REPLACING ==:P:== BY ==W==.
       01 NO-VALUE PIC X(3).
       01 BIG-ORDER PIC S9(9) COMP VALUE 70000.
       01 BIG-BYTES REDEFINES BIG-ORDER PIC X(4).
       01 OWN-ORDER PIC S9(9) COMP-5 VALUE 70000.
       01 OWN-BYTES REDEFINES OWN-ORDER PIC X(4).
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY MFU-TC-PREFIX & "TaxIsRounded".
           MOVE 19 TO W-QTY.
           MOVE 3 TO W-PRICE.
           CALL "CALC" USING W-ITEM W-RESULT.
           IF W-AMOUNT NOT = 57 OR W-TAX NOT = 5
               GOBACK RETURNING 1
           END-IF.
           GOBACK RETURNING MFU-PASS-RETURN-CODE.
       ENTRY MFU-TC-PREFIX & "CompIsCut".
           MOVE 2500 TO W-QTY.
           MOVE 980 TO W-PRICE.
           CALL "CALC" USING W-ITEM W-RESULT.
           IF RETURN-CODE NOT = 2500 OR W-CUT NOT = 2500
               GOBACK RETURNING 1
           END-IF.
           IF W-FULL NOT = 10500 OR W-LIMIT NOT = "超過"
               GOBACK RETURNING 2
           END-IF.
           GOBACK RETURNING MFU-PASS-RETURN-CODE.
       ENTRY MFU-TC-PREFIX & "BytesOfBinary".
           IF BIG-BYTES NOT = X"00011170"
               GOBACK RETURNING 1
           END-IF.
           IF OWN-BYTES NOT = X"70110100"
               GOBACK RETURNING 2
           END-IF.
           GOBACK RETURNING MFU-PASS-RETURN-CODE.
       ENTRY MFU-TC-PREFIX & "NoValueIsLow".
           IF NO-VALUE NOT = LOW-VALUES
               GOBACK RETURNING 1
           END-IF.
           GOBACK RETURNING MFU-PASS-RETURN-CODE.
