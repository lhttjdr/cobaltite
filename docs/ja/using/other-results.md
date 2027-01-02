# 以前の Cobaltite と違う結果

この文書は英語版 [`docs/using/other-results.md`](../../using/other-results.md) の翻訳です。正式なのは英語版です。

どのプログラムが以前の Cobaltite と違うものを計算し、書き、表示するか、そして何をするか。

関連：[ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [Java への変換](../translation/java.md) · [文書の目次](../README.md#文書の目次)

| 影響を受けるプログラム | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| Micro Focus：`LOCAL-STORAGE SECTION` のあるプログラムが自分を呼び出し、ALTER で GO TO を変える | 1 回の呼び出しの変更がほかの呼び出しに見えた | 各呼び出しは書かれたとおりの GO TO で始まり、内側の呼び出しの後も自分の変更を持つ。[詳細](control-flow.md#以前のビルドと現在の結果) | 何もしない |
| Micro Focus：同じく独立セグメント（50 以上）にある場合 | 内側の呼び出しの後で変更が失われた | 変更が残る | 何もしない |
| Micro Focus：メソッドの ALTER、`run` とコンパイルしたプログラム | 変更が次の INVOKE まで残った | 各 INVOKE は書かれたとおりの GO TO で始まる | 状態をオブジェクトの項目に保存する |
| IBM：`RECURSIVE` のあるプログラムかメソッドの ALTER | 実行できた | 実行前に拒否される。[詳細](control-flow.md#ibm-が拒否する-alter) | `LOCAL-STORAGE` の項目で `GO TO … DEPENDING ON` を書くか、`IF` にする |
| `LOCAL-STORAGE SECTION` のある Micro Focus、`RECURSIVE` のある IBM：`LOCAL-STORAGE` または `LINKAGE` の表の指標をある CALL で SET し、次の CALL で使う（run、コンパイルしたプログラム、Java、終了状態は同じ） | 値を保った | `SEARCH` で止まり（状態 3）、添字が表の外なら止まる（実行時エラー：Micro Focus は 255、Windows は 32、他の方言は 3。`NOBOUND` なら 3）。他の使用は警告を出し、値も以前と違う。[詳細](calls.md#local-storage-または-linkage-の表の指標) | 各 CALL の始めに `SET` するか、値を `WORKING-STORAGE` に保存する |
| 同じプログラムで、最初の CALL の最初の `SET` より前にその指標を使う（run、コンパイルしたプログラム、Java） | `SEARCH` は `AT END` を実行し（Micro Focus）、または `WHEN` で止まった（IBM）。他は何も言わずに進んだ | `SEARCH` はそのメッセージで止まり（状態 3）、他は警告を出す。`OLDINDEX` では表の内側の添字は警告を出して進む。[詳細](calls.md#local-storage-または-linkage-の表の指標) | 同じ |
| GnuCOBOL、ISO 1985：`LOCAL-STORAGE` の表の指標をある CALL で SET し、次の CALL で使う | 値を保った | 各 CALL の始めに 1、cobc 3.2 と同じ。何も告げない。[詳細](calls.md#local-storage-または-linkage-の表の指標) | 各 CALL の始めに `SET` するか、値を `WORKING-STORAGE` に保存する |
| RM/COBOL、Hitachi、Fujitsu、ACUCOBOL-GT、NonStop、ISO 2002 以降：`LOCAL-STORAGE` の表の指標をある CALL で SET し、次の CALL で使う | 値を保った | 組込み規則では CALL のあるプログラムを実行しない。RM/COBOL は CALL を拒否し、Hitachi と Fujitsu は実行規則が足りず、他は `--rules` が要る。与えた規則が値と何を告げるかを決める。[詳細](calls.md#local-storage-または-linkage-の表の指標) | `--rules` のときは各 CALL の始めに `SET` するか、バイトに頼らない |
| Micro Focus と IBM：自分を呼び出すプログラムかメソッドが、CALL の後にその表の指標を使う | 内側の CALL の指標を得た | 自分の指標を持つ | 何もしない |
| 同じく、CALL の外に `PERFORM … TIMES` がある場合、`run` とコンパイルしたプログラム | 内側の CALL の 1 回で終わった | すべての回が実行される | 何もしない |
| Micro Focus：同じく、1 つの式で 2 つの節を関数として使う場合、または節が自分を実行する場合、`run` とコンパイルしたプログラム | 内側の CALL の結果か引数 | 自分の結果か引数 | 何もしない |
| GnuCOBOL：レベル 88 のない `PIC X(n) COMP-5` の項目 | `MOVE 65` は文字 `65` を格納して `DISPLAY` し、`CORRESPONDING` はその組を飛ばし、集団項目を移すと文字が入った | cobc 3.2 と同じく数値です。`MOVE 65` は X"4100" を格納し `DISPLAY` は 00065 を出します。`CORRESPONDING` はその組を含め、集団項目を移すとそのバイトが入ります。[詳細](#gnucobolpic-xn-comp-5-は数値) | 以前の Cobaltite が書いたファイルは変換します。古いレコードを `PIC X(n)` で記述し、新しい項目へ個々に移してからレコードを書き直します |
| GnuCOBOL：符号なしのカウンタが負に減る場合：`COMP-5`、`BINARY-SHORT UNSIGNED` など、`GC,GC+MF`、`GC,GC+IBM`、`GC,GC+MVS` の `COMP`、およびどの規則集合でも `PERFORM VARYING` の `COMP` | 1 になり、起点より大きい数を待つループは終わらない | cobc 3.2 と同じく 65535、ループは終わる。[詳細](#gnucobol-の-2-進項目に整数を一つ加える) | `COMPUTE N = N - 1` で以前の結果を保つか、`S` で項目を記述する |
| GnuCOBOL：PICTURE の最大値まで数える `PERFORM VARYING N`：`UNTIL N > 99`、`N PIC 99 COMP`。`GC`、`GC,GC+ACU`、`GC,GC+RM` の `COMP-4` と `BINARY` も同じ | 99 の次が 0 になり、ループは終わらない | cobc 3.2 と同じく N は 100 になりループは終わる。`DISPLAY` は `GC` で 00、`GC,GC+RM` と `GC,GC+BS2000` で 00100、より大きい項目への `MOVE` は 100 になる | 何もしなくてよい |
| `-std=bs2000`（以前は `GC,GC+MVS` を案内していた） | `COMP` は PICTURE を超えてもバイトを保ち、`PERFORM` はメインフレームと同じく終わった | `GC,GC+BS2000` を使う：cobc と同じく `COMP` を PICTURE に切り、`-std=default` の `PERFORM` になる。`GC,GC+MVS` で負に数えた `COMP` 項目は今は 65535 になる | `GC,GC+BS2000` と書く |
| `GC` または `GC,GC+ACU` の GnuCOBOL：[バイトにある数が PICTURE を超える `COMP`、`COMP-4`、`BINARY` の項目の `DISPLAY`](#gnucobol-の-2-進項目に整数を一つ加える) | バイトの全桁を表示し、PICTURE の桁に限らない | cobc 3.2 と同じく PICTURE の下位桁を表示する：`PIC 9(4) COMP` の 65535 は `5535` | 全桁が必要なら大きい PICTURE を使うか、`9(6)` へ `MOVE` する |
| GnuCOBOL、IBM、ISO 1985：[バイトにある数が PICTURE を超える `COMP-5` の項目の `JSON GENERATE` と `XML GENERATE`](#gnucobol-の-2-進項目に整数を一つ加える) | バイトの全桁を書く：65535 | cobc 3.2 と同じく PICTURE の桁を書く：5535。Java も同じ | 全桁が必要なら大きい PICTURE を使う |
| GnuCOBOL と ISO 1985：指数が 10 未満の `COMP-1` または `COMP-2` の `DISPLAY` | `1.2345679E+08`、`9.9999997E-06` | cobc 3.2 と同じく（実測）`1.2345679E+8`、`9.9999997E-6` | 何もしなくてよい。指数を 0 で埋めた値を見込むレコードや比較は直す |
| GnuCOBOL：2147483647 を超える 4 バイトの符号なしオペランドを `ADD` や `SUBTRACT` で使う場合 | その数そのまま | cobc 3.2 と同じく、その数から 4294967296 を引いた数 | `COMPUTE`、または `PIC 9(10)` のオペランド |
| IBM メインフレームの方言：[30 桁を超える途中の結果](#30-桁を超える途中の結果)、`ARITH(EXTEND)` では 31 桁 | `ON SIZE ERROR` を実行するか、実行が止まる。Java はすべての桁で計算 | 先頭の桁が失われ、警告が出て、実行は続く | 演算の順序を変える |
| IBM メインフレームの方言の Java：[商が 30 桁を超える `DIVIDE … REMAINDER`](#30-桁を超える途中の結果) | `ON SIZE ERROR` を実行。この句がないときは警告が出ず、余りが違うこともある | `run` と同じく商の先頭の桁が失われ、警告が出る | 商が収まるかどうかを先に調べ、変換し直す |
| GnuCOBOL：ファイルがそのために開かれていないときの、[短すぎるレコードの `WRITE` や `REWRITE`、または長すぎるレコードの `REWRITE`](#短すぎるか長すぎるレコード) | 状態 44 | `WRITE` は 48、`REWRITE` は 49、`READ` のない `REWRITE` は 43 | これらの状態も調べる |
| GnuCOBOL：[定数の中のタブ](#gnucobol-の定数の中のタブ) | 定数にタブ X"09" が入っていた | cobc 3.2 と同じく次のタブ位置までの空白になる。文字が変わり、長さも変わることが多い | タブが必要なところに `X"09"` と書き、コンパイルと変換をし直す |
| ほかのすべての方言：同じ場合と、長すぎるレコードの `WRITE` | 状態 44 | そこで `UFI056` により実行が止まる | 先にファイルを開くか、`--unspecified UFI056=unguaranteed` で GnuCOBOL の状態を受け入れる |
| IBM、ISO 1985、Micro Focus：[自分の作用対象の添字を変える `STRING`、`UNSTRING`、`INSPECT TALLYING`](string-subscripts.md) | 一部の作用対象は変わった後の添字を使う | すべて文の実行前の添字を使う | 変わった後の添字が必要なら、文を 2 つに分ける |
| すべての方言：送出し側の添字または送出し側そのものを変える、[複数の項目への `MOVE`](move-subscripts.md) | その後の、集団項目など別の種類の受取り側には、変わった後の添字の要素が入った | すべてに文の実行前の送出し側が入る。GnuCOBOL では、添字も部分参照もない送出し側は受取り側ごとに読み直す | 変わった後のものが必要なら、文を 2 つに分ける |
| IBM、ISO 1985、Micro Focus、RM/COBOL：[`CORRESPONDING` を指定した `MOVE`、`ADD`、`SUBTRACT`](move-subscripts.md#corresponding) で、ある組が集団項目の添字を変えるもの | 次の組は別の要素を使った | すべての組が文の実行前の要素を使う | 組ごとに文を書く |
| IBM、ISO 1985、RM/COBOL、Micro Focus：自分の作用対象の添字を変える [`INITIALIZE`](move-subscripts.md#initialize) | 後の項目は変わった後の添字を使った | すべて文の実行前の添字を使う。それを使い、有効でなければ実行が止まる | 変わった後の添字が必要なら、項目ごとに `INITIALIZE` を書く |
| IBM（Enterprise COBOL 6.4 の 470 ページ）、ISO 1985（ANSI X3.23-1985 VI-128）、Micro Focus（HRLHLHPDFC03）、RM/COBOL（RM/COBOL 12 の 195、423 ページ）、Hitachi（ISO/IEC FCD 1989:2001 の 549 ページ）：[複数の指標名または指標データ項目の `SET`](move-subscripts.md#set)、または `UP BY`、`DOWN BY` で、前の受取り側が送出し側またはその添字を変えるもの。例：`SET JX IX TO TI(JX)` | 後の受取り側には、変わった後の添字の値が入った | すべてに文の実行前の値が入る | 変わった後の値が必要なら、受取り側ごとに `SET` を書く |
| IBM：[複数のポインタの `SET`](move-subscripts.md#set)。IBM と Micro Focus：複数のオブジェクト参照の `SET`。前の受取り側が、後の受取り側の添字の記憶域にあるもの | 後の受取り側は変わった後の添字で決まった | 文の実行前の添字で決まる | 同上 |
| IBM と Micro Focus：[記憶域を共有する 2 つの項目の間の `SET`](overlapping-operands.md#set-が記憶域を共有するとき)。例：ポインタを、それを再定義するポインタに設定する | 動いた | `URR061` で実行が止まる | 一方に別の記憶域を与えるか、この点を受け入れる |
| IBM、Micro Focus、ISO 1985：内側のプログラムが[外側のプログラムの `EXTERNAL` レコードまたはファイルをもう一度記述](#1-つの記憶域の-2-つの名前)し、`INITIALIZE … REPLACING` や `UNSTRING` の最初の受取り側が、もう一方の名前で次の受取り側の添字になっている | 新しい添字の要素 `T (4)` に入った | 文の前の添字の要素 `T (1)` に入る。名前が 1 つのときと同じ | 何もしない。もう一方の要素が必要なら文を 2 つに分ける |
| 同じプログラム、IBM と Micro Focus：[一方の名前で読み、もう一方の名前で変える](#1-つの記憶域の-2-つの名前)文。例えば `MOVE K TO N` | 動いた | `URR061` で実行が止まる | 2 つの間に別の項目を置くか、この点を受け入れる |
| IBM、Micro Focus、ISO 1985：内側のプログラムが[外側のプログラムの `EXTERNAL` レコードまたはファイルをもう一度記述](#1-つの記憶域の-2-つの名前)し、`MOVE T (K) TO N G1` の最初の受取り側が送出し側の添字 `K` を変え、2 番目の受取り側が集団項目である | 集団項目に対して送出し側を求め直した：`33` の次に `35`、または添字が 0 | 最初の受取り側の前に送出し側を 1 度だけ求める：`33` を 2 度 | 何もしない |
| Micro Focus と `TRUNC"ACU"`（`DIALECT"ACU"` もそれを設定します）：内側のプログラムが[外側のプログラムの `EXTERNAL` レコードまたはファイルをもう一度記述](#1-つの記憶域の-2-つの名前)し、記録の `COMP-5` の項目とその同じレコードの別の項目への `MOVE`、例えば `MOVE 1234 TO K N` | 動いた：2 つの記述は 2 つのレコードだった | 実行前に拒否：`not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them`。記述が 1 つの同じプログラムは以前から拒否されていた | 文を 2 つに分け、`COMP-5` の項目を自分の `MOVE` にする |
| RM/COBOL：内側のプログラムが[外側のプログラムの `EXTERNAL` レコードまたはファイルをもう一度記述](#1-つの記憶域の-2-つの名前) | `EXTERNAL` レコードは、RM/COBOL がその充填文字を入れるため以前から拒否された（User's Guide 第 2 版 205、367 ページ）。`EXTERNAL` ファイルには RM/COBOL が持たないファイルの規則が要る | 実行前に拒否、以前と同じ。`EXTERNAL` ファイルの受取り側が次の受取り側の添字でもある `UNSTRING` では、RM/COBOL が持たない規則 `run.string-subscripts` も実行が名指しする | 何もしない。RM/COBOL にはまだファイルと `run.string-subscripts` の規則がない |
| Micro Focus：[`SAME AREA`](#1-つの記憶域の-2-つの名前) のファイルのレコードを `CALL` に渡していて、同じ句の別のファイルのレコードが、プログラムを呼ぶ関数と並んでいる | 動いた。値は評価の順序で決まった | 実行前に拒否 | 先に関数の結果を `MOVE` する |
| `SAME AREA` の Micro Focus と、索引ファイルまたは相対ファイルに `SAME AREA` を書いた IBM：[あるファイルのレコードを読み、別のファイルのレコードを変える文](#1-つの記憶域の-2-つの名前)の `check` と `lint` | 実行はそこで止まるのに、何も知らせなかった | 警告 `check.storage.shared`。終了状態は 0 のまま | 2 つの間に別の項目を置く |
| `SAME AREA` の Micro Focus と RM/COBOL、および索引ファイルまたは相対ファイルに `SAME AREA` を書いた IBM：どの文も使わない項目で、そのバイトが[別のファイルのレコード](#1-つの記憶域の-2-つの名前)の使われている項目と重なるものの `lint` | `DAT010`（参照されていない） | 知らせない。`SAME RECORD AREA` と同じ | 何もしない |
| GnuCOBOL：添字を持ち、符号が正しくない（`12A` など）`USAGE DISPLAY` の数字を複数の項目に移す `MOVE P(I) TO N G` | `P(I)` の符号も直した | cobc 3.2 と同じく `P(I)` は変わらない。`G` には以前と同じく正しい数字が入る | `P(I)` を直したいときは、`MOVE P(I) TO N` の後に `MOVE P(I) TO G` と書く |
| `URR061=unguaranteed` の IBM：[複数の項目への `MOVE`](overlapping-operands.md#手順の順に続ける) で、受取り側の 1 つが送出し側を変え、後の 1 つがその中から始まるもの | 後の受取り側には、文がそこに入れたものが入った | 文の実行前の送出し側が入る | 不要。または、送出し側を別の項目に移しておく |
| GnuCOBOL：[小数のある数や除算で求める位置](strings-functions.md)、たとえば `A(W + W:1)` | 合計の小数を切り捨て | cobc 3.2 と同じく、各作用対象と各商の小数を切り捨て | 先に位置を整数の項目に計算する |
| GnuCOBOL：索引ファイルの `REWRITE` でキーが重複することになり、プログラムが `FILE STATUS` を調べる場合：`ACCESS SEQUENTIAL` では `READ` の後に主キーを変え、その主キーか `DUPLICATES` のない副キーを別のレコードが持つとき。Java では `ACCESS RANDOM` と `DYNAMIC` で、その主キーのレコードがなく、副キーを別のレコードが持つときも | 21 | cobc 3.2 と同じ 22。`INVALID KEY` は以前と同じく実行され、レコードは変わりません。cobc と異なる場合が一つあります：変えた主キーを別のレコードが持ち、ファイルに副キーがないか `DUPLICATES` 付きのものだけのとき、cobc は 22 を返し、読み込んだレコードを失います。ここではそのレコードは残ります | 21 を調べる箇所で 22 も調べるか、`INVALID KEY` を書きます |
| Java、GnuCOBOL と ISO 1985：[最後のレコードが途中で切れている固定長の順ファイル](../translation/java.md)の `READ` | `reading a whole record of F (…) failed with the status 04`（GnuCOBOL では `00`）で終了しました | `run` と同じく実行が続きます。状態コードは 04、GnuCOBOL では 00 で、次の `READ` はファイルの終わりです。読み込んだ内容の後ろには、レコード領域に前からあった内容が残ります | プログラムを変換し直します。`FILE STATUS` が 04 かどうかを調べ（ISO 1985）、レコードの残りは使わないでください。規格では未定義です |
| Java：長さの異なるレコードを持つ、開いているファイルへの `WRITE` や `REWRITE` で、`OCCURS DEPENDING ON` がレコードを最も短いものより短くする場合 | レコードを書き、状態 00 | 書かず、状態 44。`run` と同じ。[Micro Focus と IBM では実行が止まる](occurs-count.md) | 変換し直し、ファイルも作り直す |
| Java で Micro Focus、IBM、ISO 1985：すべてのレコードが同じ長さでプリンター ファイル（`LINAGE`、`REPORT`、`WRITE … ADVANCING`。Micro Focus の[両方の `WRITE` があるファイル](files.md#advancing-のある-write-とない-write-が混在する帳票)はそちらを参照）でないファイルへの、[`OCCURS DEPENDING ON` で短くなったレコードの `WRITE` や `REWRITE`](#java-での短いレコードの終わり) | 短いレコードの後ろは空白 | レコード領域のその位置の内容。多くは前のレコードの終わりの部分。`run` と同じ | 変換し直す。空白が必要なら、各レコードを埋める前に空白を転記する |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` や `ENVIRONMENT-NAME` の [`ON EXCEPTION` と `NOT ON EXCEPTION`](#environment-value-の例外) | Micro Focus：どちらも実行しない。GnuCOBOL：拒否 | `run` と同じく実行 | 変換し直す |
| Java：[`PIC N` の項目](#java-での各国文字)と `ZERO` や `SPACE` の比較、字類条件、部分参照、`STRING`、`UNSTRING`、`INSPECT` | バイトを文字として扱う | 各国文字 1 つが 1 つの位置。`run` と同じ | 変換し直す |
| Java：`AFTER` の `FROM` が演算子のある式である [`PERFORM … VARYING … AFTER`](#java-での-from-が式の-after)。例：`AFTER J FROM M + 1` | `J` の増分が誤っていた：ループが終わらないか、繰り返しが誤っていた | `J` は自分の `BY` だけ増える。`run` と同じ | 変換し直す |
| Java、IBM、ISO 1985、Micro Focus、GnuCOBOL：[`STRING` や `UNSTRING` が、存在しない作用対象に達しない場合](string-subscripts.md#存在しない作用対象)。`K` が 0 のときの、あふれの後の `E(K)` など | 実行が止まった：`a subscript of E is 0, and has to be from 1 to 3` | `run` と同じく続く | 変換し直す |
| Java：商の `PICTURE` に `P` がある [`DIVIDE … REMAINDER`](#商に-p-があるときの剰余) | 違う剰余 | 商が実際に持つ値による剰余 | 変換し直す |
| Java：全体として使う集団の中で、[数字項目を別の項目が再定義し](#java-での集団の最初の値)、プログラムがどちらの名前も使わない場合 | 集団のその位置がゼロだった | 集団の `VALUE` の文字。`VALUE` がなければ `VALUE` のないデータのバイト。`run` と同じ | 変換し直す |
| Java：プログラムが両方の名前か集団を使う場合の、[短い項目を再定義する項目](#java-での集団の最初の値)。また、最初のレコードが別のレコードより短いファイルのレコード領域 | 長い方の項目のうち、最初の項目の終わりより後ろが、開始時に空白だった | 集団の `VALUE` の終わりの部分。`VALUE` がなければ `run.data-without-value` のバイト（空白または `DEFAULTBYTE` のバイト。IBM では X"00"）。GnuCOBOL では X"00" | 変換し直す |
| Micro Focus と RM/COBOL（Java では、プログラムが短い方のレコードの名前を使わないか、`NOBOUND` と `NOBOUNDOPT` がある場合だけ）：[レベル 01 または 77 のレコードを、より長いレコードが再定義する](#behind-a-record-of-data)もので、最初のレコードの終わりより後ろを、設定する前に読むプログラム | そこは X"00" だった | `run.data-without-value` のバイト。空白または `DEFAULTBYTE` のバイト | コンパイルし直し、変換し直す。X"00" が必要なら、先にその部分へ `LOW-VALUES` を転記する |
| Java で、規則 `GC+MF`・`GC+ACU`・`GC+RM` の GnuCOBOL：[同じレコード](#behind-a-record-of-data)で、プログラムが両方の名前を使うもの | そこは空白だった | `run` や cobc 3.2 と同じく X"00" | 変換し直す。空白が必要なら、先にその部分へ空白を転記する |
| Java、規則がゼロの符号を保つとき（既定は Micro Focus。`run.sign-of-zero`）：[数字項目が集団の `VALUE` から得る、負の符号の付いたゼロ](#java-での集団の最初の値)。たとえば `PIC S9(4)` を含む集団の `VALUE "000p"` | 符号が、メッセージなしに失われた | 別の数への `MOVE` では符号も移り、符号を表示する編集項目への `MOVE` では実行が止まる（`UAR022`）。`run` と同じ | 変換し直す。符号が要らなければ、先に項目へ `ADD 0` を行う |
| Java、Micro Focus：`SIGN … SEPARATE` の数で、符号が `+` でも `-` でもないもの（`REDEFINES` や集団項目を通して入った空白など）の `DISPLAY` | `+` を付けて表示しました：`+012` | `run` と同じく、エラー 163 で終了します。何も設定していないときのように数字の部分も空白なら、どの実行方法でも空白を表示して続きます | 符号を入れるか、`DISPLAY` の前に `IF … NUMERIC` で調べます |
| `run`、コンパイルしたプログラム、Java で、IBM メインフレームの方言か、Micro Focus の `ARITHMETIC"OSVS"`、`"VSC2"`、`"ENTCOBOL"`、`"OS390"` を使うもの：[同じ文](#商に-p-があるときの剰余) | 商全体による剰余 | 商が実際に持つ値による剰余 | コンパイルと変換をし直す。商全体による剰余が必要なら、`P` のない項目に入れる |
| IBM メインフレームの方言：`ROUNDED` を付けた、または商が数字編集項目である[同じ文](#商に-p-があるときの剰余) | 実行された | 実行の前に拒否（`UAR026`） | `P` のない項目に入れるか、商が実際に持つ値による剰余を受け入れる |
| `REMAINDER"2"` の Micro Focus：[同じ文](#商に-p-があるときの剰余) | 実行された | 実行の前に拒否（`UAR025`） | `P` のない項目に入れるか、商が実際に持つ値による剰余を受け入れる |
| プリコンパイラのオプションのない Micro Focus：`EXEC SQL` で [8 バイトを超える 2 進ホスト変数](input/sql.md#procobol-を使わないときの-8-バイトを超える-2-進ホスト変数)（`PIC S9(19) COMP-5` など）を使う | 実行した | 実行前に拒否 | プリコンパイラのオプションを指定するか、`COMP-3` の項目を使って転記する |
| Pro\*COBOL：[語が `REPLACING` にあるか、中に `COPY` がある `EXEC SQL` または `EXEC ORACLE` のブロック](input/procobol-options.md#procobol-exec-sql-in-replacing)。`USR013=unguaranteed` で `REPLACE` が登録集の上に作るブロックと、登録集の `REPLACE` 文が変えるブロックも含む | 動いた | 実行前に拒否 | ブロックの全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書く。登録集の `REPLACE` に対しては、その前に `REPLACE OFF` を書く |
| リトルエンディアンの規則での OpenESQL か Db2：[SQLDA が指す COMP の項目か COMP の標識変数](input/openesql.md#sqlda-order-of-bytes) | 正しい数値。200 のような標識変数では値 | バイトが逆になるか、NULL。多くは警告が出る。COMP-5 の項目は正しくなる。OpenESQL が Server Express 2.0 より前のときの SQLTYPE 448 と 456、および 8192 を付けたもの、ならびに HiRDB かプリコンパイラの指定なしでのこれらすべての型は拒否 | OpenESQL では SQLTYPE に 8192 か 4096 を足す。または項目を COMP-5 と宣言する |
| Db2 の `EXEC SQL`：[ブロックの中の `COPY` 文](input/procobol-options.md#procobol-exec-sql-in-replacing) | 登録集の文字列で動いた | 実行前に拒否 | 登録集の文字列をブロックに直接書く |
| どのプリコンパイラの `EXEC SQL` でも：登録集のない `COPY` 文が[ブロックの中](input/procobol-options.md#procobol-exec-sql-in-replacing)にあるもの、または `--preprocess` がないもの。Pro\*COBOL ではそこにある `-INC` と `++INCLUDE` も同じ | 動き、データベースは文字列 `COPY NOPE.` を受け取った | 実行前に拒否 | OpenESQL：`--preprocess` を付けて `-I` で登録集のフォルダーを指定する。Pro\*COBOL と Db2：ブロックに文字列を直接書く |
| Pro\*COBOL：[`REPLACE` が記述項か集団項目を変えるホスト変数](replace.md#exec-sql-の中の-replace)。COMP5=YES ではほかの 2 進項目も含む。`REPLACE` が変える `EXEC ORACLE` も同じ | 動いた | 実行前に拒否（`USR013`） | 最終的な内容で文字列を書く。`--unspecified USR013=unguaranteed` で以前の結果になる |
| Micro Focus、IBM、ISO 1985、Fujitsu、RM/COBOL、ACUCOBOL-GT、NonStop：[`END PROGRAM` と同じ行にある `REPLACE`](replace.md#end-of-replace) の後に二つ目のプログラムがあるもの。Micro Focus 以外では `END PROGRAM` だけの行でも同じ | 二つ目のプログラムも置き換えた | `REPLACE` はそのプログラムで終わる。そこで作られていた名前は未定義になる | 二つ目のプログラムの前に `REPLACE` をもう一度書く |
| IBM、ILE COBOL、GnuCOBOL、Fujitsu、RM/COBOL、NonStop、ISO 1985、および `--dialect` なし：`AUTHOR. COPY WHO.` のような[注記項の中の `COPY`](copybooks.md#注記項の中の-copy) | コピーブックを取り込んだか、見つからないと報告した | この語は注記の一部 | `COPY` を注記項の後の行に、A 領域から書く |
| `DOSVS` を付けた Micro Focus：`AUTHOR. COPY WHO.` のような[注記項の中の `COPY`](copybooks.md#注記項の中の-copy) | その語は注記の一部で、コピーブックは探されなかった | `OSVS` のときと同じく `COPY` 文：コピーブックが取り込まれるか、見つからないと報告される | 注記項に `COPY` と名前を書かない |
| すべての方言：`AUTHOR. SMITH. REPLACE …` のような[注記項の中の `REPLACE`](replace.md#end-of-replace)。Micro Focus では、同じ行の `AUTHOR.` の前か、前の行の別の語の後に、別の `REPLACE` があるときだけ | 実行していた | 注記の一部 | `REPLACE` を注記項の前に書く |
| メンバーがないために実行されない `EXEC SQL INCLUDE` と同じ行で、その後にある `EXEC SQL INCLUDE` | そのメンバーも失われ、`check` はその項目を未定義と報告した | メンバーを読む。プログラムは前の文のために引き続き拒否される | 前の文を直す |
| Pro\*COBOL：[記述項の一部が `COPY` の登録集にあるホスト変数](input/procobol-options.md#procobol-host-partly-in-copy)。`01 P COPY M.` など。または記述項がその `REPLACING` にあるもの | 動いた | 実行前に拒否 | 記述項の全体をプログラムか `EXEC SQL INCLUDE` のメンバーに書く。登録集に `VALUE`、終止符、注記しかない場合は、`--unspecified USQ140=unguaranteed` で以前の結果になる |
| Pro\*COBOL：[登録集の記述項が記述するホスト変数](input/procobol-options.md#procobol-host-partly-in-copy)。`PICTURE` や `OCCURS` のレベル 78、`SAME AS`、型、レベル 66、記述項全体への `REPLACE` | 動いた | 実行前に拒否 | それを記述するものをプログラムか `EXEC SQL INCLUDE` のメンバーに書く |
| COMP5=YES の Pro\*COBOL：[`USAGE COMP` が `COPY` の `REPLACING` に書かれた 2 進項目](input/procobol-options.md#procobol-comp5) | `COMP-5` | 登録集の項目と同じく `COMP` | `COMP-5` が必要なら、そう宣言する |
| COMP5=YES の Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca)、または Oracle が書くほかの領域 | 動いた | `CALL "SUB" USING SQLCA` と同じく実行前に拒否（`UDT053`） | `SQLCA5` を取り込むか、`--unspecified UDT053=unguaranteed` で COMP-5 を受け入れる |
| Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy) で、`COPY` の登録集にもう一つの P があるもの | プログラムにあるほうを渡した | P が COBOL にとってあいまいなので実行前に拒否 | 項目にほかにない名前を付けるか、そのような項目へ `MOVE` してその名前を書く |
| Pro\*COBOL 8.0.5 ～ 11.2（`--sql oracle:8.0.5` ～ `oracle:11.2`）：[`JUSTIFIED` の付いたホスト変数](input/sqlca.md#justified-host-variables) | 動いた。テキストは左 | 実行前に拒否（PCB-00214） | SQL ではこの句のない項目を使ってテキストを転記する。または、プリコンパイラの版（12.1 以降）を指定する |
| 終了状態、RETURN-CODE、画面の数が、[標識変数なしに NULL を受け取った](input/openesql.md#null-without-an-indicator)項目のもの：OpenESQL の `FETCH`、または [UNSAFE_NULL=YES](input/sqlca.md#数値とテキストの結果が変わるプログラム) の Pro\*COBOL | `run` では、最初のプログラムが項目の `GOBACK RETURNING` か `GIVING`、または RETURN-CODE から得た終了状態と、システム領域を持つ方言（Micro Focus）で呼ばれたプログラムの RETURN-CODE が、何も表示されずに前の値になった。`STOP RUN GIVING` か `RETURNING`、呼ばれたプログラムの RETURNING の項目、システム領域を持たない方言で呼ばれたプログラムは、すでにメッセージとともに終わっていた。コンパイルしたときは、`UNSAFE_NULL=YES` で呼ばれたプログラムの RETURN-CODE と画面の数が、何も表示されずに前の値になり、最初のプログラムの終了状態はすでにメッセージとともに終わっていた。OpenESQL の `FETCH` は `FETCH` で実行が終わった："not supported in a compiled program" | そこでメッセージとともに実行が終わり、状態は 3 | NULL が来たときに項目へ値を入れるか、標識変数を使う |
| COMP5=YES の Pro\*COBOL：[記述項の中に `COPY` があるか、`PICTURE` が登録集のレベル 78 を必要とする `COMP`、`COMP-4`、`BINARY`、`VARYING` の項目](input/procobol-options.md#procobol-comp5)。`01 N COMP COPY P9.` など | `COMP-5` | 実行前に拒否（`USQ141`） | 記述項の全体を書くか、`COMP-5` と宣言する。`--unspecified USQ141=unguaranteed` では `COMP-5` のまま |
| Java：Micro Focus の [`INIT-BY-TYPE` での指標名](#指標名の最初の値) | 別の値 | 1 | 変換し直す |
| Java、Micro Focus：[`CALL` か `INVOKE` の `RETURNING` か `GIVING` の後の項目にアドレスがない場合](returning.md#the-item-has-no-address-in-java) | 呼び出したプログラムが先に動き、その後で実行が終わった。何も入れなければ続いた | `run` と同じく、その文で実行が終わる | `CALL` の前にレコードにアドレスを与え、変換し直す |
| Java、Micro Focus：開始位置が項目にある部分（`L(I:2)` など）を渡す `CALL`、または `OCCURS UNBOUNDED` のある集団を `USING` で渡す `CALL` で、呼び出したプログラムがそのパラメーターを一度も使わないもの。パラメーター自体に `OCCURS UNBOUNDED` があるときは、まだ対応していない | `javac` がクラスを拒否 | `run` と同じ | 変換し直す |
| Java：[`SYNCHRONIZED` が空けるバイト](#synchronized-が空けるバイト) | X'00' のところが空白 | `run` と同じ | 変換し直す |
| Java：集団への `MOVE` や呼び出したプログラムが、集団の数字項目に入れた[数字でない文字](#数字でない文字) | 数字に変わった | そのまま残る（`run` と同じ） | 変換し直す |
| Java：IBM メインフレームの方言で、短いレコードを読んだ後に[レコード領域の一部へ `MOVE` する](#レコード領域の残り)場合 | 残りを定義済みとして扱う | 残りを使うところで実行が止まる。`run` と同じ | レコードにあるものだけを読むか、領域全体を埋める |
| IBM メインフレームの方言：ポインターの比較、`ADVANCING`、`LINAGE`、`JSON GENERATE`、`XML GENERATE`、または `RELATIVE KEY`、`LINK` と `XCTL` のプログラム名としての、[短いレコードが未定義のまま残した項目](#短いレコードが未定義のまま残す項目) | そのバイトにあった内容で続行 | そこで実行が止まる | 先にレコードの長さを調べる |
| IBM メインフレームの方言：`BY REFERENCE` で[短いレコードの一部を渡す `CALL`](#短いレコードの一部を渡す-call) | そのような `CALL` ごとに `F is used` で実行が止まった | 続行し、仮引数が引数より長く、未定義のバイトに届くときだけ止まる | 不要。または、仮引数を引数と同じ長さにする |
| Java、IBM メインフレームの方言：`R(1:L)` のように[長さが項目にあるレコードの一部を渡す `CALL`](#短いレコードの一部を渡す-call) で、仮引数のほうが長い場合 | `L` 文字の後ろは空白 | レコードのその位置にあるバイト。`run` と同じ。短いレコードで未定義になっていれば実行が止まる | 変換し直す。空白が必要なら、その部分を先に別の項目へ転記し、その項目を渡す |
| Java、IBM メインフレームの方言：再帰するプログラムが短いレコードを読み、それが呼んだプログラムがまだそのレコードの一部を持っていて、[より長い仮引数へ渡す](#短いレコードの一部を渡す-call)場合 | 実行が続いた | その `CALL` で実行が止まる。`run` と同じ | 仮引数を引数と同じ長さにする |
| IBM メインフレームの方言：短いレコードが未定義のまま残した `RETURNING` の項目を [`ON EXCEPTION`](#短いレコードの一部を渡す-call) や `ON OVERFLOW` で使う | そのバイトにあった内容で続行 | 項目を使う所で実行が止まる | その句で先に項目へ値を入れる |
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
| `EXEC CICS`：[ブラウズ、入力順ファイルと相対ファイルの `READ`、`EIBRCODE`、`START` の `EIBRSRCE`](../execution/cics.md#browses-which-changed) | 総称キーのブラウズでレコードが抜けたり、もう一度出たりした。レコードのないアドレスや番号は次のレコードを与えた。ブラウズ中の `NOTFND` の後も実行が続いた | CICS のページのとおり。ページからレコードが決まらないところで止まる（`UCI053`、`UCI054`、`UCI056`） | そこの表を見る。止まる場合ごとに例がある |
| DL/I：[ほかの呼び出しの後の `REPL` と `DLET`、新しいセグメントの場所、親子関係](../execution/dli.md#calls-which-changed) | 二つ目の `REPL` は `DJ`。`ISRT` のコマンドコードは使われなかった。別のところの `ISRT` の後も `GNP` が続いた | IMS のページのとおり。`F` と `L` を一緒に使い、どのページからも決まらないところで止まる（`UDL005`） | そこの表と例を見る |
| GnuCOBOL、IBM、ISO 1985：[2 つの実行が同時に 1 つの相対ファイルか索引ファイルを使い](#別の実行が開いている相対ファイルと索引ファイル)、一方が書く | どちらも状態 00 で、変更が何も知らされずに失われることがあった | 2 つ目の `OPEN` の状態は 61（GnuCOBOL）か 93（IBM）。ISO 1985 では 2 つ目の実行が止まる | 順に実行するか、状態を調べて後で実行し直す |
| Micro Focus：[相対ファイルか索引ファイルの `OPEN`](#ほかの方言のプログラムから呼ばれたときのファイル)。呼び出し側の GnuCOBOL、IBM、ISO 1985 のプログラムがそのファイルを開いている場合で、`run` とコンパイルしたプログラム | 状態 00 | 9/065。両方が `INPUT` なら 00。Java は以前からこのとおり | `CALL` の前にファイルを `CLOSE` する |
| Micro Focus：ある実行が deny-mode 3 で読んでいるファイルを、書くためにもう一度 [`CBL_OPEN_FILE`](library-routines.md) で開き、別の実行もそのファイルを読んでいる | `run` とコンパイルしたプログラム：どの場合も実行が止まった。Java：どの場合も 14657 | 別の実行が書き込みを拒否していれば 14657。両方がファイルを使える場合は、ここでは対応していないので、Java でも実行が止まる | 先に別の実行でファイルを閉じるか、`RETURN-CODE` が 14657 かどうかを調べて後でやり直す |
| Micro Focus：別の実行が読んでいるファイルを `CBL_OPEN_FILE` で読む。その実行の書くためのハンドルは、開けなかったか、閉じられている | 拒否されるか、実行が止まった | 開ける | なし |
| IBM と ISO 1985：同時に開いている、[1 つの実行の 2 つの `SELECT` が同じ索引ファイルを使い](#1-つの索引ファイルの-2-つの-select)、一方が書く | 先に閉じた側の変更が何も知らされずに失われ、もう一方は古いレコードを読んだ | どちらの変更も残り、互いの書いたものを読める。キーかレコード長が違えば、2 つ目は 39 | 両方に同じキーと同じレコード長を書く |
| GnuCOBOL、IBM、ISO 1985：[1 つの実行の 2 つの `SELECT` が、違うレコード長で同じ相対ファイルか索引ファイルを使う](#レコード長の違う-2-つの-select) | 両方が読むだけなら 00。ほかは 00 でファイルが壊れることがあるか、ファイルの大きさによって 39 | 2 つ目は 39。GnuCOBOL では実行が止まる。両方が読むだけでも同じ | 両方に、ファイルを作ったときのレコードを書く |
| IBM と Micro Focus：[自分の項目と、それが戻ってくるパラメータまたはアドレスとの間の文](overlapping-operands.md#自分の項目がパラメータとして戻る場合)。例えば `CALL "AGAIN" USING KEPT` の後の `MOVE GIVEN(3:6) TO KEPT(1:6)` | メッセージなしで続き、`KEPT` は `CDEFGHGH` になった | そこで実行が止まる（`URR061`） | 先にパラメータを別の項目へ転記する。`--unspecified URR061=unguaranteed` で、警告付きで元の結果になる |
| IBM と Micro Focus：[アドレスがないか添字が範囲外で、文が使わない作用対象](overlapping-operands.md#存在しない作用対象)。例えばゼロで割る `DIVIDE` の `REMAINDER` | 別の作用対象と記憶域を共有する可能性があれば、文の前で実行が止まった | 続く。文に別の誤りがあれば、先に達する方が表示される | 何もしない |
| Micro Focus、IBM、GnuCOBOL：[添字の中に部分参照がある表の要素を使う文](#添字の中の部分参照)、例えば `T(FUNCTION NUMVAL(P(1:1)))` | 算術など数を使う文を拒否し、そのような項目を受け取れない一部の文は実行した | `T(2)` と同じ：前者は実行し、後者は実行前に拒否する | 前者は何もしなくてよい。後者は項目を `PIC X` で記述するか、そのような項目を経由して移す |
| Micro Focus：[`ADVANCING` のある `WRITE` とない `WRITE` が混在する、ディスク上のレコード順ファイル](files.md#advancing-のある-write-とない-write-が混在する帳票)。例：見出しが `AFTER ADVANCING PAGE` の帳票 | この句のないレコードは新しい行に入った | すでにある内容のすぐ後に、レコード領域の長さで入る | すべての `WRITE` に `AFTER ADVANCING 1 LINE` と書くか、ファイルを `LINE ADVANCING FILE` に割り当てる。`check` と `lint` が該当箇所を示す（`FIL003`） |
| Micro Focus：`run` や `compile` のエラー出力、または `--json` の `run.rules.assumed` を比べるスクリプト | どの実行にも "What the program does may depend on rules which are only assumed" と同じ 7 つの規則が出た | マニュアルが述べていない部分を[プログラムが使う規則](../execution/semantic-rules.md#micro-focus-の仮定の規則)だけ。なければメッセージも出ない | この行を除いて比べる |
| Micro Focus 3.0（`MF:VC-3.0`）で IBM メインフレームの `DIALECT`：[`S` があり `SEPARATE` のない `USAGE DISPLAY` の数の `DISPLAY`](numbers.md#30-とメインフレームの方言) | -12 は `012-` | `01K`。格納されている文字のまま。`CHARSET"ASCII"` では `01r` | `SIGN TRAILING SEPARATE` と書くか、編集項目を表示する |
| `java`、IBM と Micro Focus の方言：[仮定にすぎない規則](rule-files.md#仮定にすぎない規則)に依存するプログラム | メッセージなし | 変換のときエラー出力に 1 行出る。Java のコードと終了状態は同じ | エラー出力ではなく終了状態を見る |
| Micro Focus の `TRUNC"ACU"`（`DIALECT"ACU"` によるものも）：`PIC 9(4) COMP-5 (4)` のようにバイト数を与えた `COMP-5` の項目への `MOVE`、または `COMP-5` の項目のレベル 66 を通した `MOVE` | 数は PICTURE に合わせて切り捨てられなかった。123456789 は、`COMP-5 (4)` の 4 バイトではそのまま残り、レベル 66 を通した `PIC 9(4) COMP-5` の 2 バイトでは 52501 になった | `COMP-5` と同じく PICTURE の桁数に切り捨てて 6789 | 数の桁数で項目を記述する |
| `TRUNC"ACU"` の Micro Focus、Java：`COMP-5` の項目への `MOVE` と `INTO` のすべて | 実行前に拒否 | `run` と同じく動く | 何もしない |
| `TRUNC"ACU"` の Micro Focus：集団項目を `MOVE`（`CORRESPONDING` も）か `INTO` で `COMP-5` の項目へ | エラー 163 で止まった | 指令がないときと同じく、集団項目のバイト | 何もしない |
| `TRUNC"ACU"` の Micro Focus：`COMP-5` の項目と記憶域を共有する項目、たとえばそれを `REDEFINES` する項目の `MOVE` や `INTO` | 動いた | 既定で拒否、[`URR061`](overlapping-operands.md)。指令がないときと同じ | 先に別の項目へ移す |
| Micro Focus：`$SET DOSVS` の後の `$IF OSVS SET`（HRCDRHCDIR4Y） | 成り立たない | 成り立つ。`DOSVS` は `OSVS` を設定するため | 二つを区別するときは、先に `$IF DOSVS SET` で調べる |
| 9.0 以降またはリリース指定なしの Micro Focus で、プラットフォームの指定がない場合：[`__unix` または `__windows` のある `>>IF`、`>>EVALUATE`、`>>DEFINE`](directives.md#if-と-if-の条件) | 両方の分岐の文を実行し、メッセージはなかった | どちらのプラットフォームでも有効な分岐を実行する。違うときは実行の前に拒否する | 規則ファイルで `platform` を与えるか、`--define __unix` か `--define __windows` を使う |
| 1 回の実行に Micro Focus と別の方言のプログラムがある場合：[負の数の桁が切り捨てられてゼロになる](#二つの方言の実行でのゼロの負号)とき、たとえば -10000 を `PIC S9(3) COMP-3` へ `MOVE` | ゼロが負号を保つかどうかは実行の最初のプログラムで決まった | 文のあるプログラムで決まる：Micro Focus のプログラムは保ち、別の方言のプログラムは保たない。そのため、別の方言から呼ばれた Micro Focus のプログラムは `-0` を表示することがあり、このようなゼロを符号を表示する編集項目へ `MOVE` すると `UAR022` で止まる | その `MOVE` の前に項目に対して `ADD 0 TO` と書くか、`--unspecified UAR022=unguaranteed` で受け入れる。両方の方言が使う集団項目とファイルも調べる |
| 方言を継承し、別の `environment` を書いた[自分の規則ファイル](rule-files.md#どの値が使われるか)：負の数の桁が切り捨てられてゼロになるとき | `environment` が `"micro-focus"` ならゼロは負号を保った | 方言で決まる：`extends = ["IBM"]` ではゼロに負号がなく、`extends = ["MF"]` では負号がある | 以前の結果にするには、`[run]` の下に `sign-of-zero = "kept"` または `"dropped"` を加える |
| IBM、ISO 1985、Micro Focus：`RECORD VARYING` のあるファイルの `READ ... INTO` と `RETURN ... INTO` で、[`JUSTIFIED` の付いた項目](read-into.md#justified-の付いた項目やレコード)に入れるもの。`NOIOCONV` の Micro Focus：そのような項目への `READ ... INTO` と、`JUSTIFIED` の付いたレコードへの `WRITE ... FROM` | 左から埋めた：`1234    ` | `MOVE` と同じように右から埋める：`    1234` | 左から埋めるには `JUSTIFIED` のない項目やレコードを使う |
| IBM、ISO 1985、Micro Focus、GnuCOBOL：[`READ ... INTO` と `RETURN ... INTO`](read-into.md#レコード記述が一つで-record-varying-がないとき)。ファイルのレコード記述が一つで、数字項目か集団項目、または `RECORD CONTAINS` より短いもの | レコードの文字を転記した：12.3 が 123.00 になるか、止まった | `MOVE` と同じようにレコードを転記する。`MOVE` にできないものは実行前に拒否し、数にするには短すぎるレコードでは実行が止まる | 数がほしいときは何もしない。文字がほしいときはレコードを集団項目にする |
| Micro Focus：[`CHAIN ... USING`](calls.md#chain-using-が止まるまたは別の値になるプログラム) で、作用対象か仮引数が集団項目のもの、または `MOVE` がその項目を仮引数へ移せないもの。より長いレコードが仮引数を再定義するもの。`RM`、`TRUNC"ACU"`、`HOST-NUMMOVE`、`DE-EDIT"1"`、`SIGNDISCARD` を使うもの | この規則なしに値を変換した | `MOVE` と同じ：集団のバイト、PICTURE に合わせた切り捨て、または `CHAIN` での停止。長いレコードを、渡されたものを超えて使うと止まる | [それぞれについてのページの説明](calls.md#chain-using-が止まるまたは別の値になるプログラム) |
| GnuCOBOL 以外のすべての方言：[複数の項目または集団を改名するレベル 66](move.md#複数の項目または集団のレベル-66) の数や編集項目への `MOVE`、または数からの `MOVE`。`READ` と `RETURN` の `INTO`、`WRITE`、`REWRITE`、`RELEASE` の `FROM` も | 文字を数とした、またはエラー 163 で止まった。数はその数字を入れた | 集団項目と同じくバイトを移す | 同じ記憶域を再定義する `PIC X` の項目を移す |
| IBM と Micro Focus：[集団 1 つを改名するレベル 66](move.md#集団を改名するレベル-66-がほかに集団として扱われる場所)を各国語項目と比較するもの、ビットデータ項目との間で `MOVE` するもの、`STOP RUN`、`EXIT PROGRAM`、`GOBACK` の `GIVING` の後に書くもの | 基本項目として扱った | その集団と同じ：バイトを比較し、移す。呼ばれたプログラムの `GIVING` の後の 4 バイトより短いものは拒否する | その集団を再定義する `PIC X` の項目を使う。`GIVING` の後には `COMP-5` の項目を使う |
| IBM、ISO 1985、Micro Focus、GnuCOBOL：[`WRITE ... FROM`、`REWRITE ... FROM`、`RELEASE ... FROM`](write-from.md) で、レコードへの `MOVE` が拒否されるか、指令が効くもの：英字と数、指標、オブジェクト参照、`HOST-NUMMOVE`、`TRUNC"ACU"` | この規則なしに書いた | `MOVE` と同じ：実行前に拒否、書く前に停止、または PICTURE に切り捨て | [それぞれの場合の対処](write-from.md#影響を受けるプログラム) |
| `STICKY-LINKAGE"2"` を指定した Micro Focus：[引数を省略した利用者関数、またはプログラムを呼び出す利用者関数](#引数を省略した関数)があり、その横に別の関数か項目がある文。`K + NEXT-ONE (X)` や `IF PUREF (X) = 1 OR PUREF (Y)` など | 動いたが、関数と横にあるものを評価する順序はどのページも述べていない | 実行の前に拒否する。このような関数のある `WHEN` より前の `WHEN` が一致すると、実行が止まることがある | 引数をすべて書くか、前の文で結果を項目に `MOVE` する |
| Micro Focus、コンパイルしたプログラム：[`CALL … GIVING RETURN-CODE`](library-routines.md) で呼び出したプログラムの `RETURN-CODE` に、失敗したバイトストリームファイルのルーチン（`CBL_CLOSE_FILE` など）の状態があるもの | どのページにもない数で続いた | `run` や Java と同じく、そこで `UCA053` により実行が止まる | `GIVING` なしで呼び出して 0 と比較するか、呼び出されるプログラムで自分の数を `RETURN-CODE` に `MOVE` する |
| すべての方言：[`CORRESPONDING` を指定した `ADD` や `SUBTRACT`](numbers.md#binary-long-や-pic-xn-comp-x-のある-corresponding) で、2 つの集団項目に同じ名前の `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` の項目、Micro Focus では `COMP-X` か `COMP-5` を指定した `PIC X(n)` の項目もあるもの | この組を何も言わずに飛ばした | ほかの組と同じように加算、減算する。Micro Focus では、収まらない結果で実行が終わるか、`ON SIZE ERROR` が実行される | 以前の結果が必要なら、2 つの項目の一方に別の名前を付ける。そうでなければ `ON SIZE ERROR` を書くか、大きい項目を使う |
| Micro Focus：[利用者関数の `PIC X` の結果](functions.md#結果としての集団項目)と、DBCS クラスの項目、または `NCHAR"2"` での NCHAR クラスの項目との比較 | 集団項目と同じように動いた | `PIC X` の項目と同じように、実行の前に拒否する | 結果を集団項目に `MOVE` し、それを比較する |
| RM/COBOL、IBM、GnuCOBOL、富士通、日立、1985 年の規格、および IBM の規則で代用した ISO:2002、ISO:2014、ISO:2023：`GIVING Q` だけの見出しのプログラムを `check`、`lint`、グラフで | `check` は Q を実引数と比べ、`SUB uses 4 bytes of Q, but A has only 1 byte` などと示すか、`CALL "SUB" GIVING R` や `CALL "SUB"` では `SUB uses its parameter Q, which is not given` と示して、状態 1 で終わった | Q はプログラムが返す項目なので、パラメーターはない：`CALL "SUB" USING A` は `SUB has only 0 parameters, but gets 1 argument [CAL002]` という注記になる。実引数のない CALL について `check` と `lint` は何も示さず、状態 0（RM/COBOL Language Reference 12、189、190 ページ）。グラフの PASSES は方言に従い、`CALL "SUB" GIVING R` は GnuCOBOL と 1985 年の規格で `parameter` を出し、`CALL "SUB"` は何も示さない | `CALL` の実引数を外すか、見出しに対応するパラメーターを書く：`USING P GIVING Q`。GnuCOBOL の見出しに GIVING はない：cobc 3.2 は `syntax error, unexpected GIVING` と言う |
| `run`：[1 回の実行に IBM と GnuCOBOL または ISO 1985 のプログラムがある](calls.md#return-code-of-a-program-of-another-dialect)（どちらが呼び出す場合も）、または GnuCOBOL か ISO 1985 が RM/COBOL を呼び出す | 呼び出されたプログラムが戻るときに異常終了した。`RETURN-CODE` を書いたプログラムがなくても同じ | 実行が続き、`RETURN-CODE` はその数になる | 不要 |
| コンパイルしたプログラム：[1 回の実行に同じ組み合わせのプログラムがある](calls.md#return-code-of-a-program-of-another-dialect) | 7 の `RETURN-CODE` が 1792 になり、呼び出す側が IBM ならその `WORKING-STORAGE` の 2 バイトが上書きされた | その数になり、何も上書きされない | その実行のプログラムをすべてコンパイルし直し、そのような実行が書いたデータを確かめる |
| `run` とコンパイルしたプログラム：[規則ファイルで `byte-order` が違う二つのプログラム](calls.md#return-code-of-a-program-of-another-dialect) | 7 の `RETURN-CODE` が 117440512 になった | 7 | コンパイルし直す |
| Java：[4 桁を超える `RETURN-CODE` を返すプログラムを IBM のプログラムが呼び出す](calls.md#return-code-of-a-program-of-another-dialect) | 70007 | 7。`run` と同じく先頭の桁が失われる | 変換し直し、返す数を 4 桁までにする |
| Java：[Micro Focus のプログラムが GnuCOBOL、ISO 1985、IBM のプログラムを呼び出す](calls.md#return-code-of-a-program-of-another-dialect) | `CALL` を実行した。IBM では `RTNCODE-SIZE` で止まった | `run` と同じく `CALL` で止まる：`the size of the system area of … is not known` | 両方のプログラムを同じ方言にする。この二つを一緒に実行する方法はない |
| `run`：[見出しに `RETURNING` がある別の方言のプログラムを、GnuCOBOL か ISO 1985 が `RETURNING` なしで呼び出し](calls.md#return-code-of-a-program-of-another-dialect)、その項目が 4 バイトでない | 呼び出されたプログラムが戻るときに異常終了した | そこで止まる：`… has RETURNING in its header, and is called without it` | `CALL` に数字項目を持つ `RETURNING` 句を付ける |
| RM/COBOL：[バイト数のある集団項目の中の、自分の `USAGE` がありバイト数のない項目](#rmcobol-での集団項目のバイト数)。例：`01 G BINARY (4)` の中の `05 B PIC 9(2) BINARY` | `B` は集団項目の 4 バイトだった | `B` は PICTURE どおりの 2 バイト。`LENGTH OF G`、`G` の `MOVE`、`G` を再定義するものが変わる | 集団項目をプログラムの中だけで使うなら不要。項目に `BINARY (4)` と書けば元のバイト数のまま |
| RM/COBOL：同じもので、集団項目のバイト数が項目には足りないもの。例：`01 G BINARY (1)` の中の `05 N PIC 9(4) BINARY`、`COMP-1` の集団項目の中の `05 N PIC 9(9) BINARY` | 拒否（`UDT046`） | 動く。`N` は PICTURE どおりのバイト数 | 不要 |
| `RM` を拡張し、ファイルの規則もある[自分の規則ファイル](rule-files.md)：そのような項目のあるレコード | 長いほうの項目だった | レコードが短くなる。同じ記述で古いファイルを読むと別の数になる | [ファイルを変換する](#rmcobol-での集団項目のバイト数)か、項目にバイト数を書く |
| `given-bytes` があり `MF` も `RM` も拡張しない[自分の規則ファイル](rule-files.md)、または `group-bytes = "unknown"` と書いた規則ファイル：そのような項目のあるプログラム | 項目は集団項目のバイト数だった | プログラムが項目の長さを必要とすれば、実行前に拒否 | [規則 `group-bytes` を加える](#rmcobol-での集団項目のバイト数) |
| `DIALECT"RM"` を使う Micro Focus：そのような項目のあるプログラムの `layout`、`check`、グラフ | 項目は集団項目のバイト数だった | PICTURE どおりのバイト数 | 不要。この方言のプログラムはまだ実行しない |
| `PREPROCESS(cobsql)`：自前の記述に `COMP (n)`、`COMP-4 (n)` または `BINARY (n)` のある SQLCA、SQLERRM、ORACA のバイト | バイトが逆の順だった | `COMP` と同じく拒否。その項目はこれまでどおり値で読む | 項目を読むか、`COMP-5 (n)` で記述する |
| `PREPROCESS(cobsql)`：`COMP (n)`、`COMP-4 (n)`、`BINARY (n)` の項目 | プログラムは動いたが、`DISPLAY` が 1 桁少なく、バイトが逆の順だった | `COMP` と同じく実行前に拒否（[`USQ144`](../unspecified-behaviour.md#登録済みの点)） | `COMP-5 (n)`、または `USQ144=unguaranteed` で警告を出してこれまでどおり実行 |
| Pro\*COBOL：そのような項目で始まる `CALL "SQLADR"` のバッファー | SQLLIB が誤った長さを受け取った | 実行前に拒否（[`USQ145`](../unspecified-behaviour.md#登録済みの点)） | 長さは `COMP-5 (n)`、または `USQ145=unguaranteed` |
| `COMP (n)` と `COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"`、`MS` の組み合わせ | n バイトの 2 進項目だった | 実行前に拒否（`COBCH1804`） | 同じバイト数の `BINARY (n)`、または `COMP"BINARY"` |
| バイト数のあるプログラムの `check` と `lint` | 見つけるべき指摘が出なかった | 指摘が出て、`check` が 1 で終わることがある | 指摘に従って直す |
| グラフ | `usage` は `other` で、メソッドの id は USAGE を書いたとおりだった | `binary`、`native-binary`、`BINARY(4)` | ベース層を書き直す |
| GnuCOBOL：使うと拒否される `COMP-X` の項目、例：`01 A PIC 9(4) COMP-X` | メッセージの使い方は `CompX` だった | プログラムに書いたとおり `COMP-X` になる | 何もしなくてよい |
| Micro Focus、レベル 23 から：[`TYPEDEF` の名前を書いた `SET … AS`](#set-と-move-の-as-と-typedef) | `the types must match` で拒否。名前が `TYPE` のような語で始まるときは動いた | 動く | なし |
| すべての方言：[内側のプログラムの見出し](#外側のプログラムの項目であるパラメーター)が `USING`、`RETURNING` または `GIVING` の後に外側のプログラムの項目を書いている | Cobaltite が内部エラーで終わるか、引数を別の項目と比べた | `run`、`compile`、`java` は拒否する。`check`、`lint`、グラフは、引数に何をするか分からないことを示す | 内側のプログラムの `LINKAGE SECTION` で項目を記述する |
| Micro Focus：[内側のプログラムの見出しの `RETURNING`](#外側のプログラムの項目であるパラメーター) | 実行前に拒否した | 独立したプログラムと同じように実行する（HRLHLHDPF602） | 何もしなくてよい |
| Hitachi を除くすべての方言：[デバッグ行のある `WITH DEBUGGING MODE` のプログラム](#デバッグ行)の `check`、lint、エディタ、`analyze` | これらの行は注記だった。そこにあるものに `X is not defined` や `P1 is never executed` が出て、その文はグラフになかった | `run` と同じくプログラムテキスト。そこにある誤りを報告するので、終了状態はどちらにも変わり得る。グラフでは、同じ段落でその後にある文の番号が大きくなる | 何もしない。誤った指摘のための抑制の注記は取り除く |
| Micro Focus、IBM、ISO 1985：[`WITH DEBUGGING MODE` のプログラム](#デバッグ行)の後、隣、または外側にあり、自身にはこの句がなくデバッグ行があるプログラム | ファイル全体を拒否 | これらの行は注記で、プログラムは動く | デバッグ行を実行するプログラムごとにこの句を書く |
| 句があるとき（RM/COBOL を除く）の、[デバッグ行](#デバッグ行)の 8 桁目からの `COPY` や `REPLACE`。GnuCOBOL：句の前のデバッグ行、または `REPLACE` が句を作るときのデバッグ行 | 拒否 | `COPY` と `REPLACE` を行う。その行は cobc 3.2 と同じく注記 | 何もしない |
| Micro Focus、IBM、ISO 1985：[`REPLACE` か `COPY REPLACING` が作る `WITH DEBUGGING MODE`](#デバッグ行)があり、`END PROGRAM` がなく、デバッグ行が最後の文の後だけにあるプログラム | これらの行なしで動き、何も報告しなかった | 実行前に拒否 | 句そのものをソースか登録集に書く |
| Micro Focus、IBM、ISO 1985：[`REPLACE` か `COPY REPLACING` が取り除く `WITH DEBUGGING MODE`](#デバッグ行)があり、デバッグ行が `COPY`、`REPLACE`、`EXEC SQL INCLUDE` だけのもの | これらの文を実行し、何も報告しなかった | 実行前に拒否 | 句そのものをソースか登録集から取り除く |
| GnuCOBOL：`AUTHOR` や `REMARKS` の後の B 領域のように、[注記項の中に `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | cobc 3.2 と同じく注記 | `ENVIRONMENT DIVISION` を A 領域から始める |
| GnuCOBOL：`SOURCE-COMPUTER` の後の [`REPLACE` の仮原文の中だけに `WITH DEBUGGING MODE`](#効かないデバッグ行) があり、デバッグ行がある | これらの行を実行した | 注記 | 句を `SOURCE-COMPUTER` に書く |
| Micro Focus、コンパイルしたプログラム：[`OBJECT` か `CLASS-OBJECT` の段落に記述したファイル](#files-of-objects)を 2 つのオブジェクトが使う場合 | すべてのオブジェクトが 1 つのファイルを共有し、2 番目の `OPEN` は 41 になり、そのレコードは最初のファイルに書かれた | マニュアルのとおり、オブジェクトごとにファイルがある。1 つのオブジェクトで開いて別のオブジェクトで使うプログラムは 48、47 か 42 になる | ファイルを `EXTERNAL` にするか、`CLASS-OBJECT` に記述してクラスメソッドで使う |
| Micro Focus：ファイルが開いているオブジェクトの `"finalize"`、コンパイルしたプログラムと Java | 実行の終わりまで開いていた | 閉じられる。`EXTERNAL` のファイルは開いたまま | 後で別のオブジェクトから閉じるのは `EXTERNAL` のときだけにする |
| Micro Focus：ファイルが開いているオブジェクトの `"copy"`、`"basicCopy"`、`"deepCopy"`、コンパイルしたプログラムと Java | コピーは開いているファイルを使った（コンパイル）、またはコピーでは閉じていた（Java） | 実行が止まる：`not supported: a copy of an object whose file G is open…` | コピーの前に閉じる。または `--unspecified UOO134=unguaranteed`。このときコピーではファイルは閉じている |
| Micro Focus：継承するクラスか継承されるクラスが同じ段落にファイルを記述している `WITH DATA` | 継承した項目の値が誤っていたか、実行が止まった。2 つのクラスの一方だけが自分のデータを使うときと、両方にファイルがありレコード領域の長さが同じときは正しかった | `run` と `compile` が拒否する | ファイルを `EXTERNAL` にするか、ファイルを持つクラスの本体に記述する |
| Micro Focus：クラス拡張の段落にあるファイル、Java | 動いた | 拒否する。クラス拡張に `FILE SECTION` はない | 拡張されるクラスにファイルを記述する |
| IBM：`FACTORY` か `OBJECT` の段落の `FILE SECTION` | `FACTORY` では、または何も使わなければ動いた | 拒否する。`FILE SECTION` はプログラムとメソッドだけにある | メソッドにファイルを記述する |
| Micro Focus：[ポインター](#set-と-move-の-as-と-typedef)、項目の `ADDRESS OF`、`NULL` をポインターか `ADDRESS OF` へ `MOVE` する場合 | 拒否：`a pointer cannot be in a MOVE, only in SET` | `SET` と同じに動く | 不要。Visual COBOL 2.1 より前の版では `SET` を書く。`MOVE` の `AS` には 10.0（level 23）が必要 |
| Micro Focus、level 23 以降：[`SET P AS NAME TO Q`](#set-と-move-の-as-と-typedef) で `NAME` が `TYPEDEF` でない、または `Q` の型でない場合。同じ `SET` で `P` より前の受け取り側の型が違う場合も | 何も言わずに動いた | 拒否：`there is no TYPEDEF NAME in this program for AS`、または `the types must match` | `TYPEDEF` を記述する、名前を直す、または `AS` を除く。型が違うときは、受け取り側ごとに `AS` で `Q` の型を書く。10.0 より前の版、IBM、GnuCOBOL では変わらない |
| Micro Focus：型の違うポインターの間、またはポインターと別の種類の項目の間の `MOVE` を `check` で調べる場合 | 注意 `PRT001`、または何もなし | 理由を付けて問題として知らせる | 受け取り側の型を `AS` で書く。アドレスはポインターだけへ移す |
| `run` とコンパイルしたプログラムで、[内容の分からないバイトがある](#receivers-and-subscripts-while-bytes-are-not-known)とき：文が達しない、または前の受け取り側が変える、正しくない添字や値のない項目 | 実行が止まった | Java と同じく続く。ただし IBM の `SET` のポインターの添字は、文の実行前のものなので除く | 何もしなくてよい |
| 同じ場合の、[添字の項目の後にある 2 進の受け取り側](#receivers-and-subscripts-while-bytes-are-not-known)。`ADD 1 TO K TN(K)` など。Micro Focus では `SET ADDRESS OF NM E(TN(1)) TO PT` も（これは Java でも） | バイトにあった内容で続いた | 止まる：`TN is used, but what is in it is not known`、または `READ left it undefined` | 文の前に項目に値を入れる。`SET ADDRESS OF` は 3 つの文に分ける |
| IBM メインフレームの方言で短いレコードの後、および `HOSTFD` 付きの Micro Focus で短いレコードの後か変数がない `ACCEPT ... FROM ENVIRONMENT` の後：[一方がもう一方を動かすポインターの `SET`、または `RETURNING` の項目が何も受け取らない `CALL` や `INVOKE`](#receivers-and-subscripts-while-bytes-are-not-known) の後で、そのようなバイトを使う | 一部の場合はバイトの中身のまま続いた | 後で使うところで止まる。IBM では、文の実行前の添字の要素がないか、添字に値がなければ、ポインターの `SET` はその文で止まる | 使う前にそのバイトに値を入れる |
| Micro Focus：[ポインターの `SET ... UP BY` か `DOWN BY` があるプログラム](#receivers-and-subscripts-while-bytes-are-not-known) | 変数がない `ACCEPT ... FROM ENVIRONMENT` の後、`SET` より後の使用は続いた。`HOSTFD` では、短いレコードが未定義のまま残したバイトの `MOVE` で止まった | 使うところで止まる。多くのプログラムでは `MOVE` は続き、そこから埋められた内容を使うところで止まる | この節の二つの例を参照 |
| Micro Focus：[内側のプログラムの前に `RETRYLOCK` がある](directives.md#プログラムの途中の指令)が外側の前にはなく、`GLOBAL` ファイルのロックされたレコードを読むもの | `READ` は 9/068 になった | 待つ。同じ実行のファイルがロックしているときは、実行が止まる | 内側のプログラムの前に `$SET NORETRYLOCK` を書く |
| Micro Focus：その逆で、外側のプログラムの前に `RETRYLOCK`、[内側の前に `NORETRYLOCK`](directives.md#プログラムの途中の指令) があるもの | `READ` は待つか、実行が止まった | 9/068 | 内側のプログラムの前に `$SET RETRYLOCK` を書く |
| Java、Hitachi 以外の方言：[`ASSIGN` の定数の末尾の空白や `X"00"`](#java-でのファイル名の末尾の空白) | 名前の一部、または状態 30 | 数えない。`run` と同じ | 変換し直し、ファイルの名前を変える |
| Java：[文を含むファイルを `EXEC SQL INCLUDE` で 2 回取り込む](#exec-sql-include-が取り込むファイル)、または `COPY` の後に `EXEC SQL INCLUDE` で取り込む | 拒否：`two statements at the same place of the source` | `run` と同じく変換する | なし |
| Java：[同じ場合で、ファイルに `WHEN` があり、二つの `EVALUATE` で使う](#exec-sql-include-が取り込むファイル) | 2 番目の `EVALUATE` が最初のものの対象を調べ、メッセージなしに誤った分岐へ進んだ | `run` と同じ分岐 | 変換し直す |
| `run --json`、`run --coverage`、グラフ：[`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` が取り込んだテキスト](#exec-sql-include-が取り込むファイル) | `copy` は空か、前にある同じファイルの `COPY` だった | `copy` に、その文と外側の文が入る | カバレッジのファイルを新しく始め、`--coverage` でコンパイルしたものはコンパイルし直す。グラフについては、[`kept` のプログラム](#exec-sql-include-が取り込むファイル)のほかは何もしなくてよい |
| IBM メインフレームの方言で短いレコードの後、および `HOSTFD` 付きの Micro Focus で短いレコードの後か変数がない `ACCEPT ... FROM ENVIRONMENT` の後：[`SORT`、`CANCEL`、`FREE`、`XML PARSE`、報告書、画面の文](#undefined-bytes-after-sort-cancel-initialize-and-other-statements)の後で、未定義のバイトを使う。Java では、`UNSAFE_NULL=YES` で NULL を受け取った後の `CANCEL`、`SORT`、`FREE`、`INITIALIZE ... REPLACING` も | バイトの中身のまま続いた | そのバイトを使うところで止まる。`INITIALIZE` がそのまま残したバイトなら、続いて警告を出す | レコードにあるものだけを使うか、`READ` の後で残りに値を入れる |
| 記述に `[mq]` がある場合：一部だけ埋めたバッファーや、選択フィールドだけを埋めた MQGET 用の MQMD など、[値のないバイトを渡す MQI の呼び出し](../execution/communication.md#呼び出しが使うバイト) | `CALL` で実行が止まった | そのバイトを使わなければ呼び出しが行われる | 不要 |
| 記述に `[mq]` がある場合：[MQCONN や MQCONNX が失敗した後の Hconn](../execution/communication.md#呼び出しが使うバイト)。MQGET が失敗した後の DataLength と、MQOPEN が失敗した後の Hobj | クライアントが残したハンドルと 0 | Hconn を使うと実行が止まる。DataLength と Hobj は前の内容のまま | 使う前に CompCode を調べる |
| Micro Focus：flags が `X"80"` の `CALL "CBL_READ_FILE"` のバッファーを、値を与えずに使うプログラムの `lint`（[バイトストリームファイル](library-routines.md)） | 終了ステータス 0、指摘なし | 警告 `DAT003`、終了ステータス 1（`check`：info、ステータス 0） | バッファーに `VALUE SPACES` などの値を与える |
| Micro Focus、IBM、ISO 1985、GnuCOBOL：[`RECORD CONTAINS` や `RECORD VARYING` の後の定数](#record-句の定数)、`78 KK VALUE 4` など | 無視され、ファイルに可変長レコードのヘッダーが付いた | 値が使われ、レコードは同じ長さになる。整数でないものは拒否される | そこにあるプログラムで古いファイルを書き直す |
| `--debugging` を指定した GnuCOBOL：`RECORD` 句がレコードより長いファイルの、`READ` での `DEBUG-CONTENTS` | 読んだレコードの後ろは X"00" だった | 空白になる。cobc 3.2 と同じ | 何もしなくてよい |
| IBM：メソッドが[自分のパラメーターの `ADDRESS OF`](calls.md#address-of-a-parameter-of-an-ibm-method) を使う | 引数が、メソッドの記憶域の最初の項目にメッセージなしで上書きされた。または `A is used, but it has no address` で実行が止まった | その項目は値を保ち、パラメーターは引数を持つ | 不要。そのような実行が書いたデータを確認する |
| IBM：メソッドの中の [`IF ADDRESS OF A = NULL SET ADDRESS OF A TO …`](calls.md#address-of-a-parameter-of-an-ibm-method) で、A がパラメーターの場合 | `SET` を実行した | 実行しない：パラメーターのアドレスは NULL ではない。そのような判定の後で、パラメーターが再定義する項目を使うと、実行の前に拒否する | `IF` なしで `SET` を書く。拒否された項目は、メッセージのとおりにする |
| Micro Focus：`LOCAL-STORAGE SECTION` があり、[項目が値を持つ前にそれを使う](#local-storage-without-a-value)プログラム | プログラムは何も言わずに続いた | 結果は同じで、警告を出す | 項目に `VALUE` を付けるか、使う前に値を入れる |
| 以前の Cobaltite で作ったコンパイル済みプログラム | 動いた | 何も実行する前に拒否する。終了状態は 3：`the program was compiled for version 60 of the runtime, which is 61` | プログラムをコンパイルし直す |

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

## Java での短いレコードの終わり

**すべてのレコードが同じ長さで、プリンター ファイル（`LINAGE`、`REPORT`、`WRITE … ADVANCING`。Micro Focus は後述）でないファイルでは、Java の `WRITE` と `REWRITE` はレコード領域の全体をファイルに書きます。`run` やコンパイルしたプログラムと同じです。** "When the file contains fixed-length records, the entire record area is written to the file"（HRLHLHPDFC0E）。以前の Java は、短いレコードと空白を書いていました。

次のすべてが当てはまるとき、そのファイルは影響を受けます。

- プログラムを Micro Focus、IBM、ISO 1985 のいずれかで Java に変換した。
- ファイルのレコードが `OCCURS DEPENDING ON` のある表で終わり、最大より少ない反復回数で書かれる。
- すべてのレコードが同じ長さである。`RECORD CONTAINS n` か `RECORDING MODE F` がある場合、Micro Focus では長さについての句が何もない場合か、`RECORD CONTAINS n TO m`（`1 TO 8` など）の範囲がある場合です。IBM と ISO 1985 では範囲があるとレコードは長さの異なるものになるため、そのようなファイルは影響を受けません。

可変長形式のファイル、`LINE SEQUENTIAL` のファイル、プリンター ファイル（`LINAGE`、`REPORT`、`WRITE … ADVANCING`）、GnuCOBOL は影響を受けません。`WRITE … ADVANCING` のうち影響を受ける場合が一つあります。Micro Focus のディスク上の固定形式のレコード順ファイルでは、句のない `WRITE` は Java でも[レコード領域を書きます](files.md#advancing-のある-write-とない-write-が混在する帳票)。長さの異なるレコードを持つファイルで、最も短いものより短いレコードは別の場合で、書かれず、状態は 44 になります。

**短いレコードの後ろにあるのは、多くは前のレコードの終わりの部分です。** `SECRET12` の後のレコード `AA` は、ファイルでは `AACRET12` になります。このようなファイルを他の人に渡すと、その内容も渡すことになります。空白が必要なら、一度だけでなく各レコードを埋める前に、最大の反復回数でレコードへ空白を転記してください。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPACED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9.
       01 I PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
              MOVE 8 TO N
              MOVE SPACES TO R
              IF I = 1
                 MOVE "SECRET12" TO R
              ELSE
                 MOVE 2 TO N
                 MOVE "AA" TO R
              END-IF
              WRITE R
           END-PERFORM
           CLOSE F
           GOBACK.
```

ファイルの内容は次のとおりです。

```text
SECRET12AA      AA      
```

`REWRITE` の前では、空白は読んだ内容も消します。必要なものを先に別の項目へ転記してください。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 8.
       01 KEPT PIC X(8).
       PROCEDURE DIVISION.
           OPEN I-O F
           READ F
           MOVE R TO KEPT
           MOVE SPACES TO R
           MOVE 2 TO N
           MOVE KEPT TO R
           REWRITE R
           CLOSE F
           GOBACK.
```

ファイルの `12345678` は次のようになります。`MOVE SPACES TO R` がなければ `12345678` のままです。

```text
12      
```

- すでにあるファイルの空白はそのままです。追加や書き換えをしたファイルには両方の種類のレコードがあり、古いファイルとの比較では違いが出ます。関係するのは、反復回数より後ろのバイトを読むプログラムだけです。それ以外では、ファイルを作り直す必要はありません。
- 表が持てない反復回数は、以前と同じく、何も書かないうちに[実行を終わらせます](occurs-count.md)。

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

## Java での集団の最初の値

**Java での集団の最初のバイトは、中の項目が何であっても `run` と同じです。** 集団の `VALUE` は "without consideration for the individual elementary or group items" で集団全体を埋めます（HRLHLHPDF40R、Enterprise COBOL 6.4 Language Reference、246 ページ）。[データのレコードの後ろ](#behind-a-record-of-data)を除き、違うバイトを持っていたのは Java に変換したプログラムだけです。変換し直してください。次のプログラムが影響を受けます。

- 集団を全体として使い、その中の数字項目を別の項目が再定義し、プログラムがどちらの名前も使わないもの（下の最初の例）。
- 短い項目を再定義する項目、それを囲む集団、または最初のレコードが別のレコードより短いファイルのレコード領域を使うもの（下の 2 番目の例）。
- 規則がゼロの符号を保つとき（既定は Micro Focus。`run.sign-of-zero`）、集団の `VALUE` が数字項目に負の符号の付いたゼロを与えるもの（下の 3 番目の例）。

別の項目が再定義する数字項目は、プログラムがどちらの名前も使わないとき、ゼロになっていました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12'.
          05 PRODUCT-NUMBER PIC S9(4).
          05 PRODUCT-CODE REDEFINES PRODUCT-NUMBER PIC X(4).
       01 SHOWN PIC X(4).
       PROCEDURE DIVISION.
           MOVE PRODUCT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

`--dialect MF`、`IBM`、`GC` では次のように表示します。以前の Java は `0000` を表示しました。

```text
AB12
```

短い項目を再定義する項目は、短い項目の終わりより後ろが空白になっていました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12XY99'.
          05 SHORT-CODE PIC X(4).
          05 LONG-CODE REDEFINES SHORT-CODE PIC X(6).
          05 STORE PIC X(2).
       PROCEDURE DIVISION.
           DISPLAY SHORT-CODE
           DISPLAY LONG-CODE
           DISPLAY PRODUCT
           GOBACK.
```

`--dialect MF` と `IBM` では次のように表示します。以前の Java は 2 行目に `AB12`、3 行目に `AB12  99` を表示しました。

```text
AB12
AB12XY
AB12XY99
```

- `VALUE` がなければ、これらのバイトは `VALUE` のないデータのバイトです（IBM では X"00" など）。ファイルに書かれることもあります。最初のレコードが 4 バイト、2 番目が 8 バイトで、プログラムが最初の 4 バイトだけを設定するとき、2 番目のレコードの `WRITE` は以前は後ろに空白を書き、今は `run` と同じく X"00" を書きます。空白が必要なら、先に長い方のレコードへ空白を転記してください。
- `VALUE` のないデータのレコードでは、`VALUE` を持つ項目のバイトを除き、その後ろは `run.data-without-value` のバイトです。Micro Focus と RM/COBOL では空白、`DEFAULTBYTE` が与えられていればそのバイト（HRCDRHCDIR2L、たとえば `DEFAULTBYTE"64"` なら X"4040"）、IBM では X"00" です。GnuCOBOL では、`VALUE` のないデータが空白になる規則でも、どの規則でも X"00" です（cobc 3.2、`-std=mf`・`acu`・`rm`）。`run`、コンパイルしたプログラム、Java で同じです。ただし、開始位置が分からないとき（最初のプログラムのパラメーターやアドレスにあるレコード）は、Java では空白です。
- 集団を全体として使い、長い方の項目の名前を使わないプログラムは、Java では拒否されます。まだ対応していません。`a part of it only by the item which REDEFINES it, or not at all`。

規則がゼロの符号を保つとき（既定は Micro Focus。`run.sign-of-zero`）、負の符号の付いたゼロは符号を保ちます（[数値](numbers.md#負の符号を持つゼロ)）。`000p` は `PIC S9(4)` ではこのようなゼロです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MINUSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNTS VALUE '000p0012'.
          05 AMOUNT PIC S9(4) OCCURS 2.
       01 TOTAL PIC S9(6).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE AMOUNT(1) TO TOTAL
           DISPLAY TOTAL
           ADD 0 TO AMOUNT(1)
           MOVE AMOUNT(1) TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

`--dialect MF` では次のように表示します。以前の Java は 1 行目に `000000+` を表示しました。

```text
000000-
   0
```

`ADD 0` がなければ、`SHOWN` への `MOVE` で実行が `UAR022` で止まります。

<a id="behind-a-record-of-data"></a>

レベル 01 のレコードを最上位の `REDEFINES` がより長く再定義するとき、最初の記述の後ろは、GnuCOBOL を除き `run.data-without-value` のバイトです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BEHIND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT PIC X(4) VALUE 'AB12'.
       01 LONGER REDEFINES PRODUCT PIC X(6).
       PROCEDURE DIVISION.
           IF LONGER(5:2) = SPACES DISPLAY 'SPACES'
           ELSE IF LONGER(5:2) = LOW-VALUES DISPLAY 'LOW-VALUES'
           ELSE DISPLAY 'OTHER' END-IF END-IF
           GOBACK.
```

`--dialect MF` では、`run`、コンパイルしたプログラム、Java のどれでも次のように表示します。以前はどれも `LOW-VALUES` を表示しました。

```text
SPACES
```

- `--dialect IBM` と `GC` では `LOW-VALUES` を表示します。Micro Focus で `DEFAULTBYTE"0"` を使うときも同じです。
- 影響を受けるのは、これらのバイトを設定する前に読むプログラムだけです。比較する、長い方のレコードを転記するか書き出す、そこにある数字項目で計算する、などです。そのような数字項目は、`VALUE` のないほかの数字項目と同じく、実行を `error 163` で止めます。
- `NOBOUND` と `NOBOUNDOPT` があっても同じです。添字が表を越えてこれらのバイトに届くときも変わりません。
- `COMP-6"1"` では、11 桁以上の項目の前のヌルバイトはここでも X"00" です。集団の中の再定義、`EXTERNAL` レコード、ファイルのレコード領域（`FDCLEAR` の後も）では、以前は `DEFAULTBYTE` のバイトでした。ページはヌルバイトについて述べていますが（HP MPE/iX 5.0 の compatibility-guide-32）、再定義の中のものについては述べておらず、これは私たちの解釈です。変更は必要ありません。
- `EXTERNAL` レコードを再定義するレコードの中の、まだ何も設定していないオブジェクト参照はヌルです（HRLHLHPDF40R）。そのため `IF O = NULL` は真になります。以前はそこで実行が `O does not refer to an object` で止まりました。変更は必要ありません。
- `EXTERNAL` レコードでは、この二つは、実行の中でそのレコードを持つ最初のプログラムがそう記述している場合だけ成り立ちます。後のプログラムだけが再定義の中にオブジェクト参照や `COMP-6` の項目を持つとき、まだそうなりません。`run` とコンパイルしたプログラムは今もその参照で止まり、Java では `IF O = NULL` が偽になり、ヌルバイトは `DEFAULTBYTE` のバイトのままです。どのプログラムでもレコードを同じように記述してください。
- X"00" が必要なら、これらのバイトを使う前に `MOVE LOW-VALUES TO LONGER(5:2)` を書いてください。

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
- **プログラムの代わりに入力の記述の `[[calls]]` が応える場合：** 引数の後ろに未定義のものがあれば実行が止まり、メッセージに `which is no program of the run` が入ります。`READ` の後で残りを埋めてください。
- **DL/I**（記述に `ims` がある場合の `CALL 'CBLTDLI'`、`CALL 'AIBTDLI'`）と **MQ**（記述に `mq` がある場合）は、それぞれのマニュアルのページがプログラムに埋めるよう定めるバイトだけに値を求めます：[一部だけ値を入れた I/O 域](input/README.md#一部だけ値を入れた-io-域)、[MQI の呼び出しが使うバイト](../execution/communication.md#呼び出しが使うバイト)。
- **Java でも**同じですが、次の制限があります。
  - 呼ばれたプログラムが使う仮引数は、項目より長くても、部分参照に書かれた長さより長くてもいけません。プログラムを定数で指定する場合は、変換のときに拒否されます：`CALL with K, which is shorter than B`。項目の中の名前やポインターで指定する場合は、残りを埋めても `CALL` で実行が止まり、メッセージに `cannot be called here` が入ります。仮引数を引数と同じ長さで記述してください。
  - `R(1:L)` で `L` が仮引数の長さより小さい場合：呼ばれたプログラムは `run` と同じく、レコードの中で `L` 文字の後ろにあるバイトを受け取ります。次の場合、Java はそこに空白を渡します：`WORKING-STORAGE` の項目のように、そのようなレコードにない項目。仮引数の中の項目の一部で、その項目を越えるもの。レコードの終わりより後ろ（`run` はそこで止まります）。`USING R(1:L) R` のように、プログラムがレコードそのものも受け取って変更する場合は、その一部を `L` 文字を越えて使うところで実行が止まります。`R(1:3)` のように、仮引数の長さで渡してください。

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

**Micro Focus 3.0 以降では、表に対する `FASTINIT` が最初の要素の `FILLER` 項目を中身とともに他の要素へコピーします（HRLHLHPDF90B）。** `NOFASTINIT`（2.3 Update 2 までの既定）では、各要素が自分の内容を保ちます。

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

**以前は続いたプログラムが、今は止まることがあります。** `SUM` の項目に、`PIC 9(4)` の `ab12` のように数でない文字があると、`RD` か `GENERATE` がコピーブックにある以前の Java のプログラムは、それを加えず、0 を印刷して続きました。今は、`run` やコンパイルしたプログラムと同じく、その `GENERATE` で状態 3（Micro Focus では [255](status.md#a-run-time-error-ends-with-255)）で止まります。Micro Focus では次のように書きます。ソースの位置は含みません。位置は `run` が示します。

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
| 2 つの記述で副レコードキーが違い、一方が書ける | どちらも 00 | 2 つ目の `OPEN` は 39（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、IX-11、XVII-76） |
| 同じ場合で、両方が `INPUT` で開いているか、一方が閉じている | 00 | 00。それぞれが自分のキーでレコードを読む |
| 2 つの記述でレコード長が違う。開き方は問わない | どちらも 00、またはファイルの大きさによって 39 | 2 つ目の `OPEN` は 39。[下の節](#レコード長の違う-2-つの-select)を参照 |
| 同じ場合、またはレコード長が違う場合で、一方が `INPUT` で開いていて、もう一方が `OPEN OUTPUT`：ファイルを変換するプログラム | 00 | 00。読む側は持っていたレコードを保つ |
| 一方が `I-O`、`OUTPUT`、`EXTEND` で開いている間の、もう一方の `OPEN OUTPUT` | 開いていた側の `CLOSE` が古いレコードを書き戻した | 両方にとってファイルは空になる |
| 一方が `INPUT` で開いている間の、もう一方の `OPEN OUTPUT` | 読む側は持っていたレコードを保つ | 同じ。一方の `SELECT` で読み、もう一方で書き直せる |
| もう一方が `READ` の後に削除したレコードに対する、順アクセスの `REWRITE` か `DELETE` | 00 で、変更は失われた | 実行が止まる（[`UFI028`](input/README.md#同じ実行の別のファイルが削除したレコード)） |

- **副レコードキーの順序と `WITH DUPLICATES` は違ってもかまいません。** 別の記述とはみなしません。それぞれの `WRITE` は、使っている `SELECT` に従います。
- **1 つのファイルの 2 つの名前は 1 つのファイルとして扱います。** シンボリックリンクもハードリンクも同じです。ネットワークのドライブには、名前がどのファイルを指すかを示さないものがあります。そこでは 2 つのハードリンクがそれぞれ自分のレコードを持ち、最後の `CLOSE` が残ります。Windows でも、変更したファイルを `CLOSE` した後は同じです。`CLOSE` はその名前に新しいファイルを作り、もう一方のハードリンクには古いレコードが残ります。両方に同じ名前を使ってください。
- **39 は、間違っているのが 1 つ目でも、2 つ目の `OPEN` に返ります。** データファイルは自分のキーを示しません。キーの違う `SELECT` を単独で開くと以前と同じく 00 で、そのときは正しいほうが 39 になります。両方に同じキーと同じレコード長を書いてください。
- **GnuCOBOL は変わりません。** Berkeley DB を使う cobc 3.2 と同じく、それぞれが自分の `OPEN` のときの内容を持ち、最後の `CLOSE` が残ります。2 つ目が書く前に 1 つ目を `CLOSE` してください。レコード長が違うと実行は止まります。[下の節](#レコード長の違う-2-つの-select)を参照してください。

## レコード長の違う 2 つの SELECT

**実行が開いている相対ファイルや索引ファイルを、レコード長の違う `SELECT` でもう一度開くことはできません。** IBM と ISO 1985 では 2 つ目の `OPEN` が 39 になります（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、XVII-75）。GnuCOBOL では実行が終了コード 3 で止まります。ファイルはそのままです。

```text
not supported: OPEN I-O of the file G (stock.dat) with a longest record of 12 characters, while the run has it open by the file F with a longest record of 8 characters: cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first
```

| 1 つの実行のプログラム | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| 相対ファイル。両方が読むだけか、レコードがファイルに合うほうだけが書く | 正しく動いた（IBM では、長い記述で短いレコードを `READ` すると 04） | 2 つ目は 39。GnuCOBOL では実行が止まる。両方にファイルのレコード長を使う |
| 相対ファイル。もう一方が書くか、両方が書く | 00 で、`CLOSE` の後に一方または両方がファイルを開けなくなった | 同じ |
| レコードが 1 つの長さの索引ファイル、IBM と ISO 1985 | 2 つ目はファイルの大きさによって 39 か 00。00 のときは 2 つのレコードの断片を読んだ | 常に 39 |
| 両方のレコードが複数の長さを持ち（`RECORD VARYING`、または長さの違う複数のレコード記述）、最長のレコードが違う索引ファイル、IBM と ISO 1985 | 2 つ目は 00。両方が読むだけなら、それぞれがレコード全体を読んだ（たとえば最長 8 文字と 12 文字） | 2 つ目は 39。2 つの `SELECT` の両方に、データファイルを作ったときの最長レコードを書く |
| 索引ファイル、GnuCOBOL | 同じ | 実行が止まる。プログラムが `FILE STATUS` で 39 を調べていても止まる |

- **両方のファイルに、データファイルを作ったときのレコードを使ってください。** 互いに同じにするだけでは足りません。両方が間違った長さだと、索引ファイルは 00 で開き、レコードを失うことがあります。正しいレコードは、`OPEN OUTPUT` でファイルを作るプログラムにあります。データファイルのレコードより短い記述には、最後に `02 FILLER PIC X(4)` などを加え、長い記述はその長さに切り詰めます。
- **ファイルのレコードを長くするには、新しいファイルにレコードをコピーします。** 下のプログラムがその例です。相対ファイルを読みながら書き直してはいけません。`OPEN OUTPUT` は読む側にとってもファイルを空にします。
- **メッセージの `made anew by the file G`** は、別のファイルが読んでいる間に、この実行が `G` で `OUTPUT` として開いたことを表します。それ以後ファイルには `G` のレコードがあるので、`G` と同じ記述で開いてください。
- **1 つの長さのレコードと、複数の長さのレコード**（`RECORD VARYING`、または長さの違う複数のレコード記述）は、索引ファイルでは別の種類です。最長のレコードが同じでも変わりません。GnuCOBOL では、どちらも複数の長さを持つ 2 つの記述は、cobc 3.2 と同じく一緒に開けます。
- **読むだけのファイルと同時の `OPEN OUTPUT` は使えます。** ファイルを新しく作るからです。索引ファイルを読む側は持っていたレコードを保ちます。
- **次の場合も同じです。** 2 つのハードリンクでファイルを指定している、2 つが同じ実行の別のプログラムにある。
- **単独で開く `SELECT` には、この検査はありません。** 長いレコードや短いレコードでも 00 になることがあり、その後の `REWRITE` はファイルを壊します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LENGTHEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT SHORT-FILE ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE ACCESS MODE IS SEQUENTIAL
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS OLD-STATE.
           SELECT LONG-FILE ASSIGN TO "stock.new"
               ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS NEW-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD SHORT-FILE.
       01 OLD-RECORD.
          02 OLD-KEY PIC 9(4).
          02 OLD-TEXT PIC X(4).
       FD LONG-FILE.
       01 NEW-RECORD.
          02 NEW-KEY PIC 9(4).
          02 NEW-TEXT PIC X(8).
       WORKING-STORAGE SECTION.
       01 RECORD-NUMBER PIC 9(4).
       01 OLD-STATE PIC XX.
       01 NEW-STATE PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT SHORT-FILE.
           OPEN OUTPUT LONG-FILE.
           IF OLD-STATE NOT = "00" OR NEW-STATE NOT = "00"
               DISPLAY "NOT OPENED " OLD-STATE " " NEW-STATE
               STOP RUN.
           READ SHORT-FILE NEXT RECORD.
           PERFORM UNTIL OLD-STATE NOT = "00"
               MOVE OLD-KEY TO NEW-KEY
               MOVE OLD-TEXT TO NEW-TEXT
               WRITE NEW-RECORD
               IF NEW-STATE NOT = "00"
                   DISPLAY "NOT WRITTEN " NEW-KEY " " NEW-STATE
               END-IF
               READ SHORT-FILE NEXT RECORD
           END-PERFORM.
           DISPLAY "END " OLD-STATE.
           CLOSE SHORT-FILE.
           CLOSE LONG-FILE.
           STOP RUN.
```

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

## デバッグ行

7 桁目が `D` の行は、そのプログラムか外側のプログラムに `WITH DEBUGGING MODE` があればプログラムテキスト、なければ注記です。句の効力は、それを持つプログラムの終わりまでです（HRLHLHPDF203）。GnuCOBOL ではファイルの終わりまでです。Hitachi ではこの句は注記にすぎず、これらの行はここでは注記です（3021-3-602-50）。`run`、コンパイルしたプログラム、Java、`check`、lint、エディタ、`analyze` はこの行を同じように読みます。`parse`、`query`、`batch`、`format` は書かれたとおりに示します。RM/COBOL はまだ対応していません。句の効力はファイルの終わりまでで、句より前の行は拒否し、句と `OBJECT-COMPUTER` 段落の間の行はプログラムテキストです。マニュアルではこれらは注記です（RM/COBOL 12 Language Reference、31、32、61 ページ）。IBM と ISO 1985 では、句がないとき、この行の `COPY` や `REPLACE` を処理しません。マニュアルでは処理します（未対応）。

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

`--dialect GC` では `debug 2` も表示します。Micro Focus、IBM、ISO 1985 で `SUBPROG` のデバッグ行を実行するには、そこにも `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.` を書きます。

`COPY`、`REPLACE`、`EXEC SQL INCLUDE` は、この行の 8 桁目から始められます（RM/COBOL を除く）。

次のものは実行前に拒否し、`check` も報告します（GnuCOBOL、Hitachi、RM/COBOL を除く）。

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
| `the debugging lines from line 12 on are read as comments: Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here` | 何もしない。このオプションは読みません（3021-3-602-50） |

### 効かないデバッグ行

GnuCOBOL では、次のプログラムはデバッグ行なしで動き、何も報告しません。`WITH DEBUGGING MODE` という語はありますが、句ではありません。

注記項の中：`AUTHOR` の後の B 領域にあるものはまだその文なので、このプログラムに ENVIRONMENT DIVISION はありません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINPROG.
       AUTHOR. J. SMITH.
           ENVIRONMENT DIVISION.
           CONFIGURATION SECTION.
           SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

`end` だけを表示します。`ENVIRONMENT DIVISION`、`CONFIGURATION SECTION`、`SOURCE-COMPUTER` を 8 桁目から始めると、`debug` と `end` を表示します。

`REPLACE` の仮原文の中：それは別の場所のためのテキストです。

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC.
       REPLACE ==OLD-MODE== BY ==WITH DEBUGGING MODE==.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

`REPLACE` があるので `--preprocess` を付けて実行します。これも `end` だけを表示します。`SOURCE-COMPUTER. PC WITH DEBUGGING MODE.` と書くと、`debug` と `end` を表示します。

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

- 呼び出しプロトタイプのある `CALL` とプログラムの見出しによる `CALL` で、引数の添字に関数や長さがあるもの、または `W(FUNCTION NUMVAL(Q):3)` のように引数自身の部分参照の始まりが関数であるもの。部分の長さである場合は引き続き拒否します。`W(1:FUNCTION NUMVAL(Q))` は長さが実行前に分からず、`W(1:LENGTH OF P)` は長さを Cobaltite がまだ計算しません。`W(1:3)` のように数字を書いてください。受け付けるのは、パラメーターが 1 バイトの呼び出しプロトタイプだけです。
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

## RM/COBOL での集団項目のバイト数

**集団項目の `USAGE` のバイト数は、その中で自分の `USAGE` 句がない項目のためのものです**（RM/COBOL Language Reference 12、141 ページ。Micro Focus の `DIALECT"RM"` は HRLHLHDRMF01U909）。次の集団項目では `A` が 4 バイト、`B` が 2 バイト、`C` が 3 バイトなので、`LENGTH OF G` は 9 です。以前は 11 でした。

```cobol
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
```

- その中の、`USAGE` がありバイト数のない集団項目では、外側のバイト数はその項目に及びません。`USAGE` のない集団項目は、バイト数を中の項目に渡します。
- 集団項目の `COMP-1` もここでは同じです。その 2 バイトは `USAGE` 句のない項目のためのものです。ページの規則は `BINARY`、`COMP-4`、`COMP-5` だけのものなので、これは Cobaltite の選択です。
- `DIALECT"RM"` を使わない Micro Focus では `B` もこのバイト数になります（HRLHLHPDF40Q）。`LENGTH OF G` は以前と同じ 11 です。
- `05 B PIC 9(2) BINARY (4).` と書けば、集団項目は以前の 11 バイトのままです。

**ファイル：** `--dialect RM` だけでは、ファイルの規則がわからないためファイルを読み書きしないので、古いファイルはありません。`RM` を拡張し、ファイルの規則もある次のような規則ファイルでは、古いファイルがあり得ます：

```toml
format = 1
name = "rm-files"
extends = ["MF-run", "RM"]
```

変えていない記述で読むと、1、2、3 だった `A`、`B`、`C` は 1、0、512 になり、終わりにレコードが 1 件多く、誤りなしで読まれることがあります。RM/COBOL 自身が書いたファイルは新しいバイト数です。

古いファイルの変換：

1. レコード記述を写して別の名前を付けます。写しの中で、`USAGE` がありバイト数のない 2 進項目（と集団項目）に集団項目のバイト数を書きます：`05 OLD-B PIC 9(2) BINARY (4)`。これが古いレコードです。
2. 古いファイルをこのレコードで読み、新しいファイルを変えていない記述で書くプログラムを実行します。集団項目ごとではなく、項目ごとに `MOVE` します。
3. 古いファイルを新しいファイルに置き換えます。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT OLD-FILE ASSIGN TO "old.dat" ORGANIZATION SEQUENTIAL.
    SELECT NEW-FILE ASSIGN TO "new.dat" ORGANIZATION SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD OLD-FILE.
01 OLD-G BINARY (4).
   05 OLD-A PIC 9(2).
   05 OLD-B PIC 9(2) BINARY (4).
   05 OLD-C PIC 9(2) BINARY (3).
FD NEW-FILE.
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
WORKING-STORAGE SECTION.
01 AT-END PIC X VALUE "N".
PROCEDURE DIVISION.
MAIN-1.
    OPEN INPUT OLD-FILE OUTPUT NEW-FILE
    PERFORM UNTIL AT-END = "Y"
        READ OLD-FILE
            AT END MOVE "Y" TO AT-END
            NOT AT END
                MOVE OLD-A TO A
                MOVE OLD-B TO B
                MOVE OLD-C TO C
                WRITE G
        END-READ
    END-PERFORM
    CLOSE OLD-FILE NEW-FILE
    STOP RUN.
```

レコードを元のままにする必要があるときは、記述だけを変えます。手順 1 のように、その中の項目にバイト数を書きます。

**自分の規則ファイルにはこの規則が必要です。** `given-bytes` があり、`MF` も `RM` も拡張しない場合です。規則がないか `"unknown"` のとき、`B` の長さはわからず、メッセージは `the length of B is not known: the rules of own do not tell whether the number of bytes of its group is for an item with a USAGE clause too (storage.binary.group-bytes)` です。そのような項目の下にある `USAGE` 句のない項目も同じです。例：`01 G BINARY (4)` の中の `05 H BINARY` の下の `10 B PIC 9(2)`。自分のバイト数がある項目は長さのままです。そのような集団項目の中にもそのような項目の下にもない項目も同じです。次の行で以前のバイト数になります。`"items-without-usage"` なら RM/COBOL のバイト数です：

```toml
[storage.binary]
group-bytes = "binary-items"
```

## バイト数のある USAGE

**Micro Focus の `BINARY (4)`、`COMP (4)`、`COMP-4 (4)`、`COMP-5 (4)` はバイト数だけを与え、ほかの何も変えません**（HRLHLHPDF40Q）。バイト数のある集団項目の中のテキスト項目は `DISPLAY` で、`X(4) COMP (4)` は `check` で問題になり、集団項目のバイト数はその中の自分のバイト数のない 2 進項目に及びます。

**`COMP` が 2 進でないとき、`COMP (n)` は実行前に拒否されます。** `COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"`（`DIALECT"RM"` もこれを設定します）、または `MS` と組み合わせると、その記述項はプログラムの誤りです（COBCH1804、afs1742953264826）：

```cobol
      $SET COMP"DISPLAY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP (2).
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

`cobaltite run M.cbl` は `USAGE COMP (2) with COMP"DISPLAY": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP"BINARY"; BINARY (2) is binary with every directive` で拒否します。代わりに `01 N PIC S9(4) BINARY (2).` と書くか、`COMP (2)` のまま `$SET COMP"BINARY"` を指定すると動き、`+0007` を表示します。

**`PREPROCESS(cobsql)`：`COMP (n)`、`COMP-4 (n)`、`BINARY (n)` の項目は点 `USQ144` で、実行前に拒否されます。** COBSQL が `COMP` に対してするようにそのような項目を `COMP-5` に変換するかを述べたページはありません。そのままにすると `DISPLAY` の桁が 1 桁少なく、バイトは逆の順になります。`cobaltite run M.cbl` は `not supported with PREPROCESS(cobsql): N, an item of USAGE COMP (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)` で拒否します：

```cobol
      $SET PREPROCESS(cobsql) ENDP
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 N PIC S9(9) COMP (4).
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

代わりに `01 N PIC S9(9) COMP-5 (4).` と書くと動き、`+0000000007` を表示します。`--unspecified USQ144=unguaranteed` では `USQ144` の警告が出て、最上位のバイトが先のまま `+000000007` を表示して動きます。

**`CALL "SQLADR"` の長さにバイト数があると点 `USQ145` で、実行前に拒否されます。** SQLLIB は長さを機械のバイト順で読み（Pro\*COBOL Programmer's Guide 19c、F.1.2、GUID-5EBBE48C）、プリコンパイラーがその項目を COMP-5 にするかを述べたページはありません。`cobaltite run --sql oracle M.cbl` は `not supported: the buffer BF of CALL "SQLADR" begins with VL, which is COMP (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)` で拒否します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BF.
          05 VL PIC S9(4) COMP (2).
          05 VT PIC X(10).
       01 AD PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "SQLADR" USING BF AD
           DISPLAY "RAN"
           STOP RUN.
       END PROGRAM M.
```

代わりに `05 VL PIC S9(4) COMP-5 (2).` と書くと動き、`RAN` を表示します。`--unspecified USQ145=unguaranteed` では `USQ145` の警告が出て、バイトをそのまま SQLLIB に渡して動きます。長さ 1 は SQLLIB には 256 になります。バイト数のない項目は `USQ053` です。

## SET と MOVE の AS と TYPEDEF

**ポインターや `ADDRESS OF` のあとの `AS` は、`TYPEDEF` の名前が何であっても、もう一方のポインターの型にします**（USAGE、Visual COBOL 10.0 の orn0QZ4XgkL2ETAB_kfGIw）。修飾したポインター、添字付きのポインター、受け取り側のあとにも書けます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COERCED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KIND1 TYPEDEF.
          03 C-1 PIC X(10).
       01 KIND2 TYPEDEF.
          03 C-1 PIC X(10).
       01 P1 POINTER KIND1.
       01 P2 POINTER TO KIND2.
       01 PG.
          03 PQ POINTER KIND1 OCCURS 3.
       01 G KIND1.
       PROCEDURE DIVISION.
           MOVE "0123456789" TO C-1 OF G
           SET P1 TO ADDRESS OF G
           SET P2 TO P1 AS KIND2
           DISPLAY C-1 AT P2
           SET P2 TO ADDRESS OF G AS KIND2
           DISPLAY C-1 AT P2
           SET PQ(2) TO P1
           SET P2 TO PQ OF PG(2) AS KIND2
           DISPLAY C-1 AT P2
           MOVE NULL TO P2
           MOVE P1 AS KIND2 TO P2
           DISPLAY C-1 AT P2
           STOP RUN.
       END PROGRAM COERCED.
```

表示：

```text
0123456789
0123456789
0123456789
0123456789
```

`AS` がないと、`P2` は `KIND2`、`P1` は `KIND1` を指すので、プログラムは拒否されます。`TYPEDEF` でない名前は `there is no TYPEDEF KIND3 in this program for AS` で拒否されます。

**ポインター、項目の `ADDRESS OF`、`NULL` の `MOVE` は `SET` と同じ動作です**（Enterprise Developer 2.1 の HRLHLHPDFA02）。受け取り側はポインターか、レコードの `ADDRESS OF` です。`MOVE P1 TO ADDRESS OF L` は `SET ADDRESS OF L TO P1` です。

- Visual COBOL と Enterprise Developer 2.1（level 16）からの機能です。それより前の版では `a pointer in a MOVE at level 12 of Micro Focus` で拒否します。`SET` を書いてください。
- `MOVE` の `AS` には、型付きポインターと同じく 10.0（level 23）が必要です。
- program-pointer は program-pointer だけへ移せます：`both need the same type in a MOVE`。
- ポインターとポインターでない項目の間の `MOVE` は、これまでどおり拒否します。

## 外側のプログラムの項目であるパラメーター

**パラメーターは、見出しにその名前を書くプログラムで記述する必要があります。** Micro Focus では、そのプログラムの `LINKAGE SECTION` の 01 または 77 層の項目か、`WORKING-STORAGE` または `FILE SECTION` の 01 または 77 層の項目で、後者はコピーを受け取ります（HRLHLHDPF602）。名前が外側のプログラムの `GLOBAL` の項目を指す場合は、実行前に拒否します。IBM は項目が `LINKAGE SECTION` にあることを求め（Enterprise COBOL 6.4 Language Reference、PDF p. 288）、Micro Focus のページはそのようなパラメーターが何であるかを述べていません。GnuCOBOL は外側の `LINKAGE SECTION` の項目を受け付けますが、Cobaltite はまだ実行できません。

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

項目を INNER に書けば、Micro Focus、IBM、GnuCOBOL、ISO 1985 でプログラムは実行でき、`042` を表示します。次の行を INNER の `PROCEDURE DIVISION` の前に書きます。外側の項目は残してもかまいません。

```cobol
DATA DIVISION.
LINKAGE SECTION.
01 R PIC 9(3).
```

**Micro Focus では、内側のプログラムの見出しに `RETURNING` を書けます**。独立したプログラムと同じです（HRLHLHDPF602、HRLHLHPDF403）。IBM はそこでの使用を禁じており（Enterprise COBOL 6.4 Language Reference、p. 264）、メッセージがすることを示します。項目を `USING` の後のパラメーターとして返します。

## GnuCOBOL の 2 進項目に整数を一つ加える

**`--dialect GC` では、整数を一つ加えるか引く算術文は 2 進の受け取り項目のビットを保ち、符号のない 4 バイトのオペランドは 32 ビットの符号付き数として数える**（cobc 3.2 の実測と同じ）。`ADD`、`SUBTRACT`（`CORRESPONDING` を含む）、`SET … UP BY`、`SET … DOWN BY`、`PERFORM VARYING` の 1 歩がこれに入る。`COMPUTE`、`GIVING`、`MULTIPLY`、`DIVIDE`、`MOVE`、2 オペランドの和、`ROUNDED`、`ON SIZE ERROR` は以前のまま。

このプログラムで示します：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. BELOWZERO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(4) COMP-5.
01 C PIC 99 VALUE 1.
01 D PIC 9(9) COMP-5.
01 DR REDEFINES D PIC X(4).
01 Z PIC 9(9).
PROCEDURE DIVISION.
    MOVE 0 TO N
    SUBTRACT 1 FROM N
    DISPLAY N
    MOVE 1 TO N
    ADD -3 TO N
    DISPLAY N
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5
        ADD 1 TO C
    END-PERFORM
    DISPLAY C " " N
    MOVE X"00286BEE" TO DR
    MOVE 5 TO Z
    SUBTRACT D FROM Z
    DISPLAY Z
    GOBACK.
```

表示は

```text
65535
65534
06 00006
294967301
```

- `N` は符号なしなので、`SUBTRACT 1` は 65535、`ADD -3` は 65534。符号付きなら以前と同じく -1 と -2。
- `PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5` は 6 で終わり、`DISPLAY` は `00006` を表示する。同じループを `PIC 99 COMP` で `UNTIL N > 99` にすると 100 で終わり、`DISPLAY` は `GC` で `00`、`GC,GC+RM` と `GC,GC+BS2000` で `00100` になる。
- `D` は符号なし 4 バイトの 4000000000 で、-294967296 として数えるので、`5 - D` は 294967301。
- `--rules GC,GC+ACU` と `--rules GC,GC+RM` でも同じで、cobc 3.2 の `-std=acu` と `-std=rm` と同じ。`-std=bs2000` には `GC,GC+BS2000` を書く：`COMP` は PICTURE に切られ、`PERFORM` は `-std=default` と同じく 1 個の数を共有して有効のまま残る。
- Micro Focus は変わらない。符号なし項目について Micro Focus 自身の規則（バイトが収める値を持つ、HRLHLHCLANU943）は `COMP-5` と `COMP-X` に適用され、`COMP` は PICTURE に切り詰められる。IBM と ISO 1985 の算術の結果は変わらない。両者の `JSON GENERATE` と `XML GENERATE`、および ISO 1985 の `COMP-1` と `COMP-2` の `DISPLAY` は、このページの初めの表のとおりに変わる。
- バイトにある数が PICTURE を超える `COMP`、`COMP-4`、`BINARY` の項目の `DISPLAY` は、`GC`、`GC,GC+ACU`、`GC,GC+MF` では PICTURE の桁だけを表示する：`PIC 9(4) COMP` の 65535 は `5535`。`GC,GC+IBM`、`GC,GC+MVS`、`GC,GC+BS2000`、`GC,GC+RM` では `65535` を表示し、`COMP-5` の項目はどの規則集でも全桁を表示する。`JSON GENERATE` と `XML GENERATE` は `COMP-5` の項目を PICTURE の桁で `5535` と書き、Java も同じである。
- 未対応：`COMP-5` などで `NOT ON SIZE ERROR` だけを書いた場合。その文は以前のままで、0 から 1 を引くと 1 になる。GnuCOBOL の `COMP-X` は拒否する。

## GnuCOBOL：PIC X(n) COMP-5 は数値

**GnuCOBOL では、レベル 88 のない `PIC X(n) COMP-5` の項目は数値です**。n が 1 から 8 のとき桁数は 2、4、7、9、12、14、16、18 で、cobc 3.2 と同じです。`MOVE 65` は X"4100" を格納し、`DISPLAY` は `00065` を出します。直下のレベル 88 があると文字のままです。以前の Cobaltite は文字 `65` を格納し、数値の右側を切り捨てていました。

以前の Cobaltite が書いたファイルは変換します。古いレコードを `COMP-5` のない `PIC X(n)` と別の名前で記述し、新しいレコードの `PIC X(n) COMP-5` の項目と他の項目へ個々に移してから、新しいレコードを書き直します。キーはそのとき作り直されます。n 桁を超える数は格納時に切り捨てられており、元に戻せません。

次のプログラムは古いレコードを 2 つ書き、変換して、新しいファイルを読みます：

```cobol
identification division.
program-id. CONVERT.
environment division.
input-output section.
file-control.
    select old-file assign to "old.dat" organization sequential.
    select new-file assign to "new.dat" organization sequential.
data division.
file section.
fd old-file.
01 old-rec.
   05 old-a pic x(2).
   05 old-b pic x.
fd new-file.
01 new-rec.
   05 new-a pic x(2) comp-5.
   05 new-b pic x.
working-storage section.
01 eof pic x value "n".
procedure division.
    open output old-file
    move "65a" to old-rec
    write old-rec
    move "7 b" to old-rec
    write old-rec
    close old-file
    open input old-file
    open output new-file
    perform until eof = "y"
        read old-file at end move "y" to eof
        end-read
        if eof = "n"
            move old-a to new-a
            move old-b to new-b
            write new-rec
            display function hex-of (new-rec)
        end-if
    end-perform
    close old-file new-file
    open input new-file
    perform 2 times
        read new-file
        display new-a new-b
    end-perform
    close new-file
    display "done"
    goback.
```

表示は

```text
410061
070062
00065a
00007b
done
```

cobc 3.2 が文字を要求する位置で COMP-5 の数を拒否する場合、Cobaltite も実行前に拒否します。バイトや数字として使う `INSPECT N`、`STRING ... INTO N`、`UNSTRING N`、部分参照、比較と `EVALUATE`、`ORD`、`NUMVAL`、`HEX-OF`、`CONCATENATE`、`CALL N` では実行できます。`PIC X(n)` で再定義するか、`PIC X` 項目へ移してください。`FILE STATUS` には USAGE DISPLAY の項目を使います。

- `STRING N DELIMITED BY SIZE INTO X`、`UNSTRING X DELIMITED BY N INTO X`、`INSPECT X TALLYING C FOR ALL N`、`DISPLAY FUNCTION HEX-TO-CHAR (N)`：`N has to be an integer with USAGE DISPLAY here`。部分参照 `STRING N (1:1) DELIMITED BY SIZE INTO X`：`N (1:1) has to be of USAGE DISPLAY here: use an item PIC X(n) which redefines N (cobc 3.2, measured)`。
- `MOVE SPACES TO N`：`N is a number, which cannot receive this constant`。N の `VALUE SPACES`：`a number needs a numeric VALUE`。`FILE STATUS IS N`：`FILE STATUS N must be USAGE DISPLAY (cobc 3.2, measured)`。
- `DISPLAY FUNCTION TRIM (N)`：`not supported: DISPLAY of TRIM of N, a binary number, as the digits which it shows depend on the bytes which are left; MOVE it to an item first`。
- 未対応：文字引数の `MAX`、`MIN`、`ORD-MAX`、`ORD-MIN` はその数の m 桁で比較しますが、数が勝つと結果はその数字として読まれます（DISPLAY の桁幅と LENGTH が項目と異なります）。`FUNCTION LENGTH (N (1:1))` は 1、`FUNCTION MEAN (N)` は 9 桁です。

直下に 88 水準がある項目は文字のままなので、これらの拒否は適用されません。

<a id="files-of-objects"></a>

## オブジェクトのファイル

**`OBJECT` の段落の `SELECT` のファイルはオブジェクトごとに、`CLASS-OBJECT` の段落のファイルはクラスオブジェクトごとにあります**（Micro Focus、"Files in OO Programs"、Server Express 4.0 SP2 の `opclap`）。2 つのオブジェクトが同時に 2 つのファイルを開けます：

```cobol
PROGRAM-ID. Twofiles.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Writer IS CLASS "writer".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A OBJECT REFERENCE.
01 B OBJECT REFERENCE.
PROCEDURE DIVISION.
    INVOKE Writer "new" RETURNING A
    INVOKE Writer "new" RETURNING B
    INVOKE A "named" USING BY CONTENT "one.dat"
    INVOKE B "named" USING BY CONTENT "two.dat"
    INVOKE A "openfile"
    INVOKE B "openfile"
    INVOKE A "put" USING BY CONTENT "first "
    INVOKE B "put" USING BY CONTENT "second"
    INVOKE A "closefile"
    INVOKE B "closefile"
    STOP RUN.
END PROGRAM Twofiles.

CLASS-ID. Writer INHERITS FROM Base.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Base IS CLASS "base"
    Writer IS CLASS "writer".
OBJECT.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT G ASSIGN TO G-NAME
        ORGANIZATION LINE SEQUENTIAL FILE STATUS G-STATUS.
DATA DIVISION.
FILE SECTION.
FD G.
01 G-RECORD PIC X(6).
OBJECT-STORAGE SECTION.
01 G-NAME PIC X(7).
01 G-STATUS PIC XX.

METHOD-ID. "named".
DATA DIVISION.
LINKAGE SECTION.
01 N PIC X(7).
PROCEDURE DIVISION USING N.
    MOVE N TO G-NAME
    EXIT METHOD.
END METHOD "named".

METHOD-ID. "openfile".
PROCEDURE DIVISION.
    OPEN OUTPUT G
    DISPLAY "OPEN " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "openfile".

METHOD-ID. "put".
DATA DIVISION.
LINKAGE SECTION.
01 R PIC X(6).
PROCEDURE DIVISION USING R.
    WRITE G-RECORD FROM R
    DISPLAY "WRITE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "put".

METHOD-ID. "closefile".
PROCEDURE DIVISION.
    CLOSE G
    DISPLAY "CLOSE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "closefile".
END OBJECT.
END CLASS Writer.
```

行末はプラットフォームで変わるので、規則ファイルに `unix` か `windows` を書く必要があります。`unix.toml` は次のとおりです：

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

実行：

```sh
cobaltite run --dialect MF --format FREE --rules unix.toml twofiles.cbl
```

次のように表示し、`first` は `one.dat` に、`second` は `two.dat` に入ります：

```text
OPEN one.dat 00
OPEN two.dat 00
WRITE one.dat 00
WRITE two.dat 00
CLOSE one.dat 00
CLOSE two.dat 00
```

**すべてのオブジェクトで 1 つのファイル**を使うには `EXTERNAL` が必要です。次の記述と `ASSIGN TO "one.dat"` では、1 つのオブジェクトが開いたファイルを別のオブジェクトが使えます。このとき 2 番目の `OPEN` は 41、2 番目の `CLOSE` は 42 になります：

```cobol
FD G EXTERNAL.
```

- クラスの本体（`CLASS-OBJECT` と `OBJECT` の前）に記述したファイルもすべてのオブジェクトで 1 つです。
- `"finalize"` はオブジェクトの開いているファイルを閉じます。その後の `CLOSE` は 42 になります。
- ファイルが開いているオブジェクトの `"copy"`、`"basicCopy"`、`"deepCopy"` では実行が止まります：`not supported: a copy of an object whose file G is open, as no page tells whether the copy has it open too: close G before the object is copied`。先にファイルを閉じてください。`--unspecified UOO134=unguaranteed` では続行し、コピーのファイルは閉じています。

<a id="receivers-and-subscripts-while-bytes-are-not-known"></a>
## 内容の分からないバイトがあるときの受け取り側と添字

**文は、そのようなバイトを使うまでは、そのようなバイトがないときと同じことをします。** 記憶域には、値の分からないバイトがあることがあります。

- `CBL_ALLOC_MEM` の新しいメモリー（Micro Focus）。全体に値が入るか、解放されるまで
- 短いレコードを読んだ後の、レコード域の残り（IBM メインフレームの方言と、`HOSTFD` を使う Micro Focus）
- 変数がないときの `ACCEPT ... FROM ENVIRONMENT` の項目（Micro Focus）
- [入力の記述](input/README.md)で `rest = "unknown"` のあるパラメーター
- SQLCA のコピー、例外で終わった PL/SQL ブロックの受け取り側、`UNSAFE_NULL=YES` のときの NULL、OpenESQL の `FETCH` が標識変数なしに受け取った NULL

このような実行では、以前の `run` とコンパイルしたプログラムは、文の始まる前に、前の添字で文のすべての項目を調べました。今は、前の受け取り側が位置を変える受け取り側は、その番が来たときに調べます。ただし IBM の `SET` のポインターの添字は、文の実行前のものです（[詳細](move-subscripts.md#set)）。見つからない項目は、文がそこに達したときにだけ知らせます。`SET ADDRESS OF` を除き、Java は以前からそうでした。見つからない項目で以前に止まったのは次の場合だけです。新しいメモリー、入力の記述、SQL に由来するバイトがあるときはどの項目でも。短いレコードの後と `ACCEPT` の後は、項目自体がその記憶域（レコード領域、または `ACCEPT` の項目とそれを再定義する項目）にあるときだけです。

特に書かないとき `K` は 0、`E` は値のある表、`TN` はそのようなバイトにある表です。

| 文 | 以前の Cobaltite | 今 |
| --- | --- | --- |
| `ADD 1 TO K E(K)`。`SUBTRACT`、`MULTIPLY`、`DIVIDE ... INTO` も同じ | `a subscript of E is 0, and has to be from 1 to 3` | `E(1)` を使って続く |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...` | `a subscript of E is 0, and has to be from 1 to 3` | `ON SIZE ERROR` の文を実行する |
| 同じで、`ON SIZE ERROR` がない | `a subscript of E is 0, and has to be from 1 to 3` | `division by zero` |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION ...` | `a subscript of E is 0, and has to be from 1 to 3` | `ON EXCEPTION` の文を実行する |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`、`A` は 3 文字。GnuCOBOL を除く | `a subscript of E is 0, and has to be from 1 to 3` | あふれとなり、続く |
| `SUBTRACT 1 FROM K TN(K)`、`K` は 2、`TN(1)` だけに値がある | `TN is used, but what is in it is not known` | `TN(1)` を使って続く |
| `MOVE 2 TO TN(1) E(TN(1))` | `TN is used, but what is in it is not known` | 続く。`E` を探すとき `TN(1)` は 2 |
| **`ADD 1 TO K TN(K)`、`K` は 1、`TN(2)` に値がない、2 進** | バイトにあった内容で続いた | `TN is used, but what is in it is not known` |
| **一方がもう一方を動かすポインターの `SET`（`N` が `Q1` の記憶域にある `SET Q1 TP(N + 1) TO NULL` など）、または項目に何も渡さない `CALL` や `INVOKE ... RETURNING ... ON EXCEPTION` の後で、値のないバイトを使う** | 一部の場合はバイトの中身のまま続いた | 後で使うところで `... is used, but READ left it undefined`、または `but ACCEPT ... FROM ENVIRONMENT left it undefined`。先に `Q1` を変え、新しい `N` で `TP` を求める。IBM では文の実行前の `N` で求め（[詳細](move-subscripts.md#set)）、その `TP` がないか、添字に値がなければ、`SET` で止まる |
| **Micro Focus：`SET ADDRESS OF NM E(TN(1) + 1) TO PT`、`TN` は `NM` の中、`PT` は新しいメモリー** | `NM` に前からアドレスがあれば続いた | `TN is used, but what is in it is not known` |
| **Micro Focus：ポインターの `SET ... UP BY` か `DOWN BY` があるプログラムで、その `SET` より後に、`ACCEPT ... FROM ENVIRONMENT` が値のないまま残したバイトを使う** | バイトの中身のまま続いた | `... is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` |
| `HOSTFD` 付きの Micro Focus：同じプログラムで、短いレコードが未定義のまま残したバイトを、文字の項目か集団から、自分の記憶域の文字の項目か集団へ `MOVE` する | `MOVE` で止まった | 続き、その状態も一緒に移る。そのバイトから埋められた内容を使うところで止まる。プログラムに `CALL`、`INSPECT`、`STRING`、`UNSTRING`、`ACCEPT ... FROM ENVIRONMENT`、`JSON GENERATE`、`XML GENERATE` があれば、以前と同じく `MOVE` で止まる |

短いレコードの後では、メッセージは `TN is used, but READ left it undefined` です。変数がない `ACCEPT` の後では `TN is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` です。

**続いていたプログラムが止まるようになるのは、太字の文だけです。** `ADD` と `SET ADDRESS OF` はその文でメッセージを出し、`CALL`、`SET Q1`、`SET ... UP BY` は後でバイトを使う所で出します。IBM では `SET Q1` がその文で止まることもあります。次のプログラムは、`cobaltite run --dialect MF --format FREE TURN.cbl` で以前は `2 00001` を表示しましたが、今は `ADD` で止まります。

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

**`SET ... UP BY` を持つ Micro Focus のプログラムの二つの例**です。`cobaltite run --dialect MF --format FREE` で実行します。次のプログラムは以前は続いて `g` の 4 バイトを表示しましたが、今は `DISPLAY` で `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` となって止まります。**対処：**先に項目へ値を入れます。`display` の前に `move spaces to g` を書きます。

```cobol
identification division.
program-id. KEPT.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
01 w pic x(8) value "abcd".
01 pt pointer.
procedure division.
accept g from environment vn
set pt to address of w
set pt up by 1
display g
goback.
```

次のプログラムは以前は `MOVE` で `UR is used, but READ left it undefined` となって止まりました。今は `AB` を表示し、`display h(3:2)` で `H is used, but READ left it undefined` となって止まります。**対処：**読み込んだ部分だけを使うか、その部分だけを移します。`move ur(1:ul) to h` にすると `AB` と空白 2 文字を表示します。

```cobol
$set hostfd
identification division.
program-id. CARRIED.
environment division.
input-output section.
file-control.
select uf assign to "kept.dat".
data division.
file section.
fd uf record varying from 2 to 8 depending on ul.
01 us pic x(2).
01 ur pic x(8).
working-storage section.
01 ul pic 9(4) comp value 2.
01 h pic x(8).
01 w pic x(8).
01 pt pointer.
procedure division.
open output uf
move "AB" to us
write us
close uf
open input uf
read uf
set pt to address of w
set pt up by 1
move ur to h
display h(1:2)
display h(3:2)
goback.
```

**まだそうならないもの：** `GC` では、`STRING` や `UNSTRING` のオペランドの添字が正しくないと、文がそこに達しなくても、`run` とコンパイルしたプログラムは止まります。文の前に `IF` で添字を調べてください。


## 引数を省略した関数

**影響を受けるプログラム：** `STICKY-LINKAGE"2"` を指定した利用者関数のある Micro Focus のプログラムで、参照が引数を省略しているもの（別の関数の中で省略している場合も含む）、またはプログラムを呼び出す関数を参照しているものです。そのような参照の横に書けるものは[利用者関数](functions.md#sticky-linkage2-と省略した引数)にあります。それに合わない文は、制御が達するかどうかに関係なく、実行の前に拒否します。ただし、下の表の最後の行のように `WHEN` がその関数を省くことがある場合は、実行がそこで止まります。たとえば `PUREF (X K)` と `BUMP (X K)` の後の次の文です。`PUREF` は二つのパラメーターを足し、`BUMP` は二番目のパラメーターに 1 を足し、`VIAB` は引数一つで `BUMP` を参照し、`CALLER` はプログラムを呼び出し、`CHANGE` は自分のパラメーターを変えます。

| 文 | 以前の Cobaltite | 現在 | 書き方 |
| --- | --- | --- | --- |
| `COMPUTE Z = K + VIAB (X)` | 106。逆の順序では 105 | 拒否する | `MOVE VIAB (X) TO J` の後に `K + J` |
| `COMPUTE Z = Y + BUMP (X)` | 動いた | 拒否する | `Y + BUMP (X K)` |
| `COMPUTE Z = Y + CALLER (X)`、`ADD CALLER (X) TO Y`、`MOVE CALLER (X) TO T (J)`、`IF CALLER (X) = Y` | 動いた | 拒否する | `CALLER (X)` を項目に `MOVE` し、その項目を使う |
| `IF PUREF (X) = 1 OR PUREF (Y)`、`= 1 OR PUREF (Y K2)`、`= 1 OR CHANGE (Y)` | 動いた | 拒否する | `PUREF (X K)` と `PUREF (Y K)`、または `MOVE` |
| `IF ONE (X) = 1 OR CALLER (Y)`。`ONE` は計算だけをする | 動いた | 拒否する | `MOVE CALLER (Y) TO J` の後に `= 1 OR J` |
| `EVALUATE PUREF (X) WHEN CHANGE (Y)` | 動いた | 拒否する | `EVALUATE PUREF (X K)`、または `MOVE` |
| `IF PUREF (X K) = 1 OR PUREF (Y K2)`。ソースの別の所に `PUREF (X)` がある | 動いた。後の `PUREF (X)` は `K2` を使った | 拒否する | `MOVE PUREF (X K) TO J` の後に `J = 1 OR PUREF (Y K2)` |
| `EVALUATE 16 WHEN 16 ... WHEN PUREF (Y K2)`。ソースの別の所に `PUREF (X)` がある | 最初の `WHEN` | 実行が最初の `WHEN` で止まる | 先に `MOVE PUREF (Y K2) TO J`、その後に `WHEN J` |

**対処：** メッセージのとおりに文を直してください。`STICKY-LINKAGE"2"` を指定していないプログラムには影響しません。

<a id="undefined-bytes-after-sort-cancel-initialize-and-other-statements"></a>
## 1 つの記憶域の 2 つの名前

**内側のプログラムがもう一度記述した `EXTERNAL` レコードは、どちらの名前でも同じ記憶域です（HRLHLHPDF409）。Micro Focus では `SAME AREA` のファイルのレコードも同じです（HRLHLHPDF20A）。** 以前の Cobaltite は、いくつかの文で 2 つの名前を 2 つの記憶域とみなしていました。`run`、コンパイルしたプログラム、Java のどれも同じでした。

ここでは `K` と `N` は同じ 1 桁です。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "0000".
   05 T PIC 9 OCCURS 4.
01 S PIC X(3) VALUE "3,4".
PROCEDURE DIVISION.
    UNSTRING S DELIMITED BY "," INTO N T (K).
    DISPLAY TBL.
    MOVE "0000" TO TBL.
    MOVE 1 TO N.
    INITIALIZE N T (K) REPLACING NUMERIC DATA BY 4.
    DISPLAY TBL.
    MOVE K TO N.
    DISPLAY "END".
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- Micro Focus、IBM、ISO 1985 では `4000` を 2 度表示します。両方に同じ名前を書いたときと同じで、添字は文の前のものです。以前の Cobaltite は `0040` と `0004` を表示しました。GnuCOBOL は `0040` と `0004` のままです。
- 次に Micro Focus と IBM は `MOVE` で実行が止まります。点は `URR061` です。ISO 1985 と GnuCOBOL は続けて `END` を表示します。以前の版はすべての方言でそうでした。

```text
MOVE with K and N, which share storage
```

`INNER` に `01 W PIC 9.` を加え、この `MOVE` の代わりに次のように書くと `END` を表示します。

```cobol
    MOVE K TO W.
    MOVE W TO N.
```

`MOVE` は最初の受取り側の前に送出し側を 1 度だけ求めます。受取り側が送出し側の添字を変える集団項目の場合も同じです（HRLHLHPDFA02）。ここでは `K` と `N` が同じ 1 バイトで、`G1` は集団項目です。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
P1.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "3456".
   05 T PIC 9 OCCURS 4.
01 X1 PIC 9.
01 G1.
   05 G2 PIC X.
PROCEDURE DIVISION.
P1.
    MOVE T (K) TO N X1.
    DISPLAY N X1.
    MOVE 1 TO N.
    MOVE T (K) TO N G1.
    DISPLAY N G1.
    EXIT PROGRAM.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- Micro Focus、IBM、ISO 1985 では `33` を 2 度表示します。両方に同じ名前を書いたときと同じです。以前の Cobaltite は `33` の次に `35` を表示しました。
- GnuCOBOL は以前も今も `33` を 2 度表示します。

`SAME AREA` は、Micro Focus と RM/COBOL ではすべてのファイルで、IBM では `ORGANIZATION INDEXED` または `RELATIVE` のファイルで 1 つの記憶域です。ほかの方言（GnuCOBOL と ISO 1985）では何も変えません。次の Micro Focus のプログラムでは、`ORDER-FEE` のアドレスを受け取った `TARIFF` が `BILL-FEE` を変えることができます。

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
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORDERS ASSIGN TO "orders.dat".
    SELECT BILLS ASSIGN TO "bills.dat".
I-O-CONTROL.
    SAME AREA FOR ORDERS BILLS.
DATA DIVISION.
FILE SECTION.
FD ORDERS.
01 ORDER-FEE PIC 9(4).
FD BILLS.
01 BILL-FEE PIC 9(4).
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING ORDER-FEE.
    COMPUTE Z = BILL-FEE + PRICE (QTY).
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

これは拒否されます。以前の Cobaltite は `000400` を表示しました。

```text
not supported yet: the function PRICE can change the operand BILL-FEE beside it; MOVE its result to an item in a statement before, and use the item
```

`COMPUTE` の代わりに次の 2 つの文を書くと `000400` を表示します。

```cobol
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = BILL-FEE + Z.
```

Micro Focus と `TRUNC"ACU"`（`DIALECT"ACU"` もそれを設定します）では、`EXTERNAL` レコードの `COMP-5` の項目とその同じレコードの別の項目への `MOVE` は実行前に拒否されます。内側のプログラムがそのレコードをもう一度記述し、2 つの名前を使う場合も同じです。記述が 1 つの同じプログラムは以前から拒否されていました。

```cobol
$SET TRUNC"ACU"
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PAD PIC X.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9(4) COMP-5.
   05 FILLER PIC X(2).
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 FILLER PIC X(2).
   05 N PIC 9(2).
PROCEDURE DIVISION.
    MOVE 1234 TO K N.
    DISPLAY N K.
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

```text
not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them
```

文を 2 つに分け、`COMP-5` の項目を自分の `MOVE` にすると、`0501234` を表示します。

```cobol
    MOVE 1234 TO K.
    MOVE 5 TO N.
```

## Java での FROM が式の AFTER

**Java では、`FROM` が演算子のある式でも、`AFTER` の項目は自分の `BY` だけ増えます。** 以前の Cobaltite は `FROM` の値をもう一度項目に入れていたため、中の文がループを抜けるか `FROM` の項目を変えない限り、ループは終わりませんでした。

- 影響あり：すべての方言の Java。`WITH TEST BEFORE` と `AFTER` の両方で、`BY` が何であっても同じです。
- 影響なし：`FROM` が定数、項目、表の要素、関数のどれか一つだけの場合、`VARYING` 自体の項目、`run` とコンパイルしたプログラム。

`M` と `O` が 1 で、段落 `P` が `I`、`J`、`K` を表示する場合：

```cobol
PERFORM P VARYING I FROM M + 1 BY O + 1 UNTIL I > 4
AFTER J FROM M + O BY O + 1 UNTIL J > 3
AFTER K FROM J + 1 BY O + 2 UNTIL K > 6
```

```text
223 226 423 426
```

以前の Java は `223` を繰り返し表示しました。マニュアルでは、`AFTER` の項目は `FROM` の値を得て、条件が真になるまで `BY` だけ増えます（HRLHLHPDFB01）。

## Java でのファイル名の末尾の空白

**`ASSIGN TO "o.dat "` は Java でも `o.dat` を開きます。`run` やコンパイルしたプログラムと同じで、名前の末尾の空白と `X"00"` は数えません。** 以前の Java への変換では、Hitachi を除いて、これらも名前の一部でした。

影響を受けるのは、`ASSIGN` または `VALUE OF FILE-ID` にこのような定数があり、Java に変換したプログラムです。`HITACHI` と `HITACHI64` 以外のどの方言でも同じです。Hitachi は変わりません。名前は Java でも[最初の空白または `X'00'`](hitachi.md) で終わり、空白だけの名前は `its name is empty` で止まります。データ項目にある名前には、この違いはありませんでした。

| 定数 | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| `"o.dat "` | 空白の付いた名前のファイル `o.dat ` | `o.dat` |
| `"o.dat" & X"00"`、Micro Focus では `Z"o.dat"` も | `OPEN` で状態 30 | `o.dat` |
| Micro Focus：`"stdout "` | その名前のファイル | 標準出力 |
| `"myf "` で、変数 `DD_myf` がある | ファイル `myf ` | 変数が示すファイル |
| 空白だけ | 名前が空白のファイル。それがなければ `OPEN INPUT` で状態 35 | Micro Focus、IBM、ISO 1985：実行が `its name is only spaces` で止まる。GnuCOBOL では状態 31 |

以前の変換が書いたファイルの名前には、空白が付いたままです。変換し直した後の `OPEN INPUT` は、状態 35 になるか、そこにある別の `o.dat` を開きます。古いファイルの名前を一度変えてください。

```sh
mv -n 'o.dat ' o.dat
```

`-n` は、すでにある `o.dat` を上書きしません。実行後も `o.dat ` がフォルダーに残っていれば、ファイルが二つあります。プログラムに必要なデータがどちらにあるかを確かめ、もう一方を先に移してください。

一つの EXTERNAL ファイルを使う二つのプログラムでは、名前を同じに書く必要があります。一方が `"o.dat"`、もう一方が `"o.dat "` だと拒否されます。

## EXEC SQL INCLUDE が取り込むファイル

**`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` が取り込んだテキストは、それ自身の文の位置を持ちます。同じファイルを 2 回取り込むときも同じです**（「Each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement」、Pro\*COBOL Programmer's Guide 26、p. 54）。次のプログラムは二つのファイルを 2 回ずつ取り込みます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X VALUE "A".
       01 V PIC X VALUE "B".
       PROCEDURE DIVISION.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EVALUATE W
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "W IS A"
           END-EVALUATE
           EVALUATE V
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "V IS A"
           END-EVALUATE
           EXEC SQL INCLUDE LAST1 END-EXEC.
           STOP RUN.
```

`LINE1.cpy`:

```cobol
           DISPLAY "-----".
```

`ISA.cpy`:

```cobol
               WHEN "A"
```

`LAST1.cpy`:

```cobol
           CALL "NOWHERE".
```

`cobaltite.toml`：

```toml
[project]
name = "twice"
sources = ["."]
[source]
format = "fixed"
dialect = "mf"
sql = "oracle"
[copybooks]
paths = ["."]
```

Java に変換して起動します：

```sh
cobaltite java --project . --classes -o out CHOICES.cbl
java -cp out Choices
```

`run` と同じく次のように表示し、プログラム `NOWHERE` がないので `CALL` で止まります：

```text
-----
-----
W IS A
```

- 以前の Java への変換は、`LINE1` を `two statements at the same place of the source` というメッセージで拒否しました。`LINE1` がなければ変換できましたが、2 番目の `WHEN` が `W` を調べたため、`V IS A` も表示しました。このようなプログラムは変換し直してください。
- `cobaltite run --json --project . CHOICES.cbl` は `CALL` のメッセージに次の `copy` を付けます。以前は空でした：

```json
[{"file": "CHOICES.cbl", "line": 18, "column": 12}]
```

- `run --coverage` の `copy` も同じです。以前の版がこのようなプログラムについて書いたファイルの数はそのまま残り、新しい数はその横に並びます（[カバレッジのファイル](../execution/coverage.md#ファイル)）。
- グラフ：いつもどおり `analyze` を実行してください。版が変わると、上の層（`--base`）にはすべての単位が改めて入るので、新しい `copy` も入ります。`kept` に挙がったプログラム、つまりソースを今は読めないものだけは、下の層の `copy` のままです。ソースを直してから、もう一度 `analyze` を実行してください（[単位](../ai/graph-export/units.md#単位キーマニフェスト)）。
- 全体を `REPLACE` が書き、一つのテキストに 2 回現れる文は、Java では今も拒否されます。その文を直接書くか、`COPY` を使ってください。
- **二つの `EVALUATE` の中で全体を `REPLACE` が書く `WHEN` は、Java では今も誤った分岐に進みます**。メッセージは出ません。その `WHEN` を直接書いてください。

## SORT、CANCEL、INITIALIZE などの文の後の未定義のバイト

**文が定義済みにするのは、その文が値を入れるバイトだけです。** 短いレコードや `ACCEPT` が未定義のまま残したバイトは、何かが入れられるまで未定義のままで、使うと実行が止まります。以前の Cobaltite は、一部の文の後でプログラムのすべてのバイトに値があるものとみなし、その中身のまま続きました。

影響を受けるプログラム：

- IBM メインフレームの方言：ファイルのほかのレコードより短いレコードを読むプログラム（Enterprise COBOL 6.4 の Language Reference、429 ページ）
- Micro Focus：変数がない `ACCEPT ... FROM ENVIRONMENT`（HRLHLHPDF801）と、`HOSTFD` での短いレコード（HRLHLHPDFB02）
- Java ではさらに、`UNSAFE_NULL=YES` と `HOSTFD` を指定した Pro\*COBOL で NULL を受け取った後

| `READ` や `ACCEPT` と使用の間にある文 | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| **`SORT`、`MERGE`、`RETURN AT END`、表の `SORT`、`ALLOCATE` と `FREE`、`CANCEL`、`XML PARSE`、報告書の `INITIATE` から `TERMINATE` まで、パラメーターのある節の `PERFORM`** | バイトの中身のまま続いた | 使うところで止まる |
| `FILLER`、指標データ項目、ポインターのある集団の `INITIALIZE`、または `REPLACING` 付きの `INITIALIZE`。その後で、変わらなかったものか集団全体を使う（`WRITE` も） | 何も言わずに続いた | 続き、警告を出す：`INITIALIZE` はこれらの項目を変えず、`REPLACING` ではほかの類の項目も変えない（351 ページ、HRLHLHPDF90B）。Micro Focus 3.0 以降（`FASTINIT` が既定）では、表の他の要素が最初の要素の `FILLER` 項目を得ます。最初の `FILLER` が未定義ならすべて未定義で、集団項目全体を使うときに上のように一度だけ警告します（`HOSTFD` では、ファイルのレコードがそれらを残したときと同じく、その使用のところで UFI040 または UFI041 で止まります）。最初に値があれば他の要素がその値を得て、何も警告しません（HRLHLHPDF90B）。`NOFASTINIT` では各要素が自分の内容を保ちます。数字項目のない集団への `REPLACING NUMERIC` のように、入れる項目がない `INITIALIZE` は何もしない：使うところで、これまでどおり実行が止まる。`HOSTFD` で、`OPEN` や `READ` の後に何も入れられていないレコードは、これまでどおり実行を止める |
| **そのようなバイトの画面への `DISPLAY`（`DISPLAY G AT 0101` など）。画面の `DISPLAY`、`ACCEPT`、`CALL` で、そのような項目を添字、位置、長さに使う（`DISPLAY E(GN) AT 0101` など）** | そのまま表示した、またはバイトがたまたま示す要素を使った | その文で止まる |
| `CBL_ALLOC_MEM` の新しいメモリをこのような添字に使う | `a subscript of E is 0, and has to be from 1 to 3` で止まった | `K is used, but what is in it is not known` で止まる |
| **Micro Focus の Net Express 4.0 と Server Express 4.0 SP1 から 6.0 まで（`MF:VC-2.3-U2` など）：`OCCURS DEPENDING ON` のある集団の `INITIALIZE` の後で、その時の回数より後ろの要素を使う** | 続いた | 使うところで止まる：これらの版の `INITIALIZE` は[現在の回数までの反復](initialize-depending.md)だけを設定する（HRLHLHPDF40F）。`INITIALIZE` の前に回数を最大にし、後で戻す。集団への `MOVE` も現在の回数までなので、役に立たない。版を付けない `MF` と 7.0 以降は、すべての反復を設定する |
| **そのようなバイトを位置付きの `ACCEPT`（`ACCEPT G AT 0101` など）で受け取り、何も入力しない** | 値があるものとした | 次に使うところで止まる：`ACCEPT` は何も入れていない |
| **Java：`UNSAFE_NULL=YES` で NULL を受け取った後の `CANCEL`、`SORT`、`FREE`、またはそのレコードの `INITIALIZE ... REPLACING`** | ホスト変数にあった内容を表示した | `run` と同じく、使うところで止まる |
| **Java、`HOSTFD` 付きの Micro Focus：短いレコードの残りを、節の `PERFORM` の引数にする** | 節がそのバイトを表示した | `run` と同じく、`PERFORM` で止まる |
| `CANCEL`、`SORT`、`FREE`、画面への `DISPLAY` があり `CALL` のないプログラムでの、そのようなバイトの `MOVE` | `MOVE` で止まった | 続き、写した先を使うところで止まる。`STRING`、`UNSTRING`、`INSPECT`、`XML` や `JSON` の文、報告書、画面の `ACCEPT`、パラメーターのある節があれば、これまでどおり `MOVE` で止まる |
| Micro Focus：`ACCEPT` が未定義のまま残した `LOCAL-STORAGE` の、次の `CALL` での使用。解放した後に `INITIALIZED` で再び割り当てたメモリ | 止まった | 続く：`VALUE` の値か空白が入っている |

次のプログラムは、`cobaltite run --dialect IBM AFTERWD.cbl` で `READ AB|`、続いて `ALL  AB          |` と表示していました。現在は最初の行を表示し、最後の `DISPLAY` で `R is used, but READ left it undefined` と出して止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AFTERWD.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 2 TO 12 DEPENDING ON LEN.
       01 R.
          05 A PIC X(4).
          05 FILLER PIC X(4).
          05 B PIC X(4).
       WORKING-STORAGE SECTION.
       01 LEN PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'AB' TO R
           MOVE 2 TO LEN
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CANCEL 'OTHER'
           DISPLAY 'READ ' R(1:LEN) '|'
           DISPLAY 'ALL  ' R '|'
           GOBACK.
```

**対処方法**（どれか一つ）：

- 最初の `DISPLAY` の `R(1:LEN)` のように、レコードにあるものだけを使ってください。
- `READ` の**後で**残りに値を入れてください。前に入れても、`READ` が残りを再び未定義にするので効果はありません。

```cobol
           IF LEN < 12 MOVE SPACES TO R(LEN + 1:) END-IF
```

最後の `DISPLAY` の前に `INITIALIZE R` を書くと、プログラムは続き、`ALL              |` と表示します。`INITIALIZE` は `FILLER` に何も入れないので、`R` の使用に警告が出ます。

```text
warning: R is used, with bytes which INITIALIZE of R left as they were, without a value, as those of FILLER, of an index data item or a pointer, or of an item which REPLACING does not name: READ of a shorter record or ACCEPT ... FROM ENVIRONMENT without the variable left these bytes undefined (docs/using/other-results.md)
```

この行には、文が何かを入れるまでに、そのようなバイトを使った回数が付きます。受け入れた `UFI041` の警告も同じように数えます。`INITIALIZE` の前に `MOVE SPACES TO R` を書けば、警告は出ません。

次の Micro Focus のプログラムは、`cobaltite run --dialect MF --format FREE NOVAR.cbl` で `g` の 4 バイトを表示していました。現在は `DISPLAY` で `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` と出して止まります。

```cobol
identification division.
program-id. NOVAR.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
procedure division.
accept g from environment vn
cancel "OTHER"
display g
goback.
```

**対処方法：** 変数がないときに `g` へ値を入れてください。次の `ACCEPT` では `none` と表示します。

```cobol
accept g from environment vn
  on exception move "none" to g
end-accept
```

**まだそうならないもの：** `ACCEPT G AT 0101` は、何かが入力される前に、未定義のバイトをフィールドに表示します。`GLOBAL` のファイルや、`OCCURS DEPENDING ON` のあるレコードを持つプログラムの `CALL` は、レコード全体に値があることを求めます。
## RECORD 句の定数

**`78 KK VALUE 4` があれば、`RECORD CONTAINS KK` は `RECORD CONTAINS 4` と同じです。VALUE 句の定数をその場所に書いたのと同じ効果になります（HRLHLHCLANU014F005）。** 以前の Cobaltite はこの定数を無視し、何も知らせませんでした。そのためファイルのレコードはいろいろな長さのものになり、ファイルと各レコードにヘッダーが付きました。

影響を受けるのは、`RECORD CONTAINS` または `RECORD VARYING` の後に定数（レベル 78、`CONSTANT`、指令 `CONSTANT`）を書いたプログラムです。`run`、コンパイルしたプログラム、Java のどれでも同じです。

| プログラムの書き方 | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| Micro Focus、IBM、ISO 1985：`RECORD CONTAINS KK` | ファイルにヘッダーがある | レコードだけが続く |
| GnuCOBOL：`RECORD CONTAINS KK` が最も長いレコードより大きい。`RECORD VARYING TO 10` は数字でも同じ | レコードだけ | 各レコードの前に長さが付く。cobc 3.2 と同じ |
| `RECORD VARYING FROM 2 TO KK DEPENDING ON N`、レコードは 4 文字の一つだけ、`N` は 3 | 状態 44、書かれない | 状態 00、書かれる |
| GnuCOBOL 以外：`KK` が最も長いレコードより小さい。`RECORD VARYING TO KK` も同じ | 動いた | 拒否される：`the records of F have from 4 to 4 bytes` |
| GnuCOBOL：`RECORD CONTAINS KK TO KK`、または最初の数が二つ目より小さくない範囲 | 動いた | 同じメッセージで拒否される。cobc 3.2 も拒否する。`RECORD CONTAINS KK` と書く |
| 索引ファイル：`RECORD VARYING FROM K2` で、キーが先頭の `K2` 文字の中にない。GnuCOBOL では `RECORD CONTAINS K2 TO 4` も同じ | 動いた | 拒否される：`RK is not in all records of F`。キーの終わりまでの長さを書く |
| `HOSTCONTZERO` のある Micro Focus：`KK` が 0 | 動いた | `RECORD CONTAINS 0` と同じく拒否される。長さを書く |
| `SD` の `RECORD CONTAINS KK` が `GIVING` の後のファイルのレコードより大きい | 動いた | 数字のときと同じく拒否される：`the records of SF are longer than those of G`。句を取るか、レコードの長さを書く |
| IBM：`78 KK VALUE 2 * 2`。IBM と ISO 1985：`78 KK VALUE H"04"` | 動いた。ヘッダーあり | 拒否される。数字を書く |

**ベンダーの製品やほかのプログラムが書いたファイル、および句に数字を書いた Cobaltite のプログラムが書いたファイルは、そのままで正しいものです。変換しないでください。** 新しい版はこうしたファイルを正しく読みます。以前の版は正しく読めませんでした。変換が必要なのは、`RECORD CONTAINS` または `RECORD VARYING` の後に定数があるプログラムで、以前の Cobaltite が書いたファイルだけです。GnuCOBOL では、`RECORD VARYING TO` の後が数字のものも含みます。

どちらであるかは、`od -A d -t x1 -N 8 data.dat` で見る先頭のバイトでわかります。4 文字のレコードの場合：

| 方言 | 以前の Cobaltite が書いたもの | `RECORD CONTAINS KK` に正しいもの |
| --- | --- | --- |
| Micro Focus | 128 バイトのヘッダー `30 7e 00 00` で始まる | 最初のレコードで始まり、大きさはレコードの長さの倍数 |
| IBM | 最初のレコードの前に `00 08 00 00`、長さに 4 を足したもの | 同じ |
| ISO 1985 | 最初のレコードの前に `00 04 00 00`、その長さ | 同じ |
| GnuCOBOL、`KK` がレコードより大きい | 最初のレコードで始まる | 最初のレコードの前に `00 04 00 00` |

**こうしたファイルは、新しい版を初めて実行する前に変換してください。** 変換せずに開くと、ファイルが壊れることがあり、多くの場合、状態は何も知らせません。

| 古いファイル | 変換しないとどうなるか |
| --- | --- |
| Micro Focus、IBM、ISO 1985：順ファイル、`RECORD CONTAINS KK` | `INPUT` と `SORT` はヘッダーをデータとして読む。`REWRITE` はヘッダーを上書きする。**`OPEN EXTEND` は状態 00 で、ヘッダーのないレコードを後ろに加える。その後は、どのプログラムもこのファイルを正しく読めない** |
| 同じく索引ファイル | Micro Focus：状態 39。IBM と ISO 1985：状態 00 でレコードが違い、`WRITE` はファイルを壊す |
| GnuCOBOL：`RECORD CONTAINS KK` や `RECORD VARYING TO KK` がレコードより大きく、レコードがすべて同じ長さ | 状態 39。ファイルはそのまま |
| Micro Focus：`RECORD VARYING FROM 2 TO KK` や `TO KK` で、`KK` が最も長いレコードより大きい | `INPUT` と `I-O` はそのまま動く。`OPEN EXTEND` は状態 39。索引ファイルでは、`INPUT` を含むどの `OPEN` でも実行が止まる |

相対ファイル、IBM と ISO 1985 で `RECORD VARYING` のあるファイル、GnuCOBOL でいろいろな長さのレコードがあるファイルには、何もする必要がありません。

1. そのファイルを使うプログラムをすべて、新しい版でコンパイルし、変換し直します。古いプログラムと新しいプログラムは同じファイルを共有できません。
2. 古いファイルを別の名前に移し、残しておきます：`mv -n data.dat old.dat`。その後も `data.dat` があれば、`old.dat` がすでにあったということです。
3. 次のプログラムの `DIALECT` に方言を、`LONGEST` に最も長いレコードの長さを、`REC-LEN` にお使いの句の数を書きます。お使いのプログラムと同じオプションでコンパイルし、一度実行します。`old.dat` を最後まで読んでから書き始め、`new.dat` を作ります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "new.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
      * The length of your longest record, and that of the clause.
       78 LONGEST VALUE 4.
       78 REC-LEN VALUE 4.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(LONGEST).
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(LONGEST).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC. Without it nothing is done.
       01 DIALECT PIC X(3) VALUE SPACES.
       01 RAW-STATUS PIC XX VALUE SPACES.
       01 OLD-STATUS PIC XX VALUE SPACES.
       01 NEW-STATUS PIC XX VALUE SPACES.
       01 OLD-LENGTH PIC 9(5) VALUE 0.
       01 IS-SUCH-A-FILE PIC X VALUE "Y".
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 IS-INDEXED PIC X VALUE "N".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 BYTES-READ PIC 9(15) VALUE 0.
       01 RECORDS-READ PIC 9(8) VALUE 0.
       01 RECORDS-MADE PIC 9(8) VALUE 0.
       01 RECORDS-THERE PIC 9(8) VALUE 0.
       01 WHOLE-PARTS PIC 9(15) VALUE 0.
       01 ODD-BYTES PIC 9(5) VALUE 0.
       01 BLOCK-SIZE PIC 9(8) VALUE 0.
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4) VALUE SPACES.
       01 FIRST-BYTES PIC X(4) VALUE SPACES.
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           IF DIALECT NOT = "MF" AND DIALECT NOT = "IBM"
                 AND DIALECT NOT = "ISO" AND DIALECT NOT = "GC"
              DISPLAY "set DIALECT to MF, IBM, ISO or GC, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "new.dat is there already, nothing is done"
              PERFORM GIVE-UP
           END-IF
           PERFORM LOOK-AT-BYTES
           PERFORM LOOK-AT-RECORDS
           PERFORM MAKE-NEW-FILE
           DISPLAY "new.dat is complete, records: " RECORDS-MADE
           STOP RUN.
      * Each byte: how many there are, and the lengths before records.
       LOOK-AT-BYTES.
           OPEN INPUT RAW-FILE
           PERFORM UNTIL RAW-STATUS (1:1) NOT = "0"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           IF DIALECT = "MF" AND RAW-STATUS = "39"
      * An indexed file: it is looked at in LOOK-AT-RECORDS.
              MOVE "Y" TO IS-INDEXED
           ELSE
              IF RAW-STATUS NOT = "10"
                 DISPLAY "old.dat: status " RAW-STATUS
                    ", nothing is done"
                 PERFORM GIVE-UP
              END-IF
              CLOSE RAW-FILE
           END-IF
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-PARTS
              REMAINDER ODD-BYTES
           EVALUATE DIALECT
              WHEN "MF"
                 IF FIRST-BYTES NOT = X"307E0000"
                       AND FIRST-BYTES NOT = X"3000007C"
                       AND IS-INDEXED = "N"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN "GC"
                 IF HAS-LENGTHS = "Y" OR ODD-BYTES > 0
                       OR FIRST-BYTES = X"307E0000"
                       OR FIRST-BYTES = X"3000007C"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN OTHER
                 MOVE HAS-LENGTHS TO IS-SUCH-A-FILE
           END-EVALUATE
           PERFORM REFUSE-OTHER-FILES.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF FILE-SIZE < 5
              MOVE RAW-BYTE TO FIRST-BYTES (FILE-SIZE:1)
           END-IF
           IF HAS-LENGTHS = "Y" AND DIALECT NOT = "MF"
              IF DATA-LEFT > 0
                 SUBTRACT 1 FROM DATA-LEFT
              ELSE
                 ADD 1 TO PLACE
                 MOVE RAW-BYTE TO PREFIX (PLACE:1)
                 IF PLACE = 4
                    PERFORM LOOK-AT-PREFIX
                 END-IF
              END-IF
           END-IF.
       LOOK-AT-PREFIX.
           MOVE 0 TO PLACE
           MOVE LOW-VALUES TO NUMBER-BYTES
           MOVE PREFIX (1:2) TO NUMBER-BYTES (3:2)
           MOVE PREFIX-NUMBER TO DATA-LEFT
           IF DIALECT = "IBM" AND DATA-LEFT > 3
              SUBTRACT 4 FROM DATA-LEFT
           END-IF
           IF PREFIX (3:2) NOT = LOW-VALUES OR DATA-LEFT = 0
                 OR DATA-LEFT > LONGEST
              MOVE "N" TO HAS-LENGTHS
           END-IF.
      * Each record, to the end, before anything is written.
       LOOK-AT-RECORDS.
           IF DIALECT = "MF"
              MOVE 128 TO BYTES-READ
           END-IF
           OPEN INPUT OLD-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-RECORD
              END-READ
           END-PERFORM
           IF OLD-STATUS NOT = "10"
              DISPLAY "old.dat: status " OLD-STATUS
                 " behind record " RECORDS-READ ", nothing is done"
              PERFORM GIVE-UP
           END-IF
           CLOSE OLD-FILE
           IF BYTES-READ NOT = FILE-SIZE AND IS-INDEXED = "N"
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           PERFORM REFUSE-OTHER-FILES
           IF RECORDS-READ = 0
              DISPLAY "old.dat has no record, nothing is done"
              PERFORM GIVE-UP
           END-IF.
       LOOK-AT-RECORD.
           ADD 1 TO RECORDS-READ
           IF OLD-LENGTH = 0 OR OLD-LENGTH > LONGEST
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           EVALUATE DIALECT
              WHEN "MF"
                 ADD 2 OLD-LENGTH GIVING BLOCK-SIZE
                 IF LONGEST > 4094
                    ADD 2 TO BLOCK-SIZE
                 END-IF
                 DIVIDE BLOCK-SIZE BY 4 GIVING WHOLE-PARTS
                    REMAINDER ODD-BYTES
                 IF ODD-BYTES > 0
                    COMPUTE BLOCK-SIZE = BLOCK-SIZE + 4 - ODD-BYTES
                 END-IF
                 IF BLOCK-SIZE < 8
                    MOVE 8 TO BLOCK-SIZE
                 END-IF
              WHEN "GC"
                 MOVE OLD-LENGTH TO BLOCK-SIZE
              WHEN OTHER
                 ADD 4 OLD-LENGTH GIVING BLOCK-SIZE
           END-EVALUATE
           ADD BLOCK-SIZE TO BYTES-READ.
       REFUSE-OTHER-FILES.
           IF IS-SUCH-A-FILE = "N"
              DISPLAY "old.dat is not such a file, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF.
       MAKE-NEW-FILE.
           OPEN INPUT OLD-FILE
           OPEN OUTPUT NEW-FILE
           PERFORM CHECK-NEW-STATUS
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
                    PERFORM CHECK-NEW-STATUS
                    ADD 1 TO RECORDS-MADE
              END-READ
           END-PERFORM
           CLOSE OLD-FILE
           CLOSE NEW-FILE
           PERFORM CHECK-NEW-STATUS
      * What is there now is read and counted.
           OPEN INPUT NEW-FILE
           PERFORM UNTIL NEW-STATUS (1:1) NOT = "0"
              READ NEW-FILE NEXT
                 AT END CONTINUE
                 NOT AT END ADD 1 TO RECORDS-THERE
              END-READ
           END-PERFORM
           IF NEW-STATUS NOT = "10" OR RECORDS-MADE NOT = RECORDS-READ
                 OR RECORDS-THERE NOT = RECORDS-READ
              PERFORM NOT-COMPLETE
           END-IF
           CLOSE NEW-FILE.
       CHECK-NEW-STATUS.
           IF NEW-STATUS (1:1) NOT = "0"
              PERFORM NOT-COMPLETE
           END-IF.
       NOT-COMPLETE.
           DISPLAY "new.dat: status " NEW-STATUS
              ", not complete, delete it"
           PERFORM GIVE-UP.
       GIVE-UP.
           MOVE 1 TO RETURN-CODE
           STOP RUN.
```

4. `new.dat is complete, records: ` と正しいレコード数が表示されたときだけ、新しいファイルに名前を付けます：`mv -n new.dat data.dat`。それ以外の場合は、何があったかを表示し、終了状態 1 で終わります。`old.dat` は変わりません。お使いのプログラムが新しいファイルを使うまで、`old.dat` を残しておいてください。

| 表示 | 対処 |
| --- | --- |
| `set DIALECT to MF, IBM, ISO or GC, nothing is done` | 設定してください。このプログラムをコンパイルする方言と同じにします |
| `new.dat is there already, nothing is done` | 前の実行の `new.dat` を確認し、不要なら削除する |
| `old.dat: status 35, nothing is done`、または `37` | ファイルがないか、読む権限がない |
| `old.dat is not such a file, nothing is done` | ファイルがすでに正しい、別の方言のものである、空である、`LONGEST` より長いレコードがある、または壊れている。先頭のバイトを表と比べる |
| `old.dat: status 30 behind record 00000003, nothing is done`、または別の状態 | 最後まで読めない。途中で切れているか、新しい版のプログラムが `OPEN EXTEND` でレコードを加えている。その前のコピーを使う。`39 behind record 00000000` は上の行と同じか、索引ファイルなのに `SELECT` にそう書いていない。`9)` は 9/041 で、索引ファイルが壊れている |
| `old.dat has no record, nothing is done` | 削除して、お使いのプログラムに新しく作らせる |
| `new.dat: status 34, not complete, delete it`、または別の状態 | 書けなかった。ディスクがいっぱいである、フォルダーに書く権限がない（`37`）、または記述したどのレコードより短いレコードがある（`44`）。`new.dat` を削除し、原因を取り除いて、もう一度実行する |

- ヘッダー付きの二つのレコード `ABCD` と `EFGH` は、8 バイトの `ABCDEFGH` になります。短いレコードは、`NEW-RECORD` の長さまで空白で埋められます。
- だれが書いたファイルかはわかりません。`RECORD VARYING` のあるプログラムが正しく書いたファイルにも、同じヘッダーがあります。また、GnuCOBOL の古いファイルには、レコードの長さを示すものがありません。`LONGEST` に半分の長さを書くと、一つのレコードが二つになります。レコード数を確かめてください。
- 索引ファイルでは、`OLD-FILE` と `NEW-FILE` の `SELECT` に `ORGANIZATION INDEXED ACCESS DYNAMIC` と、お使いのプログラムのすべてのキーを書きます。
- お使いのプログラムに `RECORD VARYING FROM 2 TO KK` や `TO KK` があれば、`NEW-FILE` にその句を書き、後ろに `DEPENDING ON OLD-LENGTH` を付けます。レコードの長さはそのまま残ります。`TO KK` の場合は、最も短いレコードも `NEW-FILE` に記述します。たとえば `NEW-RECORD` の後に `01 NEW-SHORT PIC X(2).` と書きます。この句には最小の長さがないので、記述したどのレコードより短いレコードも書かれません。

**整数でないものは実行前に拒否されます。** これも以前は無視されていました。

| `RECORD CONTAINS` の後 | 書き方 |
| --- | --- |
| `LENGTH OF W` | 数字を書く。Micro Focus では、`W` より後で `FD` より前に定数 `78 W-LENGTH VALUE LENGTH OF W.` を定義し、`RECORD CONTAINS W-LENGTH` と書いてもよい |
| データ項目 | 数字か定数 |
| 値が `"4"`、`4.0`、`X"04"`、`-4` の定数、または `$SET CONSTANT KK"4"` | `VALUE 4`、または `$SET CONSTANT KK(4)` |
| `-4` | 文字数 |

最初のものには、Micro Focus では次のメッセージが出ます。ほかの方言では `needs an integer` と `write the number` になります。

```text
the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry
```

**数字の `RECORD VARYING TO 4` も動きます。** 最も短いレコードが 4 より短いと拒否されていました。ファイルに `RECORD VARYING FROM 2` がある報告書も、レコードが短すぎるとして拒否されることはなくなりました。

<a id="local-storage-without-a-value"></a>
## 値のない LOCAL-STORAGE

**`LOCAL-STORAGE SECTION` の `VALUE` のない項目は、プログラムが呼ばれるたびに、文が何かを入れるまで不定です（HRLHLHCPRO01U052、HRLHLHPDF306）。** そのようなバイトを使う Micro Focus のプログラムは、これまでと同じ出力と終了状態で続きます。`run` とコンパイルしたプログラムは、メッセージの最後に警告を出します。

影響を受けるのは、この節があり、コンパイルして、または `run` で動かし、まだ値のない項目（またはそのようなバイトを一つでも含む集団）を使う、すべての Micro Focus のプログラムです。例えば、加算だけされるカウンター、設定の前に調べられるスイッチ、`FILLER` のある印刷行です。Java はまだ警告しません。ユーザー関数とメソッドは調べません。

このプログラムは `cobaltite run --dialect MF TOTALS.cbl` で `[     TOTAL]` と `+08225` を表示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 LINE-OUT.
          05 FILLER PIC X(5).
          05 TEXT-OUT PIC X(5).
       01 COUNTER PIC S9(4) COMP-5.
       PROCEDURE DIVISION.
           MOVE "TOTAL" TO TEXT-OUT
           DISPLAY "[" LINE-OUT "]"
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           GOBACK.
```

`LINE-OUT`（`FILLER` を設定する文はありません）と `COUNTER` について、このように告げます：

`warning: COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)`

対処は次のどれかです：

- 項目に `VALUE` を付ける：`05 FILLER PIC X(5) VALUE SPACES.` と `01 COUNTER PIC S9(4) COMP-5 VALUE 0.`。プログラムは `+00001` を示し、警告しません。
- 先に値を入れる。`INITIALIZE LINE-OUT` は `FILLER` を変えないので、集団はやはり警告されます。`INITIALIZE LINE-OUT WITH FILLER` と `MOVE SPACES TO LINE-OUT` は埋めます。`INITIALIZE COUNTER` か `MOVE 0 TO COUNTER` がカウンターに値を入れます。

ほかに知っておくこと：

- 指令 `DEFAULTBYTE` は、そのページによればこの節には適用されません。Cobaltite がそこに置くのは今もそれが埋めるバイトです：Micro Focus の ASCII では空白（X"20"）、オブジェクト参照は null、指令があればそのバイト。プログラムはそれに頼れません。
- 同じバイトの警告は、プログラムの呼び出しごとに一度だけで、警告の末尾の `(reached N times)` が回数を示します。項目の一部と全体は別々に警告します。
- 値のない項目に `STRING ... INTO` しても、文のところでは警告しません：書き込んだ文字に値を与え、残りの部分は使うときに警告します。`UNSTRING` でその項目に書き込むと全体が埋まり、警告しません。
- 項目を `BY REFERENCE` で渡すことは使用ではなく、その後は警告しません。パラメーターを読むプログラムも警告されません。`BY CONTENT` と `BY VALUE` は使用です。
- 調べないもの：`GLOBAL` のレコードと、プログラムがアドレスを取るレコード。この節には `EXTERNAL` の項目は置けません（HRLHLHPDF402）。
- `DISPLAY`（ゾーン）や `COMP-3` の数を計算に使うと、これまでどおりエラー 163 で止まります。
- この節のあるコンパイル済みプログラムは、命令が最大で約 4 % 増えます。とても短いプログラムが頻繁に呼ばれるときはもっと増えます。プログラムの最初の文が値を入れる項目には費用がかかりません。
