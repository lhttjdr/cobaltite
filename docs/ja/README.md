# 文書の目次

[English](../README.md) · [简体中文](../zh/README.md) · 日本語

すべての文書を章ごとに、1 つにつき 1 行で挙げます。この目次は英語版 [docs/README.md](../README.md) に対応します。

関連：[README](../../README.ja.md) · [compatibility](dialects/compatibility/README.md)

## 1. はじめに

- [README](../../README.ja.md#cobaltite)：Cobaltite が何をするか、方言、コマンドライン、クレート、テスト。
- [アーキテクチャ](start/architecture.md)：システム全体の 6 層構成と、ソースの処理パイプライン。
- [開発とデリバリーのシステム](start/delivery.md)：AI チームで何がどの機械の上で動くか。共有開発機、PM サービス、ボード、EC2 Spot プール、GitHub と、真人チームとの比較。

## 2. 使い方

- [コマンドライン](../../README.ja.md#コマンドライン)：`cobaltite` のコマンドとよく使うオプション。
- [デスクトップアプリケーションとプロジェクト](using/gui-features.md)：デスクトップアプリケーションのプロジェクト（`cobaltite.toml`）と、Java 版との比較。
- [copybooks](using/copybooks.md)：Micro Focus プロジェクトのコピーブックが見つからないときに設定するもの：大文字と小文字、フォルダー、拡張子。取り込まれていない `COPY` でプログラムが止まる理由と、`OLDCOPY` での `COPY` も。
- [replace](using/replace.md)：Micro Focus の `REPLACE` と `COPY … REPLACING` がどの文字列をどこまで変えるか、`EXEC SQL` の中やホスト変数の記述項の `REPLACE` が拒否されたときの対処。
- [input](using/input/README.md)：`cobaltite run` のプログラムの入力と `EXEC SQL`：Pro*COBOL、Oracle データベース、PL/SQL インタープリター、OpenESQL、動的 SQL の発見、Micro Focus の指令。
- [calls](using/calls.md)：Micro Focus の `CALL` がプロトタイプや、1 つのパラメーターへの 2 つの引数のために、または最初のプログラムがその `RETURNING` のために拒否されるとき、何を直し、何を設定するか。`REDEFINES` を持つ項目への `SET ADDRESS OF` と `CHAIN` も。
- [プログラムの名前](using/program-names.md)：`CALL` がどのプログラムを見つけるか、見つからないときや以前の Cobaltite と結果が違うときに何を直すか。UNIX での Micro Focus の既定である `CASE` の場合も。
- [プロジェクトの一覧での、内側のプログラムの呼び出し](using/contained-calls.md)：プログラムが別のプログラムに含まれるとき、`export` と `find` が `CALL` に対してどのプログラムを示すか、その CSV を読むツールで何を直すか。
- [何も実行しないソース](using/source-units.md)：プログラムの前にテキストがある Micro Focus のソースが拒否されるとき、またはプログラムがないときに、何を直すか。プログラム名の後ろや注記の中の見出し。記述項の一部だけの copybook の調べ方と、理解できない記述項のテキストを `check` と `lint` がどう扱うかも。
- [コンパイラのライブラリのルーチン](using/library-routines.md)：Cobaltite にないルーチン（`PC_PRINT_FILE`、`X"91"`、`CEEDAYS` など）をプログラムが呼ぶときに何をするか、`CBL_ALLOC_MEM` のメモリをどう使うか、以前のビルドと何が違うか。
- [Java での呼び出し](using/java-calls.md)：Java へ変換し直すと結果が変わるプログラムと、呼び出しが拒否されるときに直すこと。
- [status](using/status.md)：Micro Focus の `STOP RUN` や `GOBACK` の `GIVING` の後の項目が拒否されるとき、何を直し、何を設定するか。また、以前の Cobaltite と違うテスト スイートの結果と、Java に翻訳したプログラムの終了コード。Micro Focus の実行時エラーの終了コード 255 と、値のない `EXTERNAL` レコードとファイルのレコード領域が何で始まるかも説明します。
- [返される値](using/returning.md)：`CALL` や `INVOKE` の `RETURNING` や `GIVING` の後の項目や `RETURN-CODE` が以前の版と違う理由と、書き方。
- [ユーザー関数](using/functions.md)：Micro Focus のプログラムがソースの関数（`FUNCTION-ID`）を参照する方法、条件や `EVALUATE` の中の関数がいつ有効になるか、拒否されたときの書き方。
- [methods](using/methods.md)：Micro Focus の `METHOD-ID` の句や `OPERATOR-ID` が拒否されるとき、代わりに何を書くか。
- [制御の流れ](using/control-flow.md)：Micro Focus の `PERFORM`、`NOT`、`SET … TO TRUE` が思ったように動かないとき、または実行が止まるとき、何を直すか。
- [数が 2 つある `VALUE`](using/value.md)：`VALUE 10 -1` や `VALUE 1 1` が拒否されるとき、何を直すか。
- [`CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL`、レベル 78](using/data-descriptions.md)：Micro Focus のプログラムでこれらが拒否されるとき、何を直し、何を設定するか。
- [`WITH DATA`](using/with-data.md)：Micro Focus の、名前に数字があるクラスの結果が古い版と違う理由、または実行されるようになった理由。
- [move](using/move.md)：GnuCOBOL で複数の項目への `MOVE` が古い版と違う値になる理由と、すること。
- [クラスの `PROCEDURE DIVISION`](using/class-initialization.md)：Micro Focus のクラスを初期化する文が実行されるようになった理由と、クラスの `LOCAL-STORAGE` を使えなくなったメソッド。
- [numbers](using/numbers.md)：Micro Focus のプログラムが数の `MOVE` や比較で止まるとき、実行前に拒否されるとき、ゼロになるとき、何を直し、何を設定するか、また `DISPLAY` が数をどう表示するか。すべての方言について、使わない半バイトがゼロでない `COMP-3` や `COMP-6` の項目と、拒否される `BLANK WHEN ZERO` も。
- [overlapping-operands](using/overlapping-operands.md)：文の 2 つの作用対象が記憶域を共有するとき（自分の項目がパラメータとして戻る場合も）、および IBM のみ `INSPECT TALLYING` の被検査項目が `BEFORE` または `AFTER` の後ろのテキストと記憶域を共有するとき、何を直し、何を設定するか（Micro Focus、IBM）。
- [floating-moves](using/floating-moves.md)：Micro Focus の `COMP-1` や `COMP-2` の項目の `MOVE` で 8.7 が 8.6 になる理由と、代わりに何を書くか。外部浮動小数点項目（`PIC +9.9(3)E+99` など）も。
- [literals](using/literals.md)：定数のすぐ前のデータ項目 `O` で Micro Focus のプログラムが止まるとき、何を直すか。
- [ビット演算子](using/bitwise.md)：Micro Focus の `B-AND`、`B-OR`、`B-XOR`、`B-NOT` の作用対象が拒否されるとき、何を直すか。
- [strings and functions](using/strings-functions.md)：関数や文字列の文が拒否されるとき、プログラムを止めるとき、何を直すか（Micro Focus、IBM、ISO 1985、RM/COBOL、GnuCOBOL）。Micro Focus のどの関数の結果が近似かも。
- [`EXHIBIT`](using/exhibit.md)：Micro Focus の `EXHIBIT NAMED` や `EXHIBIT CHANGED` が拒否されるとき、実行を止めるとき、何を書き、何を設定するか。
- [画面の `ACCEPT`](using/screens.md)：Micro Focus の `TIME-OUT AFTER`、その単位の設定のしかた、実行が止まる場合。Tab、Backtab、矢印、Home、End、Undo の行き先と、まだないキー。
- [other results](using/other-results.md)：どのプログラムが以前の Cobaltite と違うものを計算し、書き、表示するか、そして何をするか。
- [directives](using/directives.md)：Micro Focus の指令やその値が拒否されるとき、何を直し、何を設定するか。`LINKAGE` の項目の部分参照がどこまで届くか（`SSRANGE`）と、`NATIVE"EBCDIC"` がどの順序で比較し、整列するかも。
- [指令と結果](using/directive-results.md)：指令のために以前の Cobaltite と結果が変わる Micro Focus のプログラムと、その対処。
- [厳格モード](using/strict.md)：`--strict` が Micro Focus の後の版の構文を報告したときに、何を書き、何を設定するか、および Micro Focus 9.0 が予約する名前。
- [バージョンの名前](using/versions.md)：設定での Micro Focus のバージョンの書き方と、古い名前と新しい名前の対照表。
- [2.3 Update 2 のプログラムを 9.0 で](using/from-2-3-to-9-0.md)：9.0 で 2.3 Update 2 と違う結果になるか拒否される場所と、例。
- [索引ファイルとそのキー](using/indexed-files.md)：ファイルと違うキーでの状態 39（Micro Focus）、影響を受けるプログラム、ファイルを作り直す方法。
- [Java が書いた索引ファイル](using/java-files.md)：古い Java ランタイムが書いた、長さの異なるレコードの索引ファイルを変換する方法。
- [コンパイルしたプログラム](using/compiled.md)：`cobaltite compile` で作ったプログラムが止まるか、古い版と違うものを表示する理由と、対処。
- [自分の添字を変える `STRING`、`UNSTRING`、`INSPECT`](using/string-subscripts.md)：結果が古い版と違う理由と、書き方。
- [自分の添字を変える `MOVE`（`CORRESPONDING` を含む）、`INITIALIZE`、`SET`](using/move-subscripts.md)：結果が古い版と違う理由、止まるもの、書き方。
- [`READ INTO`](using/read-into.md)：結果が古い版と違う理由と、書き方や設定。
- [`WRITE FROM`](using/write-from.md)、`REWRITE FROM`、`RELEASE FROM`：プログラムが拒否される、止まる、または古い版と違う数を書く理由と、書き方。
- [Micro Focus のファイル](using/files.md)：フォルダーに対する `OPEN OUTPUT` の状態と、`WRITE ADVANCING` が拒否されたときに何を書くか、`ADVANCING` のある `WRITE` とない `WRITE` が混在する帳票に何が入るか、`SORT`、`MERGE`、2 度目の `OPEN` がどの `USE` の手続きを実行するか、相対レコード 0 と `NOT OPTIONAL` のある `OPEN EXTEND` の状態、どのファイルの文で実行が終わるか、`$`、`dd_`、`EXTERNAL` がファイル名をどうマップするか。
- [Micro Focus の `RECORD DELIMITER`](using/record-delimiter.md)：プログラムが `UFI053` で止まる理由と、書き方や設定。
- [Micro Focus の副キーの抑制される値](using/sparse-keys.md)：`SUPPRESS` の動作と、プログラムが `UFI057`、`UFI058` で止まる理由。
- [RM/COBOL 向けの Micro Focus プログラムのファイル](using/rm-files.md)：`FILETYPE"21"` のときの状態、`INTEROP=RM`、`CODE-SET`、`CLOSE WITH NO REWIND`。
- [使われない値](using/unused-values.md)：`check` と `lint` の指摘が古い版と違う理由。
- [`OCCURS DEPENDING ON` のある集団項目の `INITIALIZE`](using/initialize-depending.md)：どの方言が拒否するか、ほかの方言がいくつの反復を設定するか、書き方や設定。
- [`OCCURS DEPENDING ON` のある表でプログラムが止まる場合](using/occurs-count.md)：各方言がどの回数を許すか、表を持つ集団項目の長さ、書き方や設定。
- [最大回数のない表 `OCCURS UNBOUNDED`](using/occurs-unbounded.md)：使える方言、記憶域の与え方、拒否されたときの書き方。
- [`ANY LENGTH`：長さが引数の長さになる仮引数](using/any-length.md)：使える場合、拒否されるもの、書き換え方。
- [ファイルの `SORT` や `MERGE` でプログラムが止まる場合](using/sort-files.md)：どこに書けないか、`USING` や `GIVING` のファイルのエラーで何が起きるか、書き方。
- [Micro Focus：添え字が表の外にある場合](using/table-bounds.md)：`BOUND`、`NOBOUND`、`BOUNDOPT` の働き、`SSRANGE` との順序、先へ進むようになるプログラム。
- [Java に変換したプログラムの `GO TO`](using/java-go-to.md)：古い版の Java コードが終わっていた所で、変換したプログラムが先へ進む理由。
- [`VALUE OF FILE-ID` のあるファイル](using/file-id.md)：古い版と違うファイルを開く理由と、書き方。
- [JSON と XML での `#` 付きのデータ名](using/json-names.md)：Micro Focus のプログラムが読み書きする名前が以前と違う理由と、`#` を残す方法。
- [JSON の null](using/json-null.md)：Micro Focus と IBM の `JSON GENERATE` と `JSON PARSE` が `null` をどう扱うか、`SUPPRESS` が何も残さないときに `JSON GENERATE` が何を書くか、また IBM のプログラムが `JSON-STATUS` を読むところで止まるようになった理由。
- [JSON と XML での表の出現の数](using/json-tables.md)：Micro Focus のプログラムが `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` で止まるようになった理由と、書き方。
- [GnuCOBOL で文字を数へ `MOVE` するとき](using/characters-to-numbers.md)：結果が古い版と違う理由と、プログラムが止まるとき。
- [ファイル状態](using/file-statuses.md)：Micro Focus のどのファイル状態が古い版と違うか、`OPEN` や `REWRITE` でプログラムが止まるときに何をするか。
- [レポート名を書いた `GENERATE`](using/report-totals.md)：レポートの合計が古い版と違う理由、DETAIL が二つ以上あるプログラムが拒否される理由と、書き方、二つのレポートにある同じ名前の集団の示し方。
- [自分の規則ファイル](using/rule-files.md)：Cobaltite の知らないリリース、リリースごとの規則、指令の加え方と、規則の出どころ。
- [Hitachi COBOL2002 のプログラム](using/hitachi.md)：`run`、`compile`、`java` がどう扱うか。
- [上書きするファイル](using/written-files.md)：`-o` がどのファイルを上書きするか、コマンドが書き込みを拒否したときに何をするか。
- [formatter](using/formatter.md)：レイアウトだけを変える `cobaltite format`。
- [lint](using/lint.md)：`cobaltite lint` とそのルール、コード、抑止。
- [json](using/json.md)：`check`、`lint`、`run`、`test`、`rules` の JSON 出力。

## 3. AI とインデクサーのために

- [ai-loop](ai/ai-loop.md)：AI エージェントのフィードバック ループを、サンプル プロジェクトで演習。
- [graph-export](ai/graph-export/README.md)：`cobaltite analyze` が出力する制御フローとデータフローの JSON lines。
- [corpus](ai/corpus.md)：変更を試す公開 COBOL リポジトリ。

## 4. 実行

- [semantic-rules](execution/semantic-rules.md)：コンパイラごとの違いを記述する規則ファイル。
- [cics](execution/cics.md)：`EXEC CICS` を持つプログラムを CICS なしで実行。
- [dli](execution/dli.md)：IMS の DL/I を持つプログラムを IMS なしで実行。
- [communication](execution/communication.md)：COBOL 85 の通信モジュール。
- [precompilers](execution/precompilers.md)：プリコンパイラ、コンパイラ、方言、データベース、サブシステム。
- [mfunit](execution/mfunit.md)：`cobaltite test` による Micro Focus の単体テスト。
- [coverage](execution/coverage.md)：実行のカバレッジとそのレポート。
- [performance](execution/performance.md)：速度とメモリーの測定。

## 5. 変換とコンパイル

- [java](translation/java.md)：COBOL の Java への変換。
- [native](translation/native.md)：LLVM によるネイティブ プログラム（`cobaltite compile`）。

## 6. 方言と互換性

- [compatibility](dialects/compatibility/README.md)：方言とバージョンごとのサポート範囲。
- [compatibility-notes](dialects/compatibility-notes/README.md)：バージョンの表の個々のセルの理由と出典（注ごと）。
- [dialect-versions](dialects/dialect-versions.md)：方言のバージョンの仕組みと出所。
- [dialect-history](dialects/dialect-history.md)：各コンパイラとバージョンがいつ出たか。
- [syntax-diagrams](dialects/syntax-diagrams.md)：書き写した言語リファレンスの構文図。
- [gnucobol-layout](dialects/gnucobol-layout.md)：GnuCOBOL 3.2 のレコード配置。
- [typedef](dialects/typedef.md)：`TYPEDEF` と `SAME AS`。

## 7. 根拠と進み具合

- [evidence](evidence/README.md)：マニュアルやページを探した記録。
- [unspecified-behaviour](unspecified-behaviour.md)：マニュアルが定めていない動作を Cobaltite がどう扱うか：拒否、測定値、保証なしの受け入れ。
- [design](../../design/README.md)：各部分の内部の働きと、そのケースの表（英語のみ）。
- 残りの作業は文書ではなく、メンテナーの作業台帳にあります。

## 翻訳

`docs/zh` と `docs/ja` の翻訳は英語版に従い、正式なのは英語版です。翻訳は英語版と同じコミットで変更します。`docs/evidence` と `docs/unspecified-inventory.tsv` は英語版だけを更新し、`docs/zh` と `docs/ja` にある根拠の写しは更新しません。

英語版が変わったら、翻訳を次のように更新します。

- 英語のファイルの差分を翻訳する。
- コードブロック、表、見出しの数は英語版と同じに保つ。
- 相対リンクとアンカーをすべて確かめる（GitHub のアンカーは CJK の文字を残し、句読点を落とす）。
- 中国語や日本語の段落の中では改行しない。GitHub は改行を空白として表示するため。
- 中国語や日本語の文字とラテン文字、数字、インラインコードの間には半角スペースを入れる（`Micro Focus の画面`、`Micro Focus 的屏幕`、`3 つ`）。全角の句読点の隣には入れない。
