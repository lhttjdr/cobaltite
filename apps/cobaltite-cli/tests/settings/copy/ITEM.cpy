      * 品目の記録。:P: を各プログラムの接頭語に置き換える。
       01 :P:-ITEM.
          05 :P:-CODE PIC X(4).
          05 :P:-NAME PIC X(12).
          05 :P:-QTY PIC S9(5) COMP.
          05 :P:-PRICE PIC S9(7) COMP-3.
          05 :P:-AMOUNT PIC S9(9) COMP-3.
          05 :P:-STATE PIC X(4).
             88 :P:-VALID VALUE "有効".
             88 :P:-STOPPED VALUE "停止".
