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
| Java、Micro Focus：[`CALL` か `INVOKE` の `RETURNING` か `GIVING` の後の項目にアドレスがない場合](returning.md#the-item-has-no-address-in-java) | 呼び出したプログラムが先に動き、その後で実行が終わった。何も入れなければ続いた | `run` と同じく、その文で実行が終わる | `CALL` の前にレコードにアドレスを与え、変換し直す |
| Java、Micro Focus：開始位置が項目にある部分（`L(I:2)` など）を渡す `CALL`、または `OCCURS UNBOUNDED` のある集団を `USING` で渡す `CALL` で、呼び出したプログラムがそのパラメーターを一度も使わないもの。パラメーター自体に `OCCURS UNBOUNDED` があるときは、まだ対応していない | `javac` がクラスを拒否 | `run` と同じ | 変換し直す |
| Java：[`SYNCHRONIZED` が空けるバイト](#synchronized-が空けるバイト) | X'00' のところが空白 | `run` と同じ | 変換し直す |
| Java：集団への `MOVE` や呼び出したプログラムが、集団の数字項目に入れた[数字でない文字](#数字でない文字) | 数字に変わった | そのまま残る（`run` と同じ） | 変換し直す |
| Java：IBM メインフレームの方言で、短いレコードを読んだ後に[レコード領域の一部へ `MOVE` する](#レコード領域の残り)場合 | 残りを定義済みとして扱う | 残りを使うところで実行が止まる。`run` と同じ | レコードにあるものだけを読むか、領域全体を埋める |
| IBM メインフレームの方言：ポインターの比較、`ADVANCING`、`LINAGE`、`JSON GENERATE`、`XML GENERATE`、または `RELATIVE KEY`、`LINK` と `XCTL` のプログラム名としての、[短いレコードが未定義のまま残した項目](#短いレコードが未定義のまま残す項目) | そのバイトにあった内容で続行 | そこで実行が止まる | 先にレコードの長さを調べる |
| IBM メインフレームの方言、`run` とコンパイルしたプログラム：`BY REFERENCE` で[短いレコードの一部を渡す `CALL`](#短いレコードの一部を渡す-call) | そのような `CALL` ごとに `F is used` で実行が止まった | 続行し、仮引数が引数より長く、未定義のバイトに届くときだけ止まる | 不要。または、仮引数を引数と同じ長さにする |
| IBM メインフレームの方言、`run` とコンパイルしたプログラム：短いレコードが未定義のまま残した `RETURNING` の項目を [`ON EXCEPTION`](#短いレコードの一部を渡す-call) や `ON OVERFLOW` で使う | そのバイトにあった内容で続行 | 項目を使う所で実行が止まる | その句で先に項目へ値を入れる |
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
| GnuCOBOL：画面の `ACCEPT` での[端末の Ctrl+Home、Ctrl+End、Ctrl+T](screens.md#例) | Ctrl+Home と Ctrl+End は Home と End と同じで、Ctrl+T は何もしなかった | cobc 3.2 と同じく、ベルを鳴らし、`TIMEOUT` の時間を計り直すだけ | Ctrl なしで Home と End を押す |
| Micro Focus：[画面の `ACCEPT` での Tab、Backtab、矢印、Home、End、Undo](screens.md#キーでカーソルがどこへ行くか)、Clear to end、Clear field と、`FULL` があるときの Enter。端末でも、入力の記述の `keys` でも。小数点にある `CURSOR`。UNIX の端末での Insert | 別の場所へ行くものがあった：Backtab はフィールドの途中から前のフィールドへ、Down は次のフィールドの先頭へ、Home はフィールドの先頭へ。Clear to end と Clear field はフィールドのすべての行を消し、最後の位置に打った後の Clear to end は何も消さなかった。`FULL` で拒否された Enter はカーソルを先頭に置いた。`CURSOR` が数の小数点にあるとき、打ったものは小数点の前に入った | Adis のキー機能のとおり：これらの後に打ったものは別の場所に入る。消去のキーはカーソルのある行だけを、最後の文字も含めて消す。Enter が拒否された後、文字列は元の場所から、編集した数は小数点から続く。小数点の前に数字があるとき、小数点にある `CURSOR` はその後ろの数字を指す。UNIX で挿入モードを切り替えるキーは Ctrl+T で、Insert は何もしない。End、Left、Right、Tab、Up、Down が `PROMPT` のある文字列の後ろで止まるとき（`USC053`）と、Undo の後（`USC054`）では、実行が警告することがある | 以前の結果が必要なら、これらのキーを含む `keys` を直す |
| Micro Focus：[画面節の集団項目に書いた句](#画面の集団項目の句)。例：`01 S BLANK SCREEN JUSTIFIED` | 集団項目そのものにだけ効く句があり、`JUSTIFIED` はまったく効かなかった | 各項目に書いたときと同じく、集団の中の項目に効く。`BELL`、`ERASE`、`BLANK LINE`、`SIGN` は集団項目では拒否する（`USC051`、`USC052`） | 句を、必要な項目に書く |
| Micro Focus：[一方のプログラムが `EXTERNAL AS "rec"`、他方が `AS "REC"`](calls.md#external-as-の大文字と小文字)、または `01 REC EXTERNAL.` と `AS "rec"` | 一つのレコード | 二つのレコードで、内容は別々。何も知らせません | すべてのプログラムで定数を同じ文字で書く |
| IBM と Micro Focus：[自分の項目と、それが戻ってくるパラメータまたはアドレスとの間の文](overlapping-operands.md#自分の項目がパラメータとして戻る場合)。例えば `CALL "AGAIN" USING KEPT` の後の `MOVE GIVEN(3:6) TO KEPT(1:6)` | メッセージなしで続き、`KEPT` は `CDEFGHGH` になった | そこで実行が止まる（`URR061`） | 先にパラメータを別の項目へ転記する。`--unspecified URR061=unguaranteed` で、警告付きで元の結果になる |
| IBM と Micro Focus：[アドレスがないか添字が範囲外で、文が使わない作用対象](overlapping-operands.md#存在しない作用対象)。例えばゼロで割る `DIVIDE` の `REMAINDER` | 別の作用対象と記憶域を共有する可能性があれば、文の前で実行が止まった | 続く。文に別の誤りがあれば、先に達する方が表示される | 何もしない |
| Micro Focus：`run` や `compile` のエラー出力、または `--json` の `run.rules.assumed` を比べるスクリプト | どの実行にも "What the program does may depend on rules which are only assumed" と同じ 7 つの規則が出た | マニュアルが述べていない部分を[プログラムが使う規則](../execution/semantic-rules.md#micro-focus-の仮定の規則)だけ。なければメッセージも出ない | この行を除いて比べる |
| Micro Focus 3.0（`MF:VC-3.0`）で IBM メインフレームの `DIALECT`：[`S` があり `SEPARATE` のない `USAGE DISPLAY` の数の `DISPLAY`](numbers.md#30-とメインフレームの方言) | -12 は `012-` | `01K`。格納されている文字のまま。`CHARSET"ASCII"` では `01r` | `SIGN TRAILING SEPARATE` と書くか、編集項目を表示する |
| `java`、IBM と Micro Focus の方言：[仮定にすぎない規則](rule-files.md#仮定にすぎない規則)に依存するプログラム | メッセージなし | 変換のときエラー出力に 1 行出る。Java のコードと終了状態は同じ | エラー出力ではなく終了状態を見る |
| Micro Focus の `TRUNC"ACU"`（`DIALECT"ACU"` によるものも）：`PIC 9(4) COMP-5 (4)` のようにバイト数を与えた `COMP-5` の項目への `MOVE`、または `COMP-5` の項目のレベル 66 を通した `MOVE` | 数は PICTURE に合わせて切り捨てられなかった。123456789 は、`COMP-5 (4)` の 4 バイトではそのまま残り、レベル 66 を通した `PIC 9(4) COMP-5` の 2 バイトでは 52501 になった | `COMP-5` と同じく PICTURE の桁数に切り捨てて 6789。`java` は拒否する | 数の桁数で項目を記述する |
| Micro Focus：`$SET DOSVS` の後の `$IF OSVS SET`（HRCDRHCDIR4Y） | 成り立たない | 成り立つ。`DOSVS` は `OSVS` を設定するため | 二つを区別するときは、先に `$IF DOSVS SET` で調べる |
| 1 回の実行に Micro Focus と別の方言のプログラムがある場合：[負の数の桁が切り捨てられてゼロになる](#二つの方言の実行でのゼロの負号)とき、たとえば -10000 を `PIC S9(3) COMP-3` へ `MOVE` | ゼロが負号を保つかどうかは実行の最初のプログラムで決まった | 文のあるプログラムで決まる：Micro Focus のプログラムは保ち、別の方言のプログラムは保たない。そのため、別の方言から呼ばれた Micro Focus のプログラムは `-0` を表示することがあり、このようなゼロを符号を表示する編集項目へ `MOVE` すると `UAR022` で止まる | その `MOVE` の前に項目に対して `ADD 0 TO` と書くか、`--unspecified UAR022=unguaranteed` で受け入れる。両方の方言が使う集団項目とファイルも調べる |
| 方言を継承し、別の `environment` を書いた[自分の規則ファイル](rule-files.md#どの値が使われるか)：負の数の桁が切り捨てられてゼロになるとき | `environment` が `"micro-focus"` ならゼロは負号を保った | 方言で決まる：`extends = ["IBM"]` ではゼロに負号がなく、`extends = ["MF"]` では負号がある | 以前の結果にするには、`[run]` の下に `sign-of-zero = "kept"` または `"dropped"` を加える |
| IBM、ISO 1985、Micro Focus、GnuCOBOL：[`READ ... INTO` と `RETURN ... INTO`](read-into.md#レコード記述が一つで-record-varying-がないとき)。ファイルのレコード記述が一つで、数字項目か集団項目、または `RECORD CONTAINS` より短いもの | レコードの文字を転記した：12.3 が 123.00 になるか、止まった | `MOVE` と同じようにレコードを転記する。`MOVE` にできないものは実行前に拒否し、数にするには短すぎるレコードでは実行が止まる | 数がほしいときは何もしない。文字がほしいときはレコードを集団項目にする |
| `STICKY-LINKAGE"2"` を指定した Micro Focus：[利用者関数の隣にある項目で、その参照がパラメーターの引数を省略しているもの](functions.md#sticky-linkage2-と省略した引数)。別の参照がこの項目を同じパラメーターに渡している場合で、`NEXT-ONE (X K)` が別の所にあるときの `K + NEXT-ONE (X)` など | 動き、関数が残した値を使った | 実行の前に拒否する | 前の文で結果を項目に `MOVE` するか、引数をすべて書く |
| Micro Focus、コンパイルしたプログラム：[`CALL … GIVING RETURN-CODE`](library-routines.md) で呼び出したプログラムの `RETURN-CODE` に、失敗したバイトストリームファイルのルーチン（`CBL_CLOSE_FILE` など）の状態があるもの | どのページにもない数で続いた | `run` や Java と同じく、そこで `UCA053` により実行が止まる | `GIVING` なしで呼び出して 0 と比較するか、呼び出されるプログラムで自分の数を `RETURN-CODE` に `MOVE` する |
| すべての方言：[`CORRESPONDING` を指定した `ADD` や `SUBTRACT`](numbers.md#binary-long-や-pic-xn-comp-x-のある-corresponding) で、2 つの集団項目に同じ名前の `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` の項目、Micro Focus では `COMP-X` か `COMP-5` を指定した `PIC X(n)` の項目もあるもの | この組を何も言わずに飛ばした | ほかの組と同じように加算、減算する。Micro Focus では、収まらない結果で実行が終わるか、`ON SIZE ERROR` が実行される | 以前の結果が必要なら、2 つの項目の一方に別の名前を付ける。そうでなければ `ON SIZE ERROR` を書くか、大きい項目を使う |
| Micro Focus：[利用者関数の `PIC X` の結果](functions.md#結果としての集団項目)と、DBCS クラスの項目、または `NCHAR"2"` での NCHAR クラスの項目との比較 | 集団項目と同じように動いた | `PIC X` の項目と同じように、実行の前に拒否する | 結果を集団項目に `MOVE` し、それを比較する |
| `EXEC CICS`：[ブラウズ、入力順ファイルと相対ファイルの `READ`、`EIBRCODE`、`START` の `EIBRSRCE`](../execution/cics.md#browses-which-changed) | 総称キーのブラウズでレコードが抜けたり、もう一度出たりした。レコードのないアドレスや番号は次のレコードを与えた。ブラウズ中の `NOTFND` の後も実行が続いた | CICS のページのとおり。ページからレコードが決まらないところで止まる（`UCI053`、`UCI054`、`UCI056`） | そこの表を見る。止まる場合ごとに例がある |
| DL/I：[ほかの呼び出しの後の `REPL` と `DLET`、新しいセグメントの場所、親子関係](../execution/dli.md#calls-which-changed) | 二つ目の `REPL` は `DJ`。`ISRT` のコマンドコードは使われなかった。別のところの `ISRT` の後も `GNP` が続いた | IMS のページのとおり。`F` と `L` を一緒に使い、どのページからも決まらないところで止まる（`UDL005`） | そこの表と例を見る |
| GnuCOBOL、IBM、ISO 1985：[2 つの実行が同時に 1 つの相対ファイルか索引ファイルを使い](#別の実行が開いている相対ファイルと索引ファイル)、一方が書く | どちらも状態 00 で、変更が何も知らされずに失われることがあった | 2 つ目の `OPEN` の状態は 61（GnuCOBOL）か 93（IBM）。ISO 1985 では 2 つ目の実行が止まる | 順に実行するか、状態を調べて後で実行し直す |
| Micro Focus：[相対ファイルか索引ファイルの `OPEN`](#ほかの方言のプログラムから呼ばれたときのファイル)。呼び出し側の GnuCOBOL、IBM、ISO 1985 のプログラムがそのファイルを開いている場合で、`run` とコンパイルしたプログラム | 状態 00 | 9/065。両方が `INPUT` なら 00。Java は以前からこのとおり | `CALL` の前にファイルを `CLOSE` する |
| Micro Focus：ある実行が deny-mode 3 で読んでいるファイルを、書くためにもう一度 [`CBL_OPEN_FILE`](library-routines.md) で開き、別の実行もそのファイルを読んでいる | `run` とコンパイルしたプログラム：どの場合も実行が止まった。Java：どの場合も 14657 | 別の実行が書き込みを拒否していれば 14657。両方がファイルを使える場合は、ここでは対応していないので、Java でも実行が止まる | 先に別の実行でファイルを閉じるか、`RETURN-CODE` が 14657 かどうかを調べて後でやり直す |
| Micro Focus：別の実行が読んでいるファイルを `CBL_OPEN_FILE` で読む。その実行の書くためのハンドルは、開けなかったか、閉じられている | 拒否されるか、実行が止まった | 開ける | なし |
| IBM と ISO 1985：同時に開いている、[1 つの実行の 2 つの `SELECT` が同じ索引ファイルを使い](#1-つの索引ファイルの-2-つの-select)、一方が書く | 先に閉じた側の変更が何も知らされずに失われ、もう一方は古いレコードを読んだ | どちらの変更も残り、互いの書いたものを読める。キーかレコード長が違えば、2 つ目は 39 | 両方に同じキーと同じレコード長を書く |
| Hitachi を除くすべての方言：[デバッグ行のある `WITH DEBUGGING MODE` のプログラム](#デバッグ行)の `check`、lint、エディタ、`analyze` | これらの行は注記だった。そこにあるものに `X is not defined` や `P1 is never executed` が出て、その文はグラフになかった | `run` と同じくプログラムテキスト。そこにある誤りを報告するので、終了状態はどちらにも変わり得る。グラフでは、同じ段落でその後にある文の番号が大きくなる | 何もしない。誤った指摘のための抑制の注記は取り除く |
| Micro Focus、IBM、ISO 1985：[`WITH DEBUGGING MODE` のプログラム](#デバッグ行)の後、隣、または外側にあり、自身にはこの句がなくデバッグ行があるプログラム | ファイル全体を拒否 | これらの行は注記で、プログラムは動く | デバッグ行を実行するプログラムごとにこの句を書く |
| RM/COBOL：同じもの | これらの行を実行した | 注記 | 同じ |
| RM/COBOL：[`REPLACE` か `COPY REPLACING` が取り除く `WITH DEBUGGING MODE`](#デバッグ行)、またはこの句があり `PROGRAM-ID` か `END PROGRAM` を `REPLACE` が作るプログラムで、その後にデバッグ行がある | これらの行を実行した | 実行前に拒否 | 句と、プログラムの名前と終わりを、ソースか登録集に直接書く |
| 句があるときの、[デバッグ行](#デバッグ行)の 8 桁目からの `COPY` や `REPLACE`。GnuCOBOL：句の前のデバッグ行、または `REPLACE` が句を作るときのデバッグ行 | 拒否 | `COPY` と `REPLACE` を行う。その行は cobc 3.2 と同じく注記 | 何もしない |
| Micro Focus、IBM、ISO 1985、RM/COBOL：[`REPLACE` か `COPY REPLACING` が作る `WITH DEBUGGING MODE`](#デバッグ行)があり、`END PROGRAM` がなく、デバッグ行が最後の文の後だけにあるプログラム | これらの行なしで動き、何も報告しなかった | 実行前に拒否 | 句そのものをソースか登録集に書く |
| GnuCOBOL と RM/COBOL：`AUTHOR` や `REMARKS` の後の B 領域のように、注記項の中に `WITH DEBUGGING MODE` があり、[デバッグ行](#デバッグ行)がある | これらの行を実行した | cobc 3.2 と同じく注記 | `ENVIRONMENT DIVISION` を A 領域から始める |
| GnuCOBOL と RM/COBOL：`SOURCE-COMPUTER` の後の `REPLACE` の仮原文の中だけに `WITH DEBUGGING MODE` があり、デバッグ行がある | これらの行を実行した | 注記 | 句を `SOURCE-COMPUTER` に書く |
| Micro Focus、IBM、GnuCOBOL：[添字の中に部分参照がある表の要素を使う文](#添字の中の部分参照)、例えば `T(FUNCTION NUMVAL(P(1:1)))` | 算術など数を使う文を拒否し、そのような項目を受け取れない一部の文は実行した | `T(2)` と同じ：前者は実行し、後者は実行前に拒否する | 前者は何もしなくてよい。後者は項目を `PIC X` で記述するか、そのような項目を経由して移す |
| すべての方言：[内側のプログラムの見出し](#外側のプログラムの項目であるパラメーター)が `USING`、`RETURNING` または `GIVING` の後に外側のプログラムの項目を書いている | Cobaltite が内部エラーで終わるか、引数を別の項目と比べた | `run`、`compile`、`java` は拒否する。`check`、`lint`、グラフは、引数に何をするか分からないことを示す | 内側のプログラムの `LINKAGE SECTION` で項目を記述する |
| Micro Focus：[内側のプログラムの見出しの `RETURNING`](#外側のプログラムの項目であるパラメーター) | 実行前に拒否した | 独立したプログラムと同じように実行する（HRLHLHDPF602） | 何もしなくてよい |
| Micro Focus：[`ADVANCING` のある `WRITE` とない `WRITE` が混在する、ディスク上のレコード順ファイル](files.md#advancing-のある-write-とない-write-が混在する帳票)。例：見出しが `AFTER ADVANCING PAGE` の帳票 | この句のないレコードは新しい行に入った | すでにある内容のすぐ後に、レコード領域の長さで入る | すべての `WRITE` に `AFTER ADVANCING 1 LINE` と書くか、ファイルを `LINE ADVANCING FILE` に割り当てる |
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

## 短いレコードの一部を渡す CALL

**IBM メインフレームの方言では、読んだレコードがほかより短くても、`CALL` でその一部を渡せます。** 引数そのものは読まれている必要があります。レコードの中で引数の後ろにあるものは、呼ばれたプログラムの仮引数のほうが長いときだけ関係します。両者は "must describe the same number of character positions" です（Enterprise COBOL 6.4 の Language Reference、320 ページ）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PASSPART.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC X(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SHOWKEY' USING K
           CALL 'NOTTHERE' RETURNING N
              ON EXCEPTION DISPLAY 'NOT THERE'
           END-CALL
           CALL 'SHOWALL' USING K
           GOBACK.
       END PROGRAM PASSPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWKEY.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'KEY ' A
           GOBACK.
       END PROGRAM SHOWKEY.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWALL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION USING B.
           DISPLAY 'ALL ' B '|'
           GOBACK.
       END PROGRAM SHOWALL.
```

`--dialect IBM` では最初の 2 つの `CALL` が次のように表示し、最後の `CALL` で実行が止まります。

```text
KEY ABC
NOT THERE
```

メッセージ：

```text
what is after K in its record is used by SHOWALL, whose parameter B is longer, but READ left it undefined
```

- **仮引数のほうが長い場合：** 引数と同じ長さで記述するか、`READ` の後で残りを埋めてください。最後の `CALL` の前に `MOVE SPACES TO N` を置くと、`ALL ABC   |` と表示されます。関係するのは仮引数の長さだけで、呼ばれたプログラムがそれをどう使うかは関係しません。
- **仮引数の `OCCURS DEPENDING ON`** は最大の反復回数で数えます。そのような表を自分で持つレコードは最大の長さで渡される（206 ページ）ので、短いレコードの後ではその `CALL` は必ず止まります。`BY CONTENT` で渡してください。
- **存在しないプログラムと `RETURNING`：** 項目は "is not changed"（323 ページ）なので、`ON EXCEPTION` の中で `N` は未定義のままで、`DISPLAY N` で実行が止まります。その句の `MOVE SPACES TO N` のように、先に値を入れてください。
- **プログラムの代わりに入力の記述の `[[calls]]`、DL/I、MQ が応える場合：** 引数の後ろに未定義のものがあれば実行が止まり、メッセージに `which is no program of the run` が入ります。`READ` の後で残りを埋めてください。
- **Java では**、どれもまだこのとおりではありません。
  - 長さが同じでも、そのようなレコードの一部を渡す `CALL` ごとに実行が止まります：`F is used, but READ left it undefined`。`READ` の後で残りを埋めてください。
  - 仮引数のほうが長く、プログラムを定数で指定する場合：呼ばれたプログラムがその仮引数を使うなら、変換のときに拒否されます：`CALL with K, which is shorter than B`。使わないなら、長さが同じ `CALL` と同じです。
  - 仮引数のほうが長く、プログラムを項目の中の名前やポインターで指定する場合：残りを埋めても `CALL` で実行が止まり、メッセージに `cannot be called here` が入ります。仮引数を引数と同じ長さで記述してください。
  - `ON EXCEPTION` の `DISPLAY N` は未定義のバイトの中身を表示し、止まりません。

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

## 二つの方言の実行でのゼロの負号

**負の数の桁が切り捨てられてゼロになるとき、負号を保つかどうかは文のあるプログラムで決まります。** Micro Focus は保ち（HRLHLHDPF60RS005）、IBM メインフレームの方言は保ちません。数としてはどちらもゼロです。バイトが異なり、編集項目は符号を表示します。このようなゼロを符号を表示する編集項目へ `MOVE` すると、Micro Focus のプログラムは単独で実行したときと同じく止まります。

```toml
[source]
format = "fixed"
dialect = "ibm"

[[override]]
files = "*MF.cbl"
dialect = "mf"
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTIBM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTIBM: MINUS'
           ELSE DISPLAY 'CUTIBM: PLUS' END-IF
           CALL 'CUTMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTMF: MINUS'
           ELSE DISPLAY 'CUTMF: PLUS' END-IF
           GOBACK.
```

`cobaltite run --project . CUTIBM.cbl CUTMF.cbl` は次のように表示し、Java に変換したプログラムも同じです。以前の `run` は、IBM のプログラムから始まるため `CUTMF: PLUS` と表示しました。`compile` は二つを一緒には受け付けず、`not supported when compiling: programs which are compiled with different rules for CALL` というメッセージで拒否します。

```text
CUTIBM: PLUS
CUTMF: MINUS
```

IBM のプログラムから呼ばれ、このような数を編集する Micro Focus のプログラム：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWIBM.
       PROCEDURE DIVISION.
           CALL 'SHOWMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 A PIC S9(3) COMP-3.
       01 E PIC -(4)9.
       PROCEDURE DIVISION.
           MOVE B TO E
           DISPLAY '[' E ']'
           MOVE B TO A
           MOVE A TO E
           DISPLAY '[' E ']'
           GOBACK.
```

以前の `run` は 2 回とも `[    0]` と表示しました。今は `cobaltite run --project . SHOWIBM.cbl SHOWMF.cbl` も、Java に変換したプログラムも、次のように表示します：

```text
[   -0]
```

そして `E` への 2 番目の `MOVE` で止まります。このゼロがそこで負と見なされるかどうかを述べるページがないためです（[UAR022](../unspecified-behaviour.md#登録済みの点)）：

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

すること：その `MOVE` の前に `ADD 0 TO A` と書きます。その結果はゼロで、負ではないためです。または `--unspecified UAR022=unguaranteed` で受け入れます。どちらでも、続けて `[    0]` と表示します（[負の符号を持つゼロ](numbers.md#負の符号を持つゼロ)）。


## 別の実行が開いている相対ファイルと索引ファイル

**ある実行が書いている相対ファイルと索引ファイルは、ほかの実行では開けません。読んでいるファイルは、ほかの実行では `INPUT` でだけ開けます。** 以前の Cobaltite はどちらにも状態 00 で開かせ、最後に閉じた実行が、もう一方の書いたものを打ち消していました。これは GnuCOBOL、IBM メインフレームの方言、ISO 1985 に当てはまり、`run`、コンパイルしたプログラム、Java で同じです。互いに同時に実行しても同じです。これらの方言の順ファイルは以前と同じように開きます。Micro Focus には[独自の規則](input/README.md#別の実行が開いているファイルmicro-focus)があります。

| 方言 | 失敗する `OPEN` | 根拠 |
| --- | --- | --- |
| GnuCOBOL | 61 | cobc 3.2 が相対ファイルで返す状態。Berkeley DB の索引ファイルは cobc では両方が開け、変更の一方が失われる。ここでは同じく 61 |
| IBM | 93 | QSAM 以外のすべてのファイルで "Resource unavailable"（Enterprise COBOL 6.5 Language Reference、312 ページ）。`SHAREOPTIONS(1)` と同じく、1 つの実行が書くか、複数が読む（SC23-6855-02、199 ページ） |
| ISO 1985 | 状態なし。実行は終了コード 3 で止まる | 規格は番号を作成者に任せていて（VIII-5、IX-6）、ここには番号がない |

失敗した `OPEN` は何も変えません。`OPEN OUTPUT` もファイルを空にしません。プログラムは状態を調べられます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUSY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE
               ACCESS MODE IS DYNAMIC
               RELATIVE KEY IS STOCK-NUMBER
               FILE STATUS IS FILE-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD PIC X(6).
       WORKING-STORAGE SECTION.
       01 FILE-STATE PIC XX.
       01 STOCK-NUMBER PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           OPEN I-O STOCK.
           IF FILE-STATE = "61" OR "93"
               DISPLAY "STOCK is in use, start this program again later"
               STOP RUN
           END-IF.
           READ STOCK.
           DISPLAY FILE-STATE " " STOCK-RECORD.
           CLOSE STOCK.
           STOP RUN.
```

`--dialect GC` か `IBM` では、別の実行がファイルを開いている間は次のように表示し、そうでなければレコードを表示します。

```text
STOCK is in use, start this program again later
```

`--dialect ISO:1985` では、`FILE STATUS` や `USE` 手続きがあっても、実行は次のメッセージで止まります。

`not supported: OPEN I-O of the file STOCK (stock.dat), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. Start this run again when the other one has closed it`

- **`FILE STATUS` も `USE` 手続きもない場合**、実行は終了コード 3 で止まり、`opening STOCK (stock.dat) failed with the status 61`、または `93` と表示します。`FILE STATUS` を加えるか、実行を順に始めてください。
- **読むだけのプログラム**、たとえば一覧や報告書も、別の実行がファイルを書いている間は開けません。もう一方がファイルを閉じてから始めるか、コピーを使ってください。
- **`SORT` の `USING` か `GIVING`** がそのようなファイルを使う場合、GnuCOBOL では `SORT-RETURN` が 16 になり、整列しません。ISO 1985 では実行が止まります。IBM でも `opening STOCK (stock.dat) failed with the status 93` で止まります。そのファイルに `USE` 手続きがあれば先に実行し、それが `SORT-RETURN` に 16 を入れればプログラムは続きます。
- **2 つの `SELECT` で同じファイルを読み書きする実行**は、書く側が閉じるまでほかの実行を締め出します。その後、読む側だけが開いている間は、ほかの実行も読めます。
- **GnuCOBOL の共有の句は何も変えません**。cobc 3.2 と同じです：`LOCK MODE`、`SHARING`、`WITH LOCK`。IBM の `SHAREOPTIONS` 2 から 4 と `DISP` はプログラムにないので、指定できません。
- **実行がファイルを作れないフォルダー**では、実行は以前と同じように続き、書く実行は警告 `other runs are not kept from the file` を出します。フォルダーにファイルを作る権限を実行に与えてください。ロックはデータの隣の空のファイル `stock.dat.cobaltite-lock` です。
- **強制終了された実行**は、ほかの実行を妨げません。システムがそのロックを解放します。
- **Windows では試していません。** 終わったばかりの実行のロックがしばらく残ることがあるので、書くための `OPEN` は、失敗する前に 0.2 秒の間やり直します。

## ほかの方言のプログラムから呼ばれたときのファイル

**同じ実行の別のプログラムが開いている相対ファイルか索引ファイルを Micro Focus のプログラムが開くと、相手がどの方言でも状態は 9/065 になります。両方が `INPUT` なら 00 です。** `OPEN` の表はすべてのファイル結合子に当てはまります（HRLHLHPDFA07）。`run` とコンパイルしたプログラムでは、以前は `OPEN` が 00 になり、索引ファイルへの 2 つの変更の一方が失われていました。`CALL` の前にファイルを `CLOSE` してください。

- そのようなファイルに対する Micro Focus のプログラムの `CBL_COPY_FILE`、`CBL_OPEN_FILE`、`DELETE FILE` は実行を止めます（`UCA060`、`UCA056`、`UFI069`）。Micro Focus のファイルと同じです。先に `CLOSE` してください。
- COBOL 3.2、Object COBOL 4.1、レベル 10 以下は、自分の実行単位のファイルを調べません。これらの版のプログラムは、両方が `INPUT` でなければ `OPEN` で `UFI024` により止まります。以前は 00 でした。`CALL` の前にファイルを `CLOSE` するか、`--unspecified UFI024=unguaranteed` で両方が開くことを受け入れてください。その場合、索引ファイルの内容は最後の `CLOSE` で決まります。
- 逆に、Micro Focus のプログラムが実行の中で開いたままにしたファイルを GnuCOBOL、IBM、ISO 1985 のプログラムが開くと、以前と同じく 00 です。そのプログラムが `LOCK MODE IS AUTOMATIC` などでファイルを共有していて、レコードを変更していれば、`OPEN` は `has changes of Micro Focus programs which are not in the data file yet` で拒否されます。これも以前と同じです。先に Micro Focus のプログラムでファイルを `CLOSE` してください。

## 1 つの索引ファイルの 2 つの SELECT

**IBM と ISO 1985 では、1 つの実行で同じ索引ファイルを開いている 2 つのファイルは、そのレコードを共有します。** 互いの書いたものがすぐに見え、どの順に閉じても変更は失われません。2 つが 1 つのプログラムにあっても、呼び出し合うプログラムにあっても同じです。相対ファイルは以前からこのとおりでした。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS F-KEY
               FILE STATUS IS S.
           SELECT G ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS G-KEY
               FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-RECORD.
          02 F-KEY PIC X.
          02 F-TEXT PIC X(4).
       FD G.
       01 G-RECORD.
          02 G-KEY PIC X.
          02 G-TEXT PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "1 old" TO F-RECORD. WRITE F-RECORD.
           MOVE "2 old" TO F-RECORD. WRITE F-RECORD.
           CLOSE F.
           OPEN I-O F.
           OPEN I-O G.
           MOVE "1 new" TO F-RECORD. REWRITE F-RECORD.
           MOVE "2 new" TO G-RECORD. REWRITE G-RECORD.
           CLOSE F.
           CLOSE G.
           OPEN INPUT F.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           CLOSE F.
           STOP RUN.
```

`--dialect IBM` か `ISO:1985` では、両方の変更を表示します。以前の Cobaltite は `1 old` を表示しました。

```text
1 new
2 new
```

1 つのデータセットに 1 組の制御ブロック構造を使うのが VSAM の既定です（SC23-6855-02、194 ページ）。`REWRITE` はファイルの中のレコードを置き換えます（X3.23-1985、IX-33）。

| プログラムで | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| 両方が同じキーのレコードを書く | どちらも 00 | 2 つ目は 22 |
| 2 つの記述で副レコードキーかレコード長が違い、一方が書ける | どちらも 00 | 2 つ目の `OPEN` は 39（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、IX-11、XVII-75） |
| 同じ場合で、両方が `INPUT` で開いているか、一方が閉じている | 00 | 00 |
| 同じ場合で、一方が `INPUT` で開いていて、もう一方が `OPEN OUTPUT`：ファイルを変換するプログラム | 00 | 00。読む側は持っていたレコードを保つ |
| 一方が `I-O`、`OUTPUT`、`EXTEND` で開いている間の、もう一方の `OPEN OUTPUT` | 開いていた側の `CLOSE` が古いレコードを書き戻した | 両方にとってファイルは空になる |
| 一方が `INPUT` で開いている間の、もう一方の `OPEN OUTPUT` | 読む側は持っていたレコードを保つ | 同じ。一方の `SELECT` で読み、もう一方で書き直せる |
| もう一方が `READ` の後に削除したレコードに対する、順アクセスの `REWRITE` か `DELETE` | 00 で、変更は失われた | 実行が止まる（[`UFI028`](input/README.md#同じ実行の別のファイルが削除したレコード)） |

- **副レコードキーの順序と `WITH DUPLICATES` は違ってもかまいません。** 別の記述とはみなしません。それぞれの `WRITE` は、使っている `SELECT` に従います。
- **1 つのファイルの 2 つの名前は 1 つのファイルとして扱います。** シンボリックリンクもハードリンクも同じです。ネットワークのドライブには、名前がどのファイルを指すかを示さないものがあります。そこでは 2 つのハードリンクがそれぞれ自分のレコードを持ち、最後の `CLOSE` が残ります。Windows でも、変更したファイルを `CLOSE` した後は同じです。`CLOSE` はその名前に新しいファイルを作り、もう一方のハードリンクには古いレコードが残ります。両方に同じ名前を使ってください。
- **39 は、間違っているのが 1 つ目でも、2 つ目の `OPEN` に返ります。** データファイルは自分のキーを示しません。キーの違う `SELECT` を単独で開くと以前と同じく 00 で、そのときは正しいほうが 39 になります。両方に同じキーと同じレコード長を書いてください。
- **GnuCOBOL は変わりません。** Berkeley DB を使う cobc 3.2 と同じく、それぞれが自分の `OPEN` のときの内容を持ち、最後の `CLOSE` が残ります。2 つ目が書く前に 1 つ目を `CLOSE` してください。


## デバッグ行

7 桁目が `D` の行は、そのプログラムか外側のプログラムに `WITH DEBUGGING MODE` があればプログラムテキスト、なければ注記です。句の効力は、それを持つプログラムの終わりまでです（HRLHLHPDF203）。GnuCOBOL ではファイルの終わりまでです。Hitachi ではこの句は注記にすぎず、これらの行はここでは注記です（3021-3-602-50）。`run`、コンパイルしたプログラム、Java、`check`、lint、エディタ、`analyze` はこの行を同じように読みます。`parse`、`query`、`batch`、`format` は書かれたとおりに示します。

次のファイルでは、最初のプログラムだけに句があります。

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 1"
           CALL "SUBPROG"
           STOP RUN.
       END PROGRAM MAINPROG.
       PROGRAM-ID. SUBPROG.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 2"
           DISPLAY "sub"
           GOBACK.
       END PROGRAM SUBPROG.
```

表示：

```text
debug 1
sub
```

`--dialect GC` では `debug 2` も表示します。Hitachi を除くほかの方言で `SUBPROG` のデバッグ行を実行するには、そこにも `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.` を書きます。

`COPY`、`REPLACE`、`EXEC SQL INCLUDE` は、この行の 8 桁目から始められます。

次のものは実行前に拒否し、`check` も報告します（GnuCOBOL と Hitachi を除く）。

| メッセージ | すること |
| --- | --- |
| `the debugging line in line 12 stands before WITH DEBUGGING MODE of its program, and is read as a comment` | その行を句の後に置く |
| `the debugging line in line 12 is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program` | 句そのものをソースか登録集に書く |
| `the debugging line in line 12 is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program` | 句そのものをソースか登録集から取り除くか、置き換えない |
| `the debugging line in line 12 is read as program text, though its program is not WITH DEBUGGING MODE: either the end of a unit before it which has the clause was not found, or REPLACE or COPY REPLACING takes the clause out of this one` | 句のあるプログラムごとに名前と終わりの標識（`END PROGRAM MAINPROG.` など）を、また効かせる所に句を、`REPLACE` によらずソースか登録集に書く |

次のものは `check`、lint、エディタ、`analyze` が報告するだけです。

| メッセージ | すること |
| --- | --- |
| `the debugging lines from line 12 on are read as comments: WITH DEBUGGING MODE can be in what was not read before them` | `--preprocess` を付けるか、プロジェクトで `expand = false` を取り除く。そうでなければ、ない登録集を見つける |
| `the debugging lines from line 12 on are read as comments: whether they are program text depends on the source which copies this file` | 何もしない。単独で検査した登録集です |
| `the debugging lines from line 12 on are read as comments: Hitachi takes them for program text by the option -DebugLine` | 何もしない。このオプションは読みません（3021-3-602-50） |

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

## 添字の中の部分参照

**`T(FUNCTION NUMVAL(P(1:1)))` のような要素は T の要素全体で、字類も長さも T のものです。部分参照は P のものです（HRLHLHCLANU045F005）。** どの文も `T(2)` と同じように扱います。`T(LENGTH OF P(1:2))` など、部分参照を含むほかの添字も、方言がその添字を受け付けるなら同じです。IBM では `T(J + FUNCTION NUMVAL(Q))` のように関数を含む式は引き続き拒否します。

**以前の Cobaltite が拒否し、現在は実行する文：** 算術文、`PERFORM … TIMES` と `VARYING`、`GO TO … DEPENDING ON`、`SET … UP BY`、`STRING` と `UNSTRING` の `POINTER` と `COUNT IN`、`INSPECT`、ポインターの `SET`。Micro Focus では次のものも実行します。

- 呼び出しプロトタイプのある `CALL` とプログラムの見出しによる `CALL` で、引数の添字に関数や長さがあるもの、または `W(FUNCTION NUMVAL(Q):3)` のように引数自身の部分参照の始まりが関数であるもの。`W(1:FUNCTION NUMVAL(Q))` や `W(1:LENGTH OF P)` のように部分の長さである場合は、実行前に長さが分からないので引き続き拒否します。`W(1:3)` のように数字を書いてください。受け付けるのは、パラメーターが 1 バイトの呼び出しプロトタイプだけです。
- `G::Y(…)` または `G(…)::Y` と書き、添字に関数がある文字の項目の `UPPER-CASE`、`LOWER-CASE`、`REVERSE`、`TRIM`。

**偶然に実行できていて、現在は実行前に拒否する文：**

| 方言 | 文 | 以前の Cobaltite | すること |
| --- | --- | --- | --- |
| Micro Focus、IBM、GnuCOBOL | そのような数または編集項目から `PIC A` の項目への `MOVE`、およびその逆 | 文字を移した | 項目を `PIC X` で記述するか、`PIC X` の項目を経由して移す |
| Micro Focus、IBM、GnuCOBOL | 数、`ZERO` または編集項目から `PIC A` のそのような要素への `MOVE`、およびその要素から数への `MOVE` | 文字を移したか、`MOVE` で停止した | 要素を `PIC X` で記述する。数にはその `FUNCTION NUMVAL(…)` を使う |
| IBM。GnuCOBOL は `PIC A` との間だけ | `USAGE INDEX` のそのような要素の `MOVE` | 実行した | 指標名に `SET` し、そこから数に `SET` する |
| Micro Focus、IBM | `USAGE DISPLAY` のそのような数の `UPPER-CASE`、`REVERSE`、`TRIM` | 数字の文字を返した | 数を `PIC X` の項目に移し、その関数を使う |
| Micro Focus | そのような集団への `STRING … INTO` | 実行した | 集団の中の項目か、部分 `GR(…)(1:4)` を書く |

`--dialect MF` では、このプログラムは次のメッセージを出して停止し、何も実行しません。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC A(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC A(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4).
      10 CODE-1 PIC 9(2).
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY FUNCTION REVERSE(T(FUNCTION NUMVAL(P(1:1))))
    STRING "ab" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(1:1)))
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:17:40: T(FUNCTION NUMVAL(P(1:1))) is numeric, so it cannot be moved to AA, which is alphabetic
SHOW.cbl:18:15: N is numeric, so it cannot be moved to AL(FUNCTION NUMVAL(P(1:1))), which is alphabetic
SHOW.cbl:19:30: T(FUNCTION NUMVAL(P(1:1))) is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
SHOW.cbl:20:40: GR(FUNCTION NUMVAL(P(1:1))) is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
```

次のプログラムは IBM と GnuCOBOL でも実行でき、その下の内容を表示します。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC X(3).
01 TX PIC X(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC X(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4) VALUE SPACES.
      10 CODE-1 PIC 9(2) VALUE 0.
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    DISPLAY AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY AL(2)
    MOVE FUNCTION NUMVAL(AL(FUNCTION NUMVAL(P(1:1)))) TO N
    DISPLAY N
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO TX
    DISPLAY FUNCTION REVERSE(TX)
    STRING "ab" DELIMITED BY SIZE INTO NAME(FUNCTION NUMVAL(P(1:1)))
    STRING "cd" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(3:1)))(1:4)
    DISPLAY NAME(2) NAME(1) "|"
    STOP RUN.
END PROGRAM SHOW.
```

```text
001
007
007
100
ab  cd  |
```

`--dialect IBM` では、このプログラムは下のメッセージを出して停止します。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3).
01 G1.
   05 T PIC X OCCURS 3 INDEXED BY J.
01 G2.
   05 IDX INDEX OCCURS 3.
PROCEDURE DIVISION.
    SET J TO 3
    SET IDX(2) TO J
    MOVE IDX(FUNCTION NUMVAL(P(1:1))) TO N
    DISPLAY N
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:14:42: IDX(FUNCTION NUMVAL(P(1:1))) is an index, so it cannot be moved to N, which is numeric
```

`MOVE` の代わりに次のように書きます。

```cobol
    SET J TO IDX(FUNCTION NUMVAL(P(1:1)))
    SET N TO J
```

そのような要素について `check` が何を報告するかは、[リンター](lint.md#添字の中の部分参照)にあります。


## 外側のプログラムの項目であるパラメーター

**パラメーターは、見出しにその名前を書くプログラムの `LINKAGE SECTION` で記述する必要があります。** 名前が外側のプログラムの `GLOBAL` の項目を指す場合は、実行前に拒否します。IBM は項目がそこにあることを求め（Enterprise COBOL 6.4 Language Reference、PDF p. 288）、Micro Focus のページはそのようなパラメーターが何であるかを述べていません。GnuCOBOL は外側の `LINKAGE SECTION` の項目を受け付けますが、Cobaltite はまだ実行できません。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9(3) VALUE 1.
LINKAGE SECTION.
01 R PIC 9(3) GLOBAL.
PROCEDURE DIVISION.
    CALL "INNER" USING A
    DISPLAY A
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
PROCEDURE DIVISION USING R.
    MOVE 42 TO R
    GOBACK.
END PROGRAM INNER.
END PROGRAM SHOW.
```

`run` は次のメッセージを出して終わり、何も実行しません。

```text
SHOW.cbl:14:26: not supported: R, which belongs to another program: describe R in the LINKAGE SECTION of INNER
```

`check` は状態 0 で終わり、次のように報告します。

```text
SHOW.cbl:14:26: uncertain: R after USING is an item of SHOW, a program around INNER: what INNER does with its argument is not known
```

項目を INNER に書けば、実行の規則があるどの方言でもプログラムは実行でき、`042` を表示します。次の行を INNER の `PROCEDURE DIVISION` の前に書きます。外側の項目は残してもかまいません。

```cobol
DATA DIVISION.
LINKAGE SECTION.
01 R PIC 9(3).
```

**Micro Focus では、内側のプログラムの見出しに `RETURNING` を書けます**。独立したプログラムと同じです（HRLHLHDPF602、HRLHLHPDF403）。IBM はそこでの使用を禁じており（Enterprise COBOL 6.4 Language Reference、p. 264）、メッセージがすることを示します。項目を `USING` の後のパラメーターとして返します。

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

**まだそうならないもの：** `STRING` や `UNSTRING` のオペランドの添字が正しくないと、文がそこに達しなくても、Java は止まります。文の前に `IF` で添字を調べてください。また、次の 2 つでは、未定義のバイトのまま、メッセージなしで続きます。Java と、`ACCEPT ... FROM ENVIRONMENT` の後の Micro Focus では、`CALL ... RETURNING E(1)` は、どのプログラムも値を入れなくても `E(1)` に値があるものとみなします。`SORT`、`MERGE`、`RETURN`、`XML PARSE`、`CANCEL`、`FREE`、報告書、メッセージや画面の文、パラメーターのある節の `PERFORM` の後では、プログラムのすべてのバイトに値があるものとみなします。これらの後で短いレコードの残りを使わないか、先に値を入れてください。
