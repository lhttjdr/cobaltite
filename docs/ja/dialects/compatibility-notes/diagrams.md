# 言語リファレンスと構文図

[English](../../../dialects/compatibility-notes/diagrams.md) · [简体中文](../../../zh/dialects/compatibility-notes/diagrams.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility-notes/diagrams.md`](../../../dialects/compatibility-notes/diagrams.md) の翻訳です。正式なのは英語版です。

[バージョンの表の注](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

<a id="micro-focus-diagrams"></a>

## Micro Focus：言語リファレンスと構文図

Micro Focus では、文法はここにある言語リファレンス（最後の列を参照）のうち読んだ部分に従っています。アイコン付きの 586 の方言の枠と、文法が引用している規則です。3.0 から 11.0 はすべての構文図を文法と突き合わせた（下記）ので、その構文はマニュアルによります。2.1 から 2.3 Update 2 も、すべての図を仕様と突き合わせました。2.1 より前は「一部」のままです。これらの行の欄が ◐ である理由は注 ⁴ から ⁶ にあります。

3.0 から 11.0 には足りない本はありません。日本語の言語リファレンスが全部あります。12.0 には英語の言語リファレンスがあります（`visual-cobol-12.0-en`、935 トピック）。

3.0 より前の言語リファレンス。どの版でも構文図は GIF 画像、スキャン、または PDF 内の図で、3.0 以降のようなテキストではなく、2.1 から 2.3 Update 2 の図は書き写してあります（各ファミリーがそれを挙げるか、専用の仕様を持つか、`before:` を持ちます。下記）。ほかで書き写したのはレベル 12 の九つの図だけです（[下記](#レベル-12-の図)）：

- `MF:LEVEL-1`：LEVEL II COBOL、言語リファレンスのスキャン 2 冊（`level-ii-cobol/`：1984 年 2 月、1985 年 5 月）。図の OCR テキストは崩れています。
- `MF:LEVEL-2` から `MF:LEVEL-9`：言語リファレンスはここにも、調べたアーカイブにもありません（`reference/` の README を参照）。ブラウザーによる検索でも見つかりませんでした（[証拠](../../evidence/README.md#browser-search-t0435)）。あるのはレベル 1 から 10 の予約語だけで、HP MPE/iX 5.0 向けに再版された COBOL for UNIX の言語リファレンス（`cobol-for-unix-hp-mpeix-5.0/`、数ページ）によります。
- `MF:OC-4.1`（レベル 10）：`object-cobol-4.1/` に言語リファレンスの各章（37 ページ）と、520 枚の図のうち 210 枚；`object-cobol-developer-suite-4.1.40/` 27 ページ、521 枚のうち 134 枚；`object-cobol-4.1.20-unix/` 18 ページ、315 枚のうち 1 枚；`object-cobol-developer-suite-4.2/` 7 ページ。
- `MF:NE-3.0`、`MF:NE-3.1`、`MF:SX-2.0`、`MF:SX-2.2`（レベル 11）：`net-express-3.0/` 27 ページ、525 枚の図はどれもなし；`net-express-3.1/` 28 ページ、389 枚のうち 50 枚；`server-express-2.0/` 28 ページ、390 枚のうち 68 枚；`server-express-2.2-sp1/` 27 ページ、389 枚はどれもなし；`server-express-2.2-ja/` 言語リファレンス全体（118 ページ、544 枚の図）；`net-express-3.0-ja/` 日本語の Net Express 3.0 J の言語リファレンスと追加トピックの全体（678 ページと 171 ページの PDF、構文図はその中に描かれている。テキストに Unicode の対応表がないため、ページとして読む）、まだ書き写していない。amc にある Server Express 2.0 J の言語リファレンスは `server-express-2.2-ja/` とバイトが同じなので、新しい図はありません（[証拠](../../evidence/README.md#browser-search-t0435)）。
- `MF:NE-4.0`、`MF:NE-5.0`、`MF:NE-5.1`、`MF:SX-4.0-SP1`、`MF:SX-4.0-SP2`、`MF:SX-5.0`（レベル 12）：`net-express-4.0/` 26 ページ、378 枚の図のうち 3 枚；`net-express-4.0-ja/bklr.pdf` 日本語の Net Express 4.0 J の言語リファレンス全体（741 ページ、2003 年 5 月、構文図を含む。テキストは 3.0 J と同様）、まだ書き写していない；`net-express-5.0/` 418 ページ、図はなし；`net-express-5.0-ja/lrpubb.pdf`（日本語、222 ページ）；`net-express-5.1-wp1/` 言語リファレンス全体（832 ページ、図は Rocket のサイトへのリンク）；`server-express-4.0-sp1/` 言語リファレンス全体（395 ページ）、ページが参照する構文図はすべてあり；`server-express-4.0-sp1-ja/` 日本語の全体（119 ページ、432 枚の図、うち 9 枚なし）；`server-express-4.0-sp2/` 英語と日本語（`classic/lr…`）；`server-express-5.0/` 406 ページ、454 枚の図のうち 3 枚；`server-express-5.0-ja/` と `server-express-5.1-ja/` は日本語の全体（各 287 ページ、512 枚の図）；`server-express-5.1-wp2/` 言語リファレンス全体（832 ページ、図はリンク）。
- `MF:SX-1.0`（そのレベルを述べた資料はここにありません）：`server-express-1.0/` に言語リファレンス 22 ページ、340 枚の図はどれもなし。Server Express 2.0.11 SP1：27 ページ、389 枚のうち 112 枚。
- `MF:LEVEL-13` から `MF:LEVEL-15`：言語リファレンスはここにも、調べたアーカイブにもありません。ブラウザーによる検索でも見つかりませんでした（[証拠](../../evidence/README.md#browser-search-t0435)）。
- `MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`（レベル 16 から 18）：日本語の言語リファレンス全体（436、436、428、425、425 ページ）と、英語の Enterprise Developer 2.1（886 ファイル）。3.0 の図の仕様 592 個のうち、267 個は五つの版すべてで 3.0 と同じ画像のバイト列、16 個は別の画像、残りは 2.x にないページか、2.x のページが参照するのにない画像です。
- `MF:VC-2.3-U1`、`MF:VC-2.3-U2`（レベル 18。`MF:LEVEL-18` は VC-2.3-U2 を表します）：Enterprise Developer 2.3 Update 1 と 2、Visual COBOL 2.3 Update 2 の日本語の言語リファレンス（456、457、464 ページ。`enterprise-developer-2.3-u1-ja`、`enterprise-developer-2.3-u2-ja`、`visual-cobol-2.3-u2-ja`、[根拠](../../evidence/micro-focus.md)）。ほとんどのページは 2.3 の図を、一部は 3.0 の図を示し、3.0 の仕様がそれを記します。文法で区別が要るところでは、その印が製品を名指しします（`MF<VC-2.3-U1` など、[strict-mode.md](strict-mode.md#micro-focus-2x)）。

したがって 2.1 より前の Syntax のセルは ◐（「一部」）のままで、厳格モードはすべてのレベルで ◐ のままです。2.1 から 2.3 Update 2 の図はすべて仕様と照合し、その文は後の版と同じくカバー率に数えます。2.3 にはサイトが提供しない図が 1 枚あります（GUID-F6C97724）。

- ページがその図を描く版は、ファミリーの仕様がその版を挙げます。この七つの版のどれかの前と後の版を挙げながらその版を挙げないファミリーがあると、テスト `diagrams_of_micro_focus` は失敗します。また、それぞれの版を挙げるファミリーの数（2.1 と 2.2 は 678 個中 549 個、2.2 Update 1 は 560 個、2.2 Update 2 は 566 個、2.3 は 574 個、2.3 Update 1 は 576 個、2.3 Update 2 は 578 個）、後の版から始まるファミリーの数、その前に終わったファミリーの数を出力します。
- ほかのファミリー（2.3、2.3 Update 1、2 で 103、101、99 個）はすべて後の版から始まり、`before:` を持ちます。ED23U2 と VC23U2 でのそのページは、ないか（65、うち一つ GUID-A20DC585 はサイトにあります）、3.0 と同じバイト列の図を示すか（20）、2.x のマネージドの式のページ（GUID-CF8F85BD、17）で、`before:` がそのページを挙げています。
- 2.1、2.2、2.2 Update 1、2.2 Update 2 でも、ほかのファミリー（129、129、118、112 個）は後の版から始まります。サイトにその版のページがないか（すべてのページを問い合わせ、2026-12-25）、ページが 3.0 の同じページと同じものを示してファミリーが 3.0 より後に始まるか、その版を挙げるほかのファミリーの図を示すか図がありません（マネージドの式のページ、RM/COBOL のページ、XML GENERATE、用語集）。下の描き直しを除き、この四冊のどの図も、その版を挙げない仕様のバイト列を持ちません。
- サイトへのページごとの問い合わせ（2.1 から 2.3 Update 2）で、フォルダーになかったページが三つ見つかりました。PERFORM の JVM のページ GUID-A20DC585 は 2.1 から 3.0 で 4.0 と同じバイト列の GUID-F6C97724 を描くので（ED23 は図を提供しません）、その仕様は 2.1 から 4.0 を挙げます。2.3 の ATTACH と DETACH のページは 3.0 と同じバイト列の GUID-75666983 と GUID-DB8D444E を描くので、その仕様は 2.3 を挙げます。HRLHLHPDF60F は 2.1 から 2.2 Update 1 では図がなく、2.2 Update 2 からは 3.0 の gif で、HRLHLHPDF607IMG の `before:` のとおりです。
- RM/COBOL バージョン 2.0 の章の VALUE OF LABEL 句（HRLHLHDRMF01U906 の `HRLHLHDRMF03IMG`、2026-12-25 に取得）は独立したファミリーで、2.2 Update 2 で終わります。2.3 にはこのページがありません。`lists/old.tsv` に載せました。
- バイト列の違う図は日本語で描き直したもので、多くは一章を一ページにまとめたページにあります：`atamso01.gif` から `atamso12.gif`（HRLHLHDMSO01）、`atadgi01.gif` から `atadgi03.gif`（HRLHLHDDGI01）、`lrpdf605.gif` と `lrpdf607.gif`（HRLHLHDPF608）、2.1 から 2.3 Update 1 の `lrpdf307.gif`、`lrpdf308.gif`（HRLHLHPDF402）と `lhxmls01.gif`、`lhxmls02.gif`、`lhxmls09.gif`、`lhxmls13.gif`（HRLHLHXMLS01 など）。各仕様の `#` 行が、その図の描く内容を記します。
- 2.1 から 2.2 Update 2 にはさらに、手続き部の見出しの書き方 1 と 3 の `HRLHLHPDF603IMG` と `HRLHLHPDF625IMG`（HRLHLHDPF602）があり、構文は GUID-429DB6B2 と GUID-A39F9673 と同じです。また RM/COBOL バージョン 2.0 の一ページの章（HRLHLHDRMF01）の `atarmf01.gif` から `atarmf08.gif`（Server Express 4.0 SP2 から 5.1 の図、2026-12-25 に取得）は、各書き方のページと同じ構文です。
- 2.2 Update 2 の英語の PERFORM のページ GUID-FF194F09 は、GUID-C3B69CFA と GUID-D82F2E72 を 4.0 と違うバイト列で描きます。3.0 の PERFORM（インライン宣言がなく、EXIT が UNTIL の選択肢の一つ）で、lrpdfb14 から lrpdfb16 が書き写しています。
- 2.2 Update 2 の `atarmf06.gif` と `atarmf07.gif` にはまだ POS がありますが、描き直したページ HRLHLHDRMF01U915 と U916 では 3.0 と同じく POS がありません。2.2 Update 2 の仕様はそのページに従います。
- そのうち二枚は書き方のページと違い、仕様は書き方のページに従います：`atamso04.gif` は HRLHLHDMSO04IMG が一意名とするところを整数とし、`atadgi03.gif` は `USING` の後に省略記号がありません。
- ED23 と ED23U1 は、4.0 の `PERFORM` の図（GUID-C3B69CFA、GUID-D82F2E72、GUID-4FAFD785）を描く英語のページ GUID-FF194F09 も提供しています。その日本語のページ HRLHLHPDFB01 は 3.0 の図を描き、仕様はそちらに従います。2.2 Update 2 の英語のページと同じ扱いです。
- 挿絵（`lrclan02.gif` など、流れ図 `lrpdfc01.gif`）、チェック マーク（`lhglos01.gif`）、画面写真、2.1 と 2.2 のナビゲーションの矢印（`a_left.gif`、`a_right.gif`）、言語リファレンスの外のページの図（DB2、OpenESQL Assistant、2.1 で追加された機能）は構文ではありません。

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
- 12.0：`lists/b12.tsv` の画像を加えて 654 のうち 654（2026-12-20）。そのページの構文の画像はすべて 12.0 を持つ仕様があります（[注 4](strict-mode.md#micro-focus-12)）。
- Visual COBOL と Enterprise Developer 3.0 から 10.0 だけにある構文図（一覧は `lists/old.tsv`、そのうち構文は 338）も、それぞれの版とともに書き写し、仕様が各レベルの構文を示すようにしました：338 のうち 338（100%、2026-12-17）、テストの出力どおり。そのうち 5 は 11.0 の同じ図と同じく `run-time` です：3.0 と 4.0 の `NUMVAL` と `NUMVAL-C` の引数（lrpdf735、lrpdf736、lrpdf738、lrpdf739）は 11.0 のものと同じで、`CONTROL` 句の項目（lrpdf510）は 5.0 以降より語が少なく、色は整数だけです。
- 1 回目に数えた 442 の図は突き合わせ終わりました。

### 11.0 の各部で変えたもの

**データ部**（画面節を含む）、77 の図、すべて書き写し済み（2026-12-17。仕様は [mf/](../../../../crates/cobaltite-parser/tests/diagrams/mf/) にあり、テスト `diagrams_of_micro_focus` がすべて通る）。これで変えたもの：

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
- 名前の用途でしか区別できない `SET` の書き方は、`FLAG` がデータ部の用途で区別する：ポインターは `TO` なら書き方 3（VSC2）、`UP` か `DOWN` なら書き方 5（ISO2002 MF）、手続きポインターは書き方 8（MF）、オブジェクト参照は書き方 9（ISO2002 MF）、イベント、モニター、ミューテックス、セマフォのポインターは書き方 10〜17（MF）、条件値は書き方 20（NET JVM）。名前一つで、その名前がデータ項目でありファイルでない `START` は書き方 3、スレッドの `START`（MF、HRLHLHPDFC45IMG）。書き方 21（.NET のデータ項目）は、どの用途でも書き方 6 と区別できないので、区別しない（ここでは .NET のコードを作らない）。同じ構文をアイコンなしで描くページ（JVM COBOL リファレンスの GUID-EB68BB01、一意名の HRLHLHCLAN35IMG と HRLHLHCLAN36IMG）には既知の行があり、FLAG は HRLHLHPDFC03 の枠に従う。
- `STOP RUN` の `GIVING` と `RETURNING`（書き方 2、MF の枠、HRLHLHPDFC20IMG）と `STOP ITERATOR`（NET JVM、GUID-BA83AAC3）を `FLAG` が報告するようになった。
- `STRING` で `DELIMITED` のない組は製品 2.3 より前では受け付けない（同じレベル 18 の 2.2 Update 2 も受け付けない）。2.1 から 4.0 の lrpdfc21 はどの組にも `DELIMITED` を描くが、2.3 から 4.0 の JVM COBOL リファレンスはこれを省略可能に描き（GUID-F9CE37EA、ED23 のページ GUID-0BD5F787 が参照）、レベルはどちらかのページにある構文を受け付けるからである。5.0 以降の HRLHLHPDFC07 は、それのない最後の組を ANS85 ISO2002 MF の枠で囲む。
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
- HRLHLHCOMP0D から HRLHLHCOMP0I：`BASIS`、`DELETE`、`INSERT`、`-INC`、`++INCLUDE` に `PREPROCESS(BASIS)`、`LIBRARIAN`、`PANVALET` が必要で（HRLHLHCOMP0C、HRCDRHCDIRB7）、指令があれば受け付けます（`(with …)`）。`-INC` と `++INCLUDE` はファイルを取り込み、ソースの外から `PREPROCESS(BASIS)` を指定すると BASIS 機構がプログラムを編集します。5.0 より前は点 `UDI069` です（[BASIS 機構](../../using/input/README.md#the-basis-mechanism)）。

**言語の概念（第 1 部）と第 3 部の追加トピック**（報告書作成機能、デバッグ、区分化、2 バイト文字、オブジェクト指向 COBOL と XML の拡張、ほかの方言）、77 の図、すべて済み、仕様にも 77 すべて書き写し済み（2026-12-17）。これで変えたもの：

- 修飾のあとの添え字としての算術式。これまでは修飾のない名前にしか書けませんでした。そちらと同じく ANS85、COBOL370、OS390、ENTCOBOL に報告します（HRLHLHCLANU045F002、HRLHLHCLAN26IMG）。
- 文内メソッド呼び出しの引数としての `OMITTED`（HRLHLHCLAN33IMG）。
- Micro Focus の `ADDRESS OF PROGRAM`。`EVALUATE` と `INITIALIZE` の `BY` の後にも書けます。そのページにない `PROCEDURE` と `FUNCTION` は含めません（HRLHLHCLAN36IMG）。
- 宣言節の見出しの区分番号と、`USE FOR DEBUGGING` に少なくとも 1 つ要る作用対象（HRLHLHDEBU04IMG、HRLHLHPDF601IMG）。
- `CLASS-OBJECT` の前の部の見出し（HRLHLHOOXT05IMG）。
- `INVOKED` は必須で `AS` は省略可、`OR` のあとも同じ（HRLHLHOOXT08IMG。文法は逆になっていました）。`FUNCTION` のある記述は文を定義しません。
- 報告集団で `DISPLAY` の前の `USAGE` の省略と、そこでの `SIGN` に必須の `SEPARATE`（HRLHLHRWRI21IMG、HRLHLHRWRI0Y）。
- FLAG は `MF` のない方言に Micro Focus のオブジェクト指向の構文を報告します（クラス管理段落、クラス内の `OBJECT SECTION`、`WITH DATA`、`CLASS-ID` の `EXTERNAL` と `EXTEND`、`CLASS-OBJECT`、クラス本体内のメソッド、メソッド名としての定数、インライン呼び出し。HRLHLHOOXT01IMG から 09IMG）。`IDENTIFIED BY`、`MF`（HRLHLHXMLS04IMG）も同じです。
- 定数 `N` と `NX`（`ISO2002` `MF`）、`U` と `UX`（`ENTCOBOL` `MF`）、2 バイト文字の `N`（`VSC2` `MF`）（HRLHLHCLAN31IMG、HRLHLHCLAN32IMG、GUID-384CA591、GUID-9CE96DF9、HRLHLHDBCS01IMG）。
- `DISPLAY-1`（`VSC2` `MF`）と `NCHAR`、`JAPANESE`（`MF`）（HRLHLHDBCS02IMG、HRLHLHEDBC01IMG）。
- データ名の相対添え字（`ANS85`）は ANS74 に報告するようになり、指標名の相対添え字は 1974 年の規格のものなので報告しません。`(DN2 + DN3)` は算術式で、相対添え字ではありません（GUID-651DDF89）。
- `READY TRACE` と `RESET TRACE` は、ほかの翻訳指示文と同じく、そのページのアイコン `OSVS` と `VSC2` を持たない方言の FLAG が報告します（HRLHLHDEBU08、HRLHLHDEBU09）。

報告書作成機能のファイル記述と `CODE` の枠（HRLHLHRWRI01IMG、HRLHLHRWRI05IMG）は 3 倍に拡大すると読め、文法と合っています。RM/COBOL と BS2000 の 12 の形式は拒否する方言を設定するもので、今の動作を既知の行で固定しています：Micro Focus のどのレベルも受け付けない文は refused、それ以外は FLAG が報告します。ページにアイコンがなく、その構文はその方言だけのものだからです（HRLHLHDRMF01、HRLHLHDSNI01）。ライブラリ名で修飾したテキスト名（HRLHLHCLAN22IMG）は形式の下にアイコン `MF` と `XOPEN` がありますが、`COPY` のページは枠の外に描いており（HRLHLHCOMP02IMG）、FLAG はそちらに従います。この食い違いは既知の行で固定しています。

変えなかったもの：

- 報告集団の `BLANK WHEN` の `ZEROS` には `OSVS` と `MF` があって `VSC2` はありませんが、`VSC2` のある FLAG の方言に報告書作成機能はありません。
- RM/COBOL と BS2000 の形式は `DIALECT"RM"` と `DIALECT"BS2000"` のもので、これらは拒否します。両者が版ごとに設定し有効にするものと、拒否させているもの：[根拠](../../evidence/micro-focus.md#mf-dialect-rm-bs2000)。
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
- `SHARING WITH READ ONLY`（3.0 の `lrpdf206` から `209`。4.0 以降にはない）。
- `DATA DIVISION` の後で最初に来るときの作業場所節の見出しの省略、レベル 20 と 21 だけ（5.0 から 7.0 の GUID-CDE1F36E は、`DATA DIVISION` や `FILE SECTION` と同じくその括弧を MF で囲みます）。部の見出しもないときは、見出し部か環境部の後でだけ受け付けます（2026-12-25）。記述項の前に見出しが一つもないプログラムは、どの誤った記述項からでも始まってしまうからです。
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
- `RELEASE` とレコードの `REWRITE` の `FROM` の後に定数は書けません（lrpdfb11、lrpdfc40、lrpdfc02、lrpdfc03）。コレクションの `REWRITE` は、その `KEY` のリテラルと同じくレベル 16 から書けます。GUID-54161CCB の例が 2.1 から書き、2.2 から 2.2 Update 2 の COBCH1644（GUID-CE0C473B）が正しい書き方として挙げ、2.3 からの JVM COBOL リファレンス（GUID-7FC564F6）が描くからです。2.1 から 2.2 Update 2 の図は描きません。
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

### レベル 12 の図

レベル 12 の九つの図は、後の版の図より描いている構文が少ないです。これらは独立した本として書き写してあり（`crates/cobaltite-parser/tests/diagrams/mf12`、テスト `diagrams_of_micro_focus_level_12`）、厳格モードはこれらにない構文をレベル 12 で報告します（テスト `micro_focus_level_12_reports_what_its_pictures_do_not_draw`）。NE 5.1 は Net Express 5.1 WrapPack 1 で、その図は Server Express 5.1 WrapPack 2 の図とバイトが同じです。

| ページ | 図 | レベル 12 にあるもの | そこで報告するもの |
| --- | --- | --- | --- |
| `lhpdf804`、`CALL` | `lhpdf810`（NE 5.1） | `BY VALUE integer-1 [SIZE IS integer-2]`。算術式はない | なし。同じページの書き方 2（`lhpdf829`）に算術式がある |
| `lhpdf40q`、`USAGE` | `lhpdf413`（NE 5.1） | 2.1 から 3.0 の書き方 | `POINTER TO`、`POINTER-32`、`UTF-8`、バイト数。それらが入る前のほかのレベルと同じ |
| `lhpdfb01`、`PERFORM` | `lhpdfb18`（NE 5.1） | `VARYING identifier-8 THROUGH identifier-9` | `KEY`、`VALUE`、`AS`、`AUTO`、`THROUGH` の後の定数、`PERFORM USING`。`VARYING ... FROM` の `AS` も |
| `lhpdfc03`、`SET` | `lhpdfc50` から `lhpdfc53`（NE 5.1） | `TO`。`SET CONTENT` では定数だけ | `=` と、`SET CONTENT` の一意名と式。複数の受取り側項目は書き方 6 と 9 にあるので報告しない（`lhpdfc12`、`lhpdfc35`） |
| `lhpdfx03`、`CLASS-ID` | `lhpdfx03`（NE 5.1） | `AS`、`PARTIAL`、`FINAL`、`ABSTRACT`、`INHERITS`、`USING` と、終止符の後の `CUSTOM-ATTRIBUTE` | `STATIC`、アクセス修飾子、`IMPLEMENTS`、`ATTRIBUTE`。ほかのレベルでは終止符の後の `CUSTOM-ATTRIBUTE` |
| `lhxmls01`、XML 構文の `SELECT` | `lhxmls01`（Server Express 4.0 SP2 と 5.0、NE 5.1） | `CHECK VALIDITY` は 5.0 から、`[NOT] LINE ADVANCING` は 5.1 から | それぞれその版より前で報告。名前または定数の前の `LINE ADVANCING` は、どのファイルの `ASSIGN` にもあるので報告しない（`lhpdf206`） |

- レベル 13 から 15 の図はここにないので、レベル 12 にない構文のうち、`CLASS-ID` のものと `PERFORM VARYING` の `AS` は、そこでは報告しません。固有のレベルを持つものは報告します：`PERFORM VARYING` の `KEY` と `VALUE`（16 から）、`AUTO`（7.0 から）、`THROUGH` の後の定数（9.0 から）、`PERFORM USING`（2.2 から）、`SET` の `=`（2.3 から）。12 より前のレベルはレベル 12 と同じです。
- `lhpdf80d` の書き方 4 の `DISPLAY SUBWINDOW` と `DISPLAY WINDOW`（`lhpdf830`）は受け付けません。この書き方を描くのは Net Express 5.1 WrapPack 1 だけで、そのページに規則はなく、図の波かっこも閉じていないため、どの指定を省けるのか分からないからです。`PREPROCESS"window1"` の `DISPLAY WINDOW` は別の構文で（BKUIUIWNSYS003F003）、受け付けます（テスト `display_subwindow_of_lhpdf830_is_not_taken`）。

### レベル 11 と 12 の本

これらの本の図が後の版の図と同じなら、そのレベルは図の構文をすべて受け付けます。図は一つずつ仕様と見比べてあり、テスト `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` がそれらの仕様の各文を本のレベルで解析します：

| 本 | 版 | 図が同じ仕様 | 文 |
| --- | --- | --- | --- |
| Net Express 3.0 J | `MF:NE-3.0` | 298 | 2170 |
| Net Express 4.0 J | `MF:NE-4.0` | 329 | 1924 |
| Server Express 4.0 SP1 | `MF:SX-4.0-SP1` | 402 | 2993 |

- 除く文：ページの規則が拒否するものと、`OSVS` などの指令が要るもの。
- 見比べた結果は `crates/cobaltite-parser/tests/diagrams` の表 `mf-ne30-ja-reading.tsv`、`mf-ne40-ja-reading.tsv`、`mf-sx40sp1-reading.tsv` にあります。

次の構文は、本に最初に現れる製品より前では厳格モードが報告します（テスト `micro_focus_syntax_by_the_books_of_levels_11_and_12`。ページはテストに書いてあります）：

| 最初の製品 | 構文 |
| --- | --- |
| Net Express 3.0 | `REPOSITORY`、`FLOAT-SHORT`、`FLOAT-LONG` |
| Net Express 3.1、Server Express 2.0 | `FUNCTION-ID`、`REPOSITORY` の `FUNCTION`、手続き部の見出しの `OPTIONAL`、`WAIT`、スレッドの `START`、項目の `THREAD-LOCAL`、スレッドのポインタ（`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER`、`THREAD-POINTER`） |
| Server Express 2.0.11 SP1、Net Express 4.0 | `RECURSIVE`、`COPY` と `REPLACE` の `LEADING` と `TRAILING` |
| Net Express 4.0 | `USAGE NATIONAL`、`ANY LENGTH`、`INITIALIZE` の `FILLER`、`VALUE`、`DEFAULT`、オブジェクトビュー（`AS`）、`FINAL`、`OVERRIDE`、`FACTORY` と `OBJECT` の `IMPLEMENTS`、`REPOSITORY` の `PROGRAM`、`INHERITS` の後の複数のクラス、表要素の `VALUE ... FROM`、`AS NESTED` またはプロトタイプを伴う `CALL`、`INVOKE` の `OMITTED`、`CALL` と `INVOKE` の引数としての算術式 |
| Server Express 4.0 SP1 | ページが `NET` の枠で囲む構文：`USAGE` の `STRING`、`CHARACTER`、`OBJECT`、`CONDITION-VALUE`、`STATIC`、`DELEGATE-ID`、`PROPERTY-ID`、`ITERATOR-ID`、句 `ATTRIBUTE` と `CUSTOM-ATTRIBUTE`、`TRY`、コレクションの `PERFORM VARYING ... THROUGH`、`REPOSITORY` の `DELEGATE` と `ENUM`。ほかに、添字としての算術式 |
| Server Express 4.0 SP2 | `XML GENERATE`、`ENUM-ID`、`VALUETYPE-ID`、`CLASS-ATTRIBUTES`、`INTERNAL` |
| Net Express 5.0、Server Express 5.0 | `PARTIAL`、`REDEFINE`、`PUBLIC`、`PRIVATE`、`PROTECTED`、`OPERATOR-ID`、`CONSTRAINTS`、`ASSEMBLY-ATTRIBUTES`、`USAGE` の `DECIMAL` と `EVENT` |
| Studio Enterprise Edition 6.0（レベル 14） | `XML PARSE` の `RETURNING NATIONAL`（テスト `micro_focus_xml_parse_phrases_by_level_hrlhlhclanu020`） |
| Visual COBOL R4（レベル 16） | `XML PARSE` の `ENCODING` と `VALIDATING`（同じテスト） |
| 5.0（レベル 20） | レベル 78 の `SIZE OF`、数字の `LENGTH OF`、括弧、`EXCLUSIVE OR`、`NOT`（テスト `micro_focus_level_78_expressions_from_5_0_hrlhlhpdf40r`） |

- `MF:SX-2.0` は Server Express 2.0 とそのサービスパックを表すので、2.0.11 SP1 で加わった構文を受け付けます。
- マネージド構文の最初の製品は、指令 `NET` の列にその語がある最初の予約語表（lhares01）で決めています。`PROPERTY-ID`、`ITERATOR-ID` と句 `ATTRIBUTE` はレベル 12 のこの列にありません。この列を持つ最初の製品、つまり考えられる最も早い製品から受け付けます。

- レベル 11 が `FLOAT-SHORT`、`FLOAT-LONG`、`REPOSITORY` を予約するのは指令 `ISO2000` のときだけなので（`lrares`）、同じ名前の項目を定義するプログラムでは名前のままです。
- 算術式の添字とは、名前と整数を `+` か `-` でつないだもの以外の、演算子のある添字です。例は `E(J * 2)` や、`K` がデータ項目のときの `E(J + K)` です。`REPOSITORY` に関数を書いたソースでは、引数の付いた名前は関数かもしれないので報告しません。
- 次のものはどの本でも決まらないため、受け付けたままです（[調べた場所](../../evidence/micro-focus.md#mf-later-syntax-levels-11-12)）：
  - レベル 12 で `PROCESSING PROCEDURE` のない `XML PARSE`
  - レベル 12 で `AS` のない `CALL` の算術式。プロトタイプの形式だけにあります
- 報告される形の代わりに何を書けるかは[利用者ガイド](../../using/strict.md)にあります。
- レベル 13 の本は見つかっていません。これらの句についてはレベル 12 と同じに扱います。
- 英数字定数の `LENGTH OF` はどのレベルでも受け付けます。この特殊レジスタの後には英数字定数を書くことができ、レベル 78 の値を設定できます（Object COBOL 4.1 の lrclan、2.1 の HRLHLHCLANU020）。
- 2.1 から 4.0 の本（HRLHLHPDF40R）は、レベル 78 の値に括弧を使用できないとし、論理演算子として `AND` と `OR` だけを挙げています。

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

Enterprise Developer 9.0 にあり 10.0 で消えたもの：`PERFORM` の `THROUGH` 定数、`VARYING ...UNTIL EXIT`、複数の宣言または `AUTO` を持つ `USING`（GUID-0A827FF0）、関数として呼ぶ節の `BY REFERENCE`、`VALUE`、`CONTENT`（GUID-507DB86F）、パラメーター化セクション全体（9.0 の GUID-5F718DAC、GUID-7241BE36、GUID-B798A606。10.0 にはこれらのページがありません）。11.0 と 12.0 の英語のページがまた描いているので（GUID-4FAFD785、GUID-1C3D56C7、GUID-B01D26E1、GUID-BDFEB990）、レベル 24 では受け付け、レベル 23（10.0）と 9.0 より前のレベルが報告します（印 `MF<23 MF>=24` と `MF=23`）。テスト：`micro_focus_by_the_jvm_cobol_reference`、`by_value_is_no_subscript`。GUID-0A827FF0 が描くもう一つの `PERFORM VARYING AUTO` は、7.0 から例にあり、10.0 も同じです（GUID-F371F594）。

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
  - レベル 11 と 12 は、`>>DEFINE` を除くこれらの指令と `>>REPOSITORY UPDATE` を受け付けます。このレベルの古いマニュアルに載っているためです：Net Express 3.0 から 4.0 と Server Express 1.0 から 4.0 の `lrcomp`、Server Express 4.0 SP1 の lhcomp04、lhcomp09、lhcomp0b、日本語版の 4.0 SP2。
  - `MF:NE-5.0` と `MF:SX-5.0` は指摘します。この二つの製品のマニュアルには載っていないためです。Net Express 5.1 のマニュアルにもありませんが、`MF:NE-5.1` は `MF:LEVEL-12` と同じ版なので受け付けます。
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
- 9.0 の定数 `__unix`、`__windows`、`__dotnet`、`__jvm`、`__native` も同じで、`$IF` の中の名前です（9.0 から、ここで動くプログラムはネイティブ コードなので `__native` は常に定義されます（テスト `compiled_as_native_code`）。`__unix` と `__windows` は規則のプラットフォームに従い、それがないと、これらを使う条件のうち結果がプラットフォームによって違うものは、プラットフォームの与え方を示すメッセージで拒否されます（テスト `platform_constants_not_known`）。どちらも `crates/cobaltite-interp/tests/micro_focus.rs` にあります。`__dotnet` は定義しません）。

組み込み関数も同じ変更一覧に従います：

- レベル 18 から（2.2 Update 2、84 ページ）：`ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH`。
- レベル 21 から（6.0、50 ページ）：`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`。`TEST-DATE-YYYYMMDD` と `TEST-DAY-YYYYDDD` も同じ（7.0、45 ページ）。
- レベル 22 から（8.0、41 ページ）：`COMBINED-DATETIME`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-PAST-MIDNIGHT`、`SECONDS-FROM-FORMATTED-TIME`、`TEST-FORMATTED-DATETIME`、`UUID4`。

テスト：`micro_focus_by_the_list_of_changes`。

マネージド COBOL のレベル：

- レベル 12 から：`ENUM-ID`、`DELEGATE-ID`、`VALUETYPE-ID`、`PROPERTY-ID`、修飾子 `STATIC`（`CLASS-ID` ではレベル 13 から。[上記](#レベル-12-の図)）、`TRY`。Server Express 4.0 SP1 からの予約語表（lhares01）に `NET` の列があるためです。Net Express 4.0 にはこの列がないので、そこでは報告し、`ENUM-ID` と `VALUETYPE-ID` は Server Express 4.0 SP1 でも報告します（[レベル 11 と 12 の本](#レベル-11-と-12-の本)）。これは予約語の表で、構文図ではありません。変更一覧が 2010 R4 とするのは JVM COBOL についてだけです（103 ページ）。
- レベル 16 から：`SHARING PARENT`、`EXTENSION`（メソッドの見出しでは `STATIC` も。3.0 と 4.0 の GUID-77E5950C。それらの `lrpdf109` はネイティブのメソッド見出し）、`SYNC` 文（それ以前の予約語表の `SYNC` は句）、`USING` の前に `GIVING` を書く `CALL`（2010 R4、103、104 ページ）、`DECLARE`、`GETTER`、`SETTER`、`INDEXER-ID`（2.0、101 ページ）、`ATTACH`、`DETACH`、委譲の `RUN`、`+` と `-` による委譲の結合（2.2、92 ページ。一覧は委譲とイベントの機能の一部が以前の版にもあったと書きますが、どれかは書いておらず、ここにあるそれより前のページにもありません）。
- レベル 18 から：`ATTRIBUTE-ID`（2.3、81 ページ）と `VOLATILE`（2.3 Update 1、75 ページ）。

テスト：`micro_focus_managed_by_level`。

レベル 22 から：`::` による修飾（9.0、37 ページ。Cumulative Changes 10.0、22 ページ）。9.0 の HRLHLHCLANU045F001 の書き方 5 `data-name-2 :: data-name-1` で、最も外側の名前が先に来て、`data-name-1 OF data-name-2` と読みます。10.0 と 11.0 の日本語のページにはこの書き方がもうありませんが、それを取り除いたとする変更一覧はなく、10.0 のリリースノートも `::` を挙げているので、22 からずっと受け付けます（テスト `qualification_with_colons`）。

レベル 23 から：添え字付きの `::` による修飾。名前ごとに自分の添え字を付け、上位の名前から順に与えるので、`x0(2)::x1(2)` は `x1(2, 2)` です（10.0 の英語のページの Qualification の書き方 5、MINrWe_o30Xc_kMAiR6GUg。12.0 の Uniqueness of Reference の書き方 5、rdKjEpNx2UUJISRjn3bDAA。9.0 の書き方 5、GUID-CC7AE3C9 には添え字がありません）。

- 構文解析はこれらの語をマネージ COBOL のメンバーアクセスとして読みます。最初の名前がオブジェクト参照でもポインターでもない項目で、最後の名前がその中の項目なら、解析が修飾として解決します。
- `MULTIPLY 2 BY x0(2)::x1(2)`、`READ F INTO x0(2)::x1(2)`、`INSPECT A TALLYING x0(2)::x1(2) FOR ALL "X"` のように、項目を名前で指定するすべての文に書けます。`READ` と `SORT` の `KEY` はキーの名前なので、添え字は付きません。
- 添え字には、その名前か、それを含む項目に OCCURS が要ります（General Rules for Format 5）。
- 解析はレベル 23 より前と、MF 以外の方言の `FLAG` でこれらを報告します。ページは書き方 5 に ROCKET の印だけを付けているからです。
- テスト：インタープリターと Java の `qualification_with_colons_and_subscripts`。

レベル 23 から：ポインターの参照（10.0、32 ページ）。インタープリターと Java が実行します。ポインターのアドレスにある、そのポインターの TYPEDEF の記憶域です（Pointer Dereferencing：10.0 の英語のページの la9sNSuv1cVrJ577_SFSKA、11.0 の WoWFAJ7zUmUivFsBpzWUHQ、12.0 の 6fVuN8Enwj7ZJXsKAYELdw。Pointer Examples：10.0 の SxqxYvQ3NfNo9YB4zwNvCw、12.0 の qqNOPpe~Z704NBM_GMmKGw）。10.0 のページは docs.rocketsoftware.com に新しい ID で見つかりました（[evidence.md](../../evidence/micro-focus.md#mf-pointer-dereferencing)）。

- レベル 23 より前では、ポインタの `::`、`name AT pointer`、下付きのポインタは拒否され、メッセージは 9.0 の What's New（`GUID-66AAEFB6`）を引きます。データ名の修飾子として、またポインタを逆参照するときに `::` を使えると述べていますが、9.0 のページはその形式を示しません。9.0 では `DATA ... AT` は実行できます。

- 型付きポインター：`USAGE POINTER [TO] typedef-name-1`。`TO` に下線はありません（USAGE、10.0 の orn0QZ4XgkL2ETAB_kfGIw）。11.0 と 12.0 は `TO` を ROCKET で囲みます（GUID-2A637728）。
- 書き方 1、`pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`。構成要素の後に添字と部分参照を書けます（`p1::array1(2)(2:1)`）。`pointer-1 :: name` は修飾の書き方 5 やマネージ COBOL と同じ語で、ポインターであることは解析が見分けます。
- 書き方 2、`{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`。DISPLAY と ACCEPT では `AT` の前の名前を画面の位置として構文解析します。`AT` の後の名前がポインターなら、解析が参照として扱います（例の `display array1(2) at p1`）。
- `AS` による型の変換：ポインターや `ADDRESS OF` の後に書きます（SET や MOVE）。ないときは、これらの文の両側の TYPEDEF が一致しなければなりません。どちらかが PIC X なら別です。
- 型のないポインターは、部分参照付きの `DATA` だけです。そのバイトには TYPEDEF がないので、解析が拒否します。
- 構文解析で見分けられないものは、レベル 23 より前と、`FLAG` が MF 以外の方言のときに解析が報告します（MF で囲み）。
- PERFORM の条件の中の参照は拒否します。ポインターが変わった後で条件をもう一度判定するからです。Java は TYPEDEF ごとに領域が 1 つなので、同じ TYPEDEF への 2 つのポインターを 1 つの文で使うと拒否します。
- Pointer Examples の最初のプログラムは `"abcde"` を `n1::array1(2)(2:5)` に転記しますが、ARRAY1 の 5 文字を超えるのでここでは拒否されます。テストは `(2:4)` にしています。
- テスト：インタープリターと Java の `pointer_dereferencing`。


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL：言語リファレンスと構文図

IBM Enterprise COBOL for z/OS の言語解説書（4.2、5.2、6.1 から 6.4、`reference/ibm/`）の構文図も同じ方法で `tests/diagrams/ibm/` に書き写し、テスト `diagrams_of_ibm` が照合します。図のある版はその各文を受け付け、構文が新しく加わった場合はそれより前の版が報告します（`before: flagged`）。

書き写したもの：300 のうち 298（99.3%、2026-12-18）、テストの出力どおり。

3.1 から 3.4、4.1、5.1.1 の言語解説書も `reference/ibm/` にありますが、構文図はまだ書き写していないため、バージョン表の 3.x、4.1、5.1 の行はこれらに拠っていません。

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

版：形式はマニュアルの一つの版から書き写したもので、方言 `ACU` にはバージョンがないので、バージョンごとの報告はありません。9.2.5、10.0、10.0.1、10.2 のリファレンスマニュアルも `reference/acucobol/` にありますが、これらの形式とはまだ照合していません。それまでは、下のリリースノートにより各行が 8.1.3 から 10.2 を表します：

- extend 9.0 から 10.2 のリリースノートはその形式をどれも変えないので、各行は 8.1.3 から 10.2 のものです。
- リリースノートは、マニュアルに形式のない構文を加えます：`DISPLAY ... UPON ENVIRONMENT-VALUE`（9.0、ECN-3984）、`FUNCTION` の代わりの `$`（10.2、ECN-4489）、関数 `TRIM`、`COUNT-LEADING`、`COUNT-TRAILING`（10.2、ECN-4490）。文法の `ACU` には前のものはありますが、後のものはまだありません。
- 11.0 のリリースノートはここになく、その付録 F だけです。

### spec が受け付けるもの

210 の spec はすべて通ります。4250 の文のうち 2777 が受け付けられ（65.3%）、残りの 1473 はそれぞれ `known:` の行で、文法に足りないものとそのページを書いています。その大部分はグラフィカルな文と句です（`MODIFY`、`INQUIRE`、`DESTROY`、`CREATE`、`DISPLAY` と `ACCEPT` のウィンドウとコントロール、画面節のコントロール、`USAGE HANDLE OF`）。小さい不足は次のとおりです：

- `RECORD-POSITION OF`（5-19 ページ）と `IS SPECIAL-NAMES`（5-45 ページ）。
- 画面記述項の `PROCEDURE` 句と `POSITION`（5-115、5-117 ページ）。
- `ACCEPT` の `DEFAULT`、`SAME`、`NUMERIC-FILL`、`CONTROL KEY`、`ALLOWING MESSAGES`、`UNTIL`、`FROM CONFIGURATION`、`FREE`（6-32 ページ、6-64 から 6-71 ページ）。
- `ADVANCING` のない `NO`、`JUSTIFIED` のない `OUTPUT LEFT`、`UP` のない `SCROLL`（6-44、6-45、6-51 ページ）。
- `ADD TABLE` と `SUBTRACT TABLE`（6-105、6-361 ページ）、`CALL` の HP COBOL のパラメーター（6-110 ページ）、`CLOSE WINDOW`（6-121 ページ）。
- `READ` と `WAIT` の句を任意の順に書くこと（6-300、6-382 ページ）。
- `FUNCTION` の代わりの `$`（10.2 の ECN-4489）。構文図はありません。

二つの文は、ある語がデータ名と見なされるためだけに通ります：`SET H1 TO HANDLE OF PB1` と `SUBTRACT TABLE E1 FROM E2`。文法にこれらの規則ができたら、もう一度確かめます。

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
