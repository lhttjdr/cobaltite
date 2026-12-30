# 指令によってプログラムの結果が変わるとき（Micro Focus）

どのプログラムに影響するか、以前と現在の結果、そして何をするか。

この文書は英語版 [`docs/using/directive-results.md`](../../using/directive-results.md) の翻訳です。正式なのは英語版です。

関連：[各指令の働き](../dialects/compatibility/option-effects.md) · [指令が拒否されるとき](directives.md) · [表の外を指す添え字](table-bounds.md) · [すべての文書](../README.md)

**これらのプログラムは指令のページどおりに動きます。古い版の Cobaltite と結果を比べる前に、該当するものを探してください。**

| プログラム | 以前 | 現在 |
| --- | --- | --- |
| [`BY REFERENCE` で渡す `RETURN-CODE`](#引数としての-return-code) | バイトは機械の順 | `COMP` と同じく最上位バイトが先頭 |
| [`INIT-BY-TYPE` と `DEFAULTBYTE"0"`](#init-by-type-と-defaultbyte0) | 効果がなく、すべての項目が `X"00"` | 型によって空白、ゼロ、1 |
| [`STICKY-LINKAGE"1"` での `ENTRY`](#sticky-linkage1-での-entry) | 引数のところで実行が止まる | 前の呼び出しの引数が残る |
| [含まれるプログラムの `RETURN-CODE`](#含まれるプログラムの-return-code) | 外側のプログラムのものだった | プログラムごとに自分のものを持ち、最初はゼロ |
| [`MS` での `LOCKING IS EXCLUSIVE`](#ms-での-locking-is-exclusive) | 同じファイルの 2 つの `OPEN INPUT` はどちらも 00 | 2 つ目は 9/065 |
| [何が `DBSPACE` と `DBCS` を設定するか](#レベル-8-と-9-の製品の-dbspace)、すべての製品 | `VSC2`、`VSC2"4"`、`COBOL370"1"`、`ENTCOBOL`、`OS390`、`MVS` はどちらも設定しなかった。レベル 8 の既定は `DBSPACE` | どちらも設定する。レベル 8 の既定は `NODBSPACE`。レベル 8 と 9 の `MF"n"` は変えない |

## 引数としての RETURN-CODE

**`RETURN-CODE` は `COMP` なので、引数として受け取るプログラムには `COMP-5` ではなく `COMP` が必要です**（HRCDRHCDIR5S、GUID-A34A0AD2）。影響するのは `CALL ... USING RETURN-CODE` があり、相手のプログラムが `COMP-5` を使う場合です。そこでは値 1 が 16777216 になります：

```cobol
      $SET NOP64
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           MOVE 1 TO RETURN-CODE
           CALL "SHOW" USING RETURN-CODE
           MOVE 0 TO RETURN-CODE
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 CODE-IN PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING CODE-IN.
           DISPLAY CODE-IN
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
+0016777216
```

- **対処：**引数を `PIC S9(9) COMP` と記述するか、`RETURN-CODE` を `COMP-5` にする `RTNCODE-TYPE"COMP5"` を設定します。どちらも 1 を表示します。
- **プラットフォームが与えられないと `RETURN-CODE` の長さは分からず**、この `CALL` は拒否されます。この例のように `NOP64` で 4 バイトとするか、`platform` を設定してください（[長さが現れる場所](directives.md)）。8 バイトのときは、引数を `PIC S9(18) COMP` と書きます。
- `COMP` の引数は以前は誤りで、現在は正しい値です。変更は不要です。
- `RTNCODE-SIZE"2"` と `RTNCODE-TYPE"COMP5"` では引数は `PIC S9(4) COMP-5` です。以前は `COMP` として読まれました。
- 影響しないもの：`CALL` の後の `RETURN-CODE`、実行の状態、`CALL ... GIVING`。

## INIT-BY-TYPE と DEFAULTBYTE"0"

**`DEFAULTBYTE` が何であっても `INIT-BY-TYPE` は有効です**（GUID-FC6FFD2F）。影響するのは `INIT-BY-TYPE` と `DEFAULTBYTE"0"` を使うプログラム（後者は `CHARSET"EBCDIC"` と `MS` も設定します）と、`INIT-BY-TYPE` と `INDEXED BY` を使う Java のプログラムです：

```cobol
      $SET CHARSET"ASCII" DEFAULTBYTE"0" INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME PIC X(5).
       01 COUNTER PIC 9(3).
       PROCEDURE DIVISION.
           IF CUSTOMER-NAME = SPACES
               DISPLAY "NO NAME"
           ELSE
               DISPLAY "A NAME"
           END-IF
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           STOP RUN.
```

```
NO NAME
001
```

- 以前は `COUNTER` が `X"000000"` だったため、`A NAME` を表示し、`ADD` で止まるか誤った結果になりました。
- Java でも、表の指標は `run` やコンパイルしたプログラムと同じく 1 から始まります。
- `X"00"` が必要なときの**対処：**`INIT-BY-TYPE` を外すか、項目に `VALUE LOW-VALUES` を書きます。

## STICKY-LINKAGE"1" での ENTRY

**`USING` のない `ENTRY` を呼び出しても、プログラムの引数のリンクは残ります**（HRCDRHCDIR6S）。新しくリンクされるのは、呼び出された入口点の引数だけです。以前は `ENT` の `LINK-1` で実行が止まりました：

```cobol
      $SET STICKY-LINKAGE"1"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           CALL "SUB" USING PARAM
           CALL "ENT"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LINK-1 PIC X.
       PROCEDURE DIVISION USING LINK-1.
           DISPLAY "SUB " LINK-1
           EXIT PROGRAM.
       ENTRY "ENT".
           DISPLAY "ENT " LINK-1
           EXIT PROGRAM.
       END PROGRAM SUB.
```

```
SUB a
ENT a
```

- 変更は不要です。引数なしで `SUB` を呼び出すと、以前と同じく `LINK-1` のリンクは外れます。
- 前の呼び出しが引数を `BY CONTENT` で渡していた場合、`run` は `ENTRY` の呼び出しで止まり、コンパイルしたプログラムと Java は実行の前にそのプログラムを拒否します。`BY REFERENCE` で渡してください。
- 写しがそのプログラムに届く可能性があるときも、コンパイルしたプログラムと Java は拒否します。間のプログラムが `BY CONTENT` で受け取ったものをさらに渡す場合と、写し（`BY CONTENT` または定数）を渡す `CALL` がプログラム名を項目に持つ場合です。プログラム名は定数で書いてください。ほかのプログラムだけが受け取る写しは関係しません。

## 含まれるプログラムの RETURN-CODE

**プログラムの中のプログラムは、独立したプログラムと同じく自分の `RETURN-CODE` を持ちます**（HRLHLHCLANU020）。最初に入ったときはゼロで、値は次の `CALL` まで残り、プログラムが戻るときに呼び出し側の `RETURN-CODE` に入ります。**終了状態が変わることがあります。** このプログラムは以前は 8 で終わり、現在は 0 で終わります：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RESULT PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           MOVE 8 TO RETURN-CODE
           CALL "CHECKS"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKS.
       PROCEDURE DIVISION.
           IF RETURN-CODE = 8
               DISPLAY "AN ERROR BEFORE"
           ELSE
               DISPLAY "NO ERROR BEFORE"
           END-IF
           GOBACK.
       END PROGRAM CHECKS.
       END PROGRAM MAIN.
```

```
NO ERROR BEFORE
```

- **影響するもの：** 含まれるプログラムのある Micro Focus のプログラムで、その `CALL` の前に `RETURN-CODE` を設定し、その中または後で読むもの。含まれるプログラムに名前が書かれている必要はありません。何も設定せずに戻ると呼び出し側は 0 になり、そこで `STOP RUN` を実行すると終了状態は 0 です。
- **直し方、呼び出し側の値を残す：** `CALL "CHECKS" GIVING RESULT` とします。`MAIN` の `RETURN-CODE` は 8 のままで、終了状態も 8 です。
- **直し方、含まれるプログラムで値を読む：** 項目に移して `USING` で渡すか、その項目を `GLOBAL` にします。
- 含まれるプログラムの値で終わるには、そこで `STOP RUN GIVING 8` か `MOVE 8 TO RETURN-CODE` を実行します。
- 影響がないもの：含まれるプログラムが `RETURN-CODE` を設定して戻り、その後に呼び出し側が読む場合。IBM と GnuCOBOL では、以前と同じくすべてのプログラムが一つの `RETURN-CODE` を使います。

## MS での LOCKING IS EXCLUSIVE

**`LOCKING IS EXCLUSIVE` または `NO LOCKING` のあるファイルは、`INPUT` でも一度しか開けません**（HRLHLHPDF61F、HRLHLHDMSO01U913、HRLHLHDMSO01U914）。以前は、ここの `OPEN` は 2 つとも 00 でした。

```cobol
      $SET MS"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RATES-A ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               LOCKING IS EXCLUSIVE
               FILE STATUS IS STATE.
           SELECT RATES-B ASSIGN TO "rates.dat"
               ORGANIZATION RELATIVE
               FILE STATUS IS STATE.
       DATA DIVISION.
       FILE SECTION.
       FD RATES-A.
       01 RATE-A PIC X(5).
       FD RATES-B.
       01 RATE-B PIC X(5).
       WORKING-STORAGE SECTION.
       01 STATE PIC X(2).
       PROCEDURE DIVISION.
           OPEN OUTPUT RATES-A
           CLOSE RATES-A
           OPEN INPUT RATES-A
           DISPLAY "FIRST " STATE
           OPEN INPUT RATES-B
           IF STATE = X"3941"
               DISPLAY "SECOND 9/065"
           ELSE
               DISPLAY "SECOND " STATE
           END-IF
           STOP RUN.
```

```
FIRST 00
SECOND 9/065
```

- **影響するもの：** `MS` を使い、`SELECT` か `OPEN` にこのどちらかの句があり、そのファイルを同時にもう一度 `INPUT` で開くプログラム。別の `SELECT`、呼び出したプログラム、`SORT` の `USING`、別の実行のどれで開いても同じです。`FILE STATUS` がなければ、実行は `failed with the status 9/065` で終わります。句が 2 つのどちらにあっても変わりません。
- **2 つの実行が 2 つのハードリンクで同じファイルを読む**場合も、この規則に従います。`MS` がなくても、`LOCK MODE IS EXCLUSIVE`、`SHARING WITH NO OTHER`、`WITH LOCK` で同じです。以前は、2 つ目の `OPEN INPUT` は 00 でした。
- **直し方、どちらも読むだけの場合：** 両方から句を外します。相対ファイルと索引ファイルでは、`SELECT` か `OPEN` で代わりに `LOCKING IS AUTOMATIC` と書くこともできます。
- **直し方、一方がファイルを独占する場合：** もう一方が開く前に `CLOSE` します。
- **`EXTERNAL` ファイル**では、それを持つすべてのプログラムに句を書くか、どれにも書かないようにします。そうでなければ、2 つ目のプログラムの `CALL` で実行が終わり、メッセージに `whether it is shared with no other (LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE, SHARING WITH NO OTHER) is not the same for the EXTERNAL file` とあります。Java では実行の前に拒否し、メッセージに `not supported in Java: the EXTERNAL file` とあります。以前は、このようなプログラムも動きました。
- 影響がないもの：行順ファイル、句のないファイル、そして以前から 9/065 だった `I-O`、`EXTEND`、`OUTPUT`。Object COBOL 4.1 とレベル 10 以前では、一つの実行の 2 つのファイルは両方とも開けます。別の実行は、そこでも 9/065 になります。

## レベル 8 と 9 の製品の DBSPACE

**`--dialect MF:LEVEL-8` では、指令が `DBSPACE` を設定しない限り、DBCS 項目の `SPACE` は 1 バイトの空白 2 個です**（Microsoft COBOL 5.0 のヘルプ。[どの指令が設定するか](../dialects/compatibility/option-effects.md#製品ごとの-dbspace)）。以前は、このプログラムは `DOUBLE-BYTE SPACES` と表示しました。

```cobol
      $SET DBCS"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KANJI PIC G(2) DISPLAY-1.
       01 KANJI-BYTES REDEFINES KANJI PIC X(4).
       PROCEDURE DIVISION.
           MOVE SPACE TO KANJI
           IF KANJI-BYTES = X"20202020"
               DISPLAY "SINGLE-BYTE SPACES"
           ELSE
               DISPLAY "DOUBLE-BYTE SPACES"
           END-IF
           STOP RUN.
```

```
SINGLE-BYTE SPACES
```

```console
$ cobaltite run --dialect MF:LEVEL-8 --rules MF --encoding Shift_JIS main.cbl
```

- **影響するもの：** `MF:LEVEL-8` で実行し、`DBSPACE`、`DBCS"2"`、`SAA`、`VSC2`、`COBOL370` のどれもなく、DBCS 項目があるプログラム。また、`MF:LEVEL-9` で実行し、`NODBSPACE` と `MF"n"` があるプログラム（今は `NODBSPACE` が有効）と、`MF"7"` 以下があるプログラム（今は `DBSPACE` のまま）。
- **すべての製品：** `NODBSPACE`、`NODBCS`、別の `DBCS` の後に、値のない `VSC2`、`VSC2"4"`、`COBOL370"1"`、`COBOL370"2"`、またはレベル 12 からの `ENTCOBOL`、`OS390`、`MVS` があるプログラム。これらは `DBSPACE` を設定するので（HRCDRHCDIR76、HRCDRHCDIR8L、HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y）、今は `SPACE` が 2 バイト空白になり、ソースの 2 バイト空白も残ります。以前は `NODBSPACE` が有効でした。直し方：`NODBSPACE` をその後に書きます。
- **`DBCS` も設定します：** `VSC2` は `DBCS"2"` を、ほかは `DBCS"3"` を設定します。`PIC N` と `VSC2` か `VSC2"4"` があるプログラムは、その前に `DBCS"3"` がある場合と、`DBCS` がなく `DBCS"3"` が既定である場合（Windows、HRCDRHCDIR2I。UNIX では `UDI007` が `unguaranteed` のとき）に、以前は動きましたが、今は拒否され、メッセージに `as PIC N and N literals of DBCS come with DBCS"3"` とあります。直し方：`DBCS"3"` を `VSC2` の後に書きます。
- **レベル 7 と 8：** `VSC2"2"` は `DBCS"1"` を設定します。`PIC G` があって動いていたプログラムは拒否され、メッセージに `as DBCS"1" is that of older versions of the compiler` とあります。直し方：その後に `DBCS"3"` を書きます。
- **製品にない指令や値**は今は拒否され、メッセージが何を書くかを示します。レベル 11 までの `ENTCOBOL`、`OS390`、`MVS`（`which came with level 12`：外す）、レベル 9 までの `COBOL370"2"`（`which came with level 10`：`COBOL370` と書く）、レベル 7 までの `VSC2"4"` と値のある `SAA`（`which came with level 8`：`VSC2"3"`、`SAA` と書く）です。以前は、3 つの方言はそこで語を予約するだけで、これらの値は受け付けていました。
- **直し方、レベル 8：** プログラムの前に `$SET DBSPACE` と書くか、`--directives DBSPACE` を付けます。結果は以前と同じです。
- **直し方、レベル 9 の `MF"7"`：** `NODBSPACE` を加えます。
- **ソースの中の 2 バイト空白**は、レベル 8 までは `NODBSPACE` があってもそのまま残ります。`CONVSPACE` はレベル 9 からです。以前は、レベル 7 までと、レベル 8 で `NODBSPACE` を書いた場合に 1 バイトの空白 2 個になり、UTF-8 のソースではプログラムを拒否しました。`$SET CONVSPACE` と `NOCONVSPACE` は、今はそこで拒否され、メッセージに `which came with level 9` とあります。直し方：外します。
- 影響がないもの：ほかの製品のほかの指令と、それより後の製品のプログラムで指令として書いた `MF"8"`。
