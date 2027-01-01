# Micro Focus のユーザー関数

ソースが `FUNCTION-ID` で定義する関数は、それを参照するプログラムと同じソースにあり、そのプログラムより前にあれば、`run` でもコンパイルしたプログラムでも動きます。Java はそのようなソースを拒否します。

関連：[文字列と関数](strings-functions.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [すべての文書](../README.md)

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00042
```

- **定義：** 見出しには `RETURNING` と `LINKAGE` の項目が必要です（HRLHLHDPF602）。`GOBACK`、`EXIT FUNCTION`、最後の文のどれかで関数は終わり、プログラムは返却項目の値を受け取ります（HRLHLHPDF907）。
- **引数：** パラメーターと同じ記述の項目は参照で渡ります。関数が変えた内容は、プログラムでも変わります。リテラル、式、定数は写しで渡り、写しは `COMPUTE` または `MOVE` と同じように値を受け取ります（HRLHLHPDF620S005）。
- **状態：** `WORKING-STORAGE` の値は、ある参照から次の参照まで残ります（HRLHLHCPRO01U052）。

## 名前は REPOSITORY に必要です

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
ADDUP is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION ADDUP. in the environment division
```

- **対処：** 最初の例にある段落 `REPOSITORY. FUNCTION ADDUP.` を、その関数を参照するプログラムごとに書きます。内側のプログラムには要りません。
- **`DIALECT"ENTCOBOL"` では**、語を付けた参照 `FUNCTION ADDUP (X 30)` にこの段落は要りません（Visual COBOL 12.0 の `qve1742953075164`）。組み込み関数と同じ名前の関数には、そこでも必要です。
- **プログラムより後ろにある定義** は拒否します。前に移してください（HRLHLHPDF206）。
- **パラメーターと記述が違う項目** は拒否します。`PIC 9(5)` に対する `PIC 9(4)` などです（HRLHLHPDF620S004）。両方が数字なら `(X + 0)` のような式を渡し、そうでなければパラメーターと同じ記述の項目に `MOVE` してください。`BINARY-LONG` と `PIC S9(9) COMP-5` は別の記述で、`BINARY-LONG` と `BINARY-LONG SIGNED` は同じ記述です。

## どのページも決めていない点

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    IF KIND = "A" MOVE 100 TO R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0100
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)
```

| コード | 内容 | 対処 |
| --- | --- | --- |
| `UCA081` | 関数が値を与えていない結果を使った | すべての分岐で返却項目に値を与えます。`--unspecified UCA081=unguaranteed` は、数字ならゼロ、ほかは空白とし、警告を出します |
| `UCA079` | 関数の名前に対する `CALL` または `CANCEL` | 関数を参照してください。受け入れるレベルはありません |
| `UCA080` | 同じ名前のプログラムと関数 | どちらかの名前を変えてください。受け入れるレベルはありません |
| `UCA067` | 二つのパラメーター、またはパラメーターと返却項目が一つの記憶域を共有する | [引数ごとに自分の記憶域を与える](#二つの記憶域の参照)か、その点を受け入れる |

レベルの設定は[マニュアルが決めていない動作](../unspecified-behaviour.md)にあります。

### 二つの記憶域の参照

関数の `USING` が項目とそれを再定義する項目を名指すとき、またはパラメーターが返却項目を再定義するとき、ヘッダーは使えます（HRLHLHDPF602）。参照が二つの名前に二つの記憶域を与えるときは、`CALL` と同じく点 `UCA067` を問います（[calls](calls.md#1-つのパラメーターに-2-つの引数)）：参照は実行の前に拒否されます。`--unspecified UCA067=unguaranteed` では各名前に自分の引数があり警告が出て、コンパイルしたプログラムは書き出す前にそのレベルを拒否します。両方に同じ項目を渡すか、最後のパラメーターを省けば記憶域は一つで、実行されます。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. DIFF.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC X(4).
01 B REDEFINES A PIC X(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING R.
    MOVE 1 TO R.
    GOBACK.
END FUNCTION DIFF.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION DIFF.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(4) VALUE "abcd".
01 Y PIC X(4) VALUE "efgh".
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE DIFF (X Y) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported: A and B, which have the same storage, are both after USING of DIFF, and the reference to DIFF gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA067 …
```

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. DIFF.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC X(4).
01 B REDEFINES A PIC X(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING R.
    MOVE 1 TO R.
    GOBACK.
END FUNCTION DIFF.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION DIFF.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(4) VALUE "abcd".
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE DIFF (X X) TO Z.
    DISPLAY Z X.
    MOVE DIFF (X) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0001abcd
0001
```

## パラメーターの一部

パラメーターまたは返却項目の一部（`P (1:N)` や `R (1:4)` など）が使えます。パラメーターのより長い再定義、およびパラメーターの記憶域にあって添字が検査されない表も使えます。パラメーターを離れうる関数は、引数を含むレベル 01 のレコード全体に及びます。そのレコードで引数の隣にある項目は実行の前に拒否されます（HRLHLHEXAM04）。メッセージは `the function F can change the operand B beside it` で、回避策は前の文で結果を項目に `MOVE` することです。関数の中の `SSRANGE"2"` は、項目を越える部分で従来どおり実行を終わらせます（HRCDRHCDIR6Q）。

```cobol
$SET SSRANGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE ALL "*" TO P (1:N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
**c
P(1:4) is not within its 3 characters
```

`SSRANGE"2"` がなければその部分は使え、パラメーターの後ろのバイトは引数の周りのレコードのものになります。参照の隣にある項目は実行の前に拒否されます。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PUT9.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X.
01 N PIC 9.
01 R PIC 9(4).
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "z9" TO P (1:N).
    MOVE 1 TO R.
    GOBACK.
END FUNCTION PUT9.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PUT9.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X VALUE "a".
   05 B PIC 9 VALUE 2.
01 N PIC 9 VALUE 2.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = B + PUT9 (A N).
    DISPLAY Z A B.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function PUT9 can change the operand B beside it; MOVE its result to an item in a statement before, and use the item
```

前の文で結果を項目に `MOVE` すれば、参照は実行されます。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PUT9.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X.
01 N PIC 9.
01 R PIC 9(4).
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "z9" TO P (1:N).
    MOVE 1 TO R.
    GOBACK.
END FUNCTION PUT9.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PUT9.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X VALUE "a".
   05 B PIC 9 VALUE 2.
01 N PIC 9 VALUE 2.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PUT9 (A N) TO Z.
    DISPLAY Z A B.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0001z9
```

3.0 より前は、パラメーターの後ろの文字に届く方法は、その上に表 `01 V REDEFINES P. 05 C PIC X OCCURS n.` を置き `C (I)` を使うことでした（HRCDRHCDIR1H）。これも使え、添字はほかの表と同じく実行時に検査されます。拒否される隣の項目を避ける方法ではなくなりました。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 V REDEFINES P.
   05 C PIC X OCCURS 3.
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "*" TO C (N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
a*c
a subscript of C is 4, and has to be from 1 to 3
```

以前動いていたプログラムは止まりません。これらの形と、形同士が一つの記憶域を共有するヘッダーは、以前は実行の前に拒否されていました。`check`、`lint` とグラフでは、パラメーターを離れうる関数は要約に `can_leave` を、自分の文に `linkage-memory` を表示します。呼び出し側の注記は従来のままです。

## プログラムを呼び出す関数

関数の中の `CALL` は、プログラムの中と同じように、どの書き方でも使えます（HRLHLHPDF804）。呼び出されたプログラムは、参照で渡されたものの記憶域を受け取ります。関数自身の項目、パラメーター、または返却項目です。返却項目は、先に値を持っている必要があります。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING KIND R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING KIND AMOUNT.
    EVALUATE KIND
        WHEN "A" MOVE 100 TO AMOUNT
        WHEN "B" MOVE 250 TO AMOUNT
    END-EVALUATE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
0100
0250
```

次の 5 種類のプログラムは、それぞれのメッセージで止まります。

| 影響を受けるプログラム | メッセージ | 書き方 |
| --- | --- | --- |
| 参照の横に項目かレジスタがあり、呼び出されたプログラムがそれを変えることができる（[どれか](#呼び出されたプログラムが変えることのできるもの)） | `the function F can change the operand E beside it`、`can change the receiver E, which is an operand too`、`can change E, which tells where the receiver T (E) is`。実行の前 | 前の文で結果を項目に `MOVE` する |
| 参照の後でプログラムの `RETURN-CODE` を見て、[関数がその `CALL` から別の値を得ている](#関数の後の-return-code) | `RETURN-CODE is used after the function F, …`。見る所で | 関数の中で `CALL … GIVING` に項目を書く |
| 呼び出されたプログラムが、関数が戻る前にその関数をまた参照する | `not supported yet: the function F is activated again by S before it came back; write it as a loop`。2 回目の参照で | ループにする |
| 返却項目を、値を持つ前に渡す | `the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)`。`CALL` で | `CALL` の前に `MOVE 0 TO R` または `MOVE SPACES TO R` を書く |
| `ADDRESS OF P` または `RETURN-CODE` | 関数は `has ADDRESS OF`、`uses RETURN-CODE`。実行の前 | 代わりに `WORKING-STORAGE` の項目を使う |

### 呼び出されたプログラムが変えることのできるもの

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    COMPUTE Z = FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
not supported yet: the function PRICE can change the operand FEE beside it; MOVE its result to an item in a statement before, and use the item
```

文が `FEE` の値を関数の前に取るのか後に取るのかは、どのページにも書かれていません。`TARIFF` は前に `FEE` を受け取っており、そのアドレスを保存しているかもしれません。2 つの文に分ければ明確です。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = FEE + Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000400
```

プログラムを呼び出す関数の横では、次のものを拒否します。

- `EXTERNAL` 項目、`EXTERNAL` ファイルのレコード、指令 `EXTINDEX`（レベル 12 まで）を指定したときの `EXTERNAL` の表の指標
- 関数がパラメーターをさらに渡す場合、引数のレベル 01 にある項目
- このソースが外に渡すレベル 01 にある項目。外側のプログラムや内側のプログラムが渡すものも含みます。`CALL` での参照渡し、`RETURNING` や `GIVING` の後、`ADDRESS OF`、またはそれをさらに渡す関数への引数です。参照のパラメーターを持つ節の `PERFORM` と `INVOKE` も含みます。表の指標と、`RETURN-CODE` などのレジスタも、同じ方法で渡せば同じです
- プログラムかその外側のプログラムが `RECURSIVE` であるか `LOCAL-STORAGE SECTION` を持ち、再び呼び出される可能性がある場合、`LOCAL-STORAGE` 以外のすべての項目、`LOCAL-STORAGE` と `LINKAGE` の表の指標以外のすべての指標、すべてのレジスタ

ほかはすべて実行します。たとえば、両方が 1 つのレコードにある `QTY * PRICE (ITEM)` は、関数が `ITEM` をさらに渡さなければ実行します。`COMPUTE FEE = PRICE (QTY)` のように結果を受け取るだけの項目も実行します。

### 関数の後の RETURN-CODE

`GIVING` のない `CALL` は、呼び出されたプログラムのコードを関数の `RETURN-CODE` に入れます。関数を参照するプログラムもその値を持つのかは、どのページにも書かれていません。そのため、2 つの数が違うときに `RETURN-CODE` を見ると、実行は止まります。数がシステムに渡るので、実行の終わりも見ることに当たります。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
not supported yet: RETURN-CODE is used after the function PRICE, which has the RETURN-CODE 4 of a program which it called, while MAIN has 0; give the CALL in PRICE the phrase GIVING with an item, which takes the number
```

`GIVING` があれば、数は関数の項目に入り、プログラムの `RETURN-CODE` はそのままです。項目は `PIC S9(9) COMP-5` で、`P64` のように `RETURN-CODE` が 8 バイトのときは `PIC S9(18) COMP-5` です。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R GIVING CODE-OF.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
```

- **`RETURN-CODE` に値を入れる**：参照の後、見る前に `MOVE 0 TO RETURN-CODE` などを書いても実行できます。
- **ライブラリのルーチン**：`CBL_TOUPPER` のように状態を返すルーチンは、プログラムと同じに扱います。返すのは 0 なので、プログラムの値が 0 なら止まりません。

## 結果としての集団項目

返却項目は集団項目でもよく、中の項目は何でもかまいません。ただし [6 種類は拒否します](#まだないもの)。結果の `MOVE` は、ほかの集団項目からの場合と同じく、バイトをそのまま取ります（HRLHLHPDFA02）。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. COLOURS.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE SPACES TO R.
    MOVE 2 TO HOW-MANY.
    MOVE "red" TO NAME-OF (1).
    MOVE "blue" TO NAME-OF (2).
    GOBACK.
END FUNCTION COLOURS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION COLOURS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION.
    MOVE COLOURS ("A") TO G.
    DISPLAY HOW-MANY " " NAME-OF (1) NAME-OF (2).
    STOP RUN.
END PROGRAM MAIN.
```

```text
2 red  blue
```

**集団項目のすべてのバイトに値が必要です。** `MOVE` がすべてを取るからです。値がなければ、その `MOVE`、または関数の中で集団項目を渡す `CALL` で、実行は `UCA081` により止まります。

| 値のないバイト | 関数の中で先に書くこと |
| --- | --- |
| `OCCURS DEPENDING ON` が除く要素。最大の長さで数えます（HRLHLHPDF620S007） | 個数と要素に値を入れる前に `INITIALIZE R` または `MOVE SPACES TO R` |
| `FILLER` | `INITIALIZE R WITH FILLER` または `MOVE SPACES TO R`。`INITIALIZE R` だけでは `FILLER` は元のままです（HRLHLHPDF90B） |
| `IBMCOMP` 付きの `SYNCHRONIZED` 項目の前のバイト（付けないとき `SYNCHRONIZED` は文書上の意味だけ） | `MOVE LOW-VALUES TO R` |

**`PIC X` の結果と、DBCS クラスの項目、または `NCHAR"2"` での NCHAR クラスの項目との比較**は拒否します。`PIC X` の項目の同じ比較と同じ扱いです。「Each operand must be either a group item or of class DBCS」（HRLHLHDBCS0ZU902）。結果を集団項目に `MOVE` し、それを比較してください。集団項目の結果は使えます。`NCHAR"2"` では、ほかの集団項目と同じく、比較する項目と同じ長さが必要です（HRLHLHEDBC0T）。

## 参照の横のオペランドとほかの関数

**自分の結果を計算するだけの関数の横には、どの項目も、ほかの関数もいくつでも書けます。** 式の中でも、受け取り項目の横でも、条件の中でも同じです。一つの式のオペランドと関数を評価する順序は、どのページも述べていません。ここでは順序の違いが結果に現れません。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = X + ADDUP (X Y).
    DISPLAY Z.
    COMPUTE Z = ADDUP (1 2) + ADDUP (3 4).
    DISPLAY Z.
    ADD ADDUP (X Y) TO X.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00054
00010
0054
```

**次のすべてを満たす関数が、計算だけをする関数です。**

- 自分の `RETURNING` 項目かその下位項目だけに格納し、ほかには格納しない。
- 文は `MOVE`、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`、`INITIALIZE`、`IF`、`EVALUATE`、`CONTINUE`、`GOBACK`、`EXIT FUNCTION` と、`VARYING` のない `PERFORM` だけである。
- `CURRENT-DATE` や `RANDOM` のように値がひとりでに変わる名前を使わず、参照する関数も計算だけをする。

**それ以外の関数は、計算以外もする関数です。** `WORKING-STORAGE` のカウンターや一時項目、`PERFORM VARYING`、結果への `STRING`、`DISPLAY`、`CALL` のどれか一つがあれば、そうなります。このような関数は、`ONE (Y) + SHOW (X)` のように、計算だけをする関数の間に一つだけ書けます。二つは書けません。また、その関数が変えうる項目の横にも書けません。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4).
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE P TO W.
    COMPUTE R = W + 1.
    GOBACK.
