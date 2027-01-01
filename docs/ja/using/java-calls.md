# Java への変換で CALL から戻るもの

Java へ変換し直すと結果が変わるプログラムと、以前は受け付けた `CALL`、`INVOKE`、`GOBACK` を `cobaltite java` が拒否するときに直すこと。

関連：[Java でのプログラムと呼び出し](../translation/java.md#プログラムと呼び出し) · [プロトタイプのために CALL が拒否されるとき](calls.md) · [すべての文書](../README.md)

**次の表に当てはまるプログラムがあれば、変換し直してください。以前の版の Cobaltite が作った Java は、誤った値をメッセージなしで持ち続けます。** 正しい値は `cobaltite run` の値です。ランタイムのクラス（`Cobol.java` など）も、プログラムのクラスと一緒に置き換えてください。

```sh
cobaltite java --dialect MF MAIN.cbl -o generated
```

| プログラムにあるもの | 以前の版が作った Java | 現在の Java（`cobaltite run` と同じ） |
| --- | --- | --- |
| `LOCAL-STORAGE` または `LINKAGE` の表の指標を `CALL` から次の `CALL` に保つ：`LOCAL-STORAGE SECTION` のある Micro Focus、`RECURSIVE` の IBM、メソッド。または `SET … TO`、`PERFORM VARYING` の FROM、`SEARCH ALL` が値を与える前に使う | 指標はすべての呼び出しに共通の 1 フィールドで、前の呼び出しの値を保ち、再帰呼び出しは内側の呼び出しの指標を使った | 呼び出しごとに自分の指標を持ち、その呼び出しが `SET` していない指標は警告を出すか実行を止める。[`LOCAL-STORAGE` または `LINKAGE` の表の指標](calls.md)を参照 |
| Micro Focus：`ALTER` のある再帰プログラムまたはメソッド、独立セグメントのあるプログラム | `ALTER` はすべての呼び出しに共通だった | 各呼び出しは書いたとおりの `GO TO` で始まり、外側の呼び出しは自分のものを保つ。[制御の流れ](control-flow.md)を参照 |
| 呼ばれたプログラムが、レコードの名前を書かずに読む `EXTERNAL` ファイル | 呼び出し側は `CALL` の前のレコードを持つ | 読んだレコード |
| 引数の `EXTERNAL` 項目を、呼ばれたプログラムがその名前で変える（またはその逆） | 二つの変更の一方が失われる | 両方が一つの記憶域 |
| 引数の項目を、呼ばれたプログラムの外側のプログラムの `GLOBAL` 宣言部分（またはそれが呼ぶプログラム）が変える | 二つの変更の一方が失われる | 両方が一つの記憶域 |
| `GLOBAL` 宣言部分、メソッド、または entryCallback が、まだ実行中のプログラムを呼ぶか取り消す（`CANCEL`） | プログラムが始めからやり直され、データが失われる | `cobaltite run` のメッセージで実行が終わる。`RECURSIVE` のプログラムは呼ぶことができ、呼び出しごとに自分のパラメータを持つ |
| Micro Focus で、一度も呼ばれていないがポインターにアドレスがあるプログラムの `CANCEL` | ポインターの `CALL` がそのプログラムを呼ぶ | その `CALL` で実行が終わる。アドレスは `CANCEL` で失われる（HRLHLHPDF804） |
| Micro Focus と GnuCOBOL で、ポインターが持つプログラムと同じ名前の内部プログラムを含むプログラムでの、ポインターの `CALL` | `CALL` で実行が終わる：`P is not among the programs`、または `ON EXCEPTION` が実行される | ポインターのプログラムが呼ばれる |
| Micro Focus で、実行の最初のプログラムの名前を持つ entryCallback の `active` または `finalize` | `active` は 0 を返し、`finalize` はオブジェクトを破棄する | `active` は 1 を返す（clentr01）。`finalize` では、プログラムが実行中なので実行が終わる（clentr05） |
| 引数の項目に、呼ばれたプログラムがポインター（`SET ADDRESS OF`）でも届く | 二つの変更の一方が失われる | 両方が一つの記憶域 |
| 添字付きの引数 `USING I T(I)` で、呼ばれたプログラムが `I` を変える | 値が別の要素に入る | `CALL` の時点の要素 |
| 添字または部分参照が範囲外の引数で、呼ばれたプログラムがそれを読まない場合、または `BY CONTENT` でそのプログラムがない場合 | 呼ばれたプログラムまたは `ON EXCEPTION` が実行される | 実行は `CALL` で終わる。`CALL` の前に、添字、開始位置または長さに範囲内の値を入れる |
| `OCCURS DEPENDING ON` のある集団項目が引数で、`DEPENDING ON` の後の項目が表の最大回数より大きい | 呼ばれたプログラムが実行される | 実行は `CALL` で終わる。`CALL` の前に、その項目に最大回数以下の数を入れるか、最大回数を大きくする |
| `USING` と `GIVING` の両方の後にある項目、またはその集団項目 | パラメータの値 | プログラムが返す値 |
| 引数としての `RETURN-CODE` | パラメータの値 | プログラムが終わるときの `RETURN-CODE` |
| `SELECT INTO` や `FETCH` など、`EXEC SQL` だけが設定するパラメータ | `CALL` の前の値 | その文が与えた値 |
| 複数の項目への `MOVE`、`STRING`、または `TALLYING` の付いた `INSPECT` で、ポインター（`SET ADDRESS OF`）により受け取り側が文の使うものの中にある | 文の前の段階が残したもの、または `MOVE SPACES` の前の文字 | `cobaltite run` の結果 |
| Micro Focus で、ポインターにより送り出し側の途中から始まる項目への `MOVE`（[例](#move-within-the-sender)） | すべての文字が元のまま | `BYTE-MODE-MOVE` があれば文字を一つずつ転記する。なければ `cobaltite run` のメッセージで実行が終わる |
| `EXTERNAL` かつ `GLOBAL` の項目を、自分の項目を持つ内側のプログラムが使う | 内側のプログラムの項目がそれと取り違えられる。値が誤っているか、`(1:3) is not within 1 characters` で終わるか、`javac` が生成されたクラスを拒否する | それぞれの項目が自分の記憶域を持つ |
| クラスの `EXTERNAL` の項目をメソッドが使う（Micro Focus） | 別の項目がそれと取り違えられるか、`cobaltite java` が内部エラーで終わる | クラスのその項目 |
| 自分のアドレスを通じて別の文字が入る `USAGE DISPLAY` の数値 | その文字から作った数 | その文字 |
| 呼ばれたプログラムの `STOP RUN`、または `GOBACK` や `EXIT PROGRAM` の `GIVING` | 終了コードが 0 か呼び出し側の値になることがある | `cobaltite run` の終了コード |

最後の行は、終了コードを調べるスクリプトに関係します。0 で終わっていた実行が、別の数で終わることがあります。

## 例

`NEXTLINE` はファイルを読みますが、レコードの名前は書いていません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           OPEN OUTPUT NEWS
           MOVE "line 1" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           MOVE "line 2" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           CLOSE NEWS
           OPEN INPUT NEWS
           READ NEWS
           DISPLAY LINE-OF-NEWS
           CALL "NEXTLINE"
           DISPLAY LINE-OF-NEWS
           CLOSE NEWS
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTLINE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           READ NEWS
           GOBACK.
       END PROGRAM NEXTLINE.
```

二つのプログラムのレコードは同じものなので、次のように表示されます。以前の版が作った Java は `line 1` を 2 回表示します。

```
line 1
line 2
```

## 現在は拒否するもの

以前は変換できたプログラムです。多くは誤った値を表示することがありましたが、[正しかったものもあります](#right-before)。ソースを直してください。

`CALL` のプログラム名が項目にあるときは、変換は続き、注記がそれを知らせます。そのプログラムが実際に呼ばれたときにだけ、実行がこのメッセージで終わります。

| メッセージ | すること |
| --- | --- |
| `not supported in Java: CALL: … gets …, an object reference which something else there is too, and Java copies it` | オブジェクト参照を一度だけ渡します。二つ必要なら、二つ目の項目を `SET` で一つ目と同じにして、それを渡します |
| `not supported in Java: INVOKE: … gets …, an object reference which something else there is too, and Java copies it`（その `INVOKE` の実行時） | 同じ |
| `not supported in Java: CALL: … gets … BY REFERENCE, which is used or set there other than by the parameter, and Java copies it` | [写しを渡す](#return-code-for-a-contained-program) |
| `not supported in Java: CALL: … gets … BY REFERENCE twice, and Java copies it` | 二つのうち一つを、下のように写しにして渡します |
| `not supported in Java: CALL: … gets LINAGE-COUNTER BY REFERENCE and changes it, and Java cannot set it` | [写しを渡す](#return-code-for-a-contained-program) |
| `not supported in Java: the address of …, a record of the LINKAGE SECTION of a program around this one` | その `GLOBAL` レコードを記述するプログラムでアドレスを取るか `CALL` を行い、ポインタを渡します |
| `not supported in Java: passing … to a parameter whose address is used, as it is a record of the LINKAGE SECTION of a program around this one` | 同じ |
| `not supported in Java: SET of ADDRESS OF …` | `SET ADDRESS OF` を、その `GLOBAL` レコードを記述するプログラムに移します |
| `not supported in Java: GIVING of …, an object reference, which has no bytes in Java` | メソッドの見出しの `RETURNING` か、パラメータでオブジェクトを返します |

<a id="return-code-for-a-contained-program"></a>
### 含まれるプログラムと指標名やレジスター

含まれるプログラムは、外側のプログラムの `GLOBAL` の指標名といくつかのレジスターを名前で使え、ここではその一つを引数としても受け取ります。二つのうち一方が変わり、もう一方が使われるとき、その `CALL` を拒否します。`CALL` の間に実行されるものは、含まれるプログラムが呼ぶすべてのプログラムも含めて数えます。

名前を書かずにそれらを設定する文もあります。

| 引数 | 名前を書かずにそれを設定する文 |
| --- | --- |
| `GLOBAL` の指標名 | なし |
| `JSON-CODE`、`JSON-STATUS`、`XML-CODE` | `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` |
| `LINAGE-COUNTER` | そのファイルの `OPEN` と `WRITE` |

呼ばれたプログラムがパラメータを変えるときも、`LINAGE-COUNTER` は拒否します。

<a id="right-before"></a>
**拒否されるプログラムには、以前は結果が正しかったものもあります。** Cobaltite は文の順序を見ません。含まれるプログラムがパラメータを表示するだけで、その後に指標名を設定するものも拒否します。その場合も写しを渡してください。

Micro Focus では `RETURN-CODE` はこれに含まれません。含まれるプログラムは[自分の `RETURN-CODE`](directive-results.md#含まれるプログラムの-return-code) を持ち、それを引数にする `CALL` は変換されます。ただし 2 回書かれている場合と、外側のプログラムの `GLOBAL` 宣言部分がそれを使う場合を除きます。IBM と GnuCOBOL では共用です。`RETURNING` も `GIVING` もない `CALL` がそれを設定し、`STOP RUN` とさらに内側のプログラムの終わりがそれを読みます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PLACE-NOW PIC S9(9) COMP-5.
       01 LETTERS GLOBAL.
          05 LETTER PIC X OCCURS 4 INDEXED BY PLACE.
       PROCEDURE DIVISION.
           SET PLACE TO 2
           CALL "ADDONE" USING PLACE
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING N.
           SET PLACE TO 3
           DISPLAY N
           GOBACK.
       END PROGRAM ADDONE.
       END PROGRAM MAIN.
```

プログラムに値だけが必要なら、`CALL` を次のように書き換えます。

```
           SET PLACE-NOW TO PLACE
           CALL "ADDONE" USING PLACE-NOW
```

レジスターの写しは `MOVE` で作ります。

<a id="move-within-the-sender"></a>
## 送り出し側の中にある項目への MOVE

Micro Focus では、送り出し側の途中から始まる項目への `MOVE` の結果は、指令 `BYTE-MODE-MOVE` によります（HRCDRHCDIR8G）。以前の版が作った Java は、ポインターによって項目がそこにある場合に気付きませんでした。現在は `cobaltite run` と同じです。ここでは `B` は `LINE-1` の 3 文字目にあります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHIFT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-1.
          05 HEAD PIC X(2) VALUE "ab".
          05 TAIL PIC X(6) VALUE "cdefgh".
       01 COPY-1 PIC X(8).
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION.
           SET ADDRESS OF B TO ADDRESS OF TAIL
           MOVE LINE-1 TO B
           DISPLAY LINE-1
           STOP RUN.
```

指令がなければ、実行はこの `MOVE` で終わります。

`not supported: a MOVE from LINE-1 to an item which starts within it, without BYTE-MODE-MOVE, with which several bytes are moved at once, how many depends on the system`

プログラムが何をすべきかを決めてください。

| 書くもの | その後の `LINE-1` |
| --- | --- |
| プログラムの前に `$SET BYTE-MODE-MOVE` | `abababab`：文字を一つずつ転記する |
| 次のように、別の項目を通す `MOVE` | `ababcdef`：すべての文字が元のまま |

```
           MOVE LINE-1 TO COPY-1
           MOVE COPY-1 TO B
```
