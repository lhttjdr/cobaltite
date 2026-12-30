# Micro Focus と GnuCOBOL の画面

[English](../../../dialects/compatibility/screens.md) · [简体中文](../../../zh/dialects/compatibility/screens.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/screens.md`](../../../dialects/compatibility/screens.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

## Micro Focus の画面

画面に対する `ACCEPT` と `DISPLAY`、`SCREEN SECTION`、`CONSOLE IS CRT`、`CURSOR`、`CRT STATUS` は、`--dialect MF` で Visual COBOL 8.0 のマニュアルに従って実行されます。端末がない場合は、入力の記述に[キー](../../using/input/README.md#キー)が必要です。このいずれもコンパイラとは比較していません。コンパイルされたプログラム（`cobaltite compile`）もこれを実行します。

サポートしているもの：`AT` と `(line, column)` による位置、複数のフィールドとしての集団、何かを消去する表意定数、色、および下記のものを除く `WITH` の後のオプション。番号で呼び出されるルーチンのうち、あるのは機能 1 の `X"AF"` だけで、これはファンクションキーを有効にします。最初は無効なので、`ACCEPT` はそれらを拒否します。

`BACK` と `FORE`（あるプログラムの `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7` のようなもの）は構文解析されますが、厳格モードはどの方言についても報告し、`run` は拒否します：どのマニュアルにもないからです。指令 `MS` の `ACCEPT` と `DISPLAY` のページ（HRLHLHDMSO01U908 から U911。Visual COBOL と Enterprise Developer 3.0 から 11.0 で同じ）には `BACKGROUND-COLOR` と `FOREGROUND-COLOR` しかなく、予約語の表には ACUCOBOL-GT の `GO-BACK` しかありません。Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 にはどちらの語もなく、`MS` の構文はここにない本（Net Express 3.0 の lrasyn にある「Language Reference – Additional Topics」）に任せています。`BCOLOR` と `FCOLOR` も構文ではありません：`CONTROL` 句の項目の値の中の語で、プログラムの実行時に読まれます（HRLHLHPDF509）。

マニュアルが示していないもので、ここに書いたとおりに扱うもの：

| 問題 | 扱い |
| --- | --- |
| 指定がない場合の `PROMPT` の文字 | 空白 |
| 何かを消去するだけの `DISPLAY` が終わる位置 | 開始した位置 |
| `TO` だけを持つ画面項目の `DISPLAY` | 表示しない |
| 画面を使っている間のコンソールに対する `DISPLAY` と `ACCEPT` | 同じ画面上で、カーソルの位置から続ける |

次のものは、何をするかわからないため拒否されます：

- 行のない位置、または桁のない位置。
- `DISPLAY` の中の `SIZE` 付きの `SPACE`：それでも画面の残りを消去するかどうか。
- `CONTROL` の項目の中の、そのどの語でもないテキスト（HRLHLHPDF509 は何らかの語でなければならないとしか述べていない）、および色の前の `NO`。
- `CURSOR` の位置がどのフィールドにもないときにカーソルを置く場所：Language Reference（Visual COBOL 11.0 の HRLHLHPDF205、Server Express 2.0 の lrpdf2）ではその後の次のフィールド、なければ最初のフィールド、"Adis" の本（Visual COBOL 11.0 の BKCICIADISS018、Object COBOL 4.1 の uiadis）では最初のフィールドの先頭です。
- 最後のフィールドから先に進んで終わった `ACCEPT`（`AUTO` など）の後の `CRT STATUS`：Language Reference は文字の 1（"PIC 9 DISPLAY"）、"Adis" の本は数値の 1 としています（BKCICIADISS031、032）。
- 32 未満の文字の `DISPLAY`（何かを消去するものを除く）："Adis" の本では、そのコードの文字を表示します。たとえば 7 はひし形で、"or in some environments a space" です（BKCICIADISS011）。

これらの拒否と、下のウィンドウ構文と Adis のバッファーの拒否は、どれも「マニュアルが決めていない動作」の登録表の点で、`USC003` から `USC046` と、`USC048` から `USC054` です（[unspecified-behaviour.md](../../unspecified-behaviour.md)）。メッセージは元の文を保ち、コードと調べた場所を加えます。下の `USC051` から `USC054` を除き、どれにも測定元も記録された選択もないので、`[unspecified]` や `--unspecified` のどのレベルでも受け入れません。`USC053` と `USC054` は既定で警告付きで続行します（テストは `crates/cobaltite-interp/tests/unspecified_screens.rs` と `crates/cobaltite-rules/tests/unspecified_screens.rs`）。

この 2 つの食い違いは、バージョンの間ではなく、同じバージョンの中にあります。Object COBOL 4.1 と Server Express 4.0 SP2 では、それぞれ同じバージョンの Language Reference（lrpdf2）と "Adis" の本（uiadis）の間で食い違っており、Visual COBOL 8.0 と 11.0（HRLHLHPDF205 と BKCICIADISS018、032）も同じです。Visual COBOL と Enterprise Developer 3.0 から 11.0、Net Express 3.0 から 4.0、Server Express 2.0 と 2.2 SP1 の Language Reference は同じことを書いています。microfocus.com の Visual COBOL 2.3 から 5.0 の英語ページもこれらと一致します。2026-12-17 に "Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" と "Micro Focus "CURSOR IS" ACCEPT position "does not correspond" input field "next such field" Adis "first field"" で検索しましたが、どちらかを決めるページは見つかりませんでした。

"Adis" の本（Visual COBOL 11.0、BKCICIADISS001 から 067）はさらに次のことを述べています：数字編集フィールドの打ち込めない文字の上にある `CURSOR` の位置は、その後の打ち込める次の文字へ、なければ最初のフィールドへ進みます（BKCICIADISS018）。固定形式で数値を打ち込む例は、ランタイムのテストになっています。

"Adis" の本は、さらに 4 つの点で `run` の動作と一致しており、テストで固定しています（`crates/cobaltite-interp/tests/screens.rs`）：

- `SCREEN SECTION` の項目には作業領域があります。データからそこへ転記するのは `DISPLAY` だけ、そこから転記するのは `ACCEPT` だけなので、間に `DISPLAY` のない 2 回目の `ACCEPT` は、1 回目が残した内容から始まります（BKCICIADISS017）。
- グループの各基本項目はそれぞれ 1 つのフィールドで、`FILLER` は位置を占めるだけです。画面のその位置にある内容は変わりません（BKCICIADISS013、015）。
- `AT` の位置が画面の外にあると、画面は 1 行上にスクロールします。グループのうち画面を超える行は失われます（BKCICIADISS021）。
- 項目は画面上でバイト数と同じ桁数を占め（EUC などの DBCS エンコーディングで、記憶域と表示のサイズが異なる文字を除く）、2 進項目は格納されたバイトのまま表示されます（`9(4) COMP` は 2 桁）。`COMP"UNPACKED"` を指定した `COMP` 項目の画面への `DISPLAY` は拒否します（HRLHLHPDF80D）。数字を先に `USAGE DISPLAY` に変換するのは ANSI の `DISPLAY` だけです（BKCICIADISS008、009）。

ほかのキーは Adis のキーの既定の機能を持ちます（Enterprise Developer 7.0 の BKCICIADISS043。版による違いはありません）。`run` でもコンパイルしたプログラムでも同じです。各キーの働きと、以前の Cobaltite と結果が違うもの：[利用ガイド](../../using/screens.md#キーでカーソルがどこへ行くか)。ケースは [design/cases/screens.tsv](../../../../design/cases/screens.tsv)。Java には画面がありません。

- Up と Down は桁を保ち、Backtab はまずフィールドの先頭へ、Home はすぐに最初のフィールドへ、End は行の終わり、フィールドの終わり、最後のフィールドの順に行きます。Undo は、カーソルが入ってきたときのフィールドまたは行の内容に戻します。
- 複数行にわたるフィールドの各行は、End、Undo と消去のキーにとって一つのフィールドです（Server Express 4.0 SP2 の uiadis、General Data Entry）。
- 打つキーはシステムによって違います（Windows は BKCICIADISS042、UNIX は uiadis）：挿入モードは Windows では Insert、UNIX では Ctrl+T で、UNIX の Insert は読み飛ばします。
- ページが述べていないところの読み方。どれも実行の後に警告を一つ出し、`refuse` では拒否します：`PROMPT` があるとき、途中まで入ったフィールドでキーが行ける最後の場所は文字列の後ろ、最初のプロンプト文字のところです（`USC053`）。Undo の後のカーソルは、フィールドまたは行に入ってきた場所にあります（`USC054`）。
- まだなくて読み飛ばすもの：Terminate program（Ctrl+K）、Change case（Ctrl+F）、Retype character（Ctrl+Y、UNIX では Ctrl+R）、Insert character（Ctrl+O、UNIX では Insert と Ctrl+V）、Restore character（Ctrl+R、UNIX では Ctrl+U）、Clear to end of screen と Clear screen（Ctrl+End と Ctrl+Home、UNIX では Ctrl+D と Ctrl+E）、Start of field（UNIX の Ctrl+W）、UNIX で Backtab と End になる Ctrl+L と Ctrl+O。`X"AF"` でキーに別の機能を与えることはできません。

Backspace と Delete は、ページの記述どおり Adis の復元バッファーとオーバーフロー バッファーを後入れ先出しで使います（Server Express 4.0 SP2 の `uikeyc` の Standard Adis Key Functions にある Backspace Character、Delete Character、Insert Single Character と各クリア機能、Visual COBOL 11.0 BKCICIADISS043 の機能 14）。各規則はテストで固定しています（`crates/cobaltite-runtime/src/screen.rs`、`crates/cobaltite-interp/tests/screens.rs`）。

- 復元バッファー：上書き入力、Delete（数値では除く）、Clear to End of Field、Clear Field が文字を入れます。置換モードの Backspace は最後に入った文字を戻します。バッファーが空ならスペース、数値ならゼロです。
- 上書き入力が文字を入れるのは、ADISCTRL のオプション "Auto-restore during backspace in replacement editing mode" のデフォルトが "previously overtyped characters" を復元するからです（BKCICIADCFS023）。スペースを入れるオプション 2 は使えません：`run` は ADISCTRL ファイルを読みません。
- オーバーフロー バッファー：Insert Single Character でフィールドの末尾から押し出された文字が入ります。両モードの Delete と挿入モードの Backspace は、フィールドの残りを左へ詰め、末尾をここから埋めます。
- ゼロ抑制のない数値は文字と同じように編集します。"Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"（Server Express 4.0 SP2 の `uiadis`）だからです。Backspace は小数点の左でも復元バッファーの最後の数字を戻し、数字だけを消すクリアはその数字を入れます。
- ページが述べていないところの読み方：バッファーに大きさの上限はありません。挿入モードで打ち込んで押し出された文字も、Insert Single Character キーと同じくオーバーフロー バッファーに入れます。1 文字が複数の文字を上書きしたとき（2 バイトの文字が 1 バイトの文字 2 つを上書き）は、それらを 1 つとして入れ、Backspace はまとめて戻します。戻す先よりバイト数の多いものは後ろのスペース（フィールドの末尾では前のスペース）を使い、スペースがなければ収まらないので、"not valid for the field" の文字と同じくスペースを入れます。Undo はバッファーを変えません。再入力用のバッファーは持ちません。Retype Character の機能を持つキーがないからです。
- サポートしないもの（別のフィールドへの移動や `ACCEPT` の終了でバッファーが空になるかをページは述べておらず、空にすると書かれているのは Clear Screen だけ）：カーソルがそのフィールドに入る前にバッファーに入った文字を Backspace や Delete が取り出すとき、また前の `ACCEPT` が文字を残した後に空のバッファーに当たるとき。どちらの読み方でもスペースになるなら実行します。
- ゼロ抑制のある数値でサポートしないもの：小数点の左での Backspace（そこで数字を打った直後を除く。ページは "slightly different" とだけ述べる）；数値を 1 桁長くした数字を別の位置で取り戻すこと。すべての数値でサポートしないもの：クリアが数字以外も取ったとき、またはゼロ抑制のある数値から取ったときに、それを取り戻すこと。
- 検索の記録：[evidence.md](../../evidence/micro-focus.md#mf-backspace-replace-mode)。

`ACCEPT` の `TIME-OUT AFTER` は実行します（[ガイド](../../using/screens.md)、Enterprise Developer 2.1 の HRLHLHPDF801、検索の記録：[evidence.md](../../../evidence/micro-focus.md#mf-accept-time-out)）：

- 時間は `ACCEPT` の開始から数え、キーを打っている間も進みます。時間が来ると `ON EXCEPTION` または `ON ESCAPE` を実行し、項目には打たれたものが入ります。
- 機能 1 の `X"AF"` は、`"6"` と番号 14 または 15 で、10 分の 1 秒と文字ごとの計り直しを設定します（Server Express 4.0 SP2 の uiadis）。ADISCTRL ファイルのオプション 32 と 33 は読みません。
- ページが決めていないので拒否するもの：時間を与える句が二つ（`USC048`）、時間切れのときの `CRT STATUS`（`USC049`）、文字ごとに計り直すときの、文字を入れないキー（`USC050`）。
- 画面の句が一つでもあれば `ACCEPT` は形式 5 です。`CONSOLE IS CRT` がなく `TIME-OUT` だけのときも、ページの例のとおり同じです。厳密モードは `WITH` のない書き方を受け入れますが、`AFTER` のない書き方は受け入れません。

`SCREEN SECTION` の集団項目に書いた句は、集団の中でその句を書ける項目に効きます。文が中の一つの項目だけを指定するときも同じで、同じ句が複数あれば最も内側のものが効きます（HRLHLHPDF501、[利用ガイド](../../using/other-results.md#画面の集団項目の句)、ケース DAT-690 から DAT-727）。

- `BLANK WHEN ZERO` は `S` のない数字項目と数字編集項目に（HRLHLHPDF506）、`JUSTIFIED` は英数字項目と英字項目に効きます（HRLHLHPDF50G）。`BLANK SCREEN` は、どの記述項にあっても、`CONTROL` の項目の語であっても、何かを表示する前に画面を一度消去します（HRLHLHPDF505、HRLHLHPDF509）。
- カーソルがフィールドにある間、`BLANK WHEN ZERO` は働かず、ゼロを表示します（HRLHLHPDF506）。
- 集団項目で既定で拒否するもの：`BELL`、`ERASE`、`BLANK LINE`（`USC051`）と `SIGN`（`USC052`）。それぞれのページは基本項目にだけ許し、HRLHLHPDF501 と合いません。`unguaranteed` は前の三つを集団の表示のときに一度実行し、`SIGN` を無視します。

次のものはまだ実装していません：`ACCEPT` と `SCREEN SECTION` の中の `SIZE`；`CONTROL` の項目の中の `PROTECT`、`GRID`、`LEFTLINE`、`OVERLINE`、`TAB`、`ECHO`；`SCREEN SECTION` の中の `OCCURS` と `GLOBAL`；`USING` または `FROM` を伴う `SECURE`；`SEPARATE` でない符号付きの数値；文の中で画面項目の後に置かれたオプション；入れ子プログラムを囲むプログラムの画面。

ACUCOBOL-GT のウィンドウ構文（Micro Focus では指令 `PREPROCESS"window1"` があるときに使えます。Visual COBOL 11.0 の書籍 "ACUCOBOL-GT window syntax"、BKUIUIWNSY、および Server Express 4.0 SP2 の uiwnsy）は解析されます：`DISPLAY WINDOW`、`DISPLAY LINE`、`DISPLAY BOX` とその任意の順の指定、`CLOSE WINDOW`、`ACCEPT` の `BEFORE TIME`（BKUIUIWNSY01IMG から 03IMG、BKUIUIWNSYS003F001 から F003）。この指令は BOX、BOXED、CENTERED、POP-UP、SCROLL、SHADOW、WINDOW、WRAP を予約し、`ENDP` の前に COLOR をプリプロセッサに渡すと COLOR も予約します（BKUIUIWNSYS002、004）。プリプロセッサへの指令のうち COLOR と NOERRQ は受け付け、AUTOCLOSE は未対応として拒否します。そのページによれば、このとき `EXIT PROGRAM` がウィンドウ サブシステムを終え、次のウィンドウの文がそれを再び初期化して背景画面と内容を再表示します（BKUIUIWNSYS004）が、Cobaltite はまだこれを行いません。この構文は Micro Focus だけのものなので、ほかの方言の `FLAG` は `DISPLAY WINDOW`、`LINE`、`BOX` を報告します。ページにはアイコンがありません。

次のものを実行します（BKUIUIWNSYS003F001 から F003、uiwnsy）：

- `LINE`、`COLUMN`、`SIZE`、`LINES`、`ERASE`、`REVERSED`、`POP-UP AREA` のある `DISPLAY WINDOW`。指定がない、ゼロ、または画面の外にある位置は、一番上の行または最初の桁になります。指定がないかゼロの大きさは画面の端までです。`REVERSED` はウィンドウの前景色と背景色を入れ替え、`ERASE` を含みます。`POP-UP AREA` の項目には "system information" が入ります。ここではウィンドウの番号を 10 桁で入れます。`TITLE` は `BOXED` がなければ何もせず、`NO SCROLL` と `NO WRAP` は注記にすぎません。
- `DISPLAY WINDOW` の色はウィンドウの色です：`ERASE` はその色でウィンドウを消去し、ウィンドウの中の `ACCEPT` と `DISPLAY` は色を指定しないときその色を使います。`HIGHLIGHT` または `LOWLIGHT` の輝度も同じです。ウィンドウが指定しないものは現行のウィンドウから受け継ぎます。Micro Focus のページにはこれらの指定がありますが、その働きは書かれていないので、ACUCOBOL-GT 8.1.3 の Reference Manual に従います（6-148、6-149 ページ；テスト `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`）。
  - `FOREGROUND-COLOR` と `BACKGROUND-COLOR` は 0 から 7 です（BKUIUIWNSYS003F003）。
  - 色を指定せず、色を指定したウィンドウの中にもないウィンドウは、画面と同じく、そこにある色をそのままにします。
- `REVERSED` は、ウィンドウの中のすべての `ACCEPT` と `DISPLAY` の色を入れ替えます。文が指定した色も入れ替えます。"affects every ACCEPT and DISPLAY statement in the new window" だからです（BKUIUIWNSYS003F003、uiwnsy；6-148 ページ；テスト `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`）。
- COLOR をプリプロセッサに渡したときの `WITH COLOR` は、BKUIUIWNSYS003F003 の表のとおりです（テスト `window_with_color_bkuiuiwnsys003f003`）：
  - 前景は黒 1 から白 8、背景は黒 32 から茶 224、低輝度 2048、高輝度 4096；
  - 0 は "the default system attribute"：前景は白、背景は黒です。"The default run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo database" だからです（Server Express 4.0 SP2 の uidatt。ここには terminfo データベースはありません）。Micro Focus のこのページは、指定のない色を現行のウィンドウの色とする ACUCOBOL-GT のマニュアル（6-26 ページ、規則 3）より優先します；
  - `FOREGROUND-COLOR` または `BACKGROUND-COLOR` があれば、ページのとおりその色は無視し、輝度は使います。
- `CLOSE WINDOW`：ウィンドウの下にあったものをもう一度表示し、そのウィンドウを作ったときに現行だったウィンドウが再び現行になります。開いているどのウィンドウも入れていない内容の項目はエラーです。ページはそのとき "undefined results" としているためです。
- 現行のウィンドウの中の位置付きの `ACCEPT` と `DISPLAY` は、ウィンドウの隅から数え、ウィンドウの中に収まります。ウィンドウは "a virtual terminal screen" だからです：テキストはウィンドウの次の行に続き、ウィンドウに入らない部分は捨てられます。`DISPLAY SPACES UPON CRT` はウィンドウを空白にし、見た目は変えません。コンソールに対する位置なしの `ACCEPT` と `DISPLAY` はウィンドウの中には入りません。
- 100 分の 1 秒単位の `BEFORE TIME`：時間内に何も打たれなければ `ACCEPT` は終わり、最初の文字で時間の計測は止まります。端末があるときだけです。

次のものは拒否します。ページが何が起こるかを述べていないためです：

- `DISPLAY LINE`、`DISPLAY BOX`、`BOXED`、`SHADOW`：どの文字で描くか（"the line-drawing set of the terminal"、または "equivalent ASCII characters"）。ACUCOBOL-GT 8.1.3 のマニュアルも、これを端末と自身のランタイムの設定 DOS_BOX_CHARS と SHADOW-STYLE に任せています。検索記録は [evidence.md](../../evidence/micro-focus.md#acu-window-characters)。
- `REVERSED` のあるウィンドウの中：`REVERSE-VIDEO`。色を入れ替え直すかどうかを示すページがないためです。文またはウィンドウの `HIGHLIGHT`、`LOWLIGHT`、8 以上の色。色を入れ替えるとき輝度が前景についていくかどうかを示すページがないためです（BKUIUIWNSYS003F003；ACUCOBOL-GT 8.1.3、6-148 ページ）。
- `WITH COLOR` の中（BKUIUIWNSYS003F003、uiwnsy）：反転表示 1024（ウィンドウを消去もする `REVERSED` と同じかどうか）、下線 8192 と点滅 16384（ウィンドウに何をするか）、そして白の背景です。ページはほかの背景が 32 ずつ増えるのに 25 とし、ACUCOBOL-GT 8.1.3 のマニュアルは 256 としています（6-25 ページ）。表の値の和でない値はエラーです。
- 画面の端を越えるウィンドウ：ページは "extends off the screen" としか述べていません。
- ウィンドウの中で：位置なしの `ACCEPT` または `DISPLAY`（その項目は "do not appear in the windows"）、`CURSOR`（ウィンドウの隅から数えるかどうか）、ウィンドウの最後の行より下の位置（ウィンドウが上がるのか画面が上がるのか）。
- ウィンドウを作った後の、`DISPLAY SPACES UPON CRT` 以外の消去：`BLANK`、`ERASE`、`ALL X"01"`、`ALL X"02"`、位置を指定した `SPACE`。
- 最後に開いたものではないウィンドウの `CLOSE WINDOW`：ページはその後どのウィンドウが現行になるかは述べていますが、その後に作られたウィンドウの何が表示されるかは述べていません。
- `ON EXCEPTION` または `CRT STATUS` のある `BEFORE TIME`（時間切れでの終了が例外かどうか、どの状態になるか）、入力の記述にキーがあるときの `BEFORE TIME`、時間内に打たれた文字でないキー。

指令のどこかで `PREPROCESS"window1"` が成り立っていれば、厳密モードはソースを読むときにウィンドウ構文の制限を検査します（BKUIUIWNSYS004、uiwnsy。テストは `crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_window1_*_bkuiuiwnsys004`）：

- `DISPLAY WINDOW`、`DISPLAY BOX`、`DISPLAY LINE`、`CLOSE WINDOW`、`EXIT PROGRAM` はそれぞれ単独の行に置く：その文のどの行にも、ほかの文、段落名、その他のテキストを置けません。ページが "any line which includes a windowing statement" で継続されるリテラルに触れているので、複数行にわたってもかまいません。後ろの終止符はその他のテキストに数えません。
- これらの文の行末を越えて英数字リテラルを継続しない。
- 固定形式のみ：自由形式と可変形式は、最初の語で 1 回だけ報告します。
- カラム 73 は "must not be used"。書かれたとおりに扱い、カラム 73 以降の空白以外の文字はすべて報告します。識別領域の一連番号も同じです。
- 前処理の有無にかかわらず、`COPY REPLACING` も `REPLACE` も使わない。
- ANS85 は "is implied" で、設定解除してはいけません：`NOANS85`、または `DIALECT"OSVS"` のようにそれを設定する指令は、それとウィンドウ構文がともに成り立つようになった指令で報告します。ソースの外の指令が両方を設定するときは、最初の語で報告します。

## GnuCOBOL の画面

`--dialect GC` では、画面に対する `ACCEPT` と `DISPLAY` および `SCREEN SECTION` が、cobc 3.2 が curses と既定の構成で行うのと同じように実行されます。このいずれもマニュアルによるものではありません：400 を超える小さなプログラムを cobc でコンパイルし、25 行 80 桁の端末で実行して、キーを打ち込みました。[tools/screens](../../../../tools/screens/README.md) に、それらのプログラム、ドライバ、および観察したものがあります：キーのまとまりごとの画面の内容と色、カーソル、ベル、そしてその後の項目、`CRT STATUS`、`CURSOR` です。端末なしのテストが同じプログラムを実行して比較し、各プログラムは同じ動作をするか拒否されるかのどちらかです：大半が同じ動作をし、少数は `COB_SCREEN_ESC` のような環境の設定に依存しますが、それは読み込みません。`GC+IBM` と `GC+MF` では拒否されます。cobc は `-std=ibm` と `-std=mf` では別のものを表示するためです。コンパイルされたプログラムもこれを実行します。

- 端末の Ctrl+Home、Ctrl+End、Ctrl+T はベルを鳴らし、`TIMEOUT` の時間を計り直すだけです。cobc 3.2 と同じです（ケース `w01a` から `w02c`、`timeout-keys.out`）。挿入モードのキーはどのシステムでも Insert です。

サポートしているもの：

- `AT`、`LINE`、`COLUMN` での `DISPLAY`。`HIGHLIGHT`、`LOWLIGHT`、`REVERSE-VIDEO`、`UNDERLINE`、`BLINK`、`BELL`、`ERASE EOL` と `EOS`、`BLANK LINE` と `SCREEN`、および色を伴うもの。複数のオペランドは順に並べて表示されます。
- 位置を指定した項目の `ACCEPT`。英数字、英数字編集、またはゾーン 10 進と数字編集の項目で、`UPDATE`、`PROMPT`、`SECURE`、`NO ECHO`、`AUTO`、`REQUIRED`、`FULL`、`TAB`、定数付きの `SIZE`、`TIMEOUT`、`ON EXCEPTION` を伴うもの。
- `USING`、`FROM`、`TO`、`VALUE`、`PLUS` 付きの `LINE` と `COLUMN`、同じオプション、集団を持つ `SCREEN SECTION`、およびフィールド間を移動するキー：Tab、BackTab、Up、Down、Home、End。
- 4 桁の `CRT STATUS`（数値として、または 3 バイトで）、`CURSOR`、`ACCEPT FROM ESCAPE KEY`、ファンクションキー F1 から F24、`CONSOLE IS CRT`、および画面を使っている間の位置指定のない `DISPLAY` と `ACCEPT`。

cobc がそこで行い、こちらでも同じようにしていること：

| 問題 | 動作 |
| --- | --- |
| 画面上にない行または桁 | 前のものが終わった位置 |
| `COLUMN` のない `LINE`、または `LINE` のない `COLUMN` | 1 桁目、または 1 行目 |
| 行または桁が 0 | 最後の `DISPLAY` または最後の `ACCEPT` が終わった位置から数える：それぞれ別に持つ |
| 画面を使っている間の位置指定のない `DISPLAY` | 1 行目の 1 桁目；`NO ADVANCING` がなければカーソルは次の行へ移る |
| 色 8 から 15、およびそれより大きい色 | 8 から 15 は、前景では `HIGHLIGHT` 付き、背景では `BLINK` 付きの 0 から 7；それより大きいものは色なし |
| `ERASE` と `BLANK` の色 | その文の色；一つの `DISPLAY` が前の `DISPLAY` から色を引き継ぐことはない |
| 受け付ける画面のフィールド中の空白 | `_` として表示される。ただし打ち込まれた空白は除く |
| フィールドが `REQUIRED` で空のとき、`FULL` で満たされていないとき、または数値が有効でないときの Enter | ベルが鳴り、カーソルはそのまま |
| `CRT STATUS` | 0000；F1 から F12 は 1001 から 1012、Shift 付きは 1013 以降；Tab と BackTab が端に達したときは 2007 と 2008；画面にフィールドがなければ 8000；`TIMEOUT` の後は 8001 |
| 画面のフィールド中の数値 | 数字を、空白を除いて整数として扱う；カーソルがフィールドを離れると格納された形で再表示される |
| `BEFORE TIME` | `TIMEOUT` と同じ。単位は秒 |
| 符号なし整数の `UPDATE` と `SIZE` | フィールドは `SIZE` 桁：表示された数値を、切り詰めるか後ろに空白を補う |
| 符号なし整数の `SECURE`、`NO ECHO`、`UPPER`、`LOWER` | すべての桁に `*`、何も表示しない、変化なし |
| `BELL` | それを持つ項目ごとに 1 回；フィールドが 1 つの受け付ける画面では、そのフィールドは 2 回 |
| 受け付ける画面での `BLANK` と `ERASE` | `BLANK SCREEN` は画面を消去し、`BLANK LINE`、`ERASE EOL`、`ERASE EOS` は何もしない |
| 数値の中での Backspace と Delete | 残りが左へ詰まり、末尾に 0 が入る |
| 最初のフィールドの先頭での Left、最後のフィールドの末尾での Right | 最後のフィールドの末尾へ、または最初のフィールドの先頭へ |

最後の 7 行は、[どのマニュアルも定めない動作](../../unspecified-behaviour.md)の一覧にある GnuCOBOL の行のために測りました（ケース `u01a` から `u28e`）。

次のものは拒否され、それぞれメッセージに理由が示されます：

- cobc が受け付けないもの、またはクラッシュするもの：`ACCEPT` 文の句としての `ERASE` と `BLANK`（`SCREEN SECTION` の中のものは上の表）、`SCREEN SECTION` の中の `PROMPT`、`UPPER`、`LOWER`、`DISPLAY` の中での `SCREEN SECTION` の項目に対するオプション、位置指定はないがオプションを持つ `ACCEPT`。
- cobc が別の場所に置くもの：画面上にない位置での `ACCEPT`、その行の中で終わらないフィールド、フィールドの内側を指す `CURSOR`、`ACCEPT` の `ON EXCEPTION` の後の `ACCEPT` または `DISPLAY`。
- Esc。curses はその後に続くものがあるか待ち、次のキーと一緒に受け取るためです。
- 測定した範囲を超えるものに依存するもの：受け付ける画面での、英数字以外または数字だけでない PICTURE、空白を含む数値の中での Backspace と Delete、数値への挿入、最初に打ち込まれない符号、画面のフィールドに空白が打ち込まれた後の Backspace、Delete、挿入、`ZERO-FILL`、`RIGHT-JUSTIFY`、`GRID`、`SCROLL`、`CONTROL`、`SCREEN SECTION` の中の `OCCURS` と `SIZE`、そこでの `NO UPDATE` と `NO ECHO`、フィールドがないか複数ある受け付ける画面での `BELL`、`UPDATE` 付きの `BLANK WHEN ZERO`、`ACCEPT OMITTED`、`ACCEPT FROM CRT`、印字可能な ASCII 以外の文字、および 2 進数とパック 10 進数のバイト。

端末がない場合は、入力の記述に[キー](../../using/input/README.md#キー)が必要であり、その場合 `TIMEOUT` は拒否されます。