END FUNCTION NARROW.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 N PIC 9(4).
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = X + NARROW (X).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function NARROW can change the operand X beside it; MOVE its result to an item in a statement before, and use the item
```

メッセージのとおりに `MOVE` すれば、実行します。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4).
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE P TO W.
    COMPUTE R = W + 1.
    GOBACK.
END FUNCTION NARROW.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 N PIC 9(4).
01 Z PIC 9(5).
PROCEDURE DIVISION.
    MOVE NARROW (X) TO N.
    COMPUTE Z = X + N.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00025
```

**`STICKY-LINKAGE"2"` を指定すると、引数を省略した参照の制限が増えます。** [次の節](#sticky-linkage2-と省略した引数)を見てください。

**関数がゼロ除算などのエラーで終わる場合、** 二つの関数がどちらもエラーになるときにどのメッセージが出るか、ほかの関数が表示する行がその前に出るかは、どのページも述べていません。Cobaltite は左から右へ有効にします。`SHOW (X) + OVER (0)` は `SHOW` の行を表示し、`OVER` の中で終わります。

## STICKY-LINKAGE"2" と省略した引数

`STICKY-LINKAGE"2"` を指定すると、参照で省略したパラメーターは、前の参照の引数のままです（HRCDRHCDIR6S）。それがどの項目かは文からは分からないので、そのような参照の横に書けるものには制限があります。

| 参照 | 横に書けるもの |
| --- | --- |
| 引数をすべて書き、関数がプログラムを呼び出さず、参照する関数も同じである | [上の節](#参照の横のオペランドとほかの関数)のとおり |
| 引数を省略している（関数の中の参照が省略している場合も含む）。関数は計算だけをする | リテラル、定数、項目。ほかの関数は書けない |
| 同じく省略していて、関数が計算以外もする。または、関数がプログラムを呼び出す（そのプログラムが何をするかは関係しない） | リテラルと定数だけ |

「横」とは、一つの文、一つの単純条件、または `EVALUATE` で比較する主題とオブジェクトの中のことです。省略した条件に挿入される主語も数えます。`PUREF (X) = 1 OR CHANGE (Y)` は拒否し、`PUREF (X) = 1 OR CHANGE (Y) = 7` は実行します。横の項目をどの関数にも渡していない場合も、実行の前に拒否します。

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    COMPUTE Z = K + NEXT-ONE (X).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function NEXT-ONE beside K, as the argument for COUNTER of NEXT-ONE is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item
```

代わりに、引数を書くか、先に結果を `MOVE` してください。`NEXT-ONE (X K)` と書けば、この関数が変えうる `X` と `K` を除いて、どの項目も横に書けます。

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Y PIC 9(4) VALUE 1.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    MOVE NEXT-ONE (X) TO Z.
    COMPUTE Z = K + Z.
    DISPLAY Z.
    COMPUTE Z = Y + NEXT-ONE (X K).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0018
0007
```

**拒否のメッセージは、前の引数を読む関数と、** その横にあるもの、理由を示します。`PUREF (X K)` の後の `IF PUREF (X) = 1 OR PUREF (Y K2)` では、`not supported yet: the function PUREF beside PUREF (Y K2), as the argument for Q of PUREF is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item` となります。`Y + CALLER (X)` のように関数がプログラムを呼び出す場合は、`the function CALLER beside Y, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE"2"` となります。`MOVE` した後に別のメッセージが出たら、それにも従ってください。`PUREF (X) = 1 OR CALLER (Y)` では、二つの結果をどちらも移す必要があります。

**ソースのどこかの参照が引数を省略していると、その引数を渡す二つの参照は並べて書けません。** たとえば `PUREF (X K) + PUREF (Y K2)` では、後の参照の引数が `K` にも `K2` にもなりえます。メッセージは `not supported yet: the functions PUREF and PUREF in one statement` です。同じ理由で、`PUREF (Y K2)` のある `WHEN` より前の `WHEN` が一致すると、実行は `not supported yet: the function PUREF in EVALUATE` で止まります。前の文で結果を項目に `MOVE` してください。

## 条件と `EVALUATE`

条件は左から右へ評価し、値が決まるとそこで止まるので、決まった部分より後ろにある関数は有効になりません。`IF`、`PERFORM UNTIL`、`SEARCH WHEN`、`EVALUATE` の条件にある関数は、その場所で有効になります。前の `WHEN` が一致したときは、後の `WHEN` を評価しません。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9 VALUE 1.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF A = 0 AND SHOW (X) = 5 DISPLAY "NO" END-IF.
    IF A = 1 OR SHOW (X) = 5 DISPLAY "YES" END-IF.
    IF A = 1 AND SHOW (X) = 5 DISPLAY "YES" END-IF.
    EVALUATE TRUE
        WHEN A = 1 DISPLAY "ONE"
        WHEN SHOW (X) = 5 DISPLAY "NO"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
YES
ACTIVATED 0005
YES
ONE
```

`EVALUATE` の主題は最初の `WHEN` より前に一度だけ評価し（比較するオブジェクトがすべて `WHEN = 1` のような部分式の場合を除きます。その場合は各条件が関数をもう一度有効にします）、選択オブジェクトの関数はその `WHEN` に達し、それより前のオブジェクトが一致したときだけ有効になります。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5) VALUE 0.
PROCEDURE DIVISION.
    EVALUATE ADDUP (X Y)
        WHEN 41 DISPLAY "NO"
        WHEN 42 DISPLAY "YES"
    END-EVALUATE.
    EVALUATE 42
        WHEN 41 DISPLAY "NO"
        WHEN ADDUP (X Y) DISPLAY "YES"
    END-EVALUATE.
    COMPUTE Z = ADDUP (X Y).
    DISPLAY Z.
    STOP RUN.
END PROGRAM M.
```

```text
YES
YES
00042
```

**省略した条件は、省略した主語の関数をもう一度有効にします。** 主語がそこに挿入されるからです。`SHOW (X) = 1 OR 5` は `SHOW (X) = 1 OR SHOW (X) = 5` です。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF SHOW (X) = 1 OR 5
        DISPLAY "YES"
    END-IF.
    STOP RUN.
END PROGRAM M.
```

```text
ACTIVATED 0005
ACTIVATED 0005
YES
```

**`EVALUATE` の主題が読むものを変えうる関数は、実行の前に拒否します。** たとえば `EVALUATE X WHEN CHANGE (X)` は `not supported yet: the function CHANGE can change the operand X beside it; MOVE its result to an item in a statement before, and use the item` となります。`MOVE` した後の主題は、関数が変えた `X` です。変える前の `X` と比較するには、先に `X` を別の項目に移してください。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. CHANGE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE 3 TO P.
    MOVE 7 TO R.
    GOBACK.
END FUNCTION CHANGE.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION CHANGE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 OLD-X PIC 9(4).
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE X TO OLD-X.
    MOVE CHANGE (X) TO Z.
    EVALUATE X
        WHEN Z DISPLAY "RESULT"
        WHEN 3 DISPLAY "X AS CHANGED"
    END-EVALUATE.
    EVALUATE OLD-X
        WHEN 5 DISPLAY "X AS BEFORE"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
X AS CHANGED
X AS BEFORE
```

**計算だけをする関数の中のエラーは、その関数が省かれる場所では起きません。** 一致した `WHEN` より後ろや、一致しないオブジェクトより後ろの値オブジェクトなどで、関数は有効になりません。

次は実行の前に拒否します。代わりの書き方は、前の文で結果を項目に `MOVE` することです。

- **`SEARCH ALL` の参照：** `not supported yet: the function COUNT in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item`。
- **隣のオペランドを変えうる関数。** 省略した条件に挿入される主語も含みます（`X = 1 OR CHANGE (X)`）。また、挿入後の一つの関係に計算以外もする関数が二つある場合（`SHOW (X) = 1 OR SHOW (Y)`）。前の文で一方の結果を項目に `MOVE` してください。
- **一つの単純条件または選択オブジェクトに、計算以外もする関数が二つある場合：** `not supported yet: the functions F and F in one statement; MOVE the result of the first to an item in a statement before, and use the item`。
- **受け取り項目：** 受け取り項目の添字または参照修飾にある関数、たとえば `MOVE 1 TO T (NEXT (I))` は、`not supported yet: the function NEXT in the subscript of a receiver` または `in the reference modification of a receiver` となります。

**`EVALUATE` でマニュアルの記述が異なる場所では、実行はその分かれる点で止まり、** `not supported yet: the function COUNT in EVALUATE; MOVE its result to an item in a statement before, and use the item` と示します：

- 主題の関数。二つ目の `WHEN` に達したとき。
- 一致した `WHEN` より後ろ、または一致しないオブジェクトより後ろで比較する値の関数で、計算以外もするもの。行を表示する、何かを変える、ほかの項目にしまう、揮発性の名前やレジスターを使う場合です。

自分の `RETURNING` 項目とその下位項目だけを書き、揮発性の名前を使わない関数は実行でき、一致した `WHEN` より後ろでは有効になりません。`WORKING-STORAGE` の項目はほかの項目とみなします。関数が読む前に設定する一時項目や、`PERFORM VARYING` の制御項目も同じで、まだ区別していません。

**`EVALUATE` の次の二つは、ソースから分かるため実行の前に拒否します。**

- 主題を二通りに比較する場合。最初の `WHEN` が部分式、別の `WHEN` が値か `ANY` です（`EVALUATE SHOW (X) WHEN = 1 ... WHEN 5`）：`not supported yet: the function SHOW in EVALUATE; MOVE its result to an item in a statement before, and use the item`。
- 主題と最初の `WHEN` のオブジェクトがどちらも計算以外もする場合（`EVALUATE COUNT WHEN COUNT - 1`）：`not supported yet: the functions COUNT and COUNT in one statement; MOVE the result of the first to an item in a statement before, and use the item`。

## まだないもの

次のものは、どれも実行の前に拒否します。メッセージは `not supported yet: the function` で始まり、代わりの書き方を示します。上の `EVALUATE` で実行中に止まる場合は例外です。

- **参照の場所：** 参照を書けるのは、`MOVE`、`COMPUTE`、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`DISPLAY`、任意の条件の `IF`、`PERFORM UNTIL` と `PERFORM VARYING ... UNTIL`、`SEARCH` の `WHEN`、`EVALUATE` の主題、`WHEN` の条件と選択オブジェクトです。ほかの文、添字、関数の引数、`ON SIZE ERROR` のある文では、前の文で結果を項目に `MOVE` し、その項目を使ってください。
- **参照の隣にあるもの：** `X + CHANGE (X)` のように、関数が引数を通じて変えうる項目と、[計算以外もする二つ目の関数](#参照の横のオペランドとほかの関数)です。代わりの書き方は同じです。
- **プログラムの `WORKING-STORAGE` にない引数。** たとえば `LINKAGE` の項目です：`not supported yet: the function F with X as argument, which is not in WORKING-STORAGE but in LINKAGE`。`WORKING-STORAGE` の項目に `MOVE` し、その項目を引数にしてください。関数がパラメーターを変えるなら、その文の後で項目を `MOVE` し戻します。
- **検査されない添字。** [`NOBOUND` と `NOBOUNDOPT`](table-bounds.md) が有効なときです。引数または参照の隣にある `T (I)` は `the function F beside T (I), whose subscript is not checked with NOBOUNDOPT` となります。`BOUND` を指定してください。`T (1)` のようなリテラルの添字は使えます。関数の中でパラメーター上の表は使え、引数のレベル 01 のレコードに及びます。
- **関数の中にあるもの：** ファイル、`ACCEPT`、`SORT`、`EXEC SQL`、`EXEC CICS`、`RETURN-CODE`、`LOCAL-STORAGE`、`EXTERNAL` と `GLOBAL` の項目、ポインター、自分自身への参照、`DEFAULTCALLS` の呼び出し規約 1024。
- **パラメーターと結果：** パラメーターとしての集団項目、編集項目、国別文字の項目、`COMP-1`、`COMP-2`、`BY VALUE`、`OPTIONAL`、`OMITTED`。`SIGN` 句のあるパラメーターと結果も使えません（例：`the function F gives back R, which has SIGN`）。この句なしで記述してください。レベル 88、`BIT`、`OCCURS UNBOUNDED`、`GROUP-USAGE NATIONAL`、ポインターまたはオブジェクト参照のある集団項目と、ほかのレコードが再定義する集団項目は、結果としても使えません。使えるのは `PIC X` と、ほかのすべての数字です。`DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、`COMP-X`、`COMP-6`、`COMP-5` か `COMP-X` を指定した `PIC X(n)`、`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` が含まれます。
- **ほかのソース：** プロトタイプ、`AS`、指令 `REPOSITORY` による外部リポジトリー。定義は `COPY` でプログラムの前に置いてください。
- **`cobaltite test` とカバレッジ：** 参照を含む条件や `EVALUATE` のカバレッジも含みます。
- **空の括弧：** パラメーターのない関数の `SEVEN ()`。名前だけを、`SEVEN` または `FUNCTION SEVEN` と書いてください。
- **Java：** `FUNCTION-ID` の行で `not supported yet: the user function ADDUP in Java` となります。

構文解析が知らない書き方が二つあり、そのメッセージは原因を示しません。

- **関数の内側のプログラム** は `Incomplete parse` で終わります。その文を関数の段落として書いてください。
- **`FUNCTION SEVEN ()`**、すなわち語と空の括弧を付けた書き方は、`MOVE` では `not understood`、`COMPUTE` では `Incomplete parse` で終わります。`FUNCTION SEVEN` と書いてください。

**関数が返す数字** は、組み込み関数の数字と同じく「算術式でだけ使える」ものです（HRLHLHCLANU045F004）。そのため次の書き方は未対応ではなく、規則によって拒否します。代わりの書き方は同じです。`DISPLAY` すること、数字でも数字編集でもない項目へ `MOVE` すること（HRLHLHPDFA02）、`IF ADDUP (X 1) = "0006"` のように文字と比較すること、`IF ADDUP (X 1) NUMERIC`。数字項目に `MOVE` し、その項目を使ってください。小数のある数字は、`PIC -9.99` のような数字編集項目を経て文字にします。`IF ADDUP (X 1) = 6` は動きます。
