# バージョンの表の注

[English](../compatibility-notes.md) · [简体中文](../zh/compatibility-notes.md) · 日本語

バージョンの表の個々のセルの理由と出典を、注の番号ごとにまとめています。

関連：[compatibility](compatibility.md) · [evidence](evidence.md) · [dialect-versions](dialect-versions.md) · [文書の目次](README.md#文書の目次)

[compatibility.md](compatibility.md#方言とバージョン) の表の注の詳細です。注を短くするためにここへ移しました。

<a id="note-2"></a>

## 注 2：Micro Focus のレベルとバージョン

番号は指令 `MFLEVEL`（11.0 からは `LANGLEVEL`）のレベルです：10 は COBOL 3.2、11 は Net Express 3.0、12 は Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1、13 から 18 は Net Express 5.1 WrapPack 2 から Visual COBOL と Enterprise Developer 2.2 Update 2、19 はその 3.0 と 4.0、20 は 5.0、21 は 6.0 と 7.0、22 は 8.0 と 9.0、23 は 10.0、24 は 11.0 です（2.2 Update 2 と 11.0 の HRCDRHCDIR4E）。Server Express 2.0、2.2 SP1 と Net Express 3.1 は、予約語の表の最高のレベルである 11 です。自分の表を持つ製品はそれぞれ一つのバージョン（`MF:NE4.0`）で、製品のあるレベルはその最新の製品を指します（`MF:12` は `MF:NE5.1`）。製品のないレベル（`MF:5` など）は最も近い製品の表を使います。すべて [dialect-versions.md](dialect-versions.md) にあります。12.0 は新しいレベルを加えていません（Cumulative Changes 12.0）。

<a id="micro-focus-diagrams"></a>

## Micro Focus：言語リファレンスと構文図

Micro Focus では、文法はここにある言語リファレンス（最後の列を参照）のうち読んだ部分に従っています。アイコン付きの 586 の方言の枠と、文法が引用している規則です。3.0 から 11.0 はすべての構文図を文法と突き合わせた（下記）ので、その構文はマニュアルによります。3.0 より前は「一部」のままです。これらの行の欄が ◐ である理由は注 ⁴ から ⁶ にあります。

3.0 から 11.0 には足りない本はありません。日本語の言語リファレンスが全部あります。12.0 には英語の言語リファレンスがあります（`visual-cobol-12.0-en`、935 トピック）。

2026-12-19 に確認した 3.0 より前の言語リファレンス。どの版でも構文図は GIF 画像かスキャンで、3.0 以降のようなテキストではなく、仕様への書き写しもまだありません：

- `MF:1`：LEVEL II COBOL、言語リファレンスのスキャン 2 冊（`level-ii-cobol/`：1984 年 2 月、1985 年 5 月）。図の OCR テキストは崩れています。
- `MF:2` から `MF:9`：言語リファレンスはここにも、調べたアーカイブにもありません（`reference/` の README を参照）。あるのはレベル 1 から 10 の予約語だけで、HP MPE/iX 5.0 向けに再版された COBOL for UNIX の言語リファレンス（`cobol-for-unix-hp-mpeix-5.0/`、数ページ）によります。
- `MF:OC4.1`（レベル 10）：`object-cobol-4.1/` に言語リファレンスの各章（37 ページ）と、520 枚の図のうち 210 枚；`object-cobol-developer-suite-4.1.40/` 27 ページ、521 枚のうち 134 枚；`object-cobol-4.1.20-unix/` 18 ページ、315 枚のうち 1 枚；`object-cobol-developer-suite-4.2/` 7 ページ。
- `MF:NE3.0`、`MF:NE3.1`、`MF:SX2.0`、`MF:SX2.2`（レベル 11）：`net-express-3.0/` 27 ページ、525 枚の図はどれもなし；`net-express-3.1/` 28 ページ、389 枚のうち 50 枚；`server-express-2.0/` 28 ページ、390 枚のうち 68 枚；`server-express-2.2-sp1/` 27 ページ、389 枚はどれもなし；`server-express-2.2-ja/` 言語リファレンス全体（118 ページ、544 枚の図）。
- `MF:NE4.0`、`MF:NE5.0`、`MF:NE5.1`、`MF:SX4.0SP1`、`MF:SX4.0SP2`、`MF:SX5.0`（レベル 12）：`net-express-4.0/` 26 ページ、378 枚の図のうち 3 枚；`net-express-5.0/` 418 ページ、図はなし；`net-express-5.0-ja/lrpubb.pdf`（日本語、222 ページ）；`net-express-5.1-wp1/` 言語リファレンス全体（832 ページ、図は Rocket のサイトへのリンク）；`server-express-4.0-sp1/` 言語リファレンス全体（395 ページ）、ページが参照する構文図はすべてあり；`server-express-4.0-sp1-ja/` 日本語の全体（119 ページ、432 枚の図、うち 9 枚なし）；`server-express-4.0-sp2/` 英語と日本語（`classic/lr…`）；`server-express-5.0/` 406 ページ、454 枚の図のうち 3 枚；`server-express-5.0-ja/` と `server-express-5.1-ja/` は日本語の全体（各 287 ページ、512 枚の図）；`server-express-5.1-wp2/` 言語リファレンス全体（832 ページ、図はリンク）。
- `MF:SX1.0`（そのレベルを述べた資料はここにありません）：`server-express-1.0/` に言語リファレンス 22 ページ、340 枚の図はどれもなし。Server Express 2.0.11 SP1：27 ページ、389 枚のうち 112 枚。
- `MF:13` から `MF:15`：言語リファレンスはここにも、調べたアーカイブにもありません。
- `MF:2.1`、`MF:2.2`、`MF:2.2U1`、`MF:2.2U2`、`MF:2.3`（レベル 16 から 18）：日本語の言語リファレンス全体（436、436、428、425、425 ページ）と、英語の Enterprise Developer 2.1（886 ファイル）。3.0 の図の仕様 592 個のうち、267 個は五つの版すべてで 3.0 と同じ画像のバイト列、16 個は別の画像、残りは 2.x にないページか、2.x のページが参照するのにない画像です。

したがって 3.0 より前の Syntax のセルは ◐（「一部」）のままで、その厳格モードも ◐ のままです：`diagrams_of_micro_focus` の図は 3.0 から始まります。3.0 より前の版を加えるには、その版の図をすべて仕様に書き写し、その版にない図に `before:` を付ける必要があります。まだ一つも書き写していません。

### 構文図の突き合わせ方

Enterprise Developer 11.0 の構文図（544。第五陣で見つかった JVM COBOL リファレンスの 84 を加えて 628。Visual COBOL 11.0 も同じ）を章ごとに文法と突き合わせています。各図は一度ずつ仕様にも書き写し、テスト `diagrams_of_micro_focus` が文法と照合します（`crates/cobaltite-parser/tests/diagrams/`、形式はその README）：

- その版のレベルは各選択肢、省略可能な部分、繰り返しを受け付けます。
- `FLAG` はどのアイコンも持たない枠を通る部分を報告します。
- 文が受け付けられたとするのは、パーサーがその一部も読み飛ばさなかったときだけです。文法の回復 `-->` が飛び越えたテキストは water として印が付くだけでメッセージにならないので、テストはそれを失敗と数えます（2026-12-18）。

これで、構文解析されないまま通っていた文が見つかりました：

- Micro Focus で、文法に加えたもの：`SELECT` の XML の形（`ADVANCING` のない `LINE`、`OF` のない `ADDRESS`、`VALIDITY` のない `CHECK`、HRLHLHXMLS01）、句点の前に項目のない `CONSTRAINTS`、`REPOSITORY`、`I-O-CONTROL` と制約ごとの句点（HRLHLHPDF202IMG、HRLHLHPDF211IMG、GUID-C9A2889E）、`DG` の `DATA SIZE` と `INDEX SIZE`（HRLHLHDDGI01U905、U906）。
- Micro Focus で、今は拒否し `known: ... | refused` と書くもの：データ名か定数一つだけの `VALUE OF` と `LINAGE` のない `TOP` か `BOTTOM`。HRLHLHPDF301IMG から 303IMG はそう描きますが、句自身のページは描きません（HRLHLHPDF417IMG、HRLHLHPDF321IMG）。また `DIALECT"RM"` だけの `SELECT` の `CODE-SET`（GUID-B364669E）。
- IBM で：`IS` のない `UPSI-0` から `UPSI-7` と、`SD` の `VALUE OF`、`LINAGE`、`CODE-SET`（SC27-8713-03 の 125 ページと 183 ページ）。

### 実行時に与える文字列の構文図

そのうち 6 は、プログラムが実行時に与える文字列の図で、種類は `run-time` です：`NUMVAL` と `NUMVAL-C` の引数（HRLHLHPDF735IMG から HRLHLHPDF739IMG）と `CONTROL` 句の項目（GUID-895E0A58、`DIALECT"RM"` の GUID-EE1CD0E2）。その仕様はプログラム中の場所の代わりに `check:` を持ちます。各文は実行時に渡され、受け付けられなければならず、図が作らない `wrong:` の文字列は拒否されなければなりません。こうした図は書き写したものに数えます。仕様が、実行時が各文をどう扱うか（受け付けるか、理由をもって拒否するか）を固定しているからです。

- `NUMVAL` と `NUMVAL-C`：インタープリターとネイティブ コードの実行時の `TEST-NUMVAL` と `NUMVAL` の値を調べ、`cobaltite-java` のテスト `arguments_of_numval` が同じ文字列を Java に渡します。これで、続けて二つのカンマ（`1,,234` など）が受け付けられていたことがわかりました。カンマはいずれも数字の間に来るので、今は拒否します。
- `CONTROL`：ACCEPT と DISPLAY が使う、項目の語の読み取りを調べます。ページが挙げる句の語は受け付けます。次のものは理由とともに `known: ... | refused` として拒否します：
  - 画面節がその句を行わない `ECHO`、`GRID`、`LEFTLINE`、`OVERLINE`、`PROTECT`、`TAB`。
  - `BLANK` と `ERASE` だけのもの。句には `LINE` か `SCREEN`、`EOL` か `EOS` があり（HRLHLHPDF505、HRLHLHPDF50A）、語だけで何をするかをどのページも述べていないからです。
  - `DIALECT"RM"` の `WINDOW-CREATE`、`WINDOW-REMOVE`、`CONVERT`。GUID-728852C4 がウィンドウが何かを述べず、`CONVERT` の入力変換は RM/COBOL の `ACCEPT` のもの（その Language Reference 12、p. 259）で、画面節が行わないからです。

外部浮動小数点項目の PICTURE 文字列（HRLHLHPDF401IMG）は一つの PICTURE 文字列の部分として書き写しています。パーサーは任意の PICTURE 文字列を受け取り、その形は解析が Micro Focus と IBM の規則で調べます。仮数部の前と指数部の前に符号、仮数部は小数点を一つ持つ 1 から 16 桁、指数部は `99` です（HRLHLHPDF40G の規則 12、Enterprise COBOL 6.4 の言語解説書 214 ページ）。GnuCOBOL はほかの形も受け付けます（`9(3)E+99` など）。`FLAG` は PICTURE 文字列の中を見ないため、この形を報告しません。

### 読み飛ばしたテキストはエラー

回復そのものも今はすべての方言でエラーです（2026-12-18）。ENVIRONMENT DIVISION の段落（`SPECIAL-NAMES`、`I-O-CONTROL`、`CONSTRAINTS`、`CLASS-ATTRIBUTES`、`ASSEMBLY-ATTRIBUTES`、`SOURCE-COMPUTER`、`OBJECT-COMPUTER`、各節の本体）と `FD`、`SD` 記述項の最後の `-->` が飛ばしたものは、解析が「... is not known in ...: the grammar skips it」として報告し、プログラムは拒否されます（`crates/cobaltite-semantics/src/water.rs` の `skipped`、cobaltite-semantics のテスト `water`）。

その前に、飛ばされたテキストを一覧にしました（`COBALTITE_WATER=report`）：

- COBOL 85 テストスイートのプログラムを GnuCOBOL、IBM、1985 年の規格向けにコンパイルする形では、一つもありません（NIST のテスト `water_of_the_recovery`。`COBALTITE_GOLDEN=full` でないことを確かめます）。
- golden のプログラムでは IX302M、NC174A、NC254A、RL302M、SQ302M だけでした。これらの元のソースには、どのコンパイラにも通る前に置き換えるべきプレースホルダ `XXXXX053` と `XXXXX090` があります。

したがって、そのコンパイラが受け付けるプログラムで飛ばされたテキストを持つものはなく、埋めるべき文法の穴は残っていませんでした。

### 進み具合

- 11.0：書き写したもの、628 のうち 628（100%、2026-12-17）、テストの出力どおり。
- 12.0：`lists/b12.tsv` の画像を加えて 654 のうち 654（2026-12-20）。そのページの構文の画像はすべて 12.0 を持つ仕様があります（[注 4](#micro-focus-12)）。
- Visual COBOL と Enterprise Developer 3.0 から 10.0 だけにある構文図（一覧は `lists/old.tsv`、そのうち構文は 338）も、それぞれの版とともに書き写し、仕様が各レベルの構文を示すようにしました：338 のうち 338（100%、2026-12-17）、テストの出力どおり。そのうち 5 は 11.0 の同じ図と同じく `run-time` です：3.0 と 4.0 の `NUMVAL` と `NUMVAL-C` の引数（lrpdf735、lrpdf736、lrpdf738、lrpdf739）は 11.0 のものと同じで、`CONTROL` 句の項目（lrpdf510）は 5.0 以降より語が少なく、色は整数だけです。
- 1 回目に数えた 442 の図は突き合わせ終わりました。

### 11.0 の各部で変えたもの

**データ部**（画面節を含む）、77 の図、すべて書き写し済み（2026-12-17。仕様は [mf/](../../crates/cobaltite-parser/tests/diagrams/mf/) にあり、テスト `diagrams_of_micro_focus` がすべて通る）。これで変えたもの：

- 文法が受け付けなかった `EXTERNAL` の `AS`（HRLHLHPDF316IMG。この句の唯一の図で、ファイルとデータに共通。`AS` は `ISO2002` と `MF`、`BY` は `MF`）。
- 繰り返した `OCCURS`、つまり配列の配列（HRLHLHPDF333IMG）。
- 画面項目の `LINE`、`COLUMN`、`FOREGROUND-COLOR`、`BACKGROUND-COLOR` の修飾または添え字付きの名前と、符号なしで名前だけの `LINE`（HRLHLHPDF519IMG、HRLHLHPDF508IMG、HRLHLHPDF512IMG、HRLHLHPDF503IMG）。
- 値の前に `CHARACTER` のない `PROMPT` と、`RECORDS` も `CHARACTERS` もない `BLOCK CONTAINS` を報告するようにしたこと（HRLHLHPDF524IMG、HRLHLHPDF312IMG）。
- `CUSTOM-ATTRIBUTE` のアイコン `NET` と `JVM`、`EVENT` のアイコン `NET`（GUID-BAE7479C、GUID-2A637728）。

画面節の中の `MF` の枠には自分のマークはいりません。画面節自体の枠が `XOPEN` と `MF` で、FLAG の方言に `MF` なしで `XOPEN` を持つものはないからです。

**手続き部の前半**（見出し、条件、関数、`ACCEPT`、`ADD`、マネージド コードの文）、108 の図、すべて書き写し済み（2026-12-17）。これで変えたもの：

- `ON` も `END-SYNC` もない `SYNC`（`END-SYNC` は省略可）、コレクションに対する `PERFORM VARYING` で `KEY` の前に書いた `VALUE`（GUID-B920BABB、GUID-4FAFD785）。
- Micro Focus の `ACCEPT ...FROM ENVIRONMENT`。Enterprise Developer 4.0 から 11.0 の書き方 6 で（GUID-8DFE6307）、文法は `DIALECT"ACU"` だけのものとしていました。
- `KEY` のない `ESCAPE` と、書き方 3 のほかの作用対象のあとの例外指定は、Micro Focus に報告するようになりました（HRLHLHPDF803IMG）。
- 空の括弧の `RANDOM`（HRLHLHPDF745IMG）と `PERFORM ...FOREVER` は GnuCOBOL だけのものにしました。Micro Focus のマニュアルにはどちらもありません（`FOREVER` は Enterprise Developer と Visual COBOL 3.0 から 11.0、Net Express 3.0 から 4.0、Server Express 2.0 の `PERFORM` を調べ、この語は ISO2002 の `RETRY` 指定の語としてしか出てきません）。
- `FRACTION-PART`、`LENGTH-AN`、`DECLARE`、`INSTANCE OF` のアイコン `MF`。コレクションの `CREATE` と `RESET`、`PERFORM` のコレクションとリソースの形式、手続き部の見出しで `USING` の代わりの `GIVING`、パラメータと返す項目のあとの `AS`、`YIELDING` のアイコン `NET` と `JVM`（GUID-A39F9673）。
- `ACCEPT` の書き方 4 で `MF` の枠の `COL`（HRLHLHPDF804IMG）。

変えなかったもの：文が 1 つで `END-PERFORM` のない内 `PERFORM` は、11.0 の構文図にはありませんが、Micro Focus に残します。Enterprise Developer と Visual COBOL 3.0、Net Express 3.0 から 4.0 に、文を書けば `END-PERFORM` を省略してよいというアイコン `MF` の構文規則があるからです。

**`ALTER` から `XML` までの文**、108 の図、すべて書き写し済み（2026-12-17）。これで変えたもの：

- `EXEC` に加えて `EXECUTE`（HRLHLHPDF924IMG、HRLHLHPDF906IMG）。
- 呼び出しプロトタイプの `ENTRY` で `BY` のない `DELIMITED SIZE`（HRLHLHPDF902IMG）。
- `DISPLAY` の `MODE IS BLOCK` と `ENTRY` を図の枠どおりに報告するようにしたこと（HRLHLHPDF822IMG、HRLHLHPDF902）。
- `INVOKE` で `OF` のない `LENGTH`、一つの `BY CONTENT` または `BY VALUE` の後の作用対象をすべてその方法で渡すこと、2002 年の規格に対して `AS OBJECT` を報告すること（HRLHLHPDF922IMG）。
- 同期データ項目の `OPEN` を Micro Focus 以外の方言で報告すること（HRLHLHPDFA12IMG）。
- `CHAIN ...USING` で `OMITTED` の前の `BY REFERENCE` の省略と、少なくとも 1 つ要る作用対象（GUID-0A73140E）。
- `SET SIZE OF` の次元ごとの値（GUID-C49355E8）と、`SET CONTENT OF` の括弧によるサブ配列（HRLHLHPDFC03）。
- スレッドの `START` で省略できる `BY`、`INTO`、`BY`（HRLHLHPDFC45IMG）。
- どの文の前にも置ける、手続きのない `XML PARSE`（HRLHLHPDFC48IMG）。
- `COMMIT` だけ（HRLHLHPDF815IMG）。
- `EXHIBIT` の `NAMED` と `CHANGED` は作用対象全体に 1 回。GnuCOBOL は作用対象ごとに書けます（HRLHLHPDF12907IMG）。
- `GIVING` は `EXIT PROGRAM` のあとだけ（HRLHLHPDF911IMG）。
- `GO TO` の複数の手続き名は `DEPENDING` があるときだけ（HRLHLHPDF913IMG、HRLHLHPDF914IMG）。
- アイコン：`WHEN` のあとに文がないのは `SEARCH` で `MF`、`SEARCH ALL` で `VSC2` `MF`（HRLHLHPDFC05IMG、HRLHLHPDFC06IMG、3 倍に拡大して読んだもの）。`INVOKE` の `MF` の枠の部分（HRLHLHPDF922IMG）。`SET ...TO TRUE` または `FALSE` の複数の組は `MF` `JVM` `NET`（GUID-5A2A8882）。`OR` のない `UNSTRING` は `OSVS` `MF`。`CALL` の `BY CONTENT` のあとの定数、式、`LENGTH OF` は `VSC2` `MF` で、一意名は `ANS85`（GUID-53ED6D97）。`NEXT SENTENCE` のあとの `END-IF` は `VSC2` `MF`（GUID-49AC93D0）。ポインタの比較の `ADDRESS OF` と `NULL` は `VSC2` `MF`（HRLHLHPDF60E）。

`GO TO` の書き方 1 の 2 つ目の選択肢の枠は `MF`、`END-STRING` は `ANS85` で、文法にあります。

**後半（`READ` から）：**

- `KEY` のない `INVALID` と `NOT INVALID`：Micro Focus は、`KEY` に下線を引く図に従い、`WRITE`（すべてのレベル）と `REWRITE`（レベル 20 以降）でこれを報告するようになった（Net Express 3.1 の lrpdfc34、Server Express 4.0 SP2 と 3.0〜5.0 の lrpdfc33 と lrpdfc34、HRLHLHPDFC33IMG と HRLHLHPDFC34IMG。5.0 以降の HRLHLHPDFC03IMG。Object COBOL 4.1〜4.0 の lrpdfc03 は下線なし）。`DELETE`、`READ`、`START` はどの版でも `KEY` に下線がなく、1985 年の規格と同じ（HRLHLHPDF818IMG、HRLHLHPDFB09IMG、HRLHLHPDFC17IMG）。
- 単独の `END-READ` と `END-REWRITE` は `FLAG"ANS74"` が報告する。3.0 と 4.0 がこれを `ANS85` の枠で囲むためで（lrpdfb06〜b10、lrpdfc03）、HRLHLHPDFB06IMG〜B10IMG と HRLHLHPDFC02IMG は枠なしで描く。
- キーを右に書いた `SEARCH ALL` の `WHEN`（`値 = キー`）は `OSVS` の枠なので（HRLHLHPDFC06IMG）、`FLAG` が報告するようになった。文法は `WHEN` の後に任意の条件を取るため、キーは `OCCURS` の `KEY` 指定から知る。
- `SET`（HRLHLHPDFC03）では、`OF` のない `SIZE` と `CONTENT` を構文解析するようになり、一つの書き方だけが持つ語にその書き方のアイコンを付けた（`FLAG` 用）：`ADDRESS OF`、`NULL`、`NULLS` は VSC2（書き方 3）、`ENTRY` は MF（書き方 8）、モニターの値は MF、`=`、`SIZE`、`CONTENT`、定数、算術式は NET JVM（書き方 18〜21）、`ON`、`OFF`、`TRUE` は ANS85。
- 名前の用途でしか区別できない `SET` の書き方は、`FLAG` がデータ部の用途で区別する：ポインターは `TO` なら書き方 3（VSC2）、`UP` か `DOWN` なら書き方 5（ISO2002 MF）、手続きポインターは書き方 8（MF）、オブジェクト参照は書き方 9（ISO2002 MF）、イベント、モニター、ミューテックス、セマフォのポインターは書き方 10〜17（MF）、条件値は書き方 20（NET JVM）。名前一つで、その名前がデータ項目でありファイルでない `START` は書き方 3、スレッドの `START`（MF、HRLHLHPDFC45IMG）。書き方 21（.NET のデータ項目）は、どの用途でも書き方 6 と区別できない（todo.md）。同じ構文をアイコンなしで描くページ（JVM COBOL リファレンスの GUID-EB68BB01、一意名の HRLHLHCLAN35IMG と HRLHLHCLAN36IMG）には既知の行があり、FLAG は HRLHLHPDFC03 の枠に従う。
- `STOP RUN` の `GIVING` と `RETURNING`（書き方 2、MF の枠、HRLHLHPDFC20IMG）と `STOP ITERATOR`（NET JVM、GUID-BA83AAC3）を `FLAG` が報告するようになった。
- `STRING` で `DELIMITED` のない最後の組はレベル 20 より前では受け付けない。3.0 と 4.0 の lrpdfc21 はどの組にも `DELIMITED` を描くからである（5.0 以降の HRLHLHPDFC07 はこの組を ANS85 ISO2002 MF の枠で囲む）。
- `SORT` の `DUPLICATES` の後の `IN` と `ORDER` はそれぞれ省略できる（HRLHLHPDFC15IMG、HRLHLHPDFC16IMG。以前は一つの角括弧だった）。
- `UNLOCK` の後の `RECORD` または `RECORDS` と、`UNSTRING` の区切り文字の間の `OR`（OSVS MF の枠）は、レベル 20 から省略できる。3.0 と 4.0 の lrpdfc26 と lrpdfc27 はこれらを必須として描くからである（5.0 以降の HRLHLHPDFC26IMG、GUID-A38A015F）。
- Enterprise Developer 3.0 と 4.0 の狭い `XML PARSE`（lrpdfc48、`PROCESSING PROCEDURE` が必須）には専用の仕様がある。Visual COBOL 3.0 と 4.0 は 5.0 以降の HRLHLHPDFC48IMG を描くからである。

**見出し部、環境部、翻訳群、翻訳指示文**、72 の図、すべて書き写し済み（2026-12-17）。これで変えたもの：

- `APPLY REORG-CRITERIA` の `TO` と `ON` は下線がないので省略可能に（HRLHLHPDF211IMG）。
- `SEQUENCE` で `OBJECT-COMPUTER` のコンピューター名が終わるように（HRLHLHPDF203IMG、HRLHLHPDF204）。
- クラスの中の演算子、反復子、列挙、デリゲート、値型、属性を、最上位と同じく FLAG にとって `NET` と `JVM` に。
- `FUNCTION-ID` の前の見出し部の見出しはその関数のもので、`PROGRAM-ID` のないプログラムではないこと（HRLHLHPDZ118IMG）。
- 見出し部全体の省略は `MF` で、ISO2002 で報告するように（HRLHLHPDZ113IMG）。
- 終止符のない `CONSTRAINTS ...IMPLEMENTS` の並びが `END CLASS` の `END` を取らないように（HRLHLHPDF212IMG）。
- プログラムより先に読む翻訳指示文にも、各ページのアイコンで FLAG が届くように（FLAG は方言にない構文をすべて報告する、HRCDRHCDIR39）：`EJECT` と `SKIP1` から `SKIP3` は `OSVS` `VSC2` `MF`（HRLHLHCOMP0P、HRLHLHCOMP0Q）、`TITLE` は `VSC2` `MF`（HRLHLHCOMP0R）、`$DISPLAY`、`$IF`、`$ELSE`、`$END`、`$REGION` は `MF`（HRLHLHCOMP0K から HRLHLHCOMP0N、GUID-9D3EA245）、`>>DEFINE`、`>>IF`、`>>EVALUATE` は `ISO2002` `ENT` `MF`（GUID-1A4F8633、GUID-FA468BC8、GUID-6AF0F900）、`JAVA-CALLABLE` と `JAVA-SHAREABLE` は `ENT` `MF`（9.0 の GUID-A5EBE446）、`REPLACE` は `ANS85`（HRLHLHCOMP03）。
- 空の翻訳群と指令だけの翻訳群を、`ISO2002` と `MF` を持たない FLAG の方言（GUID-2E962680）と GnuCOBOL で、語を指さずに報告するように（cobc 3.2 はどちらも拒否する、"PROGRAM-ID header missing"）。
- `>>IF` の行で条件の後に続く原文を Micro Focus で報告するように（指令はその行に収め、text-1 は新しい行で始める、GUID-FA468BC8）。
- 条件としてのブール定数 `>>IF B"1"`（GUID-0A232387）を、不明な条件とせずに構文解析して評価するように。
- `COPY ...REPLACING` の作用対象としての修飾または添え字付きの一意名（規格にもあるので、すべての方言で。HRLHLHCOMP02IMG）。
- `LEADING` と `TRAILING` のアイコン `ISO2002` と `MF`。
- 翻訳群の 2 つ目の原始単位を ANS85、COBOL370、OS390、ENTCOBOL で報告するようにしたことと、原始単位のない翻訳群を Micro Focus と 2002 年の規格で受け付けるようにしたこと（HRLHLHPDF101）。
- `END OPERATOR` の後の演算子（HRLHLHPDF102。HRLHLHPDF101 の書き方にはないので省略可能）。
- `END STATIC`、`CLASS-ID` の `STATIC`、属性句、`USING`、`METHOD-ID` の `SYNC`、`EXTENSION`、アクセス修飾子、`REDEFINE`、`ABSTRACT`、`FOR`、属性句、`USING`、`INTERFACE-ID` の属性句と `USING`、`CONSTRAINTS`、`CLASS-ATTRIBUTES`、`ASSEMBLY-ATTRIBUTES` のアイコン `NET` と `JVM`。
- `REPOSITORY` の指定子のアイコン。
- `LOCK MODE` の `EXCLUSIVE` と `ROLLBACK`（`MF`）と `MULTIPLE`（`ISO2002`）、分割キーの `=`（`MF`）と `SOURCE IS`（`ISO2002`）（GUID-7691A938）。
- 構成節の見出しの省略、`MF`（GUID-D063F048）。

変えなかったもの：

- `END PROGRAM name.` だけのプログラムは、図では許されますが（HRLHLHPDZ113IMG）、拒否のままです。program-name-1 はその前の Program-ID 段落で宣言された名前だからです（HRLHLHPDF102、Net Express 4.0 の `lrpdf1` の End Markers）。
- `BASIS`、`DELETE`、`INSERT`、`-INC`、`++INCLUDE` は、それを与える指令（`PREPROCESS(BASIS)`、`LIBRARIAN`、`PANVALET`）のもとでだけのままです。
- 構文図にない `>>DEFINE` の `OFF OVERRIDE` は、どのみち未知の指令になります。
- デリゲートは 1 つの図で `NET` と `JVM`、ほかの図で `NET` ですが、FLAG の方言にはこの 2 つを区別するものがありません。

これらの図と文法のほかの違いは仕様に `known:` として、説明するページとともに書いてあります。ページごとに：

- HRLHLHPDF101：`END FACTORY` と `END STATIC` はそれぞれ自分の部分を閉じ（HRLHLHPDF102）、`CLASS-ID` と `INTERFACE-ID` の `USING` は `NET` `JVM`（CLASSIDID2010IMG、INTERFACEID2010IMG）、何もないソースは空の翻訳群で、空のプログラムではありません。
- HRLHLHPDF102：FLAG"ANS74" に `END PROGRAM` はありません（その規格に終了見出しはない）。
- HRLHLHPDF209：`ASSIGN` と `FILE STATUS` はすべてのファイルで一つの句で（書き方 1、HRLHLHPDF206IMG では枠の外）、`PASSWORD` にはそれを予約する OSVS、DOSVS、VSC2 が必要で、`LOCK MODE` と `SHARING` は編成で区別しません。
- HRLHLHPDF20A と HRLHLHPDFX01：`APPLY` と `REMARKS` にその語を予約する指令が必要です（HRLHLHARES01U005）。
- HRLHLHPDFX04：`STATIC` はマネージ COBOL でだけ予約語です。
- HRLHLHCOMP0D から HRLHLHCOMP0I：`BASIS`、`DELETE`、`INSERT`、`-INC`、`++INCLUDE` に `PREPROCESS(BASIS)`、`LIBRARIAN`、`PANVALET` が必要で（HRLHLHCOMP0C、HRCDRHCDIRB7）、指令があれば受け付けます（`(with …)`）。`-INC` と `++INCLUDE` はファイルを取り込み、BASIS 機構は拒否します（compatibility.md の `LIBRARIAN` と `PANVALET`）。

**言語の概念（第 1 部）と第 3 部の追加トピック**（報告書作成機能、デバッグ、区分化、2 バイト文字、オブジェクト指向 COBOL と XML の拡張、ほかの方言）、77 の図、すべて済み、仕様にも 77 すべて書き写し済み（2026-12-17）。これで変えたもの：

- 修飾のあとの添え字としての算術式。これまでは修飾のない名前にしか書けませんでした。そちらと同じく ANS85、COBOL370、OS390、ENTCOBOL に報告します（HRLHLHCLANU045F002、HRLHLHCLAN26IMG）。
- 文内メソッド呼び出しの引数としての `OMITTED`（HRLHLHCLAN33IMG）。
- Micro Focus の `ADDRESS OF PROGRAM`。そのページにない `PROCEDURE` と `FUNCTION` は含めません（HRLHLHCLAN36IMG）。
- 宣言節の見出しの区分番号と、`USE FOR DEBUGGING` に少なくとも 1 つ要る作用対象（HRLHLHDEBU04IMG、HRLHLHPDF601IMG）。
- `CLASS-OBJECT` の前の部の見出し（HRLHLHOOXT05IMG）。
- `INVOKED` は必須で `AS` は省略可、`OR` のあとも同じ（HRLHLHOOXT08IMG。文法は逆になっていました）。`FUNCTION` のある記述は文を定義しません。
- 報告集団で `DISPLAY` の前の `USAGE` の省略と、そこでの `SIGN` に必須の `SEPARATE`（HRLHLHRWRI21IMG、HRLHLHRWRI0Y）。
- FLAG は `MF` のない方言に Micro Focus のオブジェクト指向の構文を報告します（クラス管理段落、クラス内の `OBJECT SECTION`、`WITH DATA`、`CLASS-ID` の `EXTERNAL` と `EXTEND`、`CLASS-OBJECT`、クラス本体内のメソッド、メソッド名としての定数、インライン呼び出し。HRLHLHOOXT01IMG から 09IMG）。`IDENTIFIED BY`、`MF`（HRLHLHXMLS04IMG）も同じです。
- 定数 `N` と `NX`（`ISO2002` `MF`）、`U` と `UX`（`ENTCOBOL` `MF`）、2 バイト文字の `N`（`VSC2` `MF`）（HRLHLHCLAN31IMG、HRLHLHCLAN32IMG、GUID-384CA591、GUID-9CE96DF9、HRLHLHDBCS01IMG）。
- `DISPLAY-1`（`VSC2` `MF`）と `NCHAR`、`JAPANESE`（`MF`）（HRLHLHDBCS02IMG、HRLHLHEDBC01IMG）。
- データ名の相対添え字（`ANS85`）は ANS74 に報告するようになり、指標名の相対添え字は 1974 年の規格のものなので報告しません。`(DN2 + DN3)` は算術式で、相対添え字ではありません（GUID-651DDF89）。
- `READY TRACE` と `RESET TRACE` はプログラムの前に指令が読みますが、ほかの翻訳指示文と同じく、そのページのアイコン `OSVS` と `VSC2` を持たない方言の FLAG が報告します（HRLHLHDEBU08、HRLHLHDEBU09）。

報告書作成機能のファイル記述と `CODE` の枠（HRLHLHRWRI01IMG、HRLHLHRWRI05IMG）は 3 倍に拡大すると読め、文法と合っています。RM/COBOL と BS2000 の 12 の形式は拒否する方言を設定するもので、今の動作を既知の行で固定しています：Micro Focus のどのレベルも受け付けない文は refused、それ以外は FLAG が報告します。ページにアイコンがなく、その構文はその方言だけのものだからです（HRLHLHDRMF01、HRLHLHDSNI01）。ライブラリ名で修飾したテキスト名（HRLHLHCLAN22IMG）は形式の下にアイコン `MF` と `XOPEN` がありますが、`COPY` のページは枠の外に描いており（HRLHLHCOMP02IMG）、FLAG はそちらに従います。この食い違いは既知の行で固定しています。

変えなかったもの：

- 報告集団の `BLANK WHEN` の `ZEROS` には `OSVS` と `MF` があって `VSC2` はありませんが、`VSC2` のある FLAG の方言に報告書作成機能はありません。
- RM/COBOL と BS2000 の形式は `DIALECT"RM"` と `DIALECT"BS2000"` のもので、これらは拒否します。
- `FUNCTION` のない名前は `REPOSITORY` 段落が名付けて初めて関数なので、それがなければデータ名のままです（HRLHLHCLAN30IMG）。

### ほかの見出しの下の画像

2 回目に数えると、11.0 のページに一般形式以外の見出しの下の画像がさらに 121 ありました。これで 11.0 の構文図は 544 になります：

- 95 は文法と突き合わせられる構文図で、これも突き合わせました（2026-12-17）。
- 7 はどの規則も解析しないもの（RM/COBOL の `CONTROL` の制御項目の内容、`NUMVAL` と `NUMVAL-C` の引数の書き方、外部浮動小数点データの PICTURE 文字列）。
- 19 は構文ではないもの（流れ図、図、表記法の説明、画像でない 2 つ）。

この 95 で変えたもの：

- `CLASS-ID` の `SERIALIZABLE`（GUID-FCE41781）。
- パラメータ、返す項目、手続き部の見出しのパラメータの型のあとの配列型、つまり大きさか `ANY` を伴う `OCCURS`（GUID-C37C8AC1）。
- `METHOD-ID` の並びのどこにでも書けるメソッドシグネチャ（GUID-E8D2C1D1）。
- JSON のブール値の 2 つの値の間の `AND` は省略可能（GUID-003D2E80）。
- Micro Focus の `COPY ...JOINING` では `AS` は省略可能で、`DISJOINING` は 1 つだけ（HRLHLHCOMP02、書き方 3 と 4）。
- 定数の `DATE-COMPILED`（HRLHLHPDF40R）。
- インタフェース、オブジェクト、ファクトリの手続き部の宣言部分（HRLHLHPDF615IMG）。
- `>>EVALUATE FALSE` は条件が偽の `>>WHEN` を選ぶ（GUID-6AF0F900）。これまでは `FALSE` を値として比べていました。
- `DECLARATIVES` と `END DECLARATIVES` のあとのピリオドは必須。文法は Micro Focus に省略を許していましたが、そう描く図はありません（5.0 から 11.0 の HRLHLHPDF601IMG も 3.0 と 4.0 の `lrpdf601.gif` も、どの枠の外にも描いています）。
- `TO` のない `EQUALS`（HRLHLHPDF621IMG）。
- `USE` には少なくとも 1 つのファイル（HRLHLHPDFC28IMG から C30IMG）。
- `JSON GENERATE` と `XML GENERATE` の `WHEN` のあとはゼロ、空白、LOW-VALUE、HIGH-VALUE だけ（GUID-27D6C615、GUID-846684AB）。
- アイコン：ピリオドのない宣言節の見出しはほかの節の見出しと同じく `OSVS` `MF`（HRLHLHPDF601IMG）、XML 構文は `MF`（HRLHLHXMLS01 から 13）で、FLAG が報告するようになりました。
- `WRITE` の `POSITIONING` は、一意名か整数と `LINES` を伴う `AFTER POSITIONING` だけになりました（HRLHLHPDFC32IMG。Object COBOL 4.1 と Net Express 3.0 から 4.0 の規則も "AFTER POSITIONING"）。
- `USE` 文のない宣言節は HRLHLHPDF601 の規則に従います。この規則はそれを載せるどのマニュアル（Object COBOL 4.1、Net Express 3.0 から 4.0、Server Express 2.0 と 4.0、Enterprise Developer 11.0）でも `VSC2` `MF` で、図の枠は `MF` だけです。FLAG"VSC2" はもう報告しません。
- 最初の節の前の段落は `DECLARATIVES` のあとの段落と同じく報告します。HRLHLHPDF601IMG（と 3.0 の `lrpdf601.gif`）の `ISO2002` `OSVS` `VSC2` `MF` の枠は `DECLARATIVES` の角括弧の外にあるからです。区分化の図（HRLHLHSEGM01IMG）は節の見出しの省略を `OSVS` `MF` の枠に入れていますが、一般形式に従います。

変えなかったもの：

- ファイル記述項の骨組みの `THREAD-LOCAL` の枠は書き方 1 では `ANS85`（HRLHLHPDF301IMG）、書き方 3 とその句のページでは `MF`（HRLHLHPDF303IMG、HRLHLHPDF40O）で、文法は `MF` のままです。
- 手続き部の見出しの書き方 1 の `RETURNING` には `FLAG` の項を付けません。その枠は `RM`、`ENTCOBOL`、`VSC2*`、`OSVS`、`OS390`、`MVS` と読め（Enterprise Developer と Visual COBOL 3.0 から 11.0 で同じ画像）、うち 2 つは表記法のアイコンではありません。一方、規則はプログラムの `RETURNING` を `MF`（Net Express 3.1 と 4.0、Server Express 4.0）または `ISO2002` `MF` `NET` `JVM`（11.0）としています。古いマニュアルの図 `lrpdf603.gif` は、Object COBOL 4.1、Net Express 3.0、3.1、4.0、Server Express 2.0、4.0 のどれも Wayback Machine にありません（2026-12-17 に確認）。

これらの画像のうち、次のものが文法も変えました（2026-12-17）：

- 定数式の `EXCLUSIVE` は `OR` なしでも書けます。`OR` に下線がないからです（GUID-B76959B4）。
- Microsoft COBOL の位置指定、`ERASE`、`EXHIBIT` の作用対象と `UPON` は `MS` のときだけです（HRLHLHDMSO01U908、U910、U911）。`LOCKING` と `START ...LOCK WAIT` は各方言の FLAG が報告します。その章にはアイコンがないからです（U913、U914、U916）。
- Data General Interactive COBOL の `CALL PROGRAM` は `DG` のときだけです（HRLHLHDDGI01U914、HRCDRHCDIR2O）。
- Siemens BS2000 COBOL の `VALUE` の書き方 4 は `BS2000` のときだけで、`DIALECT"BS2000"` がそれを設定します（HRLHLHDSNI01U936）。
- `>>EVALUATE FALSE` のアイコンは `MF` だけです（GUID-6AF0F900）。
- ラベル宣言は `OSVS` と `VSC2` です（HRLHLHPDFC0C）。
- 順ファイルへの `WRITE` の `INVALID KEY`（`OSVS`、`VSC2`、`MF`）と `TYPE` type-name（GUID-40C97453）は FLAG が報告します。

### 拡大して読んだ枠

以前読めなかった枠を 3 倍に拡大して読み直しました：

- `COMPUTE` の `ROUNDED` は 5.0 から 11.0 の図（HRLHLHPDF816IMG）では `MF` の枠に入っていますが、3.0 と 4.0 の `lrpdf816.gif` では枠がなく、1974 年の規格にあるので `FLAG` の項は付けません。
- 次のものは文法と一致します：構成節（GUID-D063F048：見出しは `MF`、節と計算機段落の省略は `ANS85` `OSVS`、`REPOSITORY` は `ISO2002`）、行順ファイルのファイル記述項（HRLHLHPDF302IMG：書き方全体が `MF`、`ANS85` は書き方 1 と同じ位置）、名前のない記述項（GUID-BAE7479C：`ANS85`）。
- `SET ...UP BY` の `LENGTH OF identifier-4` を囲む括弧（4.0 から 11.0 の HRLHLHPDFC11IMG）は採りません。同じページの規則にも、3.0（`lrpdfc11.gif`）、Net Express 3.1、Object COBOL 4.1 の図にもないからです。
- 画面項目の値のない `LINE` と `COLUMN`（次の行、次の桁）は、それを持たない方言（GnuCOBOL を含む）で報告するようになりました。否定の先読みだけが続く印は記録されないので、`%at` の形にしました。

### 手続き部のピリオド

手続き部（HRLHLHPDF601IMG、HRLHLHPDF602IMG）は、段落名の後と節見出しの後のピリオドを破線の枠で囲み、`OSVS` を付けています。破線の枠を説明する表記法はありません：

- 11.0 の HRLHLHNOTN と、Net Express 4.0 と Object COBOL 4.1 の lrfrnt が説明するのは、枠、そのアイコン、二重線の枠だけです。
- Server Express 4.0 SP2 の lrpdf602.gif も同じ破線の枠を描いており、Net Express 3.0 と 4.0、Object COBOL 4.1、Server Express 2.0 の lrpdf6 はピリオドの省略に触れていません。
- Web 検索を 2 回しても見つかりませんでした（2026-12-17）。

そのため文法はそのままです：

- 段落名の後のピリオドは文の前でだけ省略でき、節見出しの後のピリオドは後に続くものの前で省略できます。
- FLAG"VSC2" と、アイコン `OSVS` を持たない方言の FLAG は、どちらも報告します。

手続き部の見出しは書き方 2 で `MF` の枠に入っており、その前にどの部もなく、手続き部が完結文で始まる場合にだけ省略できます（11.0 と Visual COBOL 8.0 の HRLHLHPDF601、Net Express 3.0 と 4.0、Object COBOL 4.1、Server Express 2.0 の lrpdf6）。そのようなプログラムはソースの先頭か `END PROGRAM` の後でだけ受け取り、他の部の後で見出しを省略した手続き部は拒否します。以前の文法は受け取っていました（2026-12-17）。

区分番号は整数リテラルです（HRLHLHSEGM01S008F001）。そのため、ピリオドのない節見出しの後の段落名を区分番号と取ることはなくなりました。

### 3.0 から 10.0 だけの構文図

Enterprise Developer と Visual COBOL 3.0 から 10.0 にしかない図（第五陣、2026-12-17）：464 の画像。

- 10 は 11.0 と同じです。
- 10 は入手できません：3 は画像でなく、6 は Enterprise Developer 5.0 のサイトになく（reference/README.md 参照）、1 は Visual COBOL 8.0 のものです。
- 444 を突き合わせ、うち 21 は構文ではありません。
- うち 84 は Visual COBOL 8.0 の JVM COBOL リファレンスのもので、11.0 の図とバイト単位で同じです。ここに 11.0 のそのページがなかっただけで、11.0 の図であり、11.0 の総数は 628（544 とこの 84）です。

古い図から Micro Focus に取り入れたもの：

- `GIVING` の前に `TO` のない `ADD`：3.0 と 4.0 の `lrpdf807` は「...TO」を ANS85 OSVS で囲むので、書かないのは 1974 年の規格の形で、どの版の規則も `GIVING` の前の作用対象を合計します。
- `CALL [...AS] NESTED` と `CALL ...AS` プロトタイプ（3.0 の `lrpdf829`、ISO2002 MF）。
- `SHARING WITH READ ONLY`（3.0 の `lrpdf206` から `209`。4.0 にはないので、レベル 19 だけ）。
- `DATA DIVISION` の後で最初に来るときの作業場所節の見出しの省略、レベル 20 と 21 だけ（5.0 から 7.0 の GUID-CDE1F36E は、`DATA DIVISION` や `FILE SECTION` と同じくその括弧を MF で囲みます）。部の見出しがないと、誤った記述項が別のデータ部を始めてしまうので、そこでは取りません。
- メソッドで両方の見出しを省略し、記述項が `METHOD-ID` の直後に、その後に `LOCAL-STORAGE SECTION` が来るもの：レベル 10（Object COBOL 4.1）、20 と 21。レベル 10 の根拠は Personal COBOL 1.1 のクラスライブラリ（guibase.cbl のメソッド "ConvertErrorCode"）です。Object COBOL 4.1 の lrcpro03 は見出しを囲みません。後に `LOCAL-STORAGE SECTION` がなければ、その記述項はマネージド COBOL の局所データ項目です。見出しを省略したとき、定数（78）が最初の記述項になれます。

取らないもの：

- 3.0 の概要が名を挙げるが、Micro Focus のどのマニュアルにも構文のない `COMMUNICATION SECTION`。
- 描き誤りと見られるもの：`CHAIN` の `literal SIZE identifier`（3.0。11.0 は `integer SIZE integer`）、句点のない `END PROGRAM`（`lrpdf113`）、オブジェクト参照の `SET` で下線のない `TO`、.NET データの `SET` で送り出し側に付いた省略記号。

そのほかは 11.0 と同じか、その一部か、記号だけが違います。

### 古い構文図によるレベルごとの構文

3.0 から 5.0 の図が 6.0 から 11.0 と違うところは、文法がレベルで分けます（19 は 3.0 と 4.0、20 は 5.0、21 は 6.0 と 7.0、22 は 8.0 と 9.0）。古い版の仕様の known 行は検査になりました。

レベル 21 より前：

- `RELATIVE KEY` は `ACCESS MODE` の直後だけで、相対ファイルの `RANDOM` と `DYNAMIC` では必須（`lrpdf208`、4.0 と 5.0 の HRLHLHPDF208IMG）。
- `LOCK ON` と `ROLLBACK` の前に `WITH` が必須。
- `SUPPRESS` は `ALL` のない定数も取り、6.0 から 11.0 は `ALL` を必須に描きます（GUID-7691A938）。
- 6.0 で入った主キーの `DUPLICATES` と `SUPPRESS`、`NO DUPLICATES`、`GROUP-USAGE UTF-8` はありません（HRLHLHPDF206IMG、GUID-7691A938、HRLHLHPDF422IMG）。

レベル 20 より前：

- `SYMBOLIC CHARACTERS` だけ、`NUMERIC SIGN` に `LEADING` も `CHARACTER` もなく、`XML-SCHEMA` もありません（`lrpdf204`、3.0 の HRLHLHPDF205）。
- `RELEASE` と `REWRITE` の `FROM` の後に定数は書けません（lrpdfb11、lrpdfc40、lrpdfc02、lrpdfc03）。
- `METHOD-ID` に `SYNC`、`STATIC`、`EXTENSION`、属性句、`USING` はなく、アクセス修飾子、`FINAL`、`ABSTRACT` は `IS` の後だけです（lrpdf109）。

3.0 と 4.0 の lrpdfx03 にはありませんが、レベル 19 でも残すもの：

- `CLASS-ID` の `STATIC`、`PUBLIC`、`INTERNAL`、`IMPLEMENTS`、属性句、`IS` のない修飾子。3.0 のマネージド COBOL リファレンスのクラス見出しにあるからです（GUID-44DDA603）。
- ファイル記述項の `THREAD-LOCAL`。lrpdf301 から lrpdf303 にはありませんが、3.0 と 4.0 の `THREAD-LOCAL` 句の構文規則 1 が認めるからです（HRLHLHPDF40O）。

レベル 20 から拒否するもの：

- `CLASS-ID` で `PARTIAL`、`FINAL`、`ABSTRACT` の前にそれぞれ `IS` を書くこと。これは 3.0 と 4.0 の書き方で（lrpdfx03。5.0 から 11.0 はそれらすべての前に `IS` を一つ書く、CLASSIDID2010IMG）、オブジェクト COBOL の `IS FINAL IS ABSTRACT` だけは残します（HRLHLHOOXT02）。
- `METHOD-ID` の `CUSTOM-ATTRIBUTE IS`（lrpdf109）。その位置には属性句が入り、属性句は `ATTRIBUTE` だけです（GUID-AFDE1C5D、GUID-88EDFF44）。

見出しも部もないプログラムは、レベル 19 も含めてどのレベルでも受け付けます（3.0 の lrpdf113）。

図が省いても規則が許すものは、どのレベルでも残します：

- ファイル名のない装置名（11.0 の HRLHLHPDF209：`DISK` だけなら `VALUE OF FILE-ID` の名前のファイル、なければ file-name-1 を指し、キーワードは後に名前が続くときだけ無視される）。
- `BINARY SEQUENTIAL`（3.0 の GUID-C343BC7C と HRLHLHDRMF01U904）。
- `IS` のない `FILE STATUS`（11.0 の HRLHLHXMLS01 の例）。
- `PICTURE SYMBOL`（3.0 の HRLHLHPDF205 の規則）。
- `SEPARATE` のない `NUMERIC SIGN TRAILING`（3.0 から 11.0 の GUID-120E9C49）。
- `CONSTRAINTS`、`CLASS-ATTRIBUTES` と `ASSEMBLY-ATTRIBUTES`（3.0 から 11.0 の GUID-5D2A7FDC）。
- .NET の終わり見出し（3.0 のページ：HRLHLHCPRO01U944、HRLHLHPDFX11、HRLHLHCPRO01U992、HRLHLHPDFX13、HRLHLHPDFX12）。
- 名前のない `END METHOD`（GUID-123C80FB）。

`FLAG` はレベルの囲みを使います：マークの記号はレベルを持てます（`ICONISO2002>=21`）。図の検査は仕様の版の最後のレベルで `FLAG` を確かめます。そのため：

- `LOCK MODE` はレベル 21 より前は MF と XOPEN、21 からは ISO2002 も加わります。
- 21 より前は、相対ファイルと索引ファイルの `OPTIONAL` と `ORGANIZATION` のない `INDEXED` が ANS85（21 からは XOPEN）、`RECORD` のない `ALTERNATE` が OSVS、VSC2、MF で囲まれます。
- `WHEN SET TO FALSE` は 19 で MF、20 から ISO2002、21 から ENT が加わります（HRLHLHPDF415IMG、GUID-EF1A710F）。
- `READ` の分割キーは 19 で MF、20 から ISO2002 と MF（`lrpdfb10`、HRLHLHPDFB10IMG）。
- `SET` の `OF` のない `ADDRESS` はレベル 22 より前は ISO2002 と MF です。4.0 から 6.0 には書き方 3 のほかに `OF` に下線のない書き方 4 があるからです（HRLHLHPDFC55IMG、HRLHLHPDFC10IMG）。書き方 2 の `FALSE` は 19 と 20 では書き方の記号 ANS85 の下だけで、21 から MF、ENT、ISO2002 の囲みです（HRLHLHPDFC09IMG、GUID-5A2A8882）。
- `CLASS-ID` の `USING` と `METHOD-ID` の `REDEFINE` は 19 では囲みがなく、ページの記号 ISO2002 と MF の下にあり（lrpdfx03、lrpdf109）、20 から NET と JVM の囲みです。

`FLAG` は `SET` の書き方 21（NET JVM、GUID-CAD90412）を報告しません。これは .NET のデータ項目に設定するもので、書き方 6（identifier-5 TO identifier-6、HRLHLHPDFC12IMG）と区別できるのは .NET アセンブリの型だけですが、Cobaltite はそれを読みません。GUID-CAD90412 の仕様の known 行がこれを固定しています。

3.0 だけが 4.0 と違うところ（行順ファイルの書き方全体を ISO2002 でも囲む `lrpdf207`、COMP-5 を MF、XOPEN、OS390 で囲む）は、レベル 19 が 4.0 でもあるので、`FLAG` は 4.0 に従います。

### JVM COBOL リファレンス

11.0 の JVM COBOL リファレンスの 84 の図から Micro Focus に取り入れたもの：

- インデクサー、つまり手続き部の見出しを持つ `INDEXER-ID` と `END INDEXER`（GUID-3148BD21）。
- 属性の型 `ATTRIBUTE-ID` ...`END ATTRIBUTE`（GUID-61E69698）と、属性でプロパティ名の前に置く `NAME`（GUID-88EDFF44）。
- プロパティのアクセサーの前の `PROCEDURE DIVISION` の語（GUID-DC9A6B61）。
- シグネチャの `YIELDING`（GUID-6B8BB4BF）。
- 手続き部の見出しの `PARAMS`（GUID-ED0FD1A6）。
- `IS` を省いた `CONSTRAINTS`（HRLHLHPDF212IMG でも下線がありません）と型指定子（GUID-C9A2889E）。
- 型、`STATIC`、アクセス修飾子、属性を持つレベル 78（GUID-AD6B1202、GUID-F371F594）。
- 式：型のない、または `SIZE` のある `TABLE OF`、名前付き引数の前の `PARAM`/`PARAMETER` とプロパティ初期化子の前の `PROP`/`PROPERTY`、`NAME OF TYPE ...`（メンバーだけの `NAME OF` は修飾されたデータ名のまま）、`CONTAINS`、`AWAIT` と `INVOKE AWAIT`（NET）、`RUN` と `METHOD`（GUID-CF8F85BD）。

Enterprise Developer 9.0 にあり 10.0 で消えたもの：`PERFORM VARYING AUTO`、`THROUGH` 定数、`VARYING ...UNTIL EXIT`、複数の宣言または `AUTO` を持つ `USING`（GUID-0A827FF0）、関数として呼ぶ節の `BY REFERENCE`、`VALUE`、`CONTENT`（GUID-507DB86F）、パラメーター化セクション全体（9.0 の GUID-5F718DAC、GUID-7241BE36、GUID-B798A606。10.0 にはこれらのページがありません）。11.0 と 12.0 の英語のページがまた描いているので（GUID-4FAFD785、GUID-1C3D56C7、GUID-B01D26E1、GUID-BDFEB990）、レベル 24 では受け付け、レベル 23（10.0）だけが報告します（印 `MF<23 MF>=24` と `MF=23`）。テスト：`micro_focus_by_the_jvm_cobol_reference`、`by_value_is_no_subscript`。

- `IF` の `OTHERWISE`（GUID-59F456BD）は `OSVS`、`DOSVS`、`VSC2"1"`、`"2"` がなければ取りません：これらだけがこの語を予約し（HRLHLHARES01U005、マネージ COBOL は予約しません）、語を必要とする構文はその語が予約されている場合にだけあるからです（HRLHLHNOTN）。
- ブール項目の `COMPUTE`（HRLHLHPDF809 の書き方 2）は、算術式のブール演算子ですでに取り入れられていました。

書き写したものには、JVM COBOL リファレンスの 84 の図もあります（2026-12-17）。そのページには枠もアイコンもないので、仕様は Micro Focus が各文を受け付けることだけを確かめます（`flag: none`）。`FLAG` は言語リファレンスの図で確かめます。これで変えたもの：

- `GIVING` の前に複数の作用対象を持つ `ADD ...TO`。`JVM` を持たない方言では `FLAG` が報告します（GUID-44434CA3）。
- デリゲートの `RUN` の引数、名前付きのものも（GUID-23BEDA32）。
- 作用対象の前の `AWAIT` と `RUN` は名前ではなく式を始めます。
- `SIZE OF` の `OF` は省略可（`ERROR` の前を除く）で、後にリテラルも書けます（GUID-59636E7F）。
- `CLASS-ATTRIBUTES` と `ASSEMBLY-ATTRIBUTES` には句をいくつでも書けて、その後に終止符が来ます。空の段落は water にされていました（GUID-7F66976D、GUID-D063F048）。
- プロパティとインデクサーには、メソッドと同じく見出しなしの局所データ項目を書けます（GUID-CECE5B23、GUID-C995F192）。
- `INDEXER-ID` には名前がなく、型が先に来ます。マニュアルの例はすべてそう書いています（GUID-DE841EF9）。
- レベル 78 のフィールド名の後の `ATTRIBUTE` とアクセス修飾子は、その型と取られていました（GUID-DFCD0020）。
- `- - ID1` のように演算対象の前の符号を重ねられ（レベル 16 から）、`INSTANCE OF` の前には任意の式を書けます（レベル 19 から）（GUID-CF8F85BD）。

図の誤りと見て、仕様の `known` 行で固定したもの：

- `INSPECT ...REPLACING TRAILING` で下線のない `BY`（GUID-33597538。他ではどこも下線あり）。
- メソッドのシグネチャの `RETURNING` の型の後の省略記号（GUID-39FA2022。メソッドが返すのは一項目）。
- データ名の後に `OF` も `IN` もなく続く名前（GUID-A564417D。修飾語にはどちらかが要る、HRLHLHCLANU045）。

このリファレンスが決して下線を引かない大文字の語（`NEW`、キャストの `AS`、`TYPE OF`、`METHOD`）は必須と取ります。名前の後に描かれた `ATTRIBUTE-ID` の終止符は、GUID-88EDFF44 の例どおり句の後に書きます。描かれていない `CONSTRAINTS` の終止符は、そのページの例と HRLHLHPDF212IMG どおりに書きます。

このリファレンスのページは 8.0 より古く、8.0 は「マネージ COBOL リファレンス」の名前を変えただけです（3.0 の GUID-8C5F2B20 がリンクしています。2026-12-18）：

- spec が 8.0-11.0 としていた 89 の図のうち 81 は、Visual COBOL 3.0 から 7.0 のページでバイト単位で同じです（RAISE 文は 4.0 を除きます。4.0 のページは別の図を描いています）。そこで spec は 3.0-11.0 とし、本のすべてのレベルが受け付けます。
- 再帰する unary-expression は Enterprise Developer 2.1 のページにもあり（レベル 16）、任意の式の instance-of-expression は 3.0 からです（レベル 19。2.3 にはありません）。
- `AWAIT` と `INVOKE AWAIT` は 5.0 で（レベル 20。Cumulative Changes of Visual COBOL for Visual Studio 10.0、p. 45）、`NAME OF` と JSON の `CONVERTING`、`SUPPRESS` 指定は 8.0 で（レベル 22。Cumulative Changes 12.0、p. 41）入りました。これらの spec は `before: flagged` です。

テスト：`crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_managed_expressions_by_level` と `diagrams_of_micro_focus`。

### 持ち込んだリリースごとの構文

構文を、それを持ち込んだリリースで分け、各版の変更一覧（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0）に従って、厳格モードではその前のレベルで報告します：

- レベル 18（2.2 Update 2、84 ページ）から：`XML GENERATE` の `NAME`、`TYPE`、`SUPPRESS`。
- レベル 19（3.0、68 ページ）から：失敗すると null になるキャスト `AS IF`（GUID-CF8F85BD の cast-expression の本文にあり、図にはありません）。
- レベル 20（5.0、57 ページ）から：ISO 2002 の条件付きコンパイル `>>DEFINE`、`>>IF`、`>>ELSE`、`>>END-IF`、`>>EVALUATE`、`>>WHEN`、`>>END-EVALUATE`（3.0 と 4.0 に GUID-2C559AC9 はありません）。
- レベル 22 から、8.0（41 ページ）が持ち込んだもの：`JSON GENERATE` と `JSON PARSE` の `NAME` の `OMITTED`、`SUPPRESS` の `WHEN` 指定、`CONVERTING`（8.0 の GUID-EA039140、GUID-B0078DBA が最初に描きます）、JVM COBOL の `NAME OF` 式（このレベルからは、ほかの名前で修飾された名前より先に試します：`NAME OF TYPE ...`、メンバーの `NAME OF`）。
- レベル 22 から、9.0（37 ページ）が持ち込んだもの：パラメーター付きのセクション、それへの `PERFORM`、関数として呼ぶセクション、指令 `>>JAVA-CALLABLE` と `>>JAVA-SHAREABLE`。
- レベル 23（10.0、32 ページ）から：
  - `FREE ADDRESS OF`（10.0 と 11.0 の GUID-AA225442 は今も `FREE` データ名-1 だけを描きます）。
  - `JSON GENERATE` と `JSON PARSE` の `ENCODING`（10.0 と 11.0 の GUID-EA039140、GUID-B0078DBA には描かれていません。書き方は IBM Enterprise COBOL 6.4 と同じ）。
  - `FUNCTION-ID` の `ENTRY-NAME` と `ENTRY-INTERFACE`（10.0 は注記として扱い、Micro Focus のどのページにも描かれていません。書き方は IBM Enterprise COBOL 6.4 の Language Reference 95、97、114 ページの `ENTRY-INTERFACE [IS] {STATIC | DYNAMIC | DLL}`、`ENTRY-NAME [IS] {COMPAT | LONGUPPER | LONGMIXED}` で、順序は自由。IBM でも 6.4 から）。

印は不要：

- 6.0 のネイティブ COBOL のデータ項目の `CONSTANT` と `DECLARE`（51 ページ）。マネージド COBOL には以前から同じ構文があり（2.0、101 ページ。2.2 Update 1、88 ページ）、プログラムをマネージドにするのはソースではなく指令 `ILGEN` と `JVMGEN` だからです。
- 6.0 の `PIC U`（51 ページ）。`USAGE UTF-8` の項はサポートしないので、どのレベルでも拒否します。
- 9.0 の ENTCOBOL 方言の利用者定義関数（37 ページ）。`FUNCTION-ID` は 3.0 から描かれています（HRLHLHPDFX08）。
- 9.0 の Java 静的メソッドの呼び出しも同じで、定数の `CALL` です。
- 9.0 の定数 `__unix`、`__windows`、`__dotnet`、`__jvm`、`__native` も同じで、`$IF` の中の名前です（前処理がまだ定義しないことは todo.md にあります）。

組み込み関数も同じ変更一覧に従います：

- レベル 18 から（2.2 Update 2、84 ページ）：`ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH`。
- レベル 21 から（6.0、50 ページ）：`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`。`TEST-DATE-YYYYMMDD` と `TEST-DAY-YYYYDDD` も同じ（7.0、45 ページ）。
- レベル 22 から（8.0、41 ページ）：`COMBINED-DATETIME`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-PAST-MIDNIGHT`、`SECONDS-FROM-FORMATTED-TIME`、`TEST-FORMATTED-DATETIME`、`UUID4`。

テスト：`micro_focus_by_the_list_of_changes`。

マネージド COBOL のレベル：

- レベル 12 から：`ENUM-ID`、`DELEGATE-ID`、`VALUETYPE-ID`、`PROPERTY-ID`、修飾子 `STATIC`、`TRY`。Net Express 5.0 と Server Express 5.0 の予約語表（lhares01）が指令 `NET` でこれらの語を挙げ、それより前の表にはないためです。これは予約語の表で構文図ではなく、レベル 12 のうち 5.0 より前の製品（Net Express 4.0）は区別できません。変更一覧が 2010 R4 とするのは JVM COBOL についてだけです（103 ページ）。
- レベル 16 から：`SHARING PARENT`、`EXTENSION`（メソッドの見出しでは `STATIC` も。3.0 と 4.0 の GUID-77E5950C。それらの `lrpdf109` はネイティブのメソッド見出し）、`SYNC` 文（それ以前の予約語表の `SYNC` は句）、`USING` の前に `GIVING` を書く `CALL`（2010 R4、103、104 ページ）、`DECLARE`、`GETTER`、`SETTER`、`INDEXER-ID`（2.0、101 ページ）、`ATTACH`、`DETACH`、委譲の `RUN`、`+` と `-` による委譲の結合（2.2、92 ページ。一覧は委譲とイベントの機能の一部が以前の版にもあったと書きますが、どれかは書いておらず、ここにあるそれより前のページにもありません）。
- レベル 18 から：`ATTRIBUTE-ID`（2.3、81 ページ）と `VOLATILE`（2.3 Update 1、75 ページ）。

テスト：`micro_focus_managed_by_level`。

レベル 22 から：`::` による修飾（9.0、37 ページ。Cumulative Changes 10.0、22 ページ）。9.0 の HRLHLHCLANU045F001 の書き方 5 `data-name-2 :: data-name-1` で、最も外側の名前が先に来て、`data-name-1 OF data-name-2` と読みます。10.0 と 11.0 の日本語のページにはこの書き方がもうありませんが、それを取り除いたとする変更一覧はなく、10.0 のリリースノートも `::` を挙げているので、22 からずっと受け付けます（テスト `qualification_with_colons`）。

レベル 23 から：添え字付きの `::` による修飾。名前ごとに自分の添え字を付け、上位の名前から順に与えるので、`x0(2)::x1(2)` は `x1(2, 2)` です（10.0 の英語のページの Qualification の書き方 5、MINrWe_o30Xc_kMAiR6GUg。12.0 の Uniqueness of Reference の書き方 5、rdKjEpNx2UUJISRjn3bDAA。9.0 の書き方 5、GUID-CC7AE3C9 には添え字がありません）。

- 構文解析はこれらの語をマネージ COBOL のメンバーアクセスとして読みます。最初の名前がオブジェクト参照でもポインターでもない項目で、最後の名前がその中の項目なら、解析が修飾として解決します。
- 添え字には、その名前か、それを含む項目に OCCURS が要ります（General Rules for Format 5）。
- 解析はレベル 23 より前と、MF 以外の方言の `FLAG` でこれらを報告します。ページは書き方 5 に ROCKET の印だけを付けているからです。
- テスト：インタープリターと Java の `qualification_with_colons_and_subscripts`。

レベル 23 から：ポインターの参照（10.0、32 ページ）。インタープリターと Java が実行します。ポインターのアドレスにある、そのポインターの TYPEDEF の記憶域です（Pointer Dereferencing：10.0 の英語のページの la9sNSuv1cVrJ577_SFSKA、11.0 の WoWFAJ7zUmUivFsBpzWUHQ、12.0 の 6fVuN8Enwj7ZJXsKAYELdw。Pointer Examples：10.0 の SxqxYvQ3NfNo9YB4zwNvCw、12.0 の qqNOPpe~Z704NBM_GMmKGw）。10.0 のページは docs.rocketsoftware.com に新しい ID で見つかりました（[evidence.md](evidence.md#mf-pointer-dereferencing)）。

- 型付きポインター：`USAGE POINTER [TO] typedef-name-1`。`TO` に下線はありません（USAGE、10.0 の orn0QZ4XgkL2ETAB_kfGIw）。11.0 と 12.0 は `TO` を ROCKET で囲みます（GUID-2A637728）。
- 書き方 1、`pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`。構成要素の後に添字と部分参照を書けます（`p1::array1(2)(2:1)`）。`pointer-1 :: name` は修飾の書き方 5 やマネージ COBOL と同じ語で、ポインターであることは解析が見分けます。
- 書き方 2、`{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`。DISPLAY と ACCEPT では `AT` の前の名前を画面の位置として構文解析します。`AT` の後の名前がポインターなら、解析が参照として扱います（例の `display array1(2) at p1`）。
- `AS` による型の変換：ポインターや `ADDRESS OF` の後に書きます（SET など）。ないときは、SET の両側の TYPEDEF が一致しなければなりません。どちらかが PIC X なら別です。
- 型のないポインターは、部分参照付きの `DATA` だけです。そのバイトには TYPEDEF がないので、解析が拒否します。
- 構文解析で見分けられないものは、レベル 23 より前と、`FLAG` が MF 以外の方言のときに解析が報告します（MF で囲み）。
- PERFORM の条件の中の参照は拒否します。ポインターが変わった後で条件をもう一度判定するからです。Java は TYPEDEF ごとに領域が 1 つなので、同じ TYPEDEF への 2 つのポインターを 1 つの文で使うと拒否します。
- Pointer Examples の最初のプログラムは `"abcde"` を `n1::array1(2)(2:5)` に転記しますが、ARRAY1 の 5 文字を超えるのでここでは拒否されます。テストは `(2:4)` にしています。
- テスト：インタープリターと Java の `pointer_dereferencing`。


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL：言語リファレンスと構文図

IBM Enterprise COBOL for z/OS の言語解説書（4.2、5.2、6.1 から 6.4、`reference/ibm/`）の構文図も同じ方法で `tests/diagrams/ibm/` に書き写し、テスト `diagrams_of_ibm` が照合します。図のある版はその各文を受け付け、構文が新しく加わった場合はそれより前の版が報告します（`before: flagged`）。

書き写したもの：300 のうち 298（99.3%、2026-12-18）、テストの出力どおり。

### 構文図の見つけ方

- これらの PDF の構文図はベクター図形で、テキストには語はあっても線がないため、ページの画像から書き写します。
- 一覧（`lists/ibm/`、本の部ごとに一つ）は 6.4 の枠付きの図を挙げ、そのうち構文は 300 です。PDF の枠から見つけたもので、部を書き写すたびにページと照合します。
- 枠から数えた当初の数は 327 でしたが、ページと照合すると、そのうち 27 は枠に入った表でした（720-721 ページの定義済みコンパイル変数の表 75、729-743 ページの付録 A「IBM 拡張」の表 79、788 ページの付録 I の表 85）。そのため `not-syntax` とし、数は 300 になりました。
- `syntax` でない行はどれも、リストの `why` 列に理由（ページと表）を書いています。

### 部ごとに書き写したもの

- 第 1 部の言語構造（定数、修飾、添字、部分参照、関数参照）。
- 第 2 部のソース単位の構造。
- 第 3 部の IDENTIFICATION DIVISION。
- 第 4 部の ENVIRONMENT DIVISION。142 ページの assignment-name の形と、144-145 ページのファイルの環境変数の内容は `run-time` で、実行時ライブラリーがそこから取るものと照合します。規則は `run.files.variable-contents` です。132 ページの `XML PARSE ... VALIDATING` の XML スキーマの値は、`VALIDATING` がプログラムの変換時に拒否されるので `no-rule` です。
- 第 5 部の DATA DIVISION。208-210 ページの PICTURE 記号の表と 250 ページの表は `not-syntax`、214 ページの外部浮動小数点 PICTURE 文字列の形はその部分として書き写しました。
- 第 6 部の PROCEDURE DIVISION。303 ページの枠のように見えた表は `not-syntax` です。
- 第 7 部の組み込み関数。`NUMVAL` と `NUMVAL-F` の引数の三つの形式（605、609 ページ）は実行時の文字列なので、Micro Focus と同じく実行時ライブラリーと照合します（`check:`、種類 `run-time`。`NUMVAL-F` の符号は数値の前だけで、規則 `run.numval-f-sign` です）。
- 第 8 部のコンパイラー指示文とコンパイラー指令。720-721 ページの定義済みコンパイル変数の表と、729-743 ページの付録 A「IBM 拡張」の表は `not-syntax` です。
- 付録：付録 D の `DEBUGGING MODE` 付きの `SOURCE-COMPUTER`（760 ページ）を書き写しました。付録 G の QSAM ファイルの assignment-name の形式（782 ページ）は 142 ページと同じく `run-time`、付録 I の表（788 ページ）は `not-syntax` です。

### 版ごとに変わったもの

第 2 部から第 8 部までは、それより前の版をページごとに 6.4 と照合しました。同じに描かれているものは 4.2 から検査し、新しいものはそれより前の版が報告し、描き方の違うものには専用の spec があります（`lr318a@4.2-6.2.ebnf` など）。

- `CONTENT-OF` は 6.4 で受け付けられ（SC27-8713-03 の第 41 章、537 ページ）、各関数が加わる前の版はそれを報告します。
- `CALL` は 6.3 から `AS FIXED LENGTH` を受け付けます（318 ページ）。
- `JSON GENERATE` と `JSON PARSE` の `INDICATING`、`ENCODING`（整数または `FROM CODEPAGE`）、`IGNORING`、`JSON NULL` は 6.4 だけが受け付け（370-371 ページと 383-384 ページ）、`IGNORING` の形は `[JSON] NULL FOR {ALL | identifier}` です。
- `RETURN` はどの版でも `AT END` を省けます（431 ページ、4.2 と 5.2 も同じ）。そのため `RETURN MY-FILE` を拒否していた Koopa の stage テストは、今はそれを受け付けます。
- `INITIALIZE` の `REPLACING` の前の `THEN` は、`FILLER`、`VALUE`、`DEFAULT` と同じく 6.1 から受け付けます（4.2 と 5.2 は `REPLACING` だけを描いています）。
- `JSON GENERATE` の `CONVERTING` と `SUPPRESS` の WHEN 句は 6.2 から受け付けます（APAR PH28546 と PH32356、6.2 の Summary of changes）。6.1 はどちらも描いていません。
- `SET LENGTH OF`（形式 8）は 6.3 から受け付けます。
- `COPY` と `REPLACE` の `LEADING`、`TRAILING` は 5.2 から受け付けます（4.2 は被演算子と疑似テキストだけを置き換えます）。
- コンパイラー指令は各版の Summary of changes に従い、`CALLINTERFACE` は 5.2 から、`INLINE` は 6.1 から、`DEFINE`、`EVALUATE`、`IF` とその条件は 6.2 から、`DATA` は 6.3 から、`JAVA-CALLABLE` と `JAVA-SHAREABLE` は 6.4 で受け付けます。4.2 にはコンパイラー指令がありません。

採らないもの、報告しないもの：

- 6.2 の `XML GENERATE` の図には `CONVERTING phrase-1` がありますが、採りません。phrase-1 は `JSON GENERATE` の下でしか定義されておらず（6.2 の 333 ページ）、`XML GENERATE` の本文に `CONVERTING` はなく、6.1、6.3、6.4 も描いていないからです。
- `SET`（形式 6）の `ENTRY identifier-9` は 6.4 のユーザー定義関数ですが（445 ページ）、パーサーには `identifier-8` と同じに見えるため、それより前の版は報告しません（lr445a の `known` 行）。

### 部ごとに変わったもの

第 5 部から：

- `GROUP-USAGE UTF-8`（198 ページ）は 6.3 から受け付け、用途の後の `NATIVE`（237 ページ）はどの版でも受け付けます（4.2 にも描かれています。SC23-8528-01 の 242 ページ）。
- ミレニアム言語拡張の `DATE FORMAT [IS] date-pattern` は 4.2 だけが受け付けます（SC23-8528-01 の 193、196 ページ。5.2 は date-format-clause を描いていません。187 ページ）。
- PICTURE 文字列の記号 U は 6.3 で加わりました（207 ページ）が、パーサーは PICTURE 文字列の記号を検査しないため、それより前の版でも報告されません（lr207a の `known` 行）。
- `RECORD VARYING` はどの版でも `FROM` のない `TO integer` や `CHARACTERS` だけを受け付けます（187 ページ）。

第 4 部から、どの版でも：

- environment-name とその mnemonic-name の間の `IS` は省けます（125 ページ）。
- `FILE-CONTROL` の順編成と相対編成の記述項にも `PASSWORD` があります（139、141 ページ）。
- `RERUN` の `ON` は省けます（154 ページ）。

第 3 部から：114 ページは関数定義の `ENTRY-INTERFACE` と `ENTRY-NAME` を `AUTHOR` と同じく注記項目付きで描きますが、115 ページはそれらに意味を与えています（「ENTRY-INTERFACE controls the type of generated code for an invocation to this user-defined function or function prototype」）。そのため文法はここでもプロトタイプの値（`STATIC`、`DYNAMIC`、`DLL`、`COMPAT`、`LONGUPPER`、`LONGMIXED`）を受け付け、注記項目付きの文は lr114a の `known` 行です。

第 2 部から：84 ページは入れ子のソースプログラムを、どれも省略できる 4 つの部の後に描いているので、IBM では手続き部のないプログラムの後にも入れ子のプログラムを置けます。Micro Focus はそれを手続き部の中に描いており（HRLHLHPDF101）、ほかの方言ではそのままです。

第 8 部から：`BASIS`、`DELETE`、`INSERT` の前の順序番号は 1 桁目から 6 桁目（685、697、699 ページ）、つまり固定形式の順序番号領域にあり、そこでは受け付けられます。テストは順序番号領域のない自由形式で書くので、それらの文は `known` 行です。

第 1 部から：部分参照と関数一意名の図（75、77 ページ）はどの関数にもいくつでも引数を許しますが、文法は関数ごとに引数を検査します。そのため、引数を取らないか 1 つだけ取る `RANDOM`（621 ページ）に引数を 2 つ与えた文は `known` 行です。

<a id="rm-diagrams"></a>

## RM/COBOL：言語リファレンスと構文図

RM/COBOL Language Reference Manual バージョン 12 第 2 版（`reference/rm-cobol/rm-cobol-12-language-reference.pdf`）の一般形式は `tests/diagrams/rm/` に書き写し、テスト `diagrams_of_rm` が方言 `RM` で確かめる。書き写し済み：第 1 章から第 6 章、すなわち全体、335/335 行（100%、2026-12-18、テストの出力による）。

RM 方言のバージョンは 1 つで、XML の文は数えない。バージョン 12 のほかの 2 冊には構文図がないからである：

- 12.14 の補足はどの一般形式も変えない。その唯一の規則の修正 RPI 608784 は、ファイル管理記述項で ORGANIZATION LINE または BINARY を RECORD DELIMITER の後に書けるようにする。
- 12.20 の XML Extensions ガイドは文を構文図ではなくパラメータの表で示す。

構文図の書き写し方：

- この PDF では構文図の語がテキストなので、必須語の下線とともに抽出し、ページの画像と照らし合わせた。
- リスト（`lists/rm/`、章ごとに 1 つ）は構文図ごとに 1 行で、構文図が次のページに続くところは続きを別の行にする。
- 図（原始プログラムの形式、LINAGE のページ配置、PERFORM VARYING と SEARCH の流れ図、実行範囲の例）は種類 not-syntax の行で理由を書き、数えない。

これらのページによる文法の修正：

- ピリオドの代わりの `END-COPY` と `END-REPLACE`（44、48 ページ）。
- 指令 `>>IMP MARGIN-R`（50 ページ）。
- `IN` または `OF` を伴う特殊レジスタ `COUNT`、`COUNT-MAX`、`COUNT-MIN`、`HIGHEST-VALUE`、`INITIAL-VALUE`、`LENGTH`、`LOWEST-VALUE`、`MAX-VALUE`、`MIN-VALUE`、`PROCEDURE-NAME`、`PROGRAM-ID`（14–22 ページ、および `ADDRESS IN`、14 ページ。`LENGTH IN` はリテラルにも使える、17 ページ）。
- `IS` のない呼び名句（71 ページ）。
- 語 `ALPHABET` を書かないアルファベット名句（64 ページはこの語に下線を引いていない）。

この最後の形は SPECIAL-NAMES 段落そのものの中でだけ受け付け、登録集原文の中では受け付けない：登録集原文では、名前の後に `IS` とリテラルが続いても、文やほかの部の句であり得るからである。また、その種類は EBCDIC 以外の名前ではない。EBCDIC は RM/COBOL の唯一のコード名であり（表 2、11 ページ。66 ページ）、そのため、スイッチ名の後に `IS` のない呼び名が続く形（71 ページ）はこの句と取られない。

構文解析器が読み飛ばしていた箇所の修正：

- ファイル管理記述項の `CODE-SET`（80 ページ）、`COLLATING` のない `SEQUENCE`（81 ページ）、整列併合ファイルの装置 `SORT`、`SORT-MERGE`、`MERGE`（87 ページ）。
- `VALUE OF LABEL`（107 ページ）。

語 `ALPHABET` を書かないアルファベット名句は ACUCOBOL-GT にもある（その Reference Manual の 4-6 ページ。種類も同じ）。

第 4 章と第 5 章による文法の修正：

- `FROM` がなく `TO` がある `RECORD VARYING`（105 ページ）。
- 関係演算子とリテラルによる条件名の値（115、146 ページ）。
- `AS` を省略できる `SAME AS`（136 ページ。以前の文法は根拠なく RM で拒否していた）。
- バイト数を伴う `BINARY`、`COMPUTATIONAL-4`、`COMPUTATIONAL-5`（`COMPUTATIONAL` は伴わない、140 ページ）。
- どの演算対象の前にも `NOT` を書け、`**`、`EXCLUSIVE [OR]`、`SIZE`、リテラルの `LENGTH`、`DATE-COMPILED`、括弧を使えるレベル番号 78 の定数式（149 ページ）。
- 画面の句：色名を伴う `BACKGROUND` と `FOREGROUND`（168、172 ページ。これらの語はそこでは文脈依存のキーワードで、表 37、450 ページ、画面名ではない）、`BLANK REMAINDER`（169 ページ）、数のない `COLUMN` と `LINE`（170、173 ページ）、`NO HIGHLIGHT`（173 ページ）。
- 部分参照の中の `JUSTIFIED [RIGHT]`（182 ページ）。
- 手続き部の見出しで `USING` の前の `GIVING` または `RETURNING`（189 ページ）。
- ファイル名、`INPUT`、`OUTPUT`、`I-O`、`EXTEND` の 1 つ以上を書ける USE 文（198 ページ）。

第 6 章による文法の修正：

- 無条件文の間の `THEN`（251 ページ）。
- `STATUS` のない `ACCEPT ... FROM EXCEPTION`（252 ページ）。
- 端末入出力の ACCEPT と DISPLAY で、位置の指定と `MODE IS BLOCK` の前の `WITH`、任意の順序の指定、ACCEPT ではそれぞれの指定を伴う複数の項目（255、264、265、303、308、309 ページ）。
- `USING` の前の `GIVING` または `RETURNING` を伴う CALL（279 ページ）。
- KEY 指定と方式を省略でき、`TERMINAL` だけも書ける DISABLE と ENABLE（298、318 ページ）。
- 任意の言語名を伴う `ENTER`（321 ページ）。
- `TO VALUE` の前に複数の種類を書ける INITIALIZE（333 ページ）。
- INSPECT TALLYING の `FIRST`（337 ページ）。
- `OPEN EXCLUSIVE`（358 ページ）。
- LOCK 指定の後の `INTO` を伴う READ（379 ページ）。
- `WITH` のない `DATA` を伴う RECEIVE（387 ページ）。
- `AT END` のない RETURN（391 ページ）。
- `FROM` の後にリテラルを書ける SEND（401 ページ）。
- 複数の組を書ける指標名とポインタの SET（405、406 ページ）。
- `START ... KEY IS FIRST` または `LAST`（416 ページ）。
- 一意名を伴う `STOP`（424 ページ）。
- `ON NEXT PAGE` を伴える WRITE の `BEFORE` または `AFTER` `TO LINE`（436、439 ページ）。

手続き名も無条件文もない PERFORM は、365 ページがどちらかを求めるので拒否される。spec は `known:` でそう書く。

<a id="hitachi-diagrams"></a>

## Hitachi COBOL2002：拡張仕様編と構文図

「COBOL2002 言語 拡張仕様編」04-70（`reference/hitachi/3021-3-605-60.pdf`）の形式は `tests/diagrams/hitachi/` に書き写し、テスト `diagrams_of_hitachi` が方言 `HITACHI` で確かめる。書き写したもの：1 章から 25 章、348 のうち 348（100%、2026-12-18、テストの出力による）。

- ページに疑問があるときは前の版（3021-3-605-50、605-40、3020-3-D45-Q0）も読んだ。
- この本は拡張仕様だけを載せる。標準の形式は「COBOL2002 言語 標準仕様編」にあるが、これは CD-ROM でしか発行されず、手元にない。一覧ではそれらを missing とし、数えない。
- 番号は `pdfimages` が出す各ページの画像の順による。画像でなく枠付きの文字で組まれた形式（9 章と 22 章）は、形式と一般形式の見出しを画像とページごとに突き合わせて見つけた。
- 下線のない語は本の記法どおり省略できるとするが、そう読めないところは除く：SET の `TO`、ACCEPT の `FROM`、`SELECT`、`SYSCSV`、関係演算子の `OR`。
- 99 行は例、図、表（not-syntax）、5 行は標準仕様編の形式（missing）で、21 章と 23 章には独自の形式がない。

これらのページによる文法の修正（どれも `HITACHI` だけ）：

- `IS` のない機能名（`ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE`、190 ページ。`COMMAND-LINE`、193 ページ。`SYSCSV`、334 ページ。`CDECL`、`STDCALL`、`PASCAL`、487 ページ）。
- 報告書の CODE 句の文字 `literal [IS] mnemonic-name`（122 ページ）。
- `DYNAMIC LENGTH STRUCTURE`（433 ページ）。
- ファイル管理記述項の ALTERNATE RECORD KEY の `FOR`（71 ページ）と `PASSWORD`（490 ページ）。
- `FIRST` か `LAST` の START（80 ページ）。
- `TO` があり `FROM` のない `RECORD VARYING`（56 ページ）。
- ファイル記述項の `OF` のない `VALUE`（382 ページ）。
- 通信記述項の句としての `NATIVE AREA`（141 ページ）。
- 画面の `COLUMN` と `LINE` の単独指定と `PROMPT`（215、219、222 ページ）。
- INITIALIZE の一つの指定に複数の項類（48 ページ）。
- 編集文字列を取る `USING` と CANCEL MESSAGE の省略できる `WITH`（282、286 ページ）。
- 句の名前を省いた CHARACTER TYPE 句の語と、注釈とみなす `FREE`、`SHORT`、`SHORT-1`（301-302 ページ）。
- `ADDRESSED [BY]` の前のデータ名の省略（309 ページ）。
- `OF` を省略できる `NULLIFY CURRENT OWNER` または `MEMBER`（369 ページ）。
- データベース条件 `CURRENT ... [IS] [NOT] ALSO CURRENT ...`、`CURRENT ... [IS] [NOT] NULL`、`set-view CONTAINS CURRENT ...`（372-373 ページ）。

文法が意図してそのままにしているもの（仕様では `known:`）：

- START の関係演算子の `OR` は必須のまま。80 ページでは下線がないが、関係演算子は標準仕様編のもので、ISO は `OR` に下線を引いている。
- SQL の `IN` 述語の並びは括弧に入れる（165 ページ）。
- 手続き名も無条件文もない PERFORM は拒否する（460 ページ、備考 (a)）。

<a id="acucobol-diagrams"></a>

## ACUCOBOL-GT：リファレンスマニュアルと構文図

ACUCOBOL-GT 8.1.3 リファレンスマニュアル（`reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf`）の形式も同じように `tests/diagrams/acucobol/` に書き写し、テスト `diagrams_of_acucobol` が方言 `ACU` の厳格モードで確かめます。書き写したもの：275 のうち 275（100%、2026-12-18）。

分母は 275 です：

- 2 章から 6 章の "General Format" と "Format N" の見出しすべて。
- 本文が見出しなしで示す形式（浮動小数点と 16 進のリテラル、2-5 と 2-6 ページ；`$END` と `$ELSE`、2-30 と 2-31 ページ；プログラム、2-34 ページ；条件、6-8 から 6-15 ページ；オブジェクト式、6-49 ページ；表の `SORT`、6-344 ページ）。
- 6.4.9 の句。

`lists/acucobol/` のリストは章ごとに一つ（6 章は三つ）で、275 行すべて `syntax` です。下線のある語は必須、ほかの大文字の語は省略可能です。PDF のテキストには線がないので、これはページの画像から読みます。

版：マニュアルの版は一つだけで、方言 `ACU` にはバージョンがないので、バージョンごとの報告はありません。

- extend 9.0 から 10.2 のリリースノートはその形式をどれも変えないので、各行は 8.1.3 から 10.2 のものです。
- リリースノートは、マニュアルに形式のない構文を加えます：`DISPLAY ... UPON ENVIRONMENT-VALUE`（9.0、ECN-3984）、`FUNCTION` の代わりの `$`（10.2、ECN-4489）、関数 `TRIM`、`COUNT-LEADING`、`COUNT-TRAILING`（10.2、ECN-4490）。文法の `ACU` には前のものはありますが、後のものはまだありません（todo.md）。
- 11.0 のリリースノートはここになく、その付録 F だけです。

### spec が受け付けるもの

210 の spec はすべて通ります。4250 の文のうち 2777 が受け付けられ（65.3%）、残りの 1473 はそれぞれ `known:` の行で、文法に足りないものとそのページを書いています。その大部分はグラフィカルな文と句です（`MODIFY`、`INQUIRE`、`DESTROY`、`CREATE`、`DISPLAY` と `ACCEPT` のウィンドウとコントロール、画面節のコントロール、`USAGE HANDLE OF`）。小さい不足は todo.md にあります。

二つの図は規則と食い違い、spec は規則に従います：

- `EVALUATE` の `ALSO` には下線がありません（6-221 ページ）が、主体と対象はそれで数えられます（6-222 ページの構文規則 5、6、8）。
- `INSPECT` の `TALLYING` は図では繰り返します（6-246 ページ）が、構文規則 6（6-246 ページ）と一般規則 8（6-248 ページ）では一つの句です。

これで変わったもの：

- `COPY RESOURCE`（形式 2、2-15 ページ）。プログラムのテキストには何も加えません。
- `COPY` の後の `INDEXED`。無視されます（2-17 ページの一般規則 3）。
- `PROGRAM-ID` のない見出し部の段落（3-2 ページ）。
- `ACTUAL KEY`（形式 2、4-24 ページ）。構文解析はしますが実行しません。

`ACU` に加えたもの（文法にそれぞれのページがあります）：

- `FROM` のない `RECORD VARYING ... TO`。
- `CANCEL ALL` と `CANCEL SORT`。
- `CHAIN ... ON EXCEPTION`。
- `CALL` と `PERFORM` の `IN THREAD` と `HANDLE`。
- `LOCK THREAD`、`STOP THREAD`、スレッドを待つ `WAIT`。
- `UNLOCK ... ALL`。
- `ROLLBACK TRANSACTION`。
- `USE` の形式 2、3、6。
- `READ BACKWARD` と `ALLOWING UPDATERS`。
- `WRITE ... NO CONTROL`。
- `UPON COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE`。
- `SET` の形式 5、6、10、13。
- 値だけの `EXIT PROGRAM` と `GOBACK`。
- `MERGE` と `SORT` の `KEY AREA`、ファイル一つの `MERGE`。
- `EVALUATE` の `= cond-obj`。
- `ASSIGN TO SORT`、`WITH COMPRESSION`、`COMPRESSION CONTROL`、`COLLATING` のない `SEQUENCE`、名前のない `RECORD DELIMITER`、`RELATIVE` のない `ACCESS RANDOM KEY`、`LOCK ON RECORD WITH ROLLBACK`、`APPLY LOCK-HOLDING` と `PRINT-CONTROL`（4-24 から 4-34 ページ）。
- マニュアルのとおり無視される `VALUE OF LABEL`（5-30 ページ）。

このうちインタプリタが実行しないものは拒否します（crates/cobaltite-interp/tests/programs.rs の `statements_of_acucobol_which_are_not_run`）。

`USE ... OBJECT`（6-374 ページ）で、構文解析器はすべての方言で空の宣言節を終わりなく繰り返していました：見出しを省いた宣言節には今は `USE` の文全体が必要で、何も読まない繰り返しは止まります（tests/issues.rs の `declaratives_with_a_use_which_does_not_parse`）。

<a id="note-4"></a>

## 注 4：Micro Focus のレベルごとの厳格モード

厳格モードは 3.0 から 11.0 のレベルごと（レベル 19 から 24）に分かれます。レベルは予約語を変え、ある語を必要とする構文はその語が予約されているときだけあります（HRLHLHNOTN）。残りは文法のレベル付きの印（`MF<20`、`MF>=21` など）が受け持ちます。

構文図のテストがこれを確かめます（`crates/cobaltite-parser/tests/diagrams.rs` の `diagrams_of_micro_focus`）：

- 各仕様はその構文図を画像に持つ版を挙げ、それらの版のレベルは各文を受け付けなければなりません。その構文図のほかの版のレベルは、それらの版が作れない文を報告しなければなりません。
- 3.0 にない構文図は、最初の版より前のレベルがその構文を報告するか（変更一覧によればその版で入った構文です：Cumulative Changes 12.0 と Visual COBOL for Visual Studio 10.0 の変更一覧）、受け付けるか（ほかのページか古い画像にあります）を `before:` で示します。`before:` のない構文図があるとテストは失敗します（67 のうち 67 にあります）。
- レベルは同じレベルの版を区別せず（3.0 と 4.0 は 19、8.0 と 9.0 は 22）、マネージコードとネイティブコードも区別しません。ページが違うところでは、そのレベルはどちらかのページにある形を受け付け、仕様の `known:` 行がそうした文をページとともに一つずつ挙げます。

ほかの場合：

- `::` による修飾（9.0）は、構文解析ではなく解析が報告します（`crates/cobaltite-interp/tests/micro_focus.rs` の `qualification_with_colons`）。
- 10.0 が 9.0 から外した構文（`PERFORM VARYING AUTO` と[上](#micro-focus-diagrams)に挙げるほかの構文、およびパラメーター化セクション）は、レベル 23（`MF:10.0`）だけで報告します。文法の印 `MF<23 MF>=24` と `MF=23`（`=` は一つのレベルだけの印です）によります。11.0 と 12.0 の英語のページ（レベル 24）がまた描いているからです。
- 3.0 より前の言語リファレンスは一部しかなく、構文図もすべて画像です（[上記](#micro-focus-diagrams)を参照）。レベル 19 より前は予約語、変更一覧（下記）、文法の印に従い、厳格モードはそれらのレベルでは ◐ のままです。3.0 からは各レベルを測っていますが、まだ ✔ のレベルはありません。各レベルが報告する数、出典のある例外、欠落は[版の表](compatibility.md)の注 4 にあります。
- Enterprise Developer 2.1 から 2.3（レベル 16 から 18）は構文図の本の「一部」の版で、一部だけ確かめています（下記）。
- すべてのレベルで：`FLAG"BS2000"`、`"MVS"`、`"SAA"` を `FLAGAS"S"` または `"E"` と使うと、それを表すアイコンがないため拒否し、`FLAGCD` も拒否します。

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 から 2.3（一部）

Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3（レベル 16、16、17、18、18）は、構文図の本に「一部」の版として入っています（`crates/cobaltite-parser/tests/diagrams.rs` の `MICRO_FOCUS` の `partial`）。その Strict と Syntax のセルは ◐ のままです。

- 仕様がこれらの版を名指すのは、その版のフォルダー（`reference/micro-focus/enterprise-developer-<v>-ja`）の図が、書き写した 3.0 の画像の構文を描いている場合だけです。`@2.1-…` の仕様を含めて、2.1 と 2.2 では 677 の図族のうち 547、2.2 Update 1 では 558、2.2 Update 2 では 564、2.3 では 571 です（2026-12-22）。テストがこの数を出力します。
  - これらの図の多くは 3.0 の画像と同じバイト列で、2.x のページ名が違う場合も同じです（たとえば `PERFORM` の `lrpdfb13.gif` は、2.x では `HRLHLHPDFB01`、3.0 では GUID-FF194F09 にあります）。
  - 残りは日本語で描き直されたものです（報告書作成機能の `atrwri01.gif` が `HRLHLHRWRI01IMG` に、リポジトリ段落の `lrpdf216.gif` がその 9 つの仕様に対応）。1 つずつ仕様と照らして読み、仕様の `#` 行に図の名前を書きました。
  - 2.1 と 2.2 のページは比較演算子の表 `Lrpdf616.gif` から `Lrpdf623.gif` にリンクしていますが、最初のダウンロードにはありませんでした。サイトは `lrpdf…` の名前で提供しており、バイト列は 3.0 の画像と同じです（reference/README.md）。
- これらの版のレベルは、その仕様の各文を受け付け、後の版がそれを超えて描く構文を報告しなければなりません。
- レベル 19（3.0 のレベル）の `known:` 行は、構文が同じなので、これらのレベルにも当てはまります（1306 の確認）。
- `by_level` と `before:` は 2.1 から始まります（2026-12-22、T0102）。2.x にない図族はどれも `before:` を持ち、その値は 2.1 から 2.3 のレベルでも確認します。`before: accepted from <version>` は構文が入った版を示します：XML GENERATE の `NAME`、`TYPE`、`SUPPRESS` は 2.2 Update 2 から（GUID-117DEEB2、GUID-846684AB）、フィールドの `CONSTANT` は 2.2 Update 1 から（GUID-E062B05B）で、12.0 の Cumulative Changes の 84 ページと 88 ページによります。
- `PARTIAL_OPEN` は空です：47 の図族すべてで 16 から 18 の確認が動き、すべて T0103 が外しました（根拠：[evidence.md](evidence.md)、「amc に残る 2.1 から 2.3 の英語の図」）。
  - レベルによる印（`Cobol.kg`、`Directives.kg`、テスト `micro_focus_2x_later_syntax_by_level`）。19 から：`ACCEPT FROM DATE-AND-TIME` と `DAY-AND-TIME`、`ACCEPT FROM ENVIRONMENT`（書き方 6）、`CHAIN` の `ON EXCEPTION` と `ON OVERFLOW`、DBCS、KANJI、JAPANESE の字類テスト、`$REGION`、マネージドの contains 式、`[x:y]` とプロパティの初期化、`COMPUTATIONAL(n)`、`SET` の `UP` と `DOWN` の前の `ADDRESS OF`、`INVOKE` で `OF` のない `ADDRESS` と `LENGTH`、`IS` のない `SIZE`（2.1 から 3.0 の lrpdf922 は下線を引き、4.0 は引かない）、`SET CONTENT` の値の並びの中の一意名。18 から：手続き部の見出しのないコンストラクターの文（2.1 から 2.2 Update 2 の GUID-123C80FB は手続き部全体を描く）、`READ` で `NOT` のない指定より前の `NOT AT END` や `NOT INVALID KEY`（順序どおりなら報告しない。英語 2.1 のページ HRLHLHPDFB02 は順序を固定した図を指し、2.2 Update 2 と 2.3 のサイトには順序を問わない図しかなく、順序を固定して描くページもない）、コレクションの `READ` と `DELETE` で定数のキーまたは値の後の `INVALID KEY`、`NOT INVALID KEY`、終わりの標識、型も値もない定数フィールド、`SET` で `TO` の代わりの `=`、`SERIALIZABLE`、`SEPARATE` のない `NUMERIC SIGN TRAILING`、`BINARY(n)`、`COMP-4(n)`、`COMP-5(n)`。
  - ページ付きの `known:` 行。文法がその版の別のページから同じ語を受け付ける場合、または変更一覧が年代を示す場合です：`RECORD DELIMITER`（2.1 のファイル管理記述項の書き方 1）、算術式を伴う `CALL BY CONTENT` と `BY VALUE`（2.1 の `CALL` の書き方 2）、`USAGE BIT` と RM の章の `BINARY`、`COMP-3`、`COMP-4`、`COMP-5`（2.1 の GUID-BA7A2ACD）、ネイティブの `SET` の書き方の `=` と 18 での `(n)`（2.3 のページ）、`SET` の複数の受け取り側項目（2.1 の書き方 1）、定数を伴う `ENTRY` と `SET ... TO TRUE` の繰り返し（2.1 の英語の図）、`PERFORM VARYING` とコレクションの `READ`、`WRITE`、`REWRITE`、`DELETE` の `KEY` と `VALUE`（Cumulative Changes 12.0、p. 101）、リストの `WRITE`（2.1 の `WRITE` の書き方 1 と 3）、`VALUE` だけの定数フィールド（2.1 の書き方 4）、反復子の宣言（VS 10.0 の Cumulative Changes、p. 90）、`ITERATOR-ID` のアクセス修飾子と属性句（2.1 のマネージ COBOL リファレンスのメソッドの見出し、GUID-CCCCC604、その版だけのバイト）、`METHOD-ID` で単独の `AS`、アクセス修飾子、`OVERRIDE`、`REDEFINE`、`FINAL`、`ABSTRACT`（2.1 の `HRLHLHPDFX06`）、17 からのメソッドのシグネチャ（Cumulative Changes 12.0、pp. 87、88）、RM の章の `ACCEPT` と `DISPLAY` の `AT` 一意名、`MODE IS BLOCK`、`WITH` と画面の指定、`ON EXCEPTION`（2.1 の `ACCEPT` の書き方 5 と `DISPLAY` の書き方 3）。
  - 欠け。出典のない `known:` 行として記録し、[todo.md](../todo.md) に未解決として載せます：`AT` の後の `POSITION`（2.1 から 2.3 のどのページにもない。RM の章は `AT` と `NUMBER` なしの `POSITION` を描く）、`>=`、`<=`、`EQUALS`、`EXCEEDS` の前の `NOT`（英語 2.1 の `HRLHLHPDF605IMG` にも、HRLHLHPDF60C が描く日本語 2.1 の `lhpdf605.gif` にもない。文法はこの演算子を `START` と共有し、ほかの仕様は 3.0 のページにより 3.0 より前でも `NOT EQUALS` を受け付ける）、16 と 17 での `PERFORM` の `USING`（ほかの仕様が 3.0 のページにより 3.0 より前でも受け付ける）、値が 1 つの `SET CONTENT ... TO (一意名)`（算術式として受け取られる）、ブールの `COMPUTE` の `EQUAL`、`EQUALS` とブール関数（2.1 の本文は `=` だけ。文法は書き方 2 と書き方 1 を区別できない）、`METHOD-ID` の修飾子の順序と組み合わせ、`FOR TYPE`（2.1 から 2.3 の図は順序を固定し、`FOR interface-name` を描く。文法は順序を問わない）、RM の章で `WITH` のない `ACCEPT` と `DISPLAY` の画面の指定、英数字定数の `AT` や `COLUMN`、`AT` のない `COLUMN`、一意名の `PROMPT CHARACTER`、`ON EXCEPTION` の後の `NEXT SENTENCE`（2.1 の `ACCEPT` の書き方 5 と `DISPLAY` の書き方 3 は `WITH` に下線を引く）。
  - ある版の amc サイトにだけあり、その版の読めるページが名指さない図では、レベルを早めません：2.2 Update 1 のサイトに `DATE-AND-TIME` のある図がありますが、19 からのままです。
- 3.0 と違う構文を描く 2.x の図には専用の仕様を作り、16 から 18 で必要な文法の印を付けます：通信記述名による修飾（`lrclan20.gif`、`lrclan26.gif`、`atdebu04.gif`）、`AS`、`FINAL`、`INHERITS` の後の複数のクラス、`USING` のいずれもない `CLASS-ID`（`lrooxt01.gif`）、`>=` と `<=` の前の `NOT` も `NOT EQUALS` も `NOT EXCEEDS` もない比較条件（`lrpdf605.gif`）、算術式のない添え字（`lrclan24.gif`）などです。
- どの図族も 2.1 を名指すか、2.x 用の仕様を持つか、`before:` を持ちます（2026-12-22）。2.1 の英語ページが参照するファイル名と、amc が返すバイト列だけで年代を決めた図は使いません。amc は 2.x のバンドルで 3.0 のファイルを返すからです。`STOP ITERATOR`、`INSPECT` の書き方 5、`ITERATOR-ID`、`XML PARSE` は代わりに 2.1 の本文から書き写しました（`@2.1-2.3`、`@2.1-2.2U1`）。本文が句の順序を決めていないところは、仕様の note に書いています。
- 2.x のページが挙げ、3.0 と同じバイト列の 15 枚の図（`reference/micro-focus/enterprise-developer-3.0-ja` に保存）は、そのページの本文と照合しました：11 枚は一致します。4 枚（マネージ COBOL リファレンスの DISPLAY、EXIT、メソッド、MOVE）は一部が図だけに頼り、仕様にそう書いています。2.1 の本文が同じ項目を指すとき、2.x の仕様は 3.0 の被演算子名を使い（HRLHLHPDF60B と 60C の比較条件）、RM/COBOL バージョン 2.0 の章の ACCEPT と DISPLAY の波括弧を 3.0 と同じく読みます。そのため、名前や描き方だけで異なる検査はありません。
- 2.x のマネージド COBOL リファレンス（www.amc.rocketsoftware.co.jp/manuals/ED21 から ED23）も同じように確認します。その各図族は、描いている 2.x の版を名指すか、`@2.1-2.2U2` などの仕様を持つか、`before:` を持ちます（docs/evidence.md）。

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 のレベルは 11.0 と同じ 24 なので、厳格モードは両者を区別できず、そのレベルではどちらかが描くものを受け付けます。その言語リファレンスと JVM COBOL リファレンスの構文の画像はすべて 2026-12-20 までに仕様と突き合わせ、653 個の仕様ファイルが 12.0 を持ちます。厳格モードはそのレベルと同じく ◐ です（[版の表](compatibility.md)の注 4）。

英語の言語リファレンスを 11.0 のものと比べた方法（571 の画像それぞれの `data-hash` による）：

- 556 は 11.0 とバイト単位で同じです。6 は新しく、5 は変わり、2 はなくなりました。
- 467 の仕様の版に 12.0 を加えました。432 は 12.0 の画像が 11.0 と同じで、仕様が書き写した日本語の画像と同じ大きさのもの、35 は大きさの違う 82 の画像のうち構文がその仕様と同じものです（下を参照）。
- 新しい図と変わった図の 11 には 12.0 の仕様があります（`@12.0`。新しい名前の 7 つの画像は `lists/b12.tsv`）。

文法がレベル 24 で受け付け、それより前のレベルで報告するもの：

- SET の書き方 24 と 25：`UP BY` と `DOWN BY` を伴う `SET LENGTH OF` と `SET SIZE OF`。
- 制御リテラル：エスケープ シーケンスを含む `C"..."` または `c'...'`。
- `ENTRY` の書き方 2 の作用対象の後の `CONSTANT`。
- `CALL` の作用対象の後の `AS FIXED LENGTH`。
- argument-2 と argument-3 を伴う `ULENGTH`。
- JSON GENERATE の `COUNT BYTES IN` と `COUNT CHARACTERS IN`。

ほかに変わったもの：

- JSON GENERATE と JSON PARSE の `INDICATING`、`IGNORING`、JSON `NULL` は、これまで Micro Focus では拒否していましたが、レベル 24 から受け付けます。11.0 で入り（11.0 のリリースノートの「They now also have NULL support」）、11.0 と 12.0 の英語のページが描いています。
- 12.0 の修飾の書き方 6 は 9.0 の書き方 5 の `::` と同じで、ENT の印も付きます。
- GROUP-USAGE は、6.0 から 11.0 の日本語のページと同じに描かれています。
- 11.0 にない ENT の印を 12.0 が付けた構文（手続き部の見出しの `OPTIONAL`、`CALL` の `OMITTED`、`::`、`TYPE TO`、`VOLATILE`）では、`FLAG"ENTCOBOL"` はレベル 24 で 12.0 に従います。それを描く 11.0 の仕様は、その文を `known:` 行に挙げています。
- 12.0 が `CALL` で ROCKET の枠に入れた `LENGTH OF` の後のリテラルは、すべてのレベルで方言 MF のものです（HRLHLHCLANU020）。`FLAG` はそれを報告します。

11.0 と 12.0 の英語のページにあって 11.0 の日本語のページにない 18 の構文図にも、11.0 と 12.0 の仕様があります（`lists/b12.tsv`）。文法がそこから受け付けるもの：

- JSON PARSE（ENCODING、IGNORING、INDICATING、`NAME OF ... IS OMITTED`、CONVERTING）。バージョンはリリースノートによります（8.0、10.0、11.0）。indicating 指定の `IN identifier` のない `literal AND literal` はレベル 24 から。
- `OCCURS ... COUNT IN data-name`（OCCURS の書き方 4）はレベル 22 から。最初に描くのは 9.0 の英語のページで、7.0 と 8.0 のページにはありません（The OCCURS Clause、GyHFf_dA_o7BdlHw5wlU5w、HRLHLHPDF40F）。変更の一覧には載っていません。8.0 もレベル 22 です。
- PIC N DYNAMIC の `SET SIZE OF`（11.0）。`OF` は省略できます。
- FUNCTION-ID の `ENTRY-NAME` と `ENTRY-INTERFACE` はレベル 23 から（10.0、CC 32 ページ）。英語のページの枠のとおり ENT の印を付けます。
- 連結式の書き方 2 の `&`。NET と JVM の印を付けます。
- ポインターの参照はレベル 23 から。実行します（上の「レベル 23 から：ポインターの参照」）。

MOVE の書き方 3、メソッド定義の書き方 2、修飾の書き方 5、手続きポインターの比較は、文法がすでに受け付ける語です。添え字付きの修飾の書き方 5 は解析が `FLAG` で報告します（上の「レベル 23 から」）。その `known:` 行に `FLAG` が報告しない文を書いています。

大きさの違う画像：

- 大きさが 11.0 の日本語の画像と違う 12.0 の 82 の画像を 2026-12-19 に仕様と突き合わせました：2 つは HRLHLHNOTN の例、4 つは上の変更された図、35 は構文が仕様と同じで 12.0 を加えました（うち 4 つの仕様は画像が下線を引かない語を 3.0 から必須としていたもので、直しました）。41 は仕様と異なり（32 は構文、9 は枠だけ。`crates/cobaltite-parser/tests/diagrams/mf-12.0-differs.tsv`）、2026-12-20 に書き写しました：9 は枠が書き方の上の記号の行に移ったか、ピリオドがなくなっただけなので 12.0 を加え、32 は版が 11.0 と 12.0 の仕様 `<id>@12.0` を持ちます。必要な構文はレベル 24 で加えました：算術式を持つ VALUE、定数式の ** と B-AND・B-OR・B-XOR・B-NOT、POINTER TO typedef-name、METHOD-ID の ASYNC、SET の書き方 20 の条件式、9.0 にあり 10.0 で消えた PERFORM の指定です。12.0 が描く構文でないもの（EXTERNAL の定数の前の F、演算子の中の TRUE | 1、クラスとインターフェイスの見出しの二つ目のピリオド）は仕様に書き、その文は拒否するか 11.0 のとおりに書きます。

残りは 2026-12-20 に突き合わせました：最新版のリストの図のうち名前で 12.0 の画像と対応づけられなかったもの（113 個）と、仕様のなかった 12.0 の画像です（そのために 12.0 の JVM COBOL リファレンスを取得しました。`reference/README.md`）：

- 89 個は日本語の画像と同じ大きさで構文も同じか、名前が違うだけで、12.0 を加えました。RECORDING MODE の書き方 2 は書き方 3 の画像で描かれ、構文は同じです。
- 13 個は異なり、仕様 `<id>@12.0` を持ちます：JVM COBOL リファレンスの（12.0 だけ。その 11.0 の英語のページはここにありません）NULLABLE、`AS IF`、`= default-value` を伴うパラメーターの並び、`self` の ITERATOR-ID、定数のフィールド、列挙、PROPERTY または EVENT を持つフィールド、NEW と ASYNC を持つ METHOD-ID、式を伴う TABLE OF、`[IS] [NOT] CONTAINS`、`NOT INSTANCE OF`。言語リファレンスの（11.0 と 12.0）CONTENT を持つ汎用抑制指定と、データ部の一般形式。JVM COBOL リファレンスの MOVE の書き方 2 は新しいものです（`lists/b12.tsv`）。
- 11.0 の日本語の図 9 個は、12.0 では仕様のある図に置き換わっています：FUNCTION-ID の書き方 1 と 2、JSON PARSE、修飾の書き方 1、一意名の書き方 2、節を含む手続き部、手続きポインターの比較、JVM COBOL の PERFORM。局所データ項目の宣言は画像が一つ減りました。
- 10.0 で消えた 9.0 の図 11 個を、11.0 と 12.0 の英語のページがまた描いています（JVM COBOL の PERFORM は 12.0）：パラメーター化セクション、CONTENT-OF、CALL の書き方 2（ON EXCEPTION 付き、`@12.0`）、ENTCOBOL の翻訳群、修飾と一意名の書き方 1。文法はそれらをレベル 24 からまた受け付け、PERFORM の指定と同じくレベル 23 だけで報告します。

文法がレベル 24 で受け付けるもの：算術式を持つ VALUE、定数式の `**` とビット演算子、POINTER TO typedef-name、METHOD-ID の ASYNC、SET の書き方 20 の条件式、`[IS] [NOT] CONTAINS`、`NOT INSTANCE OF`。

### 変更一覧による

変更一覧は Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0（以下 CC）と、Net Express から Visual COBOL for Visual Studio 10.0 までの同じ一覧（以下 VS）で、両者は一致します。2010 R4 はレベル 16、つまりその製品（2.1）があると分かる最初のレベルとします。一覧に挙がるものは、厳格モードでは前のレベルで報告します。

レベル 16 から：

- メソッドの `SYNC` 修飾子（2010 R4、CC 104 ページ、VS 95 ページ。Enterprise Developer 2.1 から 4.0 の lrpdf109 はどの版でも同じ画像で、ネイティブのメソッド見出しのページであり、これらの版のマネージ構文を持ちません）。
- `LIST` と `DICTIONARY` とともに入った `CREATE`、`RESET` と、`READ`、`WRITE`、`REWRITE`、`DELETE`、`PERFORM VARYING` の `KEY` と `VALUE` 指定（2.0、CC 101 ページ。この二つは型の名前で、予約語ではありません）。
- 角括弧の添字（2.0、CC 102 ページ）。
- メソッドグループの前の `METHOD`（2.1、VS 88 ページ。JVM では 2.1 Update 1、CC 95 ページで、これはターゲットであって構文ではありません）。
- 名前付き引数の前の `PARAM` と `PARAMETER`。名前と `=` だけの形は、カスタム属性が前から持っていたので残します。省略可能なパラメーター（2.2、CC 92 ページ）。

レベル 17 から：メソッド、インデクサー、反復子、コンストラクター、デリゲートの見出しのパラメーターと `RETURNING`、フィールドの `CONSTANT`（2.2 Update 1、CC 87、88 ページ）。

レベル 18 から：

- `TYPE OF type-name[ANY ...]` のような型引数としての `ANY`（2.3、CC 81 ページ）。
- `ITERATOR-ID` の `USING`、つまりジェネリックの反復子で、文法にはこれまでありませんでした（2.3 Update 1、CC 75 ページ。GUID-EE7AAA74 はジェネリック `USING` 指定のコンテキストに反復子を挙げています）。
- 字類条件 `DBCS`、`KANJI`、`JAPANESE`（CC 76 ページ。Enterprise Developer 2.1 の HRLHLHDBCS0ZU903 と Net Express、Server Express 5.0 の lhdbcs0z は `DBCS` と `KANJI` の検査を "are not supported" とし、3.0 のページは三つの働きを述べています）。
- 数字項目と編集項目に `USAGE NATIONAL` を許す指令 `NATIONAL`（2.3 Update 2、CC 72 ページ。national 項目はどのレベルでも拒否します）。

印の要らないもの：

- RM/Panels 構文（2.3 Update 1、CC 76 ページ）。これは `DIALECT"RM"` のもとで使うプログラム runpan2.cob、そのコピーブック、ADISCTRL の設定です（Visual COBOL 8.0 の GUID-30E5A736、GUID-3623E30C）。
- 5.0 の "portable syntax for SET - set[string]"（CC 57 ページ）。その形を述べたページはありません：4.0 と 5.0 の `SET` のページ（HRLHLHPDFC03、GUID-F54BF74D）は文も画像も同じで、ここにあるどのページにも `>>SET` はなく、二度のウェブ検索でも何も見つかりませんでした（2026-12-17）。

型の式（`TYPE OF type-name`）は一次式ですが（GUID-CF8F85BD）、単独でもメンバーの前でも読み飛ばしていたので、いまは読み取ります。

テスト：`crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_managed_by_the_lists_of_changes` と `crates/cobaltite-rules/src/options.rs` の `micro_focus_levels`。

これらの一覧の 2010 R4 から 10.0 までの言語項目（CC pp. 32 から 104）は、2026-12-17 にすべて調べました。合わせて 52 項目で、`docs/mf-item7.tsv` にそれぞれの版、レベル、ページ、種類、扱いを挙げています。残っている項目はありません。

### 条件付きコンパイルの定数

9.0 以降、コンパイラは条件付きコンパイルの定数を自ら定義する。いずれも値なしで定義され、`$IF ... DEFINED` で使う：

- コンパイルするプラットフォームの `__unix` または `__windows`。
- 生成するコードの `__dotnet`、`__jvm` または `__native`。

出典：Visual COBOL と Enterprise Developer 9.0 の `$IF` と `$DISPLAY` のページ、HRLHLHCOMP0N、HRLHLHCOMP0K。CC p. 37 と VS は 9.0 で追加されたものに挙げている。

定義する版：

- `MF:9.0` 以降、`MF:22` と `MF` で定義し、同じレベル 22 でもページにこれらがない `MF:8.0` では定義しない。
- 10.0 と 11.0 のページはもう触れていないが、どちらの変更一覧も削除していない（VS で 10.0 がサポートしない、または非推奨にしたのは SafeNet と `HOSTSIGNS` だけ）ので残す。

値の決め方：

- プラットフォームは規則のもの（`platform = "windows"` または `"unix"`）で、Cobaltite が動いているコンピューターではない。わからないときはどちらも定義せず、それを使う `$IF`、`$ELIF`、`$WHEN` は、プラットフォームの与え方を示して拒否する。ただし `-D __windows` または `-D __unix` で与えた場合は除く（そのときもう一方は定義しない）。
- `run`、`compile` などのコマンドはネイティブコード、`cobaltite java` は `__jvm` とする。ここには .NET のコードがないので `__dotnet` は定義しない。
- `-D` で与えた名前も併せて定義される。
- 条件の名前は下線で始まってよい（Micro Focus のみ）。以前は `$IF __native DEFINED` が不明な条件になり、両方の分岐がコンパイルされていた。

ほかに確認したが何も増えなかったもの：8.0、10.0、11.0 の同じ 2 ページ（amc の VC80、VC100、VC110 と Enterprise Developer 11.0）。microfocus.com の英語ページは自動のリクエストを拒否する。

テスト：`crates/cobaltite-parser/tests/dialects.rs` と `crates/cobaltite-backend/tests/backend.rs` の `constants_which_micro_focus_defines`、`crates/cobaltite-interp/tests/micro_focus.rs` の `compiled_as_native_code` と `platform_constants_not_known`、`apps/cobaltite-cli/tests/input.rs` の `compiled_for_the_jvm_or_natively`。

<a id="note-5"></a>

## 注 5：Micro Focus の各バージョンの予約語

各バージョンは自分の製品の予約語の表を使います（`words/mf`）。ソースの `MF"n"` はその表のそのレベルまでの語を選びます（HRCDRHCDIR4E）。バージョンのレベルより上のレベルは、その働きを述べたマニュアルがないので拒否します。

表：

- COBOL 3.2 の言語リファレンスの付録 D（HP による MPE/iX 5.0 向けの再版）を、そのリリースノート（`changes.1`）で訂正したもの（[dialect-versions.md](dialect-versions.md#mf-3-2-version)）。
- Object COBOL 4.1、Net Express 3.0、3.1、4.0、Server Express 2.0、2.2 SP1 の `lrares`。
- Net Express 5.0、5.1 WrapPack 1、Server Express 4.0 SP1、SP2、5.0 の `lhares01`。
- 2.1 から 9.0 の HRLHLHARES01U005 と HRLHLHARES04、2026-12-17 に確認。
- docs.rocketsoftware.com の 10.0 から 12.0 の Reserved Words Table、2026-12-18 に確認。

同じレベルで表が異なる製品は別のバージョンです：

- レベル 10 では COBOL 3.2 は `MODIFIED`、`COMP-6`、`COMPUTATIONAL-6` を予約せず、`MF-OO` でも `AS` と `CLASS-OBJECT` を予約しません。Object COBOL 4.1 は予約します。
- レベル 11 では Net Express 3.0 が `FORMAT` を予約し、3.1 と Server Express 2.0、2.2 SP1 は予約しません。
- レベル 12 には Net Express 4.0（オブジェクト指向の語は `MF-OO` のときだけ、SQL の型名なし、`FORMAT` あり）、Server Express 4.0 SP1（Net Express 4.0 の表に `NESTED` を加え、オブジェクト指向の語はレベル 11）、Server Express 4.0 SP2、Net Express 5.0 と 5.1 があり、後の二つは `INTRINSIC` で異なります。
- レベル 22 では 9.0 だけが `FIXED` を文脈依存語としてのみ持ち、8.0 と異なります。

同じ表は一つにしています：

- 2.1、2.2、2.2 Update 1。
- 2.2 Update 2 と 2.3。
- 3.0、4.0、5.0。Enterprise Developer 3.0 の表には `JSON`、`END-JSON`、`ALLOCATE`、`FREE` がありませんが、そのページにはこれらの文があるので、不完全とみなします。
- 6.0 と 7.0。
- 11.0 と 12.0。

除いたもの：

- 2.1 から 5.0 の表が文脈依存とする語。
- 6.0 からの `CHAR-VARYING`。その表はこれをまだ 1974 年と 1985 年の規格も含むすべての方言に与えていますが、ほかと同じく SQL の型であり（11.0 の GUID-4F4D6B22）、文脈依存語の表が漏らしている唯一の型です。

テスト：`crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_versions_of_reserved_words`、`micro_focus_levels_within_a_version`、`micro_focus_object_orientation_directive`、`levels_of_micro_focus`。

### レベル 1 から 9

レベル 1 から 9 は、HP が MPE/iX 5.0 用に再版した Micro Focus COBOL for UNIX の言語リファレンスの付録 D（81 から 83 ページ、`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`）の表によります。その MF の欄は、各語を予約する指令のレベル MF(1) から MF(10)（COBOL 3.2）を示します。これらのレベルでは Object COBOL 4.1 の表と同じで、違いは三つです：

- `MODIFIED` がありません（Object COBOL 4.1 ではレベル 7）。
- `RIGHT-JUSTIFY` は数字なしの `MF` とだけあり、ここでは 3 とします。これはその表の `LEFT-JUSTIFY` のレベルで、Object COBOL 4.1 での両者のレベルでもあります。
- MFOO では `SELFCLASS` だけを予約し（83 ページ）、`SELF`、`METHOD`、`INVOKE` などオブジェクト指向の語は予約しません。

### レベル 13 から 16

レベル 13 から 15 は Net Express 5.0 の表に、2.0 と 10.0 のガイド「Upgrading to Visual COBOL」（5、6 ページ、「MFLEVEL of some Micro Focus product releases and reserved words added for them」）が追加されたとする語を加えたものによります：

- 13：追加された語はありません。
- 14（Net Express と Server Express 6.0）：`BIT`、`BOOLEAN`、`GROUP-USAGE`。
- 15（6.0 WrapPack 2 と 5.1 WrapPack 5）：`DATA-POINTER`、`OBJECT-REFERENCE`。

REUZE Developer 6.0d の表（microfocus.com の `lhares01`、2026-12-17）はレベルが MF14「Net Express 6.0 and Server Express 6.0」までで、`BINARY` の 2 行目を除いて Net Express 5.0 の表と同じであり、この三つの語は 14 にありません。3.0 からの表はガイドと同じくこれらを 14 としています。

ガイドがレベル 16 で追加されたとする語（Visual COBOL R4：`ATTRIBUTES`、`ENCODING`、`NAMESPACE`、`NAMESPACE-PREFIX`、`VALIDATING`、`XML-DECLARATION`、`XML-SCHEMA`）は、2.1 から 2.3 の表でも 16 から予約します。これらの表には MF15 より上の欄がなく、うち五つの語を印なしで載せています。ガイドは `NAMESPACE-` と `XML-` と途中で切れた形で載せており、3.0 の表はこの二つを 16 としています。

◐：レベル 13 から 15 はこれらの追加語の一覧によります。Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0、Visual COBOL R1 の表が、`lhares01.htm` も `HRLHLHARES01.html` も見つからないためです（2026-12-17、2026-12-18 に再確認。探した記録は [evidence.md](evidence.md#mf-reserved-words-13-15)）。

### Server Express 4.0、5.0、5.1

- Server Express 5.0 の表は Net Express 5.0 の表です（Wayback Machine の `supportline.microfocus.com/Documentation/books/sx50/` の `lhares01.htm`。2006 年から 2012 年の 7 つのキャプチャはダイジェストが同じ）。amc のミラーの `SE50` と `SE51` の日本語の `lhares01.htm`（2006 年）は Net Express 4.0 の表で、4.0 SP1 の `NESTED` がないため、更新されていないものとみなします。
- サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません。これらの製品の表は手に入らないので、このままとします（2026-12-17。探した記録は [evidence.md](evidence.md#mf-reserved-words-server-express)）。

### 10.0 から 12.0

12.0 は docs.rocketsoftware.com にあるその言語リファレンスの Reserved Words Table を使います（Visual COBOL 12.0 for Eclipse (Windows) の `jutqn6Ry1JwIvl3NwdEOsg`、2026-12-02 版、英語。Enterprise Developer 12.0 for Eclipse と Visual COBOL 12.0 for Visual Studio でも同じ。`reference/micro-focus/visual-cobol-12.0-en/`）。

- そのレベルは 24 までで、12.0 の `LANGLEVEL` のページ（「24: Visual COBOL and Enterprise Developer 11.0 or later」）のとおりなので、`MF:24` と `MF` は 12.0 です。
- 6.0 から 9.0 の表と違い、21 に `CONSTANT`、`LOC`、`UTF-8`、22 に `BOOL`、`BYTE-LENGTH`、23 に `CODEPAGE`、24 に `CONDITION-VALUE`、`IGNORING`、16 に `VALIDATING` があり、`FIXED` はありません。`CHAR-VARYING` は 6.0 以降と同じく入れません。
- 3.0 以降の表と同じく 13 に `DISJOINING`、`JOINING`、`PREFIXING`、`SUFFIXING` があり、`DATA-POINTER` はありません。

10.0 と 11.0 も docs.rocketsoftware.com の英語の表を使います（Visual COBOL 10.0 for Eclipse (Windows) の `ts_AAzlpNLhEtIU66aNXAg`、2026-11-10 版。11.0 の `FS3BfOSjm3z70o3SWTOicQ`、2026-11-25 版で、12.0 のものと同じ。`reference/micro-focus/visual-cobol-10.0-en/`、`visual-cobol-11.0-en/`）。amc の日本語の表は使いません：

- 10.0 と 11.0 の amc の日本語の表は 8.0 のファイルとバイト単位で同じで（VC80、VC100、VC110 の `HRLHLHARES01U005` が同じ。それぞれ 2024-10-28 と 2025-12-17 にアップロード）、23 と 24 に語がひとつもありませんが、同じフォルダーの指令のページは既定値を `MF"23"`（VC100）、`LANGLEVEL"24"`（VC110）としています（HRCDRHCDIR4E）。
- 10.0 のリリースノート（2024-06-26）は「a new default level (MF"23") of reserved words」と「a number of reserved and context-sensitive words have been added」（666134）を述べ、11.0 のリリースノート（2025-09-05）は `JSON PARSE` の `IGNORING` 句とネイティブコードの `CONDITION-VALUE` を、Visual Studio 版は「a new LANGLEVEL (LANGLEVEL"24")」を述べています。
- microfocus.com が 2025 年に載せていた 9.0 の英語の表（Wayback Machine、`vc90/EclUNIX`、2025-03-20）は docs.rocketsoftware.com のものと語ごとに同じなので、そこの表は再公開で変わっていません。
- それと比べて 10.0 は 16 に `VALIDATING`、21 に `CONSTANT`、`LOC`、`UTF-8`、22 に `BOOL`、`BYTE-LENGTH`、23 に `CODEPAGE` を加え、`FIXED` を文脈依存語としてだけ持ち、11.0 は 24 に `CONDITION-VALUE` と `IGNORING` を加えます。

10.0 と 11.0 のその年の英語の表は見つかりませんでした（探した記録は [evidence.md](evidence.md#mf-reserved-words-10-11)）。そのため個々の語はその年の表では日付が確かめられませんが、日付のあるものはすべてこれらの表と合い、amc の表とは合いません（2026-12-18）。

<a id="note-6"></a>

## 注 6：Micro Focus のレイアウト

`SYNCHRONIZED` と 64 ビットは対応済みです（[レコードレイアウトの詳細](compatibility.md#レコードレイアウトの詳細)の注 ²¹ と ²⁰ を参照）。ポインターの用途の大きさ：

- `THREAD-POINTER` はアドレスと同じ長さで、`P64` では 8 バイトです。スレッドのハンドルを持ち、ライブラリルーチンはハンドルを `cblt-pointer`（`USAGE POINTER`）として受け取り、例ではそのような項目を `CBL_THREAD_IDDATA_GET` の thread-id として `BY VALUE` で渡しています（Server Express 2.2 の mtwrit と mtcblr、Visual COBOL 8.0 の BKMTMTWRITS012 と 014）。
- `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER`：その大きさを示すマニュアルはなく（2026-12-17 と 2026-12-18 にウェブでも検索。下記）、これらを持つ項目は拒否します（「the length of ... is not known」）。
- 「メインフレームの方言では」の `PROCEDURE-POINTER` の大きさも決めました：COBOL/370 以降の IBM の方言です。COBOL/370 と VS COBOL II の違いは procedure-pointer の既定の長さが 4 バイトでなく 8 バイトであることだけだからです（2.1 から 11.0 の HRLHLHNOTN、Object COBOL 4.1、Net Express 3.0 から 4.0、Server Express 2.0 から 4.0 の lrfrnt）。

テスト：`crates/cobaltite-interp/tests/micro_focus.rs` の `nchar_items` と `crates/cobaltite-rules/src/options.rs` の `micro_focus_dialects`。

方言ごとの `PROCEDURE-POINTER` の大きさ：

- `NOCOBOL370` を設定する `DIALECT"ENTCOBOL"`、`"MVS"`、`"OS390"` は 8.0（レベル 22）から 8 バイト、それより前は 4 バイトです（2.1 から 7.0 の HRLHLHCLANU945 は「COBOL370 指令」とだけ書きます）。
- `"COBOL370"` から `"COBOL372"` は設定する `COBOL370` で 8 バイト。
- `"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"` は 4 バイトのままです。
- Siemens のメインフレームの `"BS2000"` は未決です。

ただし、それらの `DIALECT` の値は設定する他の指令のために拒否されます。

ページは版をまたいで同じです：

- 記憶域のページ（`HRLHLHCLANU903` から `HRLHLHCLANU950`。POINTER と PROCEDURE-POINTER の 944 と 945 を含む）は 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3 で同じで、`USAGE` と `SYNCHRONIZED` のページ（`HRLHLHPDF40L` から `HRLHLHPDF40Q`）も題名以外は同じです（マークアップと空白を除いて比較、2026-12-18。`reference/micro-focus/enterprise-developer-<v>-ja/`）。
- 12.0 のこれらのページは 11.0 のものと同じです（`HRLHLHCLANU945`：「If a mainframe dialect or P64 directive is specified, then eight bytes of storage are allocated」。USAGE、SYNCHRONIZED、OCCURS、PICTURE、COMP-X と COMP-5、COMP-3、COMP-1 と COMP-2 のページは同じ文章で、POINTER と POINTER-32 はリンクが一つ多いだけ。`reference/micro-focus/visual-cobol-12.0-en/`）。

2026-12-18 にもこの五つの大きさを調べましたが、見つかりませんでした：

- 同期プリミティブのページ（`BKMTMTSYNCS007` から `S011`）、そのライブラリルーチンのページ（`HRCLRHCALL36`、`38`、`46`、`48`。ハンドルは `USAGE POINTER` で、これらの usage には触れていない）、amc の 5.0、8.0、11.0 の `HHMXCHMIXL16` と GUID-8A3FBCAA（POINTER と PROCEDURE-POINTER の大きさだけを示す）。
- docs.rocketsoftware.com のすべての本で「mutex-pointer」「event-pointer」「semaphore-pointer」「monitor-pointer」「function-pointer」を検索した結果は、言語リファレンス（MOVE の HRLHLHPDFA02、SET の HRLHLHPDFC03。一方が他方の参照する項目を参照するとだけ述べる）、予約語の表、JSON と XML GENERATE、9.0 から 13.0 の Messages Reference Guide で、大きさはありません。
- Wayback Machine の Server Express 2.0 の `mtsync`、`mtcblr`、`mtwrit` と Net Express 3.1 の `mtsync`。
- ウェブ。

◐：レベル 1 から 9 と 13 から 15 には自分の言語リファレンスがないため、言語リファレンスのある最も近い版のレイアウトによります。

<a id="note-17"></a>

## 注 17：Pro\*COBOL で実行するもの

どのバージョンも同じです。データベースがなければ記述の答えがその代わりになり、`[database]` があれば Oracle Database が文を実行します（下記）。

実行するもの：

- 問合せ、カーソル（スクロール可能なものと `WITH HOLD` も）。
- `INSERT`、`UPDATE`、`DELETE` と `RETURNING`、ホスト表と `FOR`、`VARCHAR` と `EXEC SQL VAR`、標識変数。
- 方法 1 から 4 の動的 SQL と ANSI 動的 SQL。
- `COMMIT`、`ROLLBACK` とセーブポイント、`WHENEVER`、`CONNECT` と `AT`。
- ホスト変数としての疑似型、`ALLOCATE` と `FREE`（表のものも）、実行時コンテキスト、`ENABLE THREADS`。
- LOB の文（BFILE は入力の記述から）、PL/SQL ブロックがその答えの行で開くカーソル変数。
- `SQLWARN` のフラグ（答えからも）と `PIC N` の文字単位で切り詰めたテキスト。
- 文字のホスト変数に文字として入る NUMBER（12.2 の 4-8）。
- MODE=ORACLE が各文の有効範囲に求める SQLCA（NESTED=YES では GLOBAL、`SQLCA.ANX` からは EXTERNAL）。
- ANSI 動的 SQL での `PIC X` のバイトの型 VARCHAR、VARRAW、RAW、LONG RAW、LONG VARCHAR、LONG VARRAW。
- [Pro\*COBOL のオプション](input.md#procobol-のオプション)にあるオプション（ASSUME_SQLCODE、DBMS、PICX、SELECT_ERROR、COMMON_PARSER、DEFINE、NESTED、ORACA を含む）。ORACA=YES では各文の後に ORACA を埋めます：文のテキスト、ファイル、行。データベースがないので、COMMIT と ROLLBACK の後のカーソル・キャッシュの統計は不明です。
- SQLLIB のルーチン `SQLGLM`、`SQLGLS`、`SQLADR`、`SQLPRC`、`SQLPR2`、`SQLNUL`、`SQLROWIDGET`（実行時コンテキスト付き、または null アドレスか `BY VALUE` の 0 で既定のコンテキスト。[input.md](input.md#sqlrowidget)）も呼び出せ、方法 4 とその SQLDA はコンパイルしたプログラムでも動きます。

理由を示して拒否するもの：

- マニュアルがエラーとしながらどのエラーかを述べていない LOB とカーソル変数の操作。
- マニュアルがサポートしない動的 SQL でのカーソル変数。
- [拒否する Pro\*COBOL の文](input.md#拒否する-procobol-の文)にあるもの。そのうち初めの二つは 2026-12-21 に docs.oracle.com でも探しました（Pro\*COBOL 26ai から 9.2、Pro\*C/C++ 26ai、Pro\*FORTRAN Supplement 21c、SQL Language Reference 26ai、Administrator's Guide 19c、Oracle Call Interface Programmer's Guide）が見つかりませんでした（ページは [evidence.md](evidence.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)）。二つ以上の表の副問合せを DML の表にする文は拒否せず、その答えかデータベースが決めます。

### PL/SQL ブロック

PL/SQL ブロックは `CALL` と同じくその答えで実行し、中の PL/SQL 自体は実行しません。その表とホスト変数の扱いを知るために、PL/SQL Language Reference 26 の第 14 章の構文図に従って構造を解析します（構文図に合わないテキストは unknown として報告します。[動的 SQL を見つける](input.md#動的-sql-を見つける)を参照）。

ブロック内の代入や制御構造もここでは実行しません。マニュアルはブロックをデータベースの側に置いているからです：

- プログラムは「an entire block」をサーバーに送ります（Programmer's Guide 10.2、6-2、C-2）。
- Oracle は「entering a PL/SQL block」のときに VARCHAR ホスト変数の長さフィールドを調べます（6-1）。
- プリコンパイルには SQLCHECK=SEMANTICS と USERID が必要で、Pro\*COBOL はデータベースに照らしてブロックを検査します（6-2）。

PL/SQL が何をするかは PL/SQL User's Guide and Reference によるもので、マニュアルはそれを参照しています。reference/oracle にはその各バージョンと、その後の PL/SQL Language Reference がありますが、それらに従って PL/SQL を実行することはまだ残っています。そのため、データベースの代わりとなる答えがブロックの動作を示します。

### データベースがあるとき

`[database]` があれば、代わりに Oracle Database がこれらの文とブロックを実行します（インタプリタでもコンパイルしたプログラムでも）。そこで何を実行し、何をまだ拒否するかは [Pro\*COBOL のデータベース](input.md#procobol-のデータベース) にあります。テスト：`apps/cobaltite-cli/tests/oracle`、`tools/oracle-test.sh` で実行します。

### SQLERRD(3)

SQLERRD(3) は答えでもデータベースでも同じです：

- `OPEN` の後は 0（"zeroed after an OPEN statement"、Programmer's Guide 10.2、8-9；23、8-9）。
- PL/SQL ブロックの後は 1（"set to 1, not the actual number of rows fetched"、10.2、8-9；23、8-11、複数行を取り出すブロックについての記述）。
- `CONNECT`、`COMMIT`、`ROLLBACK`、`SAVEPOINT`、`PREPARE`、`CLOSE` の後は 0。これは解読であり、マニュアルには書かれていません。これらは行を処理せず、SQLERRD(3) は "the number of rows processed by the most recently executed SQL statement" だからです（調べたもの：Pro\*COBOL 8.0.5、9.2、10.2、12.2、23、Pro\*C/C++ 11.2、Precompilers 1.8）。

既知の差異：失敗した文の後は "undefined"（8-9）、データ定義文の後はマニュアルに記述がなく、どちらも値はそのままです。

ほかに残っているものは todo.md にあります。

<a id="note-18"></a>

## 注 18：Pro\*COBOL の各バージョンにあるもの

各バージョンにあるものはマニュアルによって異なります：8.0.5 にはカーソル変数がありますが、LOB、`SQL-CONTEXT`、`SQL-ROWID`、ANSI 動的 SQL はありません。8.1.5 にはそれらと実行時コンテキストがありますが、「Multithreaded applications are not supported in Pro\*COBOL」と述べています。8.1.6 で `ENABLE THREADS` と THREADS=YES が加わりました。11.1 からは `COMMON_PARSER=YES` が `INTO` のコロンのないホスト変数を受け付けません。ここではその既定値 `NO` で扱いますが、`--precompiler-option COMMON_PARSER=YES` を与えると拒否します。DBMS=V7 または V8 では、標識変数のないホスト表に長すぎるテキストが来ると拒否します。8.0.5 のガイドがこれを ORA-01406 としているためです（10-6）。

`--sql oracle:V` を指定すると、厳格モードは次のものを、それが加わる前のバージョンで報告します（各版のガイドの埋込み SQL 文の付録と「What's New」による）：

- 1.8（Precompilers 1.8、付録 F）と 8.0.5（表 F-1、F-2 と F-3）の 23 の文は同じです。カーソル変数の `ALLOCATE` は 1.7 からです（Pro\*COBOL 1.8 Supplement）。
- 8.0.5：`DECLARE CURSOR` の `WITH HOLD`（「Starting with Pro\*COBOL 8.0」、8.0.5 のガイド 8-5。Precompilers 1.8 には `HOLD` がない）。
- 8.1.5：`CALL`、`CONTEXT ALLOCATE`・`FREE`・`USE`、ANSI 動的 SQL の記述子（`ALLOCATE`、`DEALLOCATE`、`GET` と `SET DESCRIPTOR`、およびリテラル、ホスト変数、`SQL` の後で名前を付けた記述子）、`FREE` と LOB の文（8.1.5 のガイドの付録 F、F-1 から F-4）。独自のガイドがない 8.1.3 で加わった LOB の疑似型、`SQL-ROWID`、`RETURNING`、`IN SYSDBA MODE`（9.2 のガイド、xl、xli ページ）。`WHENEVER ... DO CALL`（xxxix ページ）。`SQL-CONTEXT`（8.1.5 のガイド 4-35）。Oracle の記述子、つまり `USING DESCRIPTOR BIND-DSC` のような COBOL のデータ項目は 8.0.5 にもあります（そのガイド 11-29）。
- 8.1.6：`ENABLE THREADS`（9.2 のガイド、xxxviii ページ）。
- 11.1：スクロール可能カーソル、つまり `SCROLL` と `FETCH` の方向（11.2 のガイド 5-14）、および Db2 の配列構文、つまり `INSERT` の `FOR :n ROWS` と `FETCH` の `ROWSET`（表 7-3、7-19）。COMMON_PARSER=YES のときの `SELECT`、`INSERT`、`DELETE`、`UPDATE`、`DECLARE CURSOR` の SQL99 の構文（11.1 のガイド 2-8 と 14-13）で、ガイドが名前を挙げるのは結合だけです：PL/SQL の外の `JOIN`。SQL99 のほかの形は各リリースの SQL Reference によって報告し、11.1 からは COMMON_PARSER=YES がなければ SQL99 で加わったものも報告します（[input.md](input.md#procobol-の-sql-における-sql99)）。
- これらの文の中の Oracle 独自の SQL、各リリースの SQL Reference による：`SAMPLE`（8.1.5）、`ORDER SIBLINGS BY` と `INSERT ALL`（9.0）、`AS OF`（9.2）、`VERSIONS BETWEEN`、`MODEL`、`NOCYCLE` と `CONNECT_BY_ROOT`（10.1）、`LOG ERRORS`（10.2）、`PIVOT`、`UNPIVOT` と `SKIP LOCKED`（11.1）、再帰的な `WITH`（11.2）、`LATERAL`、`APPLY`、`FETCH FIRST`、`MATCH_RECOGNIZE`、`IS JSON` と `JSON_TABLE`（12.1）、`WINDOW`（20）、`GRAPH_TABLE`、`FROM` のない `SELECT`、`UPDATE` と `DELETE` の結合、`RETURNING` の中の `OLD` と `NEW`、`GROUP BY ALL`（23）、`QUALIFY`（26）（[input.md](input.md#procobol-における-oracle-独自の-sql)）。
- 12.2：データベース・オブジェクトの名前は 128 バイトまで、それより前は 30 バイト（12.2 のガイド「Changes in This Release」xxviii ページ、Release Notes 12.2 の 1 ページ）。ホスト変数、カーソルと文の名前は「can be any length」で、最初の 30 文字（カーソルは 31 文字）が有効です（10.2 の 2-5、6-22）。
- 23：`EXEC SQL VAR` の `BOOLEAN`（23 のガイド「New Features in Pro\*COBOL Release 23c」1-2 と 5.4）。
- 23.6：`REQUEST BEGIN` と `REQUEST END`（26 のガイド「Changes in Pro\*COBOL」と 5.10）。
- 26（23.26.1）：`SQL-VECTOR`（26 のガイド 4.1.4 と 4.1.4.11）。

`DECLARE TABLE` の列は Oracle の組込みデータ型をとります（26 のガイド E.17）。これらはデータベースとともに加わったもので、各リリースの SQL Reference によります：

- 1.8：`CHAR`、`DATE`、`LONG`、`LONG RAW`、`MLSLABEL`、`NUMBER`、`RAW`、`ROWID`、`VARCHAR2`（Precompilers 1.8 Programmer's Guide 第 3 章「Internal Datatypes」）。`FLOAT` は Oracle8 SQL Reference 8.0 が ANSI のデータ型と呼ぶもので（2-12）、ほかの ANSI と Db2 の型とともに報告しません。
- 8.0.5：`NCHAR` と `NVARCHAR2`（Oracle8 SQL Reference 8.0 の 2-8、2-9）、`BLOB`、`CLOB`、`NCLOB`、`BFILE`（2-17、2-18）。`MLSLABEL`（2-20）を持つのはこれが最後で、SQL Reference 8.1.5 では予約語としてだけ載っているため、8.1.5 からは報告します。
- 8.1.5：`UROWID`（Oracle8i SQL Reference 8.1.5 の 2-23）。
- 9.0：長さの後の `BYTE` または `CHAR`（Oracle9i SQL Reference 9.0.1 の character_datatypes::=、2-3）、`[LOCAL] TIME ZONE` の有無にかかわらず `TIMESTAMP`（2-20）、`INTERVAL YEAR TO MONTH` と `INTERVAL DAY TO SECOND`（2-22）。
- 10.1：`BINARY_FLOAT` と `BINARY_DOUBLE`（SQL Reference 10g Release 1 の「Floating-Point Numbers」、2-14）。
- 20：`JSON`（SQL Language Reference 20c の「JSON Data Type」、2-31）。その修飾子 `OBJECT`、`ARRAY`、`SCALAR` は 23 のとおりに受け付けます（第 2 章 30 ページ）。
- 23：`BOOLEAN` または `BOOL`（SQL Language Reference 23ai 第 2 章 34 ページ「Boolean Data Type」）と `VECTOR`（39 ページ「Vector Data Type」）。

Trusted Oracle の擬似列 `ROWLABEL`（Precompilers 1.8 Programmer's Guide の表 3-2、Oracle8 SQL Reference 8.0 の expr_form_I、3-79）は、SQL Reference にそれがない 8.1.5 から報告します。`INTO` の前の `BULK COLLECT` は、PL/SQL の外ではどのバージョンでも報告します：これは PL/SQL のもので（PL/SQL Language Reference 26 の「BULK COLLECT Clause」）、埋込みの `SELECT`、`FETCH`、`RETURNING` は `INTO` だけを持ちます（26 のガイド E.54、E.26、E.18、E.30、E.56）。

9.0 から 23 までの文はそれ以前と同じです（各版のガイドの付録 E）。プリコンパイラが Oracle のものでなければ、方言にかかわらずその疑似型を報告します。

### JSON_VALUE、JSON_QUERY、JSON_EXISTS の句

この 3 つの関数には文法の規則があるので、各句はそれを最初に載せたリリースの SQL Language Reference によって報告します。関数そのものは 12.1 で入りました（その SQL Language Reference の 7-162、7-147、6-24）。`JSON_VALUE` と `JSON_QUERY` は句があるときだけ報告します。句のない呼出しはユーザー関数かもしれないからです（テスト `oracle_sql_of_pro_cobol`）。

- 12.2：`JSON_VALUE` と `JSON_QUERY` の `ON EMPTY`、`EMPTY ARRAY` と `EMPTY OBJECT`、`JSON_EXISTS` の `PASSING`、戻り型 `DATE`、`TIMESTAMP`、`SDO_GEOMETRY`（7-176、7-161、6-33）。
- 18：`JSON_VALUE` の戻り型 `CLOB`、`JSON_QUERY` の `CLOB` と `BLOB`、`VARCHAR2` のサイズ中の `TRUNCATE`（7-173、7-158）。
- 19：`JSON_VALUE` のオブジェクト型の戻り値と `ON MISMATCH`、`JSON_EXISTS` の `ON EMPTY`（19c の 180 ページと 26 ページ）。
- 20：`ALLOW` と `DISALLOW SCALARS`、`TRUNCATE TIME` と `PRESERVE TIME`（20c の 7-170、7-193）。
- 21：`ALLOW` と `DISALLOW BOOLEAN TO NUMBER`、サイズの後の `TRUNCATE`、`JSON_QUERY` の `ON MISMATCH`（7-190、7-167）。
- 23：`TYPE (STRICT | LAX)`、`KEEP` と `OMIT QUOTES`、`JSON_VALUE` の戻り型 `BOOLEAN`、`JSON_QUERY` の戻り型 `JSON` と `VECTOR` および `PASSING`（23ai の 229 ページと 195 ページ）。

<a id="the-other-sqljson-functions"></a>

### ほかの SQL/JSON 関数

ほかの SQL/JSON 関数と条件にも、それぞれ文法の規則があり、SQL と PL/SQL のブロックで共通です。各関数とその各句は、図に初めて現れるリリースの SQL Language Reference によって報告します（reference/oracle/sql-img-text-12.1 から 26。テスト `versions_of_pro_cobol`）。報告した関数は関数名で一度だけ報告し、その中の句は重ねて報告しません。

関数そのもの：

- 12.1：`JSON_TABLE`（7-154）、`IS JSON`（6-21）、`JSON_TEXTCONTAINS`（6-27）。
- 12.2：`JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_OBJECT`、`JSON_OBJECTAGG`（7-153 から 7-159）。
- 18：`JSON_EQUAL`（18c の 6-27）。
- 19：`JSON_MERGEPATCH`、`JSON_SERIALIZE`、`JSON_TRANSFORM`（第 7 章の 151、165、177 ページ、E96310-34）。
- 20：`JSON_SCALAR`（7-176）。

括弧の中に式だけがある呼出しは利用者の関数かもしれないので、`JSON_VALUE` と同じく句があるときだけ報告します（[input.md](input.md#procobol-における-oracle-独自の-sql)）。`JSON_TABLE`、`JSON_OBJECTAGG`、`IS JSON`、`JSON_EQUAL`、`JSON_TEXTCONTAINS` は常に報告します。利用者の関数の呼出しにはこの形がないからです。

句：

- 18：
  - `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT`、`JSON_OBJECTAGG` の `STRICT` と `WITH UNIQUE KEYS`（18c の 7-147 から 7-156）。
  - `JSON_ARRAY` と `JSON_OBJECT` の戻り型 `CLOB`、および戻り型 `BLOB`。
  - `JSON_TABLE` の中の、型のない列、`TRUNCATE`、ドットのパス、`EXISTS` 以外の列の `ON EMPTY`、`PATH` のない `NESTED`（7-164、7-165）。
- 19：
  - `JSON_OBJECT` の `*`、表の列（`T.*`）、`key : value`。および `JSON { ... }`（json_object::=、19c の 152 ページ）。
  - パスのない `JSON_TABLE`、その `ON EMPTY`、`EXISTS` 列の `ON EMPTY`（166 ページ）。
  - `JSON_DATAGUIDE` の書式とフラグ（149 ページ）。
- 20：
  - 戻り型 `JSON` と `WITH TYPENAME`。
  - `JSON [ ... ]`（20c の 7-154）。
  - `JSON_TRANSFORM` の `PASSING`（7-190）。
  - `JSON_TABLE` の列の `ALLOW` と `DISALLOW SCALARS`（7-179）。
- 21：
  - `IS JSON` の `ALLOW` と `DISALLOW SCALARS`（21c の 6-26）。
  - `JSON_TABLE` の列の `ON MISMATCH`（7-176）。
- 23：
  - `JSON_ARRAYAGG` と `JSON_OBJECTAGG` の `FILTER (WHERE ...)`（23ai の 182、193 ページ）。
  - `JSON_ARRAY` の中の問合せ（179 ページ）。SQL99 のスカラー副問合せとはしません。
  - `JSON_SERIALIZE` の `ORDERED`（203 ページ）。
  - `JSON_SCALAR` の `ON ERROR` と `EMPTY STRING ON NULL`（202 ページ）。
  - `JSON_TRANSFORM` の戻り型 `BOOLEAN` と `VECTOR`（216 ページ）。
  - `JSON_TRANSFORM` の操作のうち、19 から 21 にある `REMOVE`、`INSERT`、`REPLACE`、`APPEND`、`SET`、`RENAME`、`KEEP` 以外のもの（operation::=、217 ページ）。
  - `IS JSON` の修飾子、括弧の中の引数、`VALIDATE`（30 ページ）。

PL/SQL のブロックでは、句のある SQL/JSON 関数を PL/SQL のものとして報告します。12.2 から、最初の句のリリースがそれより後ならそのリリースからです。

PL/SQL Language Reference は、これらの関数のいくつかを PL/SQL の式の中では認めず、SQL 文の中でだけ認めます（「SQL Functions in PL/SQL Expressions」）。各バージョンの一覧：

- 12.2（2-46）：`JSON_ARRAYAGG`、`JSON_OBJAGG`（`JSON_OBJECTAGG`）、`JSON_TABLE`、`JSON_TEXTCONTAINS`。
- 18 と 19（18c の 2-47）：以上と `JSON_EQUAL`。
- 20（3-47）、21（3-46）、23、26：`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_MERGEPATCH`、`JSON_OBJECTAGG`、`JSON_TABLE`、`JSON_TRANSFORM`、`JSON_TEXTCONTAINS`。`JSON_EQUAL` はもう一覧にありません。

strict モードは、PL/SQL の式の中（SQL 文の外）のこうした関数を、そのバージョンのページとともに報告します：

- `JSON_OBJECTAGG` と `JSON_TABLE`：12.2 から。
- `JSON_ARRAYAGG`：12.2 から、句があるとき。
- `JSON_MERGEPATCH` と `JSON_TRANSFORM`：20 から、句があるとき。

報告しないもの：

- PL/SQL の式の中の `JSON_TEXTCONTAINS`、`JSON_EQUAL`、`JSON_DATAGUIDE`。呼出しに式しかないので利用者の関数かもしれず、PL/SQL では利用者の関数も `BOOLEAN` を返せます。
- 同じ理由で、そこでの句のない `JSON_ARRAYAGG`、`JSON_MERGEPATCH`、`JSON_TRANSFORM` の呼出し。
- `JSON(expr)` と `JSON_ID`。呼出しがどの関数とも同じだからです。

<a id="blocks-of-plsql-by-version"></a>

### バージョンごとの PL/SQL ブロック

`EXEC SQL EXECUTE` のブロックでは、厳格モードは後のリリースの PL/SQL で入ったものを報告し、どのバージョンでも無名ブロックに書けないものを報告します（テスト `versions_of_pro_cobol`）。ページは各書の「What's New」または本文のもので、10.2 までは PL/SQL User's Guide and Reference、11.1 からは PL/SQL Language Reference です。

どのバージョンでも無名ブロックに書けないもの（PL/SQL Language Reference 26、断りがなければ第 14 章。`EXECUTE` のブロックのサブプログラムはすべてネストしたものです）：

- `PIPELINED`（137 ページ）、`PARALLEL_ENABLE`（134）、`RESULT_CACHE`（153）。
- `ACCESSIBLE BY`、`DEFAULT COLLATION`、`AUTHID`（第 9 章 3 ページ、141）。
- コール仕様、`LANGUAGE`、`MLE`、`EXTERNAL`（26 ページ）。
- `PRAGMA DEPRECATE`（58）、`RESTRICT_REFERENCES`（151）、`SERIALLY_REUSABLE`（164）、`SUPPRESSES_WARNING_6009`（180）。
- ネストしたブロックの `PRAGMA AUTONOMOUS_TRANSACTION`（第 7 章 56 ページ、Example 7-45）。ブロック自身やネストしたサブプログラムでは書けます（11 ページ）。

各リリースで入ったもの。それより前のバージョンで報告します：

- 8.0：ネストした表と `VARRAY`（4-5）、LOB 型（2-19）、`NCHAR` と `NVARCHAR2`（2-17）。Pro\*COBOL 1.8 の PL/SQL 2.3 には `INDEX BY BINARY_INTEGER` の表しかありません。
- 8.1.5：`EXECUTE IMMEDIATE`（11-58）、文字列に対する `OPEN FOR`（10-5）、`FORALL`（4-32）、`BULK COLLECT`（4-34）、`SQL%BULK_ROWCOUNT`（4-36）、`NOCOPY`（5-63）、`PRAGMA AUTONOMOUS_TRANSACTION`（5-53）。
- 8.1.6：`EXECUTE IMMEDIATE` の `RETURNING INTO`（11-61）、`FETCH` の `LIMIT`（4-39）、`DETERMINISTIC`（7-6）。
- 9.0：`CASE` 文と式（4-5、2-31）、`TIMESTAMP` と `INTERVAL`（3-15）、日時リテラル（2-9）、`EXTRACT`（3-21）、サイズの後の `CHAR` と `BYTE`（3-5）、`PIPE ROW`（8-35）、`SAVE EXCEPTIONS` と `SQL%BULK_EXCEPTIONS`（5-38）、`EXECUTE IMMEDIATE` の `BULK COLLECT`（11-12）、`MERGE`（13-117）。
- 9.2：`INDEX BY PLS_INTEGER` と `VARCHAR2`（5-4、5-8）、`TREAT`（p. xxxi）、`INSERT` と `UPDATE` のレコード（5-61、5-62）。
- 10.1：`INDICES OF` と `VALUES OF`（11-8）、`BINARY_FLOAT`、`BINARY_DOUBLE` とそのリテラル（3-3）、コレクションの比較（5-16）、`MULTISET UNION`、`INTERSECT`、`EXCEPT`（5-13）。
- 10.2：条件付きコンパイル、`$IF`、`$ERROR`、`$$name`（2-31）。
- 11.1：`CONTINUE`（13-31）、`PRAGMA INLINE`（13-73）、`SIMPLE_INTEGER`、`SIMPLE_FLOAT`、`SIMPLE_DOUBLE`（3-3）。
- 12.1：`PRAGMA UDF`（13-115）。
- 12.2：`PRAGMA COVERAGE`（13-46）、サイズとしての静的式（2-49）、句のある `JSON_VALUE`、`JSON_QUERY`、`JSON_EXISTS`。これらが PL/SQL の SQL 演算子になったのは 12.2 からです（p. xxxix、2-46）。
- 18：修飾式のインデックス選択（5-18）。
- 20：修飾式のイテレータ選択と `FOR` の拡張イテレータ（1.1.2、1.1.1）。
- 21：修飾式の `OTHERS =>`（6-18）。
- 23：`WHEN` の後の値のリストと宙づり述語（1-4、3-44）、`VECTOR`（4-15）。

報告しないもの。テキストからはそれ以前の形と区別できないためです：

- メソッド `EXTEND`、`TRIM`、`LIMIT`（8.0）：レコードのフィールドかもしれません。2.3 の表には `EXISTS`、`COUNT`、`FIRST`、`LAST`、`PRIOR`、`NEXT`、`DELETE` があり、ブロックのネストした表や `VARRAY` はブロック内で宣言されるので、宣言で報告されます。
- `typemark(expr)` と `typemark()`（21）：呼出しです。
- `IN` の後の単一の式（20）：カーソルか式です。

<a id="note-19"></a>

## 注 19：OpenESQL

埋め込み SQL 文（HRDBRHESQLOE01）の各文を、構文の各書き方と各ページの例のとおりに解析します（パーサーのテスト `openesql`）。OpenESQL が Pro\*COBOL や Db2 と共有するものは 1 つの文法です。`sql = "openesql"` がなければ、`cobaltite run` は OpenESQL だけのものを拒否します。

解析する文と形：

- `EXECSP`、`QUERY ODBC`、`BEGIN TRAN`、`SAVE TRANSACTION`、`GET NEXT RESULT SET`、`RESET CONNECTION`、`SYNCPOINT`、`GET HDBC`、`GET HENV`、`BIND`、`GET` と `UNBIND CONNECTION`。
- SQL Server の `OUTPUT` を持つ `INSERT`、`UPDATE`、`DELETE` の前の `INTO`、`AT` の前の `FOR`。
- `DECLARE CURSOR` のオプションと、ストアド プロシージャ、`QUERY ODBC`、`OUTPUT` のカーソル。
- `:R = CALL` と名前や方向のあるパラメーター。
- `CONNECT` の 6 つの書き方と `WITH PROMPT`、`RETURNING`。
- `SET AUTOCOMMIT`、`CONCURRENCY`、`OPTION`、`SCROLLOPTION`、`TRANSACTION ISOLATION`、`TRACELEVEL`、`ERRORMAP`、`SET :H = CURRENT CONNECTION`、`CURRENT DATABASE`、`OPTION`。
- `GET CURRENT DIAGNOSTICS`、`DESCRIBE CURSOR`、`FETCH PREVIOUS`。
- `DO` のない `WHENEVER ... PERFORM`、`SAVEPOINT` のない `ROLLBACK TO`、`COMMIT` と `ROLLBACK` の `TRAN`。
- `INTO` のない `INSERT`、そして `SET OPTION` の例にある `FROM` の後の `INTO`。

`QUERY ODBC` の例は、構文で `TYPE` のところを `TABLETYPE` と書いています。両方を受け付けます。意味解析は、これらの文がどのホスト変数に値を設定するかを知っています（`GET HDBC`、`CALL` の結果、`CONNECT` の `RETURNING`）。`WHENEVER ... PERFORM` は `DO PERFORM` と同じくその段落を実行します。

ソース中の Micro Focus の指令 `SQL` も OpenESQL を選びます。ネイティブ コードではその既定が `DBMAN=ODBC` だからです（HRDBRHSQLO0H）。そのオプションの働きは [input.md](input.md#openesql) にあります。

### 実行するもの

あれば、これらの文はほかの文と同じく記述の答えで実行され（[input.md](input.md#openesql)）、内蔵の `SQLCA` は SQLCA データ構造体（HRDBRHESQL15）のページのものです：

- `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND` と `UNBIND CONNECTION`、`SAVE TRANSACTION`、`COMMIT` と `ROLLBACK` の `TRAN`、`SET` の各設定は、`sqlcode` か `other-sql` の値を得ます。
- `SET :H = CURRENT CONNECTION`、`GET HDBC`、`CONNECT` の `RETURNING`、`OUTPUT` を持つ `INSERT`、`UPDATE`、`DELETE` の前の `INTO`、`:R = CALL` は 1 行を得ます。`EXECSP` と、名前や方向のあるパラメーターは `CALL` と同じです。
- カーソルはストアド プロシージャ、`QUERY ODBC`、`OUTPUT` のものでもよく、`KEYSET`、`DYNAMIC`、`STATIC` はスクロールし、`FORWARD` はしません（SET SCROLLOPTION）。
- `FOR` の後の `AT` はその文の `AT` で、`SELECT ... INTO` の前の `FOR` は Pro\*COBOL と同じく、表、`FOR`、行の数のうち最も小さい数の行を取ります（SELECT INTO）。
- `WHENEVER SQLWARNING` は SQLCODE +1 のときで、100 以外のほかの正の値はどの条件にも当たりません（WHENEVER）。
- 複数の行を見つけた `SELECT ... INTO` は最初の行を残し、`CHECKSINGLETON`、`NOCHECKSINGLETON`、`ANSI92ENTRY` がないときのとおり +1、`21000`、`SQLWARN4` を返します（SELECT INTO、CHECKSINGLETON）。
- `FETCH` は取得した行の数を `SQLERRD(3)` に入れます（FETCH）。
- `SQLERRD(1)` と `SQLERRD(2)` はサーバーのエラーの番号と重大度で、記述はそれを与えません。それを見るプログラムは拒否されます。
- 表のある `CALL` は、すべての行か `FOR` の数だけの行について、行ごとに 1 回ずつ呼ぶようにプロシージャを呼び、表である引数が 1 つあればほかの引数もすべて表になります（ストアド プロシージャおよび結果セットの操作）。一部の引数だけが表の `CALL` や、表と戻り値のある `CALL` は拒否します。
- `GET NEXT RESULT SET` は、ほかの結果セットがある間は 0、最後の後は 100 と `02000` を返します（GUID-B5756FC8。`OPEN` の答えの `result-sets` に書きます。[input.md](input.md#openesql) を参照）。その前の `AT` は拒否します。
- `SET AUTOCOMMIT ON` と `OFF`、および指令 `AUTOCOMMIT`、`TRANSACTION=AUTO`、`ESQLVERSION=2.0`。オートコミット モードでは `BEGIN TRANSACTION` までの各文の後でコミットします。それで開いているカーソルが閉じるかはどのページも述べていないため、そのカーソルの `FETCH` には専用の応答が要ります（HRDBRHSQLO06、GUID-89019343。[input.md](input.md#openesql) を参照）。

ページが述べていないため、まだ拒否するもの：

- `EXECUTE IMMEDIATE` の前の `FOR`（この文にはホスト変数がありません）。
- カーソルや `INTO` のない `QUERY ODBC` と `OUTPUT`。
- FETCH のページが `PRIOR` と並べて「一つ前の行」と「前の行」としている `FETCH PREVIOUS`。

ここではできないため拒否するもの：

- ダイアログで尋ねる `WITH PROMPT`。
- OpenESQL Managed Runtime だけの `DATASET`。
- OpenESQL の SQLDA を実行しないため `DESCRIBE CURSOR`。

これらについてウェブで検索しました（2026-12-17）：

- "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded SQL"：英語のページも同じ語を使っています。Informix はこれらを同義としていますが、OpenESQL のマニュアルではありません。
- "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus"：Visual COBOL の CLOSE_ON_COMMIT と AUTOCOMMIT 指令。別製品の Ingres は CLOSE でコミットします。
- "Micro Focus OpenESQL CALL "FOR :host_integer" stored procedure host arrays"：ストアド プロシージャのページで、reference に入れました。

マニュアルが述べていない点はウェブで検索しました（2026-12-17）。検索語は "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" と "Micro Focus OpenESQL "SET :host_variable" "OPTION" DATEDELIM embedded SQL" です：

- 結果によると、microfocus.com の Visual COBOL 3.0 と 6.0 の英語ページにも `TABLETYPE` を使った同じ例があります。
- `SET :H = OPTION` の後の値の意味と、引用符のない `DATEDELIM` の文字については何も見つかりませんでした。後者は受け付けません。

### 厳格モード

`--strict` と `sql = "openesql"` があれば、これらの文を構文図と照合します：HRDBRHESQL ページの 50 個と、埋め込み SQL 文 の下のほかのページの 12 個（`SAVEPOINT`、`SAVE TRANSACTION`、`RELEASE SAVEPOINT`、`RESET CONNECTION`、`GET DIAGNOSTICS`、`DECLARE STATEMENT`、`INTO`、`SET host_variable`、`GET NEXT RESULT SET`、`SYNCPOINT`、`PERSIST`、`SET ERRORMAP`）で、それぞれ `crates/cobaltite-parser/tests/diagrams/openesql` に一度ずつ書き写しています（テスト `diagrams_of_open_esql`）。

構文図が作る文はすべて受け付けます。そのために `PERSIST` と、`=` のない `SET :H OPTION`（SET host_variable の例）を文法に加えました。

文法が構文図を超えて受け付けるもので、これらのほかのページにもないものは報告します：

- ページが描いていない文の `FOR`（`OPEN`、位置指定の `DELETE`、`DECLARE CURSOR` の中の文。HRDBRHESQL04 の「FOR 句を使用しないでください」）、数値の `FOR`。
- ページが描いていない文の `AT`、ホスト変数の `AT`（HRDBRHESQL09）や `FOR` の前の `AT`。
- OpenESQL が自分で処理する文の中でほかのプリコンパイラのもの：`DECLARE CURSOR` と `FETCH` の Db2 のオプション、カーソル変数、`OPEN`、`CALL`、`EXECUTE` の `INTO`、ANSI 動的 SQL、`WHENEVER ... STOP`、`DO`、`GO TO`、`COMMIT HOLD`、`COMMENT`、`FORCE`、Pro\*COBOL の `CONNECT` のオプション、レジスターの `SET`（HRDBRHESQL0H：データベースの `SET` は `EXECUTE IMMEDIATE` を通します）、ページにない `SET OPTION` のオプションと `GET DIAGNOSTICS` の項目。

仕様の `flagged:` 行がその例で、ページを示しています。ドライバーに渡る SQL は検査しません：問い合わせ、条件、`INSERT` の値、そして `CREATE TABLE` のようにページのない文です。

構文図の描き方がページの意味と違うところは、仕様の `note` に書いています：

- `CALL` と `EXECSP` の `:result_hvar` に `=` が描かれていないこと。
- `DECLARE CURSOR` の `OPTIMIZE FOR n ROWS` が 4 つめの問い合わせとして描かれていること。
- `SET OPTION` の値。
- SELECT INTO の `select_list` は省略可能に描かれていますが、必須です（HRDBRHESQL0Ta の `known:`）。

OpenESQL のキーワード（HRDBRHESQL14：自身の 130 個と ODBC の 239 個。BKDBDBESQLS010）は、カーソル、準備された文（`PREPARE`、`EXECUTE`、`DESCRIBE` のもの）、データベース オブジェクトの名前として報告します（テスト `reserved_words_of_open_esql`）。

### ほかのバージョン

ほかのバージョンのページを 11.0 と比較しました：`reference/micro-focus` の Visual COBOL 3.0〜12.0 と Enterprise Developer 2.1〜12.0 の日本語と英語を、文ごとのページで比べています。バージョンは、その番号の両製品を指します。各構文図には同じように描かれているバージョンを書き、違う構文図にはそれぞれの仕様 `<id>@<versions>.ebnf` を設けました（22 個。Enterprise Developer にだけある 3 つの文、`ALLOCATE CURSOR`、`ASSOCIATE LOCATORS`、`CALL` の形式 2 を含めて全部で 87 個の仕様）。

2026-12-19 の確認：

- Enterprise Developer 2.2 の update 1 と update 2 は、すべての構文図を 2.2 と同じに描いています（ページの違いは HTML のヘッダー、本文の言語、例の引用符だけです）。
- `PERSIST`（BKDBDBESQLS027）：Enterprise Developer 2.1〜2.3 は「構文は次のとおりです」（The syntax is:）の後に 1 行で `PERSIST cursor_name TO xml_destination` と書いています。`AT` のない 3.0 の文と同じで、仕様は `BKDBDBESQLS027a@2.1-3.0` になりました。
- ホスト変数を `:row_count` と書くページと `:host_integer` と書くページ（HRDBRHESQL0F、0G、0H、10）、線が 1 文字長いページ（HRDBRHESQL11）は、構文が同じなので仕様は 1 つです。

バージョンによる違い：

- 4.0 より前はほとんどの文に `AT` がありません。
- 2.1〜2.3 では `SET OPTION` に `QUERYTIME`、`LOGINTIME`、`APPLICATION`、`HOST` だけがあり、`FETCH` に標識変数がなく、`ROLLBACK` に `TO SAVEPOINT` がありません。
- `SET TRACELEVEL` は 6.0 まで 4 までです。
- 2.2 と 2.3 の `GET DIAGNOSTICS` は項目が少なくなっています。
- 2.1〜2.3 は `:host_integer` を `:row_count` と呼びます（構文は同じ）。
- Visual COBOL 3.0 と 11.0 の英語ページには、日本語ページにある `DATASET` がありません。

OpenESQL のバージョンを厳密モードに伝えるものがないため、すべてのバージョンを 1 つのレベルとし、どれかが描くものは受け付けます。ネイティブ コードにないものが必要なものは報告します：

- 2.1〜2.3 と Enterprise Developer 7.0・8.0 の英語ページの `EXEC ADO`（`BIND`・`GET`・`UNBIND CONNECTION`）。これは ADO.NET です（Enterprise Developer 7.0 の GUID-85E9CEC5）。
- `DECLARE CURSOR` と `CLOSE` の `WITH RETURN`。.NET プログラムである SQL CLR ストアド プロシージャの中だけのものです（Enterprise Developer 7.0〜10.0 と Visual COBOL 12.0 の英語ページの HRDBRHESQL08 と HRDBRHESQL05）。

1 つの `DECLARE CURSOR` に、それぞれ `;` を後に付けた複数の問い合わせを書けます。問い合わせごとに結果セットが 1 つできます（テスト `cursor_of_several_queries_of_open_esql` と `other_precompilers_in_open_esql`）。

- SQL CLR だけのものではなく、ネイティブの OpenESQL のものです。Visual COBOL 11.0 でも、標準の OpenESQL プログラムで書けます：
  - HRDBRHESQL08（DECLARE CURSOR）の本文；
  - GUID-F76DC9CA（OpenESQL カーソルおよび結果セットの操作）の例。
- 構文図に描かれているのは、Enterprise Developer 7.0〜10.0 と Visual COBOL 12.0 の英語のページだけです。
- 最後の問い合わせの後の `;` は省略できます。GUID-F76DC9CA の例には付いています。
- `FETCH` は最初の結果セットを読み、`GET NEXT RESULT SET` で次の結果セットに移ります。
- 問い合わせ全体で、入力の記述の 1 つの文になります。その `OPEN` の応答の `result-sets` に、2 番目以降の結果セットを書きます。
- `sql = "openesql"` がなければ、OpenESQL のものとして拒否します。

### ほかのプリコンパイラの文

ほかのプリコンパイラの文も報告します（テスト `other_precompilers_in_open_esql`）。

- `VAR`、PL/SQL のブロック、`INSERT`・`UPDATE`・`DELETE` の `RETURNING`、`FETCH` と `SELECT INTO` のコロンのないホスト変数、そして `CALL function_name (...) INTO :result_hvar`（Enterprise Developer 7.0 から 10.0 と Visual COBOL 12.0 の CALL の形式 2。「the Pro*COBOL syntax for calling database functions」）は、指令 PROCOB があるときだけ受け付けられます。PROCOB は `DBMAN=ADO` が必要で、.NET アプリケーションだけに適用されます（Enterprise Developer 7.0 の GUID-3492935C。8.0 から 10.0 と Visual COBOL 12.0 も同じ）。Visual COBOL 11.0 の指令（HRDBRHSQLO03）には PROCOB がありません。
- `ALLOCATE CURSOR` と `ASSOCIATE LOCATORS`（Enterprise Developer 11.0 の GUID-9AF327F1 と GUID-CD58633C）は、`DBMAN=ODBC` と `DIALECT=MAINFRAME` でコンパイルした SQL CLR ストアド プロシージャのクライアントのためのもので、Visual COBOL 11.0 にはこのオプションがありません。
- `DECLARE TABLE` は MDCLGEN が書く作業場所節では受け付け、手続き部では報告します（COBES0115、HRDBRHSQLE0O）。
- 手続き部の外の `SELECT` は報告します（COBES0114、HRDBRHSQLE0N）。
- `TYPE`、`ARRAYLEN`、`CONTEXT`、`ENABLE THREADS`、ホスト変数の `ALLOCATE` と `FREE`、`ALLOCATE`・`DEALLOCATE`・`GET`・`SET DESCRIPTOR`、LOB の文はどのページにもなく、そのように報告します。

探した範囲：`reference/micro-focus` の Visual COBOL 3.0 から 12.0 と Enterprise Developer 2.3 から 12.0 の日本語と英語のすべてのページ、および Net Express と Server Express。その中には 埋め込み SQL 文（HRDBRHESQL25）、EXEC SQL 文（GUID-442862E5）、キーワード（HRDBRHESQL14）、指令（HRDBRHSQLO03 とその後のページ）、プリプロセッサのメッセージ（COBES）があります。結果：

- `EXEC SQL VAR` を挙げるのは PROCOB のページだけです。
- `SQL-CURSOR` は予約語にすぎません（HRLHLHARES04）。
- `LOCK TABLE` は XDB の SQL リファレンス（HRQRRHSQLX3N）にあり、OpenESQL のものではありません。

<a id="note-21"></a>

## 注 21：Micro Focus の `SYNCHRONIZED`

既定（`NOIBMCOMP`）ではこの句は注記にすぎません（HRLHLHPDF40N）。`IBMCOMP` では `COMP` と `COMP-5` がその大きさに整列されます（HRLHLHCLANU936、938）。

不確かでオフセットなしとなるもの：

- `IBMCOMP` で `SYNC` 付きの `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2`、`OBJECT REFERENCE`（HRLHLHCLANU944、945 は埋め草のバイト数を示しません）。
- `MFSYNC` で `SYNC` 付きの 2 進項目（HRCDRHCDIR83）。
- `ACUSYNC` または `DIALECT"ACU"` での整列可能なすべての項目（GUID-363C40C7）。

テスト：`crates/cobaltite-semantics/tests/model.rs` の `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_is_uncertain`、`micro_focus_acusync_is_uncertain`、および `crates/cobaltite-interp/tests/micro_focus.rs` の `synchronized_items`。

<a id="note-22"></a>

## 注 22：数字項目への `STRING` と、比較条件のかっこ内のデータ項目（B4）

どちらも拒否のままである。2026-12-19 に `reference/micro-focus` の 86 フォルダすべてを、英語と日本語で、文言とページ ID の両方で調べ、方言アイコンもすべて見た（alt テキスト、GIF の `dialov.gif`、コメント `<!--DIAL TYPE=OV-->`）。

`STRING` の規則はどの版でも同じで、identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause"（一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない）であり、アイコンはない。受け取り側項目にあるアイコンは次だけである：

- `[ANS85]`：部分参照不可。
- `[MF]` または `[MF][OS390]`：部分参照可。
- `[ENT][MF]`：動的長項目（ED と VC 7.0 以降、日本語）。
- `[Rocket][Enterprise COBOL for z/OS]`：3 つが一致すれば NATIONAL または UTF-8（VC 11.0 と 12.0、英語）。

比較条件には "A nonnumeric literal can be enclosed in parentheses"（文字定数はかっこで囲むことができる）しかなく、常に OS/VS COBOL と VS COBOL II の下にあり、`[MF]` の下にはない。かっこ内の一意名は算術式であり、その作用対象は数字でなければならない（HRLHLPDF603）。かっこは添字、関数の引数、部分参照、算術式、条件にしか使えない（HRLHLHCLANU904）。

| フォルダ | `STRING` の規則 | 比較条件 | かっこ内の定数のアイコン |
|---|---|---|---|
| LEVEL II COBOL（1984 年 2 月、1985 年 5 月） | p. 3-97 と 3-113、identifier-7 として | p. 3-37 と 3-39：かっこ内の定数なし | なし |
| OC 4.1、OC 4.1.20 UNIX、OCDS 4.1.40、NX 3.0、3.1、4.0、SX 1.0、2.0、2.0.11 SP1、2.2 SP1、MFE 2.5 SP1 | lrpdfc.htm | lrpdf6.htm | `dialov.gif`（OSVS と VSC2） |
| SX 2.2 ja、SX 4.0 SP1 ja、SX 4.0 SP2（classic） | lrpdfc.htm | lrpdf6.htm | `dialov.gif` |
| MFE 3.0 | lrpdfc.htm、lhpdfc07.htm | lrpdf6.htm、lhpdf60a.htm | `dialov.gif`、`[OSVS][VSC2]` |
| NX 5.0、NX 5.1 WP1、SX 4.0 SP1、SX 4.0 SP2、SX 5.0、SX 5.1 WP2 | lhpdfc07.htm | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 5.0 ja、SX 5.1 ja | lhpdfc07.htm | lhpdf607.htm | `dialov.gif` |
| NX 5.0 ja | lrpubb.pdf にない（文を含まない巻） | lrpubb.pdf、PDF の 129 ページ | 画像で、テキスト層にない |
| NX 5.0 WS3、SX 5.1 | ここにそのページがない | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 4.0 | ここにそのページがない | lrpdf6.htm | `dialov.gif` |
| OCDS 4.2、Studio EE 6.0 UNIX | lrpdfc.htm、HRLHLHPDFC07 | ここにそのページがない | |
| ED 2.1 en | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| ED 2.1、2.2、2.2 U1、2.2 U2、2.3 ja | HRLHLHPDFC07 | HRLHLHDPF608（条件式） | `dialov.gif` |
| ED 3.0〜11.0 ja、VC 3.0〜11.0 ja | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| VC 11.0 en、VC 12.0 en | 5Zs5YF7AJpmroA3MZnRVTg、hTLo1dF188xJCHq_aJW34Q | QIxrHjnntjA2fe1C1WBuqw、vhwR3haDc2wyc8Tsy9uNTA | `[OS/VS COBOL][VS COBOL II]` |

55 フォルダには 2 つのページの少なくとも一方がある。残りの 31 フォルダにはどちらもない：言語リファレンスがない（`boxes`、COBOL 4.0.5 DG/UX、`community`、Dialog System、OC 4.1.10 DG/UX、`other-books`、Personal COBOL 1.1、SX 1.1、REUZE 6.0SV、`web`；ED 7.0〜12.0 en と VC 2.0、3.0、5.0〜10.0 en は別の本だけ）、またはその別のページだけがある（COBOL for UNIX HP MPE/iX 5.0、MFE 2.0、NX 5.1 WS1、NX 6.0、REUZE 6.0D、SX 6.0、VC 9.0 en UNIX）。

どちらの書き方を認める指令もない。`DIALECT`、`OSVS`、`VSC2`、`ENTCOBOL`、`COBOL370`、`ANS85`、`MF`、`OS390`、`COMP`、`IBMCOMP` のページ（全フォルダで 137 か所）は、`STRING`、かっこ、比較条件について何も言っていない。`DIALECT"ENTCOBOL"` は `NOOSVS` と `NOVSC2` を設定する（HRCDRHCDIRB5）が、これらの指令は語を予約するだけなので（HRLHLHNOTN）、ここでは何も変えない。JVM COBOL と .NET COBOL の式（GUID-CF8F85BD、VC 3.0〜11.0 ja）は `(expression)` を認めるが、そこでの比較は 2 つの算術式の間であり、作用対象は数字かその演算子を持つ型であり、ネイティブコードではない。

Cobaltite の扱い：数字項目への `STRING` と、比較条件のかっこ内の英数字項目は、下位変換（lowering）の時点で拒否する。指令なし、`OSVS`、`VSC2` のどれでも同じである（`crates/cobaltite-interp/tests/micro_focus.rs` のテスト `string_into_a_number_is_refused` と `alphanumeric_items_in_parentheses_are_refused`）。かっこ内の文字定数は、規則が位置を限っていないので比較の両側で受け付け、語を必要としないので指令なしでも受け付ける（HRLHLHNOTN）。`FLAG` と `FLAGAS"S"` または `"E"` のとき、その枠のアイコンをどちらも持たない `ANS85` と `ISO2002` はこれを報告する。`OSVS`、`VSC2`、`MF` は報告せず、VSC2 の枠をすべて持つ `COBOL370`、`OS390`、`ENTCOBOL` も報告しない（HRLHLHNOTN）。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `literals_in_parentheses_in_relations` と、`crates/cobaltite-interp/tests/micro_focus.rs` の `literals_in_parentheses_are_compared`。`X = ('A' OR 'B')` のようにかっこ内に目的語が 2 つあるものは略記組み合わせ比較条件であり、すべての方言にある。

## 注 23：数字定数の直後に書けないもの

整数または小数の数字定数の直後には、英字、数字、ハイフン、下線、数字が後に続く終止符を書けない。GnuCOBOL のいくつかの場合（後述）を除き、すべての方言で拒否する。したがって `.5E`、`1.5E`、`+1A`、`-1_2`、`1.5-A` は拒否する。以前の構文解析は `VALUE .5E` を定数 `.5` と条件名の字母名 `E`（`VALUE literal [IN] alphabet-name`）として受け付けていた。Fujitsu の浮動小数点数字定数で見つかった（`tests/diagrams/fujitsu/lr12a.ebnf`、p. 12）。

規則：

- 定数は文字列（character-string）であり、文字列は分離符で区切られる。最後の数字の直後の英字、数字、ハイフン、下線はその文字列の続きである。したがって `.5E` は 1 つの文字列であり、`.` は語の文字ではないので、定数でも COBOL 語でもない。
- 終止符は後に空白が続くときだけ分離符なので、`1.5E` の `1` も定数ではない。
- 出典：ISO 1989:1985 4.2.1 Separators と 4.2.2 Character-Strings（p. IV-4）；ISO/IEC 1989:2002 8.3.1 Character-strings（p. 68）と 8.3.2 Separators（p. 83）；Micro Focus の Character-strings（HRLHLHCLANU905）と Separators（HRLHLHCLANU904）；IBM Enterprise COBOL for z/OS 6.4 Language Reference 第 3 章（p. 11）と第 4 章 Separators（p. 49）。

定数の後で引き続き受け付けるもの：空白、文または記述項の終わりの終止符、コンマまたはセミコロン、かっこ、コロン（`(1:2)`）。浮動小数点数字定数（`1.5E+3`、`-.5E-3`；Micro Focus HRLHLHCLANU014F002、Fujitsu p. 12、IBM 第 3 章 p. 45）は指数に数字があれば受け付け、`12E` や `404-NOT-FOUND` のように数字で始まる語は引き続き語である。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `a_numeric_literal_ends_at_a_separator`、方言ごとに確認する。

同じ規則はレベル番号と指数の後にも当てはまり（T0307）、すべての方言で検査する：

- `05E`、`05-E`、`05_E` は 1 つの文字列なので、レベル番号ではない。文法がレベル番号を定数として書く `01E`、`1E`、`66E`、`78E`、`88E` も同じである。cobc 3.2 はどれも語とみなし、その記述項を報告する（2026-12-23 に実測：`05-E`、`05_E`、`01E`、`1E`、`66E`、`78E`、`88E` は「syntax error, unexpected Identifier」、`05 E`、`66 E`、`78 E`、`88 E` は受け付ける）。
- 指数の直後の終止符と数字は定数の続きである：`1.5E+3.5` は拒否し、cobc 3.2 も同じ（「invalid floating-point literal」）。`1.5E3_X` も拒否する。指数がその後の英字、数字、ハイフン、下線をすでにすべて取っている。
- テスト：同じ `a_numeric_literal_ends_at_a_separator`。

GnuCOBOL には独自の例外がある。1 つ目：小数点のある定数の後では負号と数字が別の定数を始め、どの定数の後でも負号、小数点、数字が別の定数を始める（T0321）。cobc 3.2（2026-12-23 に実測）：

| テキスト | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | 受け付ける：1.5 と -2 を加え、A は -0.5 |
| `ADD 1.5-.5 TO A`、`ADD 1-.5 TO A` | 受け付ける：A は 1.0 と 0.5 |
| `MOVE 1.5-2 TO A` | 拒否：「unexpected Literal, expecting TO」、2 つの定数 |
| `ADD 1-2 TO A` | 拒否：`1-2` は語 |
| `78 A VALUE 1.5-A.`、`1.5E.`、`-1_2.` | 拒否 |

- したがって `GC` はこれらを受け付け、ほかの方言の厳格モードはこれらを報告する（同じテスト）。
- 最初に測った `78 ... VALUE`（T0307）は何も示さない：cobc はそこで定数の並びを受け付ける（`78 A VALUE 1 2.`）。

定数の直後の演算子、比較文字、引用符も拒否する（T0316）。GnuCOBOL 以外のすべての方言でそうする。対象は、数字定数の直後の `+`、`*`、`/`、`**`、`=`、`<`、`>` と開始引用符、および終了引用符の直後の語、数字、演算子、比較文字、開始引用符である。

- どれも分離符ではない。開始引用符の直前は空白または左かっこ、終了引用符の直後は空白、カンマ、セミコロン、終止符、右かっこ、仮原文区切り記号である（Micro Focus 分離符、HRLHLHCLANU904）。
- 算術演算子と比較演算子は前後を空白で区切る（Micro Focus HRLHLPDF603S001 と HRLHLHPDF60A）。
- したがって `1*2`、`1=A`、`1'A'`、`1.5E3*2`、`'AB'TO`、`'A'"B"` はそれぞれ 1 つの文字列であり、定数とその後のものではない（HRLHLHCLANU905、HRLHLHCLANU014F002）。
- ほかのベンダーも同じことを述べている（T0321）：ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）と Arithmetic Expressions（p. 6-6）、RM/COBOL 12 Language Reference Manual の Separators（p. 6、7）と Arithmetic Operators（p. 205）、NetCOBOL V11.1 Language Reference 1.2.1（p. 2、3）と算術式の規則 4（p. 242）、ILE COBOL Language Reference 7.3 の p. 40 と p. 228、NonStop COBOL Manual 862332-003 の p. 58 と p. 274。
- Hitachi も報告する：COBOL2002 は「COBOL2002 規格（ISO/IEC 1989:2002）の主な機能に対応」している（COBOL2002 言語 拡張仕様編 3021-3-605-60、はじめに）ので、ISO 2002 の 8.3.2 と 8.7 で決まる。より詳しく述べているはずの標準仕様編はオンラインで公開されていない（[証拠](evidence.md)）。
- cobc 3.2 はすべて受け付ける（下表）ので、`GC` はこれらを受け付け、ほかの方言の厳格モードはこれらを報告する。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `an_operator_or_a_quote_is_no_separator`。

終了引用符の直後の文字列は別の定数である（T0321）。構文解析は `'A'"B"` を、継続された定数の各部分と同じく 1 つの定数としていた。

- 継続された定数の各部分は引き続き 1 つの定数になる：継続行の始めの引用符は読み飛ばすテキストであり、各部分の前にある。
- `MOVE 'A'"B" TO B` はすべての方言で拒否する。cobc 3.2 も拒否する（「unexpected Literal, expecting TO」）。`DISPLAY 'A'"B"` は cobc と同じく `GC` では受け付け、ほかの方言では報告する。
- 終了引用符の後には終了の仮原文区切り記号が来てよい（HRLHLHCLANU904）が、仮原文は定数として構文解析しないので、終了引用符の後の `=` は後に何が来ても拒否する。`REPLACE =='A'== BY =='B'==` はすべての方言で受け付ける。
- 終了引用符の後の演算子は 1 つずつ用例がある：`H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`、および接頭辞のある定数 `X'41'TO` と `N'A'TO`。Micro Focus の厳格モードはこれらを報告し、空白があれば受け付ける。
- テスト：`a_closing_quote_ends_at_a_separator`。

直後に数字が続く符号は 2 項演算子ではない（T0321）：2 項演算子の後には空白があるので `C +2` の `+2` は定数であり、2 つの演算対象は式にならない。

- 出典：Micro Focus Arithmetic Operators（HRLHLPDF603S001）、ISO/IEC 1989:2002 8.7.1（p. 120）、IBM Enterprise COBOL 6.4 Language Reference 第 27 章 Arithmetic operators（p. 267）、ACUCOBOL-GT p. 6-6、RM/COBOL p. 205、NetCOBOL p. 242、ILE COBOL p. 228、NonStop COBOL p. 274。
- cobc 3.2 はどこでも符号と数字を定数と読むので、`GC` は cobc と同じく `COMPUTE A = 1+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5`、`MOVE B(C+1:2) TO B` を拒否する。
- すべての方言は `C + 2`、`C + +2`、`C - -2`、`C * -2` を受け付ける。演算対象の並びでは `+2` は次の演算対象なので、`ADD 1 +2 TO A` は 1 と +2 を加える。
- Hitachi は上と同じく ISO 2002 により報告する。どの方言にもない書き方なので、どの方言の厳格モードも報告する。方言を指定しなければ Koopa と同じく受け付ける（`cobaltite-interp` の `signs_in_lists`）。
- テスト：`a_sign_with_digits_after_it_is_no_operator`。

連結演算子 `&` は前後を空白で区切る（T0321）。連結式のページ（HRLHLHCLANU014F006）は空白について何も述べていないので、ほかのページで決める。

- Micro Focus：「&」は直前と直後に分離符の空白が必要（MPE/iX 5.0 向けに再版された COBOL for UNIX の Language Reference、1994 年 4 月版、6 ページ）。Separators（HRLHLHCLANU904）では、終了区切り記号の後に来てよいもの、開始区切り記号の前に来てよいものに `&` はない。
- ISO/IEC 1989:2002 8.7.3（p. 120）、NetCOBOL V11.1 Language Reference 1.2.1（p. 3）、RM/COBOL 12：`&` は分離符ではない（p. 6、7）、Concatenation Expressions（p. 27）。
- cobc 3.2 は `'A'&'B'`、`'A' &'B'`、`'A'& 'B'` を受け付けるので、`GC` はこれらを受け付ける。Hitachi は ISO 2002 8.7.3 により報告する。
- テスト：`a_concatenation_operator_has_spaces_around_it`、`MF`、`FUJITSU`、`RM`、`ISO`、`GC`、`HITACHI` について。

DECIMAL-POINT IS COMMA のもとでは、指数の後のカンマと数字は浮動小数点数字定数の続きになる。`1.5E+3` の後の終止符と数字と同じである（T0307 のレビューから）。

- `1,5E+3,5` はすべての方言で拒否する：cobc 3.2 は無効な浮動小数点数字定数として報告する。
- `1,5E+3.5` は `GC` では受け付ける（cobc 3.2 が受け付ける）。ほかの方言では拒否する：終止符の後に空白がない（HRLHLHCLANU904）。
- テスト：`a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`、`MF`、`IBM`、`FUJITSU`、`GC` について。

DECIMAL-POINT IS COMMA は各プログラムの数字定数の小数点を決める（T0341）。構文解析は解析の前に各プログラムのこの句を読む：句があれば `1,5` と `,5` は定数で `1.5` は定数ではなく、句がなければ `1,2` は 2 つの定数である。

- この句は数字定数の中でカンマと終止符の働きを入れ替える：Micro Focus Special-Names 段落（HRLHLHPDF205）、ISO/IEC 1989:2002 12.2.6 一般規則 14（p. 205）、IBM Enterprise COBOL 6.4 Language Reference（p. 131）。
- 定数は小数点で始まってもよい（ISO/IEC 1989:2002 8.3.1.2.2.1 規則 3）。よって句があれば `,5` と `-,5` は定数である。句がないときの `.5` と同じである。
- この句は、そのプログラムが含むプログラムにも適用される（HRLHLHPDF205；ISO/IEC 1989:2002 12.2.3 一般規則 1）。`END PROGRAM` の後の次のプログラムには適用されない。
- 浮動小数点数字定数も同じ小数点を使う：句があれば `1,5E+0`、なければ `1.5E+0`。
- 小数点がカンマの定数の直後のカンマと数字はその定数の続きなので、`1,5,3` は定数ではない（HRLHLHCLANU904/905）。`GC` は受け付ける。cobc 3.2 は 1,5 と ,3 を加える。
- 制限：構文解析が句を知り得ないところでは、以前と同じくどちらの小数点も受け付け、どちらも検査しない。単独で解析する登録集原文（複写するプログラムに句があるかどうか分からない）と、データ部か手続き部の前、または PROGRAM-ID の前に展開していない COPY があるプログラムがこれにあたる：前処理なしの解析、または見つからない登録集原文で、COPY の場所は問わない（構成節、FILE-CONTROL など）。テスト：`the_decimal_point_of_a_copybook_by_itself_is_not_known`、`the_decimal_point_from_a_copybook`。
- 句があるとき `E(1,2)` が 2 つの添字になるのは、既定値 `NODPC-IN-SUBSCRIPT` の Micro Focus（HRCDRHCDIRCG）と、方言を指定しないときだけである。`DPC-IN-SUBSCRIPT` のときとほかの方言では `1,2` は定数 1.2 なので、cobc 3.2 と同じく、プログラムを下げる時に拒否する（`crates/cobaltite-interp/tests/programs.rs` のテスト `a_comma_between_digits_in_subscripts_with_decimal_point_is_comma`）。
- 句がないとき、2 つの数字の間に直接あるカンマは分離符ではない。カンマは後に空白があるときだけ分離符である（HRLHLHCLANU904；ISO/IEC 1989:2002 8.3.2；IBM p. 49）：`ADD 1,2 TO A` と `ADD 1.5,3 TO A` は、厳密モードでもそうでなくても拒否する。`GC` は cobc 3.2 と同じく受け付ける。Micro Focus と方言なしの解析は `E(1,2)` を 2 つの添字とする（HRCDRHCDIRCG がそこでカンマを小数点にするのは句があるときだけ）。
- 変更後の再解析は、トークンの小数点が以前と同じところでだけ保存した結果を使う。よって `END PROGRAM` を動かすと、`1,5` は新しく解析したときと同じに読まれる。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `the_decimal_point_is_the_one_of_the_program`、`the_decimal_point_of_a_contained_program`、`the_decimal_point_from_a_copybook`、`the_decimal_point_of_a_copybook_by_itself_is_not_known`、`a_comma_between_digits_is_no_separator`、`a_parse_again_has_the_decimal_point_of_each_program`。

cobc 3.2、2026-12-23 に `-std=default`、`mf`、`ibm`、`cobol85`、`acu` で実測（結果はすべて同じ）：

| テキスト | cobc 3.2 |
| --- | --- |
| `COMPUTE A = 1*2`、`1/2`、`1**2`、`1.5*2`、`1.5E3*2` | 受け付ける |
| `COMPUTE A = 1+C`、`1.5+C` | 受け付ける |
| `IF 1=C`、`1<C`、`1>C`、`1>=C`、`1<=C`、`1<>C`、`1.5=C` | 受け付ける |
| `DISPLAY 1'A'`、`1"A"`、`1.5'A'`、`1.5E3'A'` | 受け付ける |
| `MOVE 'AB'TO B`、`DISPLAY 'A'1`、`DISPLAY 'A'+1`、`IF 'A'=B`、`IF B>'A'AND B<'C'CONTINUE` | 受け付ける |
| `COMPUTE A = H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`、`MOVE X'41'TO B`、`DISPLAY N'A'1` | 受け付ける |
| `DISPLAY 'A'"B"` | 受け付ける：`MOVE 'A'"B" TO B` を拒否するので 2 つの定数 |
| `MOVE 'A'&'B' TO B`、`DISPLAY 'A' &'B'`、`DISPLAY 'A'& 'B'` | 受け付ける |
| `COMPUTE A = 1+2`、`1.5+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5`、`C-.5` | 拒否：cobc にとって符号と数字は、前に空白があってもなくても 1 つの定数 |
| `COMPUTE A = 1+ 2`、`C+C`、`C + +2`、`C - -2`；`ADD 1+2 TO A`（3） | 受け付ける |
| `DISPLAY 'A'-'B'`（AB）；`DISPLAY 'A'-1` | 受け付ける；拒否：「only literals with the same category can be concatenated」 |
| `COMPUTE A = 1,5E+3,5`（DECIMAL-POINT IS COMMA） | 拒否：無効な浮動小数点数字定数 |
| `COMPUTE A = 1,5E+3`、`1,5E+3.5`（DECIMAL-POINT IS COMMA） | 受け付ける |
| `ADD 1,2 TO A`、`ADD ,5 TO A`、`ADD 1.5,3 TO A`、DECIMAL-POINT IS COMMA なし | 受け付ける：3.00、5.00、4.50。カンマは分離符 |
| `ADD 1,5E+0 TO A`、DECIMAL-POINT IS COMMA なし | 拒否 |
| `ADD 1,5 TO A`、`ADD ,5`、`ADD -,5`、`ADD +,5`、`ADD 1 ,5`、`ADD 1, 5`、`ADD 1,5E+0`、DECIMAL-POINT IS COMMA あり | 受け付ける：1,50、0,50、-0,50、0,50、1,50、6,00、1,50 |
| `ADD 1,5,3 TO A`、DECIMAL-POINT IS COMMA あり | 受け付ける：1,5 と ,3 を加える（1,80） |
| `ADD 1.5 TO A`、`ADD 1,5.3`、`ADD 1.5E+0`、DECIMAL-POINT IS COMMA あり | 拒否：「unexpected .」 |
| DECIMAL-POINT IS COMMA のあるプログラムが含むプログラムの `ADD 1,5 TO A`；その `END PROGRAM` の後の次のプログラム | 1,50；6.00 |

まだ検査していないもの：

- COPY、REPLACE、コンパイラ指令の中の定数はどちらの小数点も受け付けるが、この句はそれらには適用されない（ISO/IEC 1989:2002 12.2.6 一般規則 14 の注）（[todo](../todo.md#separators-of-literals)）。
- cobc 3.2 は終了引用符の直後の負号を連結演算子と読む（`'A'-'B'` は `AB`）が、文法にはこの演算子がない。`GC` は `DISPLAY 'A'-1` を 2 つの定数として受け付けるが、cobc は拒否する。
- cobc 3.2 は `E(C+1)` を 2 つの添字と読む（「'E' requires one subscript」）が、文法は相対添字とする。
- 名前の直後の 2 項演算子（`C+C`、`C+ 2`）は報告しない。Micro Focus もほかのベンダーも演算子の前にも空白を求めている。

## 注 24：GOBACK の GIVING と RETURNING の後に書けるもの

マニュアルまたはコンパイラが書けるものを示している方言ではどれも、`GOBACK` の `GIVING` と `RETURNING` はオペランドを 1 つだけ取り、算術式は取らない。厳格モードは `MF`、`GC`、`ACU` では `GOBACK GIVING 1 + 2` を、`RM` と `FUJITSU` では指定そのものを報告する。

| 方言 | 書けるもの | 根拠 |
| --- | --- | --- |
| `MF` | 整数、一意名、`ADDRESS OF` | GOBACK、HRLHLHPDF908 |
| `ACU` | 数字定数またはデータ項目。`RETURNING`、`GIVING` はあってもなくてもよい。`RAISING` はない | ACUCOBOL-GT 8.1.3 Reference Manual、p. 6-229、構文規則 2 |
| `GC` | 任意の字類の定数、表意定数、一意名。`RAISING` | cobc 3.2、2026-12-23 実測 |
| `RM` | 指定はなく、`RAISING` もない | RM/COBOL 12 Language Reference Manual、p. 328 |
| `FUJITSU` | `GOBACK` 文そのものがない | NetCOBOL V11.1 Language Reference（B1WD-3304-05ENZ0）、6.4 |
| `HITACHI` | 不明：手元にあるのは言語マニュアルの拡張仕様編（3021-3-605）だけで、`GOBACK` はない | – |

cobc 3.2 の `GOBACK RETURNING` の扱い（`GIVING` も同じ）：

| オペランド | cobc 3.2 |
| --- | --- |
| `1`、`1.5`、`-1`、`+1`、`"1"`、`X"01"`、`ZERO`、`A`、`A(1:1)`、`FUNCTION LENGTH(A)`、`LENGTH OF A` | 受け付ける |
| `1 + 2`、`A + 1`、`A * 2`、`-A`、`(1)` | 拒否：「syntax error」 |
| `ADDRESS OF A`、ポインタ | 構文解析は通り、`RETURN-CODE` への `MOVE` として拒否される |
| `GOBACK 1`（キーワードなし） | 拒否。`-std=acu` でも同じ |

方言を指定しないと、構文解析器は Koopa と同じくここで式を受け付け、さらに GnuCOBOL と同じく英数字定数や表意定数（`GOBACK GIVING "foo"`）も受け付けるようになった。Hitachi には印がないので、どの定数も報告しない。NetCOBOL に `GOBACK` がまったくないことはまだ報告しない。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `goback_gives_one_operand`。
