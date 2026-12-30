# `CALL` や `INVOKE` が返す値が違うとき（`RETURNING`、`GIVING`）

Micro Focus の方言のプログラムで、`CALL ... RETURNING`、`CALL ... GIVING`、`INVOKE ... RETURNING` の後、または `RETURN-CODE` の結果が、以前の Cobaltite と違うときに知っておくことです。

関連：[規則とその根拠](../dialects/compatibility/execution.md) · [実行の状態](status.md) · [文書の目次](../README.md#文書の目次)

<a id="the-subscript-of-the-item-changes-in-the-called-program"></a>
## 呼び出したプログラムが項目の添字を変えるとき

**値は、`CALL` の前に添字が指していた要素に入ります。** 添字は文の最初の段階で 1 回だけ評価されます（ANSI X3.23-1985 の 4.3.8、IV-18 ページ）。以前は、`cobaltite run` とコンパイルしたプログラムは、プログラムが戻ったときに添字が指す要素を使いました。添字が `GLOBAL` か `EXTERNAL` の項目のときは、Java も同じでした。

- 影響を受けるもの：Micro Focus で、呼び出したプログラムが `I` を変える `RETURNING T(I)` と `GIVING T(I)`。`I` は引数、`GLOBAL` の項目、`EXTERNAL` の項目のどれかです。
- `CALL` の前に `I` が 0 のように範囲の外にあり、呼び出したプログラムが正しい値を入れる場合、`run` とコンパイルしたプログラムは今は `CALL` で終わります：`a subscript of T is 0, and has to be from 1 to 3`。することは同じです。
- 影響を受けないもの：呼び出したプログラムがアドレスを設定する `LINKAGE SECTION` の項目。
  - 呼び出したプログラムが `GOBACK GIVING`、`EXIT PROGRAM GIVING`、`RETURN-CODE` で値を返す場合：値は `CALL` の後に項目がある場所に入ります。
  - 呼び出したプログラムの見出しに `RETURNING` がある場合：見出しの項目は、`CALL` のときに項目が持つ記憶域そのものなので（HRLHLHDPF602）、値はそこに残ります。`CALL` のときにアドレスがなければ、実行はそこで終わります：`L is used, but it has no address`。
- 逆の影響を受けるもの：IBM と GnuCOBOL のコンパイルしたプログラムで、`CALL` に[入力の記述](input/README.md)だけが答え、`calls.sets` が添字を設定するもの。値は今は `run` と同じく、`CALL` の後に添字が指す要素に入ります。以前は `CALL` の前の要素に入りました。
- 影響を受けないもの：IBM。値は `CALL` の後に `MOVE` の規則で、そのとき添字が指す要素に入ります（Enterprise COBOL 6.4 Language Reference の 323 ページと 401 ページ）。GnuCOBOL の方言も、cobc 3.2 が同じ動作をするので、影響を受けません。

```cobol
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 2 TO T(2).
           MOVE 3 TO T(3).
           CALL "NEXTONE" USING I RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       PROGRAM-ID. NEXTONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           ADD 1 TO N.
           GOBACK RETURNING 7.
       END PROGRAM NEXTONE.
```

| 結果 | 表示 |
| --- | --- |
| 今 | `T(2) +0000000007, T(3) +0000000003` |
| 以前、`run` とコンパイルしたプログラム | `T(2) +0000000002, T(3) +0000000007` |

**すること：** 新しい添字の要素に入れたいときは、添字のない項目に返し、`CALL` の後に `MOVE` を書きます。`RETURNING R` と `MOVE R TO T(I)` です。こうすると、どのコンパイラでも同じ結果になります。

<a id="return-code-in-a-compiled-micro-focus-program"></a>
## `INVOKE` の `RETURNING` の後の項目の添字が変わる

**値は、添字が `INVOKE` の前に指す要素に入ります**（ANSI X3.23-1985、4.3.8、IV-18 ページ）。`run` でも、コンパイルしたプログラムでも、Java でも同じです。

- 影響を受けるもの：Micro Focus の `INVOKE ... RETURNING T(I)` で、`I` が `EXTERNAL` の項目か、次のものから届くほかの項目であり、次のどちらかがそれを変えるとき。
  - クラスの初期化。そのクラスへの最初の `INVOKE` で行われます。
  - クラスライブラリが呼ぶ COBOL のメソッド。Dictionary のキーの "hash" や "equal" などです。
- 影響を受けないもの：上のどちらもなく、COBOL のメソッド自身が `I` を変えるとき。値は以前から `INVOKE` の前の要素に入っています。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 G.
          05 T PIC 9(3) VALUE 1 OCCURS 3.
       PROCEDURE DIVISION.
           MOVE 2 TO I.
           INVOKE Counter "seven" RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           ADD 1 TO I.
           EXIT PROGRAM.
       CLASS-OBJECT.
       METHOD-ID. "seven".
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION RETURNING L.
           MOVE 7 TO L.
           EXIT METHOD.
       END METHOD "seven".
       END CLASS-OBJECT.
       END CLASS Counter.
```

| 結果 | 表示 |
| --- | --- |
| 現在 | `T(2) 007, T(3) 001` |
| 以前 | `T(2) 001, T(3) 007` |

**対処：** 新しい添字の要素に入れるには、添字のない項目に値を返し、`INVOKE` の後に `MOVE` を書きます：`RETURNING R` と `MOVE R TO T(I)`。

## コンパイルした Micro Focus のプログラムの `RETURN-CODE`

**`GIVING` のない `CALL` の後、`RETURN-CODE` は、用途が何であっても、プログラムが返した数値です**（HRLHLHPDF804）。`run`、コンパイルしたプログラム、Java は同じ動作をします。以前は、コンパイルしたプログラムは項目のバイトを `COMP-5` として読み、文字やアドレスのときはメッセージを出して終わりました。

- 影響を受けるもの：`cobaltite compile` で作ったプログラムで、呼び出したプログラムが、`COMP-5` でない項目か、小数部のある `COMP-5` の項目を `GOBACK GIVING` や `EXIT PROGRAM GIVING` で返すもの。
- 影響を受けないもの：小数部のない `COMP-5`、整数、`RETURN-CODE`、`GIVING` のある `CALL`。
- 数字でない文字やアドレスは、実行をエラー 163 で終わらせます。

```cobol
       PROGRAM-ID. COUNTER.
       PROCEDURE DIVISION.
           CALL "COUNTALL".
           DISPLAY RETURN-CODE.
           MOVE 0 TO RETURN-CODE.
           STOP RUN.
       END PROGRAM COUNTER.
       PROGRAM-ID. COUNTALL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(9) COMP VALUE 300.
       PROCEDURE DIVISION.
           GOBACK RETURNING N.
       END PROGRAM COUNTALL.
```

| 結果 | 表示 |
| --- | --- |
| 今 | `+000000300` |
| 以前、コンパイルしたプログラム | `+738263040` |

**すること：** 何もありません。ただし、間違った数値に合わせた処理がプログラムやスクリプトにあれば、それを取り除いてください。

<a id="the-item-has-no-address-in-java"></a>
## Java で項目にアドレスがないとき

**変換したプログラムは、今は `CALL` か `INVOKE` で終わり、呼び出すプログラムやメソッドは先に動きません。`run` とコンパイルしたプログラムと同じです。** 呼び出すプログラムの見出しに `RETURNING` があると、見出しの項目は `CALL` の項目の記憶域そのものなので（HRLHLHDPF602）、その記憶域が先に必要です。

- 影響を受けるもの：Micro Focus の Java で、`RETURNING` か `GIVING` の後に `LINKAGE SECTION` の項目があり、そのレコードにアドレスがないか、記憶域が解放されているか、記憶域が項目より短いもの。
- 正常に終わっていたプログラムも含みます。呼び出したプログラムが見出しの `RETURNING` の項目を一度も使わないか、`STOP RUN` で終わる場合です。今はこのメッセージで終わります。
- 影響を受けないもの：プログラムが見つからないときの `ON EXCEPTION` と `ON OVERFLOW`。見出しに `RETURNING` がないプログラムの呼び出し（値は戻った後に入ります）。ほかの方言。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC 9(3) VALUE 0.
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO NULL.
           CALL "NEXTNO" RETURNING L.
           DISPLAY L.
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTNO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "number.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-REC PIC 9(3).
       LINKAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION RETURNING N.
           OPEN OUTPUT F.
           MOVE 7 TO F-REC.
           WRITE F-REC.
           CLOSE F.
           MOVE 7 TO N.
           GOBACK.
       END PROGRAM NEXTNO.
```

| 結果 | 表示 |
| --- | --- |
| 今 | `L is used, but it has no address`。`number.dat` は書かれない |
| 以前、Java | `a record is used, but it has no address`。その前に `number.dat` が書かれた |

**すること：** `CALL` の前にレコードに記憶域を与えます。`TO NULL` の代わりに `SET ADDRESS OF L TO ADDRESS OF W` と書くと、例は `007` を表示します。その後、変換し直します。
