# 以前の Cobaltite と違う結果

この文書は英語版 [`docs/using/other-results.md`](../../using/other-results.md) の翻訳です。正式なのは英語版です。

どのプログラムが以前の Cobaltite と違うものを計算し、書き、表示するか、そして何をするか。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [Java への変換](../translation/java.md) · [文書の目次](../README.md#文書の目次)

| 影響を受けるプログラム | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| IBM メインフレームの方言：[30 桁を超える途中の結果](#30-桁を超える途中の結果)、`ARITH(EXTEND)` では 31 桁 | `ON SIZE ERROR` を実行するか、実行が止まる。Java はすべての桁で計算 | 先頭の桁が失われ、警告が出て、実行は続く | 演算の順序を変える |
| IBM メインフレームの方言の Java：[商が 30 桁を超える `DIVIDE … REMAINDER`](#30-桁を超える途中の結果) | `ON SIZE ERROR` を実行。この句がないときは警告が出ず、余りが違うこともある | `run` と同じく商の先頭の桁が失われ、警告が出る | 商が収まるかどうかを先に調べ、変換し直す |
| GnuCOBOL：ファイルがそのために開かれていないときの、[短すぎるレコードの `WRITE` や `REWRITE`、または長すぎるレコードの `REWRITE`](#短すぎるか長すぎるレコード) | 状態 44 | `WRITE` は 48、`REWRITE` は 49、`READ` のない `REWRITE` は 43 | これらの状態も調べる |
| GnuCOBOL：[定数の中のタブ](#gnucobol-の定数の中のタブ) | 定数にタブ X"09" が入っていた | cobc 3.2 と同じく次のタブ位置までの空白になる。文字が変わり、長さも変わることが多い | タブが必要なところに `X"09"` と書き、コンパイルと変換をし直す |
| ほかのすべての方言：同じ場合と、長すぎるレコードの `WRITE` | 状態 44 | そこで `UFI056` により実行が止まる | 先にファイルを開くか、`--unspecified UFI056=unguaranteed` で GnuCOBOL の状態を受け入れる |
| IBM、ISO 1985、Micro Focus：[自分の作用対象の添字を変える `STRING`、`UNSTRING`、`INSPECT TALLYING`](string-subscripts.md) | 一部の作用対象は変わった後の添字を使う | すべて文の実行前の添字を使う | 変わった後の添字が必要なら、文を 2 つに分ける |
| すべての方言：送出し側の添字または送出し側そのものを変える、[複数の項目への `MOVE`](move-subscripts.md) | その後の、集団項目など別の種類の受取り側には、変わった後の添字の要素が入った | すべてに文の実行前の送出し側が入る。GnuCOBOL では、添字も部分参照もない送出し側は受取り側ごとに読み直す | 変わった後のものが必要なら、文を 2 つに分ける |
| IBM、ISO 1985、Micro Focus、RM/COBOL：[`CORRESPONDING` を指定した `MOVE`、`ADD`、`SUBTRACT`](move-subscripts.md#corresponding) で、ある組が集団項目の添字を変えるもの | 次の組は別の要素を使った | すべての組が文の実行前の要素を使う | 組ごとに文を書く |
| IBM、ISO 1985、RM/COBOL、Micro Focus：自分の作用対象の添字を変える [`INITIALIZE`](move-subscripts.md#initialize) | 後の項目は変わった後の添字を使った | すべて文の実行前の添字を使う。それを使い、有効でなければ実行が止まる | 変わった後の添字が必要なら、項目ごとに `INITIALIZE` を書く |
| GnuCOBOL：添字を持ち、符号が正しくない（`12A` など）`USAGE DISPLAY` の数字を複数の項目に移す `MOVE P(I) TO N G` | `P(I)` の符号も直した | cobc 3.2 と同じく `P(I)` は変わらない。`G` には以前と同じく正しい数字が入る | `P(I)` を直したいときは、`MOVE P(I) TO N` の後に `MOVE P(I) TO G` と書く |
| `URR061=unguaranteed` の IBM：[複数の項目への `MOVE`](overlapping-operands.md#手順の順に続ける) で、受取り側の 1 つが送出し側を変え、後の 1 つがその中から始まるもの | 後の受取り側には、文がそこに入れたものが入った | 文の実行前の送出し側が入る | 不要。または、送出し側を別の項目に移しておく |
| GnuCOBOL：[小数のある数や除算で求める位置](strings-functions.md)、たとえば `A(W + W:1)` | 合計の小数を切り捨て | cobc 3.2 と同じく、各作用対象と各商の小数を切り捨て | 先に位置を整数の項目に計算する |
| Java：開いているファイルへの `WRITE` や `REWRITE` で、`OCCURS DEPENDING ON` がレコードを短くしすぎる場合 | レコードを書き、状態 00 | 書かず、状態 44。`run` と同じ。[Micro Focus と IBM では実行が止まる](occurs-count.md) | 変換し直し、ファイルも作り直す |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` や `ENVIRONMENT-NAME` の [`ON EXCEPTION` と `NOT ON EXCEPTION`](#environment-value-の例外) | Micro Focus：どちらも実行しない。GnuCOBOL：拒否 | `run` と同じく実行 | 変換し直す |
| Java：[`PIC N` の項目](#java-での各国文字)と `ZERO` や `SPACE` の比較、字類条件、部分参照、`STRING`、`UNSTRING`、`INSPECT` | バイトを文字として扱う | 各国文字 1 つが 1 つの位置。`run` と同じ | 変換し直す |
| Java：商の `PICTURE` に `P` がある [`DIVIDE … REMAINDER`](#商に-p-があるときの剰余) | 違う剰余 | 商が実際に持つ値による剰余 | 変換し直す |
| `run`、コンパイルしたプログラム、Java で、IBM メインフレームの方言か、Micro Focus の `ARITHMETIC"OSVS"`、`"VSC2"`、`"ENTCOBOL"`、`"OS390"` を使うもの：[同じ文](#商に-p-があるときの剰余) | 商全体による剰余 | 商が実際に持つ値による剰余 | コンパイルと変換をし直す。商全体による剰余が必要なら、`P` のない項目に入れる |
| IBM メインフレームの方言：`ROUNDED` を付けた、または商が数字編集項目である[同じ文](#商に-p-があるときの剰余) | 実行された | 実行の前に拒否（`UAR026`） | `P` のない項目に入れるか、商が実際に持つ値による剰余を受け入れる |
| `REMAINDER"2"` の Micro Focus：[同じ文](#商に-p-があるときの剰余) | 実行された | 実行の前に拒否（`UAR025`） | `P` のない項目に入れるか、商が実際に持つ値による剰余を受け入れる |
| プリコンパイラのオプションのない Micro Focus：`EXEC SQL` で [8 バイトを超える 2 進ホスト変数](input/sql.md#procobol-を使わないときの-8-バイトを超える-2-進ホスト変数)（`PIC S9(19) COMP-5` など）を使う | 実行した | 実行前に拒否 | プリコンパイラのオプションを指定するか、`COMP-3` の項目を使って転記する |
| Pro\*COBOL：[語が `REPLACING` にあるか、中に `COPY` がある `EXEC SQL` または `EXEC ORACLE` のブロック](input/procobol-options.md#procobol-exec-sql-in-replacing)。`USR013=unguaranteed` で `REPLACE` が登録集の上に作るブロックと、登録集の `REPLACE` 文が変えるブロックも含む | 動いた | 実行前に拒否 | ブロックの全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書く。登録集の `REPLACE` に対しては、その前に `REPLACE OFF` を書く |
| Db2 の `EXEC SQL`：[ブロックの中の `COPY` 文](input/procobol-options.md#procobol-exec-sql-in-replacing) | 登録集の文字列で動いた | 実行前に拒否 | 登録集の文字列をブロックに直接書く |
| どのプリコンパイラの `EXEC SQL` でも：登録集のない `COPY` 文が[ブロックの中](input/procobol-options.md#procobol-exec-sql-in-replacing)にあるもの、または `--preprocess` がないもの。Pro\*COBOL ではそこにある `-INC` と `++INCLUDE` も同じ | 動き、データベースは文字列 `COPY NOPE.` を受け取った | 実行前に拒否 | OpenESQL：`--preprocess` を付けて `-I` で登録集のフォルダーを指定する。Pro\*COBOL と Db2：ブロックに文字列を直接書く |
| Pro\*COBOL：[`REPLACE` が記述項か集団項目を変えるホスト変数](replace.md#exec-sql-の中の-replace)。COMP5=YES ではほかの 2 進項目も含む。`REPLACE` が変える `EXEC ORACLE` も同じ | 動いた | 実行前に拒否（`USR013`） | 最終的な内容で文字列を書く。`--unspecified USR013=unguaranteed` で以前の結果になる |
| Pro\*COBOL：[記述項の一部が `COPY` の登録集にあるホスト変数](input/procobol-options.md#procobol-host-partly-in-copy)。`01 P COPY M.` など。または記述項がその `REPLACING` にあるもの | 動いた | 実行前に拒否 | 記述項の全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書く。登録集に `VALUE`、終止符、注記しかない場合は、`--unspecified USQ140=unguaranteed` で以前の結果になる |
| Pro\*COBOL：[登録集の記述項が記述するホスト変数](input/procobol-options.md#procobol-host-partly-in-copy)。`PICTURE` や `OCCURS` のレベル 78、`SAME AS`、型、レベル 66、記述項全体への `REPLACE` | 動いた | 実行前に拒否 | それを記述するものをプログラムか `EXEC SQL INCLUDE` のメンバーに書く |
| COMP5=YES の Pro\*COBOL：[`USAGE COMP` が `COPY` の `REPLACING` に書かれた 2 進項目](input/procobol-options.md#procobol-comp5) | `COMP-5` | 登録集の項目と同じく `COMP` | `COMP-5` が必要なら、そう宣言する |
| COMP5=YES の Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca)、または Oracle が書くほかの領域 | 動いた | `CALL "SUB" USING SQLCA` と同じく実行前に拒否（`UDT053`） | `SQLCA5` を取り込むか、`--unspecified UDT053=unguaranteed` で COMP-5 を受け入れる |
| Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy) で、`COPY` の登録集にもう一つの P があるもの | プログラムにあるほうを渡した | P が COBOL にとってあいまいなので実行前に拒否 | 項目にほかにない名前を付けるか、そのような項目へ `MOVE` してその名前を書く |
| COMP5=YES の Pro\*COBOL：[記述項の中に `COPY` があるか、`PICTURE` が登録集のレベル 78 を必要とする `COMP`、`COMP-4`、`BINARY`、`VARYING` の項目](input/procobol-options.md#procobol-comp5)。`01 N COMP COPY P9.` など | `COMP-5` | 実行前に拒否（`USQ141`） | 記述項の全体を書くか、`COMP-5` と宣言する。`--unspecified USQ141=unguaranteed` では `COMP-5` のまま |
| Java：Micro Focus の [`INIT-BY-TYPE` での指標名](#指標名の最初の値) | 別の値 | 1 | 変換し直す |
| Java：[`SYNCHRONIZED` が空けるバイト](#synchronized-が空けるバイト) | X'00' のところが空白 | `run` と同じ | 変換し直す |
| Java：集団への `MOVE` や呼び出したプログラムが、集団の数字項目に入れた[数字でない文字](#数字でない文字) | 数字に変わった | そのまま残る（`run` と同じ） | 変換し直す |
| Java：IBM メインフレームの方言で、短いレコードを読んだ後に[レコード領域の一部へ `MOVE` する](#レコード領域の残り)場合 | 残りを定義済みとして扱う | 残りを使うところで実行が止まる。`run` と同じ | レコードにあるものだけを読むか、領域全体を埋める |
| IBM メインフレームの方言：ポインターの比較、`ADVANCING`、`LINAGE`、`JSON GENERATE`、`XML GENERATE`、または `RELATIVE KEY`、`LINK` と `XCTL` のプログラム名としての、[短いレコードが未定義のまま残した項目](#短いレコードが未定義のまま残す項目) | そのバイトにあった内容で続行 | そこで実行が止まる | 先にレコードの長さを調べる |
| Java で、[入力の記述](input/README.md)がパラメーターのすべてを示していない場合：`GO TO … DEPENDING ON` の数や `CALL` の名前が[示されていない部分にある](#記述が示していない数と名前) | `GO TO` は次の文に進み、`CALL` は読める名前のないメッセージで止まった | `run` と同じく、そこで実行が止まる | 記述でその項目に値を与え、翻訳し直す |
| `run` で、[入力の記述](input/README.md)がパラメーターのすべてを示していない場合：その部分にある [`FILLER` を含む集団項目の `INITIALIZE`](#initialize-が変えない-filler) の後に、集団項目全体を使う | 誰も与えていないバイトのまま実行が続いた | Java と同じく、そこで実行が止まる | `INITIALIZE` の前に集団項目へ転記するか、記述で残りを与える |
| 同じ記述がある `run`：その部分にあるポインターの `SET`、または項目の `ACCEPT` と、その後の使用 | 項目が不明なため、実行が止まった | 項目に値があるため、実行が続く | 何もしなくてよい |
| Java：[クラスの名前が、変換後のコードが使う Java のクラスと同じになるプログラム](#java-のクラスの名前)、たとえば `SHORT`、`INTEGER`、`LOCAL-DATE` | javac がクラスを拒否 | クラスに番号が付く。`Short2` や `LocalDate2` | 番号の付いたクラスを起動する |
| Java：`FILE STATUS` も `USE` 手続きもない[ファイルの文の失敗](files.md)で、ファイル名が項目にあり（`ASSIGN TO DYNAMIC`）、ファイルを一度も開いていないか、その後で項目が変わった場合 | メッセージに名前がない（`reading F () failed with the status 47`）か、最後の `OPEN` のときの名前 | そのとき項目にある名前。`reading F (f.dat) failed with the status 47`。`run` と同じ | 何もしなくてよい。変換し直すとメッセージが変わる |
| Java：[項目の一部の `INITIALIZE`](#項目の一部の-initialize)（`INITIALIZE A(3:2)` など） | 変換が拒否された | その部分が空白になる（`run` と同じ）。数字項目の一部はまだ対応していない | 変換し直す |
| Java：表の中の項目に対する、定数による `REPLACING` を指定した `INITIALIZE`、または表の中の編集項目の `INITIALIZE` | `javac` がクラスを拒否、または変換が拒否された | `run` と同じ | 変換し直す |
| Java で `GC` 以外の方言：定数による `REPLACING` を指定した `INITIALIZE G(I)` で、`I` が `G(I)` の記憶域にあり、設定する 2 つの項目の間に設定しない項目があるもの | 後の項目は別の要素のものになり、メッセージはなかった | `run` と同じく、すべて同じ要素のもの | 変換し直す |
| すべての方言：[PICTURE の後のコンマと空白](#picture-の後のコンマ)。例：`PIC 99, VALUE 5` | コンマが文字列の一部になり、項目は 1 バイト長い編集項目になるか、プログラムが拒否された | コンマは分離符 | コンパイルと変換をやり直す。この項目を含むレコードのファイルは書き直す |
| Java：`RD` か `GENERATE` がコピーブックにある、[`SUM` のある報告書](#java-でのコピーブックにある報告書) | 合計が 0 だった。コピーブックで `GENERATE` の前にある文が二度実行されることがあった | `run` と同じ | 変換し直し、報告書を作り直す |
| Micro Focus：[画面節の集団項目に書いた句](#画面の集団項目の句)。例：`01 S BLANK SCREEN JUSTIFIED` | 集団項目そのものにだけ効く句があり、`JUSTIFIED` はまったく効かなかった | 各項目に書いたときと同じく、集団の中の項目に効く。`BELL`、`ERASE`、`BLANK LINE`、`SIGN` は集団項目では拒否する（`USC051`、`USC052`） | 句を、必要な項目に書く |
| Micro Focus：[一方のプログラムが `EXTERNAL AS "rec"`、他方が `AS "REC"`](calls.md#external-as-の大文字と小文字)、または `01 REC EXTERNAL.` と `AS "rec"` | 一つのレコード | 二つのレコードで、内容は別々。何も知らせません | すべてのプログラムで定数を同じ文字で書く |
| IBM と Micro Focus：[自分の項目と、それが戻ってくるパラメータまたはアドレスとの間の文](overlapping-operands.md#自分の項目がパラメータとして戻る場合)。例えば `CALL "AGAIN" USING KEPT` の後の `MOVE GIVEN(3:6) TO KEPT(1:6)` | メッセージなしで続き、`KEPT` は `CDEFGHGH` になった | そこで実行が止まる（`URR061`） | 先にパラメータを別の項目へ転記する。`--unspecified URR061=unguaranteed` で、警告付きで元の結果になる |
| IBM と Micro Focus：[アドレスがないか添字が範囲外で、文が使わない作用対象](overlapping-operands.md#存在しない作用対象)。例えばゼロで割る `DIVIDE` の `REMAINDER` | 別の作用対象と記憶域を共有する可能性があれば、文の前で実行が止まった | 続く。文に別の誤りがあれば、先に達する方が表示される | 何もしない |
| `run` とコンパイルしたプログラムで、[内容の分からないバイトがある](#receivers-and-subscripts-while-bytes-are-not-known)とき：文が達しない、または前の受け取り側が変える、正しくない添字や値のない項目 | 実行が止まった | Java と同じく続く | 何もしなくてよい |
| 同じ場合の、[添字の項目の後にある 2 進の受け取り側](#receivers-and-subscripts-while-bytes-are-not-known)。`ADD 1 TO K TN(K)` など。Micro Focus では `SET ADDRESS OF NM E(TN(1)) TO PT` も（これは Java でも） | バイトにあった内容で続いた | 止まる：`TN is used, but what is in it is not known`、または `READ left it undefined` | 文の前に項目に値を入れる。`SET ADDRESS OF` は 3 つの文に分ける |
| 短いレコードの後の IBM メインフレームの方言と、変数がない `ACCEPT ... FROM ENVIRONMENT` の後の Micro Focus：[一方が他方の位置を変えるポインターの `SET`、または `RETURNING` の項目が見つからない `CALL`](#receivers-and-subscripts-while-bytes-are-not-known)があり、その後でそのようなバイトを使う | バイトにあった内容で続いた | 後で使う所で止まる | 使う前にバイトに値を入れる |

## 30 桁を超える途中の結果

**`ARITH(COMPAT)` では、文の途中の結果は最大 30 桁です。それを超えると先頭の桁が失われますが、桁あふれではありません。** Enterprise COBOL 6.5 の Programming Guide は、各段階が何桁を持つかと、"the program continues running" であることを述べています（付録 A、837-840 ページ）。`ON SIZE ERROR` は "applies only to final results, not to any intermediate results" です（Language Reference 6.4、297 ページ）。

最初の文の積は 31 桁なので、先頭の桁が失われます。2 番目の文は先に割ります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

`--dialect IBM` では次のように表示し、

```text
000000000000000005
000020000000000005
```

1 回の実行につき 1 度、次の警告を出します。

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

掛ける前に割ってください。最初の行に `CBL ARITH(EXTEND)` を書くと 31 桁になり、最初の文も正しくなります。`cobaltite java` はこのオプションを拒否します。

**`REMAINDER` 付きの `DIVIDE` の商も、このような結果です。** "The quotient used to calculate the remainder is in an intermediate field" です（Language Reference 6.5、347 ページ）。ここでは商が 35 桁で、後ろの 30 桁はすべてゼロなので、収まらないことはどこにも現れません。`IF` で、収まるかどうかを先に調べます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC V9(17) VALUE .00000000000000001.
       01 Q PIC 9(18).
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
               ON SIZE ERROR DISPLAY "TOO LARGE"
               NOT ON SIZE ERROR DISPLAY Q
           END-DIVIDE
           IF A / 999999999999999999 > B
               DISPLAY "TOO LARGE"
           END-IF
           GOBACK.
```

`--dialect IBM` では次のように表示し、同じ警告を出します。

```text
000000000000000000
TOO LARGE
```

`cobaltite java` は、以前はこの文で `ON SIZE ERROR` を実行していました。このようなプログラムは変換し直してください。

**`ON SIZE ERROR` がないとき、Java も警告を出すようになりました。商と除数の小数桁が合わせて 30 桁を超えると、余りが変わることがあります。** このとき、2 つの積は小数 30 桁に切られます。ここでは合わせて 36 桁です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TINY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 999999999999999998.
       01 B PIC V9(18) VALUE .000000000000000007.
       01 Q PIC V9(18).
       01 R PIC V9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
           DISPLAY R
           GOBACK.
```

どの方法でも次のように表示します。以前の Java はゼロを表示しました。

```text
999994000000000000
```

Programming Guide 837 ページの表では、ここの積は小数 18 桁で、最後の桁は 1 になります。どの方法もまだそうなっていません。小数桁の少ない項目で割るか、商の小数桁を減らしてください。

30 桁を超えるべき乗（`**`）は、まだこうなりません。べき乗の内部の結果が何桁かをマニュアルが述べていないため、桁あふれのままです。

## 短すぎるか長すぎるレコード

**GnuCOBOL では、ファイルの状態がレコードの長さより先です。** 出力用に開かれていないファイルへの `WRITE` は、長さに関係なく 48 になります。レコードを書けるか置き換えられる場合だけ、文字の足りないレコードが 44 になります。これは cobc 3.2 で測定したものです。

ISO は実装者に任せており、IBM と Micro Focus のマニュアルには書かれていません。そのため、ほかのすべての方言では、両方が成り立つところで実行が [`UFI056`](../unspecified-behaviour.md) により止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

`--dialect GC`、または `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed` では、次のように表示します。以前の Cobaltite では 1 行目が 44 で、Java の 2 行目は 00 でした。`--dialect MF --unspecified URR060=unguaranteed` では 48 と 00 を表示します。そこでは、`RECORD VARYING … DEPENDING ON` の数値だけが有効でない長さを与えます。

`URR060=unguaranteed` がないと、`--dialect MF` や `IBM` では最初の `WRITE` で実行が止まります。反復回数が [`OCCURS` の最初の数より小さい](occurs-count.md)ためです。

```text
48
44
```

**長すぎるレコードも影響を受けます。** ここでは `N` が 9 文字を与えますが、ファイルのレコードは最大 5 文字です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

`--dialect MF` または `IBM` では、最初の `WRITE` で実行が `UFI056` により止まります。以前の Cobaltite では 3 回とも 44 でした。`--unspecified UFI056=unguaranteed` では次のように表示します。

```text
48
49
44
```

## ENVIRONMENT-VALUE の例外

**Java では、環境変数のための `DISPLAY` の句が実行されます。** 名前が選ばれていないときの値が例外です（HRLHLHPDF80D）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

`--dialect GC` や `MF` では次のように表示します。以前の Java は、Micro Focus では空の行を 2 つ表示しました。

```text
no name
set    
```

## Java での各国文字

**Java では、`PIC N` の項目の 1 文字が 1 つの位置です。** `ZERO` と `SPACE` は項目と同じ長さです（Enterprise COBOL 6.4 の Language Reference、75、277、358 ページ）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

`--dialect IBM` では次のように表示します。以前の Java は `not zero`、`not bc`、`8` を表示しました。

```text
zero
bc
4
```

## 商に P があるときの剰余

**剰余は商の項目が持つ値によるものです。** 商 176 は `PIC 9(3)PP` では 100 で、1234 - 7 * 100 は 534 です。IBM メインフレームの方言でも同じです。商は「identifier-3, the quotient」です（Enterprise COBOL 6.4 Language Reference、338 ページ）。`--dialect IBM` ではプログラムは `001 534` を表示します。以前は `001 002` でした。

**IBM では、`ROUNDED` を付けた同じ文と、商が数字編集項目である同じ文を、実行の前に拒否します。** このとき商は中間の項目にあり、項目にない桁を中間の項目が持つかどうかを、ページは述べていません。これは [UAR026](../unspecified-behaviour.md#登録済みの点) の点です。このようなプログラムは以前は実行され、002 になりました。`P` のない項目に入れるか、警告を出して 534 を受け入れてください。`cobaltite run --dialect IBM --unspecified UAR026=unguaranteed PROG.cbl` とするか、`cobaltite.toml` の `[unspecified]` の下に `rules = { UAR026 = "unguaranteed" }` と書きます。

**Micro Focus では、`ARITHMETIC` は剰余を変えません。`REMAINDER"2"` はここでは拒否します。**

- `$SET ARITHMETIC"VSC2"` ではプログラムは `001 534` を表示します。以前は `001 002` でした。剰余のための商は項目が持つ商です（HRLHLHPDF80E）。`ARITHMETIC` は式の途中の結果についてのものです。
- `$SET REMAINDER"2"` では、プログラムを実行の前に拒否します。指令のページが、その商の最後の桁の位置を述べていないためです（HRCDRHCDIR96）。これは [UAR025](../unspecified-behaviour.md#登録済みの点) の点です。`P` のない項目に入れるか、警告を出して 534 を受け入れてください。`cobaltite run --dialect MF --unspecified UAR025=unguaranteed PROG.cbl` とするか、`cobaltite.toml` の `[unspecified]` の下に `rules = { UAR025 = "unguaranteed" }` と書きます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

`--dialect GC` では次のように表示します。以前の Java は `00100 002` を表示しました。`--dialect MF` では `001 534` です。

```text
00100 534
```

## 指標名の最初の値

**Java では、`INIT-BY-TYPE` が有効なとき、`WORKING-STORAGE SECTION` の指標名は 1 から始まります**（GUID-FC6FFD2F）。

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

`--dialect MF` では次のように表示します。以前の Java は `538976288` を表示しました。

```text
000000001
```

## SYNCHRONIZED が空けるバイト

**Java では、空いたバイトは `run` と同じです。** このプログラムは、そのうち X'00' のものをピリオドで表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

`--dialect GC` や `IBM` では次のように表示します。以前の Java は `N ..` を表示しました。

```text
N...
```

## 数字でない文字

**Java では、集団は `MOVE` で入った文字を、中の項目が数字でもそのまま保ちます。** 呼び出したプログラムがパラメーターに入れた文字も同じです。このような数字項目を文字と比較したり文字項目に転記したりすると、その項目の文字が使われます。符号が先頭または独立の場合、以前の Java は停止しました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          02 N PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
           MOVE ALL '1A' TO G
           DISPLAY G
           GOBACK.
```

`--dialect GC`、`IBM`、`MF` では次のように表示します。以前の Java は `1111` を表示しました。

```text
1A1A
```

## レコード領域の残り

**Java では、レコード領域の一部への `MOVE` で残りが定義されることはありません。** 短いレコードの後の残りは "is undefined" で（Enterprise COBOL 6.4 の Language Reference、429 ページ）、使うところで実行が止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

`--dialect IBM` では最初の `DISPLAY` が次のように表示し、2 番目で実行が止まります。以前の Java は残りを空白として表示しました。

```text
ABCXY
```

メッセージ：

```text
R is used, but READ left it undefined
```

## 短いレコードが未定義のまま残す項目

**IBM メインフレームの方言では、読んだレコードの終わりより後のバイトを使う文で実行が止まります。** その内容は "is undefined" です（Enterprise COBOL 6.4 の Language Reference、429 ページ）。次の 2 つはまだ検査されず、バイトの中身のまま実行が続きます。`FILE STATUS` や `RELATIVE KEY` の前にある表の要素数と、`GIVING` や `RETURNING` の後の項目の添字と長さです。次のものも使用に当たります。

- 条件の中のポインター（`IF P = NULL` など）
- `WRITE … ADVANCING` の行数
- `LINAGE` の項目。ページが始まるとき、つまり `OPEN OUTPUT` と `OPEN EXTEND`、および `ADVANCING PAGE` 付きの `WRITE` かページに収まらない `WRITE` で使われます（190 ページ）。改ページしない `WRITE` では使われません
- `JSON GENERATE` と `XML GENERATE` が書き出すものと、`SUPPRESS … WHEN` の項目（条件がそれを使うため）。`WHEN` のない `SUPPRESS` で省かれる項目は使用に当たりません。短いレコードにない項目は、こうして省くことができます
- 文が必要とする `RELATIVE KEY`
- `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` が何も入れなかった項目を、その後で使うこと

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTREC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC 9(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       01 J PIC X(40).
       01 C PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           IF L < 6
              JSON GENERATE J FROM K COUNT C
              DISPLAY J(1:C)
           END-IF
           JSON GENERATE J FROM R COUNT C
           DISPLAY J(1:C)
           CLOSE F
           GOBACK.
```

`--dialect IBM` では最初の `JSON GENERATE` が次のように表示し、2 番目で実行が止まります。

```text
{"K":"ABC"}
```

メッセージ：

```text
N is used, but READ left it undefined
```

このような項目を使う前に、プログラムの `L` のようにレコードの長さを調べるか、`READ` の後でその項目に値を入れてください。

## PICTURE の後のコンマ

**後に空白か行の終わりが続くコンマは PICTURE 文字列を終わらせ、文字列には含まれません。** したがって `PIC 99, VALUE 5` は 2 桁の数字です。以前の Cobaltite はコンマを文字列に含めたため、項目は 1 バイト長い編集項目になり、その集団とレコードも長くなりました。この規則はどの方言でも同じです（Micro Focus：HRLHLHCLANU904、Enterprise COBOL 6.4 Language Reference、50 ページ）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PART.
          05 PART-COUNT PIC 99, VALUE 5.
          05 PART-PRICE PIC 9,999, VALUE "1,234".
          05 PART-SHELF PIC 99,.
       PROCEDURE DIVISION.
           MOVE 7 TO PART-SHELF.
           DISPLAY PART "/".
           GOBACK.
```

次のように表示します。以前の Cobaltite は Micro Focus では `05,1,234 07,/` と表示し、ほかの方言ではプログラムを拒否しました。

```text
051,23407,/
```

- **ファイル：** この項目を含むレコードは短くなりました。ファイルを書き直すか、古いファイルの記述ではコンマを文字列に含めてください。
- **項目にコンマを残すには、** `PART-SHELF` のように句を記述項の最後に置き、コンマの直後に終止符を書きます。
- **拒否されるもの：**
  - `PIC 99, VALUE "05,"`。メッセージは `a number needs a numeric VALUE` です。`VALUE 5` と書いてください。
  - `PIC 9,999, VALUE "1,234,"`。メッセージは `the VALUE is longer than the item` です。`VALUE "1,234"` と書いてください。
- **コンマと記述項の終止符の間に空白がある場合、** たとえば `PIC 99, .` では、コンマは分離符です。IBM では文字列の一部で、`PIC 99. .` の最初の終止符も同じです（Language Reference、794 ページ）。ただし、その記号を含めて文字列が正しい場合に限ります。そのため IBM では `PIC 99. .` の項目とそのレコードが 1 バイト長くなります。ファイルを書き直すか、終止符を 1 つ取り除いてください。ISO 2002 以降と Hitachi ではプログラムは拒否されます（`UDT076`）。`PIC 99,.` か `PIC 99.` と書いてください。
- **空白がない場合、** たとえば `PIC 99,VALUE 5` では、コンマは文字列の一部で、プログラムは拒否されます。
- **GnuCOBOL** では cobc 3.2 と同じくコンマを 2 つまで取り除き（`PIC 99,, VALUE 5`）、`PIC 99., VALUE "12."` と、文字列の直後の全角空白を拒否します。

## 記述が示していない数と名前

**Java では、入力の記述が不明のままにしたパラメーターの部分に数や名前があると、`GO TO … DEPENDING ON` と `CALL` で実行が止まります。** 以前の Java はそのバイトを数として扱ったため、`GO TO` は次の文に進み、`CALL` は名前の読めないプログラムについてのメッセージで止まりました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 N PIC S9(9) COMP-5.
          05 P-NAME PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY K
           GO TO FIRST-WAY OTHER-WAY DEPENDING ON N.
           DISPLAY 'NONE'
           GOBACK.
       FIRST-WAY.
           DISPLAY 'FIRST'
           GOBACK.
       OTHER-WAY.
           DISPLAY 'OTHER'
           GOBACK.
```

次の記述（そのファイルは `COBALTITE_INPUT` で指定します）では、

```toml
format = 1

[[parameters]]
name = "P"
rest = "unknown"
[parameters.values]
K = "A"
```

プログラムは次のように表示して止まります。

```text
A
```

メッセージ：

```text
N is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

`[parameters.values]` の下でこのような項目に値を与えてください。

```toml
N = 2
P-NAME = "SUBPROG"
```

## 項目の一部の INITIALIZE

**Java は、部分参照の付いた項目の `INITIALIZE` を変換します。`run` やコンパイルしたプログラムと同じく、その部分は空白になります。** 以前は `not supported in Java: INITIALIZE CODE-1(3:2)` で変換が拒否されました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEARS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-1 PIC X(6) VALUE "ABCDEF".
       PROCEDURE DIVISION.
           INITIALIZE CODE-1(3:2)
           DISPLAY CODE-1
           STOP RUN.
```

次のように表示します。

```text
AB  EF
```

Java は、数字項目（`PIC 9(6)` など）の一部にはまだ対応していません。変換は `not supported in Java: setting some of the digits of CODE-1` で拒否されます。

## INITIALIZE が変えない FILLER

**`INITIALIZE` は `FILLER` に何も入れないため、入力の記述が示していない `FILLER` は不明のままです。** その後で集団項目全体を使うと、実行が止まります（HRLHLHPDF90B）。名前のある項目は使えます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPTIED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 FILLER PIC XX.
          05 N PIC 9.
       PROCEDURE DIVISION USING P.
           INITIALIZE P
           DISPLAY N
           IF P = SPACES DISPLAY 'EMPTY' END-IF
           GOBACK.
```

上のプログラム `CHOICE` の記述から `K` の値を除いたものを使うと、プログラムは次を表示して止まります。

```text
0
```

メッセージ：

```text
P is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

`INITIALIZE` の前に `MOVE SPACES TO P` を書くか、記述で `rest = "spaces"` を与えてください。

## Java でのコピーブックにある報告書

**`RD` と `GENERATE` がどこにあっても、Java のプログラムは `run` やコンパイルしたプログラムと同じように報告書の合計に加えます**（HRLHLHRWRI10）。以前の Cobaltite では、記述項が `GENERATE` と別のファイルにあると、`SUM` のある項目がすべて 0 でした。`RD` がコピーブックにあるとき、`GENERATE` がコピーブックにあるとき、両方が二つのコピーブックにあるときです。何も知らせませんでした。たとえば、プログラムの報告書節に `copy "list.cpy".` があり、`list.cpy` が次のとおりだとします。

```cobol
rd r1 control is c.
01 d1 type detail line plus 1.
 02 column 1 pic x value "D".
 02 column 2 pic 9(6) source a.
01 type control footing c line plus 1.
 02 column 1 pic x value "T".
 02 column 2 pic 9(6) sum a.
```

`A` を 1、次に 20 にして `GENERATE D1` を実行すると、次のように印刷します。以前は最後の行が `T000000` でした。

```text
D000001
D000020
T000021
```

もう一つ、誤った結果がありました。`ag.cpy` に `ADD 1 TO A` と `GENERATE D1` があり、二つの複写が続いていると、二つ目の `ADD` が二度実行されました。

```cobol
    copy "ag.cpy".
    copy "ag.cpy".
```

**以前は続いたプログラムが、今は止まることがあります。** `SUM` の項目に、`PIC 9(4)` の `ab12` のように数でない文字があると、`RD` か `GENERATE` がコピーブックにある以前の Java のプログラムは、それを加えず、0 を印刷して続きました。今は、`run` やコンパイルしたプログラムと同じく、その `GENERATE` で状態 3 で止まります。Micro Focus では次のように書きます。ソースの位置は含みません。位置は `run` が示します。

```text
'ab12' is not a number (error 163, COBRT163: the characters of a numeric item do not agree with its picture)
```

`GENERATE` の前に項目へ数を入れるか、`IF A NUMERIC` で調べます。

- **影響を受けるプログラム：** Java に変換した、報告書節と `COPY` のあるプログラム。`run` とコンパイルしたプログラムは正しい結果でした。
- **すること：** プログラムを変換し直し、報告書を作り直します。そのプログラムが変えた項目（ここでは `A`）は、ファイルの中でも誤っていることがあります。

## 画面の集団項目の句

**Micro Focus の画面節で集団項目に書いた句は、集団の中で、その句を書ける項目のすべてに効きます。** `DISPLAY` や `ACCEPT` が中の一つの項目だけを指定するときも同じです。同じ句が複数のレベルにあれば、最も内側のものが効きます（HRLHLHPDF501）。`run` とコンパイルしたプログラムがこのように動きます。Java は画面をすべて拒否します。

| 集団項目の句 | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| `JUSTIFIED` | 無視 | 英数字項目と英字項目に効く。数字項目と編集項目には効かない（HRLHLHPDF50G、HRLHLHPDF40B） |
| `BLANK WHEN ZERO`（集団に数の項目があるとき） | 無視、その後は拒否 | `S` のない数字項目と数字編集項目に効く（HRLHLHPDF506）。`NOBWZSTAR` では `*` のある PICTURE には効かない |
| `BLANK SCREEN`（集団の中の一つの項目を `DISPLAY` するとき） | 画面の残りがそのまま残った | 集団の `DISPLAY` と同じく、先に画面を消去する（HRLHLHPDF505）。ウィンドウ構文（`DISPLAY WINDOW`）を使った後では、項目に `BLANK SCREEN` を書いたときと同じく、そこで `USC038` で止まる |
| 項目や集団項目の `CONTROL` に `NO BLANK SCREEN` があり、外側の集団項目に `BLANK SCREEN` があるとき | 集団の `DISPLAY` で画面を消去した | 語はその項目に効く。表示するほかの項目に `BLANK SCREEN` が残っていれば、画面を消去する（HRLHLHPDF509） |
| 最初でない集団項目や項目の `BLANK SCREEN` | それより前の記述項が表示したものが消えた | 句がどこにあっても、何かを表示する前に画面を一度消去する（HRLHLHPDF505） |
| 項目や集団項目の `CONTROL` の項目に、`NO` と句のもう一方の形があるとき：`BLANK SCREEN` に `NO BLANK LINE`、`HIGHLIGHT` に `NO LOWLIGHT`、`UPPER` に `NO LOWER`、`ERASE EOS` に `NO ERASE EOL`、およびそれぞれの逆 | 句が取り消された | 句は残る。`NO` が取り消すのは、それが指す形だけ（HRLHLHPDF509） |
| `CONTROL` の項目に `BLANK SCREEN` があるとき | 集団の項目ごとに画面を消去し、最後の項目だけが残った | すべての項目の前に一度消去する |
| `PROMPT CHARACTER '*'`（項目に文字のない `PROMPT` があるとき） | `*` | 既定のプロンプト文字。ここでは空白 |
| `BELL`、`ERASE`、`BLANK LINE` | 集団に対して一度実行 | 実行の前に拒否（`USC051`） |
| `SIGN … SEPARATE` | 無視 | 実行の前に拒否（`USC052`） |

項目に書いても集団項目に書いても、カーソルがフィールドにある間 `BLANK WHEN ZERO` は働きません。そのとき `ACCEPT` はゼロを表示します（HRLHLHPDF506）。以前の Cobaltite は空白を表示しました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GROUPED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK PIC 99 VALUE 0.
       01 KIND-OF PIC XX VALUE "kg".
       SCREEN SECTION.
       01 STOCK-FORM BLANK SCREEN JUSTIFIED BLANK WHEN ZERO.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
          05 F-STOCK LINE 2 COLUMN 1 PIC 99 FROM STOCK.
          05 LINE 3 COLUMN 1 VALUE "end".
       PROCEDURE DIVISION.
           DISPLAY STOCK-FORM
           MOVE 7 TO STOCK
           DISPLAY F-STOCK
           STOP RUN.
```

最初の `DISPLAY` は `   kg` と `end` を表示し、在庫の場所には何も表示しません。二つ目は画面を消去するので、最後に残るのは次のとおりです（[入力の記述](input/README.md#キー)に `keys = []` を書いた場合）。

```text
--- screen at the end, cursor at 2,3 ---

07
---
```

画面全体を表示するときだけ消去するには、Micro Focus の例のように、`BLANK SCREEN` を独立した記述項に書きます。

```cobol
       01 STOCK-FORM.
          05 BLANK SCREEN.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
```

**集団項目の `BELL`、`ERASE`、`BLANK LINE`、`SIGN` は既定で拒否します。** それぞれのページは基本項目にだけ許し、画面記述項のページは集団項目のどの句も中の項目に渡すからです（[根拠](../../evidence/micro-focus.md#mf-screen-group-clauses)）。`01 STOCK-FORM ERASE EOS.` と書くと、メッセージは次のように始まります。

```text
not supported: ERASE EOS at the screen group STOCK-FORM, as it is allowed only with elementary items (HRLHLHPDF50A): write it at the first elementary item in the group, with its LINE and COLUMN (USC051
```

- `BELL`、`ERASE`、`BLANK LINE` は、集団の中の集団項目ではなく、最初の基本項目に書きます。`05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF ERASE EOS.` `ERASE` と `BLANK LINE` はこの項目の位置から始まります。集団項目に別の `LINE` や `COLUMN` があったとき、またはなかったときは、以前に消去した範囲と違います。
- `S` のある基本項目それぞれに `SIGN LEADING SEPARATE` か `SIGN TRAILING SEPARATE` を書きます。`SEPARATE` のない `SIGN` は、そこでも対応していません。
- `--unspecified USC051=unguaranteed` は、集団項目そのものを表示するときに句を一度実行し、警告を出します。`--unspecified USC052=unguaranteed` は `SIGN` を無視します。
- `--dialect ACU --rules MF` のように、ほかの方言のソースに Micro Focus の規則を使うときは、`CONTROL` の `NO` の行だけが当てはまります。そのほかについては、そのプログラムの表示は以前と同じです。

## GnuCOBOL の定数の中のタブ

**`--dialect GC` では、原始プログラムのタブは次のタブ位置までの空白になります。定数の中でも同じです。** タブ位置は行の 8 桁ごとで、バイトで数えます。cobc 3.2 と同じで（実測）、コピーブック、`REPLACE`、継続した定数、自由形式でも同じです。そのため定数の文字と長さが変わることがあり、本物のタブを持つファイルと比べると等しくなりません。

このプログラムの最初の定数は、`A` と `B` の間の 31 桁目にタブがあります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TABBED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(12) VALUE "A	B".
       01 T PIC X VALUE X"09".
       PROCEDURE DIVISION.
           DISPLAY A "|"
           MOVE "A" & X"09" & "B" TO A
           DISPLAY A "|"
           IF A(2:1) = T
               DISPLAY "tab"
           END-IF
           GOBACK.
```

次のように表示します。

```text
A  B        |
A	B         |
tab
```

- 本物のタブが必要なときは、2 番目の定数のように `X"09"` と書きます。
- `--tab-length n` またはプロジェクトの `tab-length` は、cobc の `-ftab-width=n` と同じく別のタブ位置を指定します。`--tab-stops` ではその位置までタブが進みます。cobc にはこのようなオプションがありません。
- [`SOURCETABSTOP`](../dialects/compatibility/options.md) のある Micro Focus を除き、ほかの方言はタブを `X"09"` のまま残します。NetCOBOL ではそれが規則で（J2UL-2305-03Z0、583 ページ）、IBM のマニュアルと 1985 年の規格はタブに触れていません。RM/COBOL（User's Guide 12、150 ページ）、ACUCOBOL-GT（Reference Manual 8.1.3、2-10 ページ）、日立（3021-3-602-50、741 ページ）でも空白になりますが、ここではまだ対応していません。空白か `X"09"` を書いてください。
- Pro\*COBOL の `EXEC SQL` の定数の中の[タブは引き続き拒否します](input/procobol-options.md#procobol-tab)（`USQ052`）。

## Java のクラスの名前

**プログラムのクラスが、変換後のコードが使う Java のクラスを隠す場合は、名前の後に番号が付きます。** COBOL の名前は変わりません。`CALL` とメッセージはその名前を使います。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

変換して、番号の付いたクラスを起動します。

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

次のように表示します。

```text
today
```

<a id="receivers-and-subscripts-while-bytes-are-not-known"></a>
## 内容の分からないバイトがあるときの受け取り側と添字

**文は、そのようなバイトを使うまでは、そのようなバイトがないときと同じことをします。** 記憶域には、値の分からないバイトがあることがあります。

- `CBL_ALLOC_MEM` の新しいメモリー（Micro Focus）。全体に値が入るか、解放されるまで
- 短いレコードを読んだ後の、レコード域の残り（IBM メインフレームの方言と、`HOSTFD` を使う Micro Focus）
- 変数がないときの `ACCEPT ... FROM ENVIRONMENT` の項目（Micro Focus）
- [入力の記述](input/README.md)で `rest = "unknown"` のあるパラメーター
- SQLCA のコピー、例外で終わった PL/SQL ブロックの受け取り側、`UNSAFE_NULL=YES` のときの NULL

このような実行では、以前の `run` とコンパイルしたプログラムは、文の始まる前に、前の添字で文のすべての項目を探しました。今は、見つからない項目は文がそこに達したときにだけ知らせます。前の受け取り側が位置を変える受け取り側は、その番が来たときに調べます。`SET ADDRESS OF` を除き、Java は以前からそうでした。

特に書かないとき `K` は 0、`E` は値のある表、`TN` はそのようなバイトにある表です。

| 文 | 以前の Cobaltite | 今 |
| --- | --- | --- |
| `ADD 1 TO K E(K)`。`SUBTRACT`、`MULTIPLY`、`DIVIDE ... INTO` も同じ | `a subscript of E is 0, and has to be from 1 to 3` | `E(1)` を使って続く |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...` | `a subscript of E is 0, and has to be from 1 to 3` | `ON SIZE ERROR` の文を実行する |
| 同じで、`ON SIZE ERROR` がない | `a subscript of E is 0, and has to be from 1 to 3` | `division by zero` |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION ...` | `a subscript of E is 0, and has to be from 1 to 3` | `ON EXCEPTION` の文を実行する |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`、`A` は 3 文字。GnuCOBOL を除く | `a subscript of E is 0, and has to be from 1 to 3` | あふれとなり、続く。Java はまだ止まる |
| `SUBTRACT 1 FROM K TN(K)`、`K` は 2、`TN(1)` だけに値がある | `TN is used, but what is in it is not known` | `TN(1)` を使って続く |
| `MOVE 2 TO TN(1) E(TN(1))` | `TN is used, but what is in it is not known` | 続く。`E` を探すとき `TN(1)` は 2 |
| **`ADD 1 TO K TN(K)`、`K` は 1、`TN(2)` に値がない、2 進** | バイトにあった内容で続いた | `TN is used, but what is in it is not known` |
| **短いレコードの後、または変数がない `ACCEPT ... FROM ENVIRONMENT` の後：`CALL "NOSUCH" RETURNING E(K) ON EXCEPTION ...`、または `N` が `Q1` の記憶域にある `SET Q1 TP(N + 1) TO NULL` があり、その後で値のないほかのバイトを使う** | バイトにあった内容で続いた | 後で使う所で `... is used, but READ left it undefined`、または `but ACCEPT ... FROM ENVIRONMENT left it undefined` |
| **Micro Focus：`SET ADDRESS OF NM E(TN(1) + 1) TO PT`、`TN` は `NM` の中、`PT` は新しいメモリー** | `NM` に前からアドレスがあれば続いた | `TN is used, but what is in it is not known` |

短いレコードの後では、メッセージは `TN is used, but READ left it undefined` です。

**続いていたプログラムが止まるようになるのは、太字の文だけです。** `ADD` と `SET ADDRESS OF` はその文でメッセージを出し、`CALL` と `SET Q1` は後でバイトを使う所で出します。次のプログラムは、`cobaltite run --dialect MF --format FREE TURN.cbl` で以前は `2 00001` を表示しましたが、今は `ADD` で止まります。

```cobol
identification division.
program-id. TURN.
data division.
working-storage section.
01 p pointer.
01 rc pic 9(9) comp-5.
01 k pic 9 value 1.
linkage section.
01 t.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using p by value 6 0 returning rc
set address of t to p
move 5 to tn(1)
add 1 to k tn(k)
display k " " tn(2)
goback.
```

- **対処：** 文の前に項目に値を入れます。`add` の前に `move 0 to tn(2)` を書くと、`2 00001` を表示します。
- **`SET ADDRESS OF NM E(TN(1) + 1) TO PT` では、文の前に値を入れても役に立ちません。** 値は `NM` が前にあった記憶域に入ります。次のプログラムは最後の `SET` で止まります。

```cobol
identification division.
program-id. MOVED.
data division.
working-storage section.
01 pt pointer.
01 rc pic 9(9) comp-5.
01 old.
   02 ot pic 9(4) comp-5 occurs 3 value 0.
01 pg.
   02 e pointer occurs 3.
linkage section.
01 nm.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using pt by value 6 0 returning rc
set address of nm to address of old
set address of nm e(tn(1) + 1) to pt
display "after"
goback.
```

  3 つの文に書き換えてください。

```cobol
set address of nm to pt
move 0 to tn(1)
set e(tn(1) + 1) to pt
```
- `CBL_ALLOC_MEM` のメモリーでは、`--unspecified UCA072=unguaranteed` がバイトを x"00" とみなし、警告を出します。

**次のプログラムは、今は続きます。** コマンドは `cobaltite run --dialect MF --format FREE --input input.toml LOOKS.cbl` です。変換したプログラムと同じく、`size error` と `after` を表示します。

```cobol
identification division.
program-id. LOOKS.
data division.
working-storage section.
01 k pic 9 value 0.
01 c pic 9(3) value 0.
01 e-table value "123".
   02 e pic 9 occurs 3.
linkage section.
01 t.
   02 tn pic 9 occurs 3.
procedure division using t.
compute c = 1 / k + e(k)
  on size error display "size error"
end-compute
display "after"
goback.
```

```toml
format = 1
[[parameters]]
name = "T"
rest = "unknown"
[parameters.values]
"TN(1)" = 1
```

**まだそうならないもの：** `STRING` や `UNSTRING` のオペランドの添字が正しくないと、文がそこに達しなくても、Java は止まります。文の前に `IF` で添字を調べてください。また、次の 2 つでは、未定義のバイトのまま、メッセージなしで続きます。`CALL ... RETURNING E(1)` は、どのプログラムも値を入れなくても `E(1)` に値があるものとみなします。`SORT`、`MERGE`、`RETURN`、`XML PARSE`、`CANCEL`、`FREE`、報告書、メッセージや画面の文、パラメーターのある節の `PERFORM` の後では、プログラムのすべてのバイトに値があるものとみなします。これらの後で短いレコードの残りを使わないか、先に値を入れてください。
