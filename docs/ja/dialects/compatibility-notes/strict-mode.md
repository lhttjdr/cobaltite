# Micro Focus の厳格モードと予約語

[English](../../../dialects/compatibility-notes/strict-mode.md) · [简体中文](../../../zh/dialects/compatibility-notes/strict-mode.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility-notes/strict-mode.md`](../../../dialects/compatibility-notes/strict-mode.md) の翻訳です。正式なのは英語版です。

[バージョンの表の注](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

<a id="note-4"></a>

## 注 4：Micro Focus のレベルごとの厳格モード

厳格モードは 2.1 から 12.0 のレベルごと（レベル 16 から 24）に分かれます。レベルは予約語を変え、ある語を必要とする構文はその語が予約されているときだけあります（HRLHLHNOTN）。残りは文法のレベル付きの印（`MF<20`、`MF>=21` など）が受け持ちます。

構文図のテストがこれを確かめます（`crates/cobaltite-parser/tests/diagrams.rs` の `diagrams_of_micro_focus`）：

- 各仕様はその構文図を画像に持つ版を挙げ、それらの版のレベルは各文を受け付けなければなりません。その構文図のほかの版のレベルは、それらの版が作れない文を報告しなければなりません。
- 2.1 にない構文図は、最初の版より前のレベルがその構文を報告するか（変更一覧によればその版で入った構文です：Cumulative Changes 12.0 と Visual COBOL for Visual Studio 10.0 の変更一覧）、受け付けるか（ほかのページか古い画像にあります）を `before:` で示します。`before:` のない構文図があるとテストは失敗します。
- 2.1 からは、版ごとに自分の方言として測ります。同じレベルの版は製品の印が区別し（3.0 と 4.0 は 19、8.0 と 9.0 は 22）、レベルだけを書くと、そのレベルの最新の製品を表します。マネージコードとネイティブコードは区別しません。同じ版のページが違うところでは、その版はどちらかのページにある形を受け付け、仕様の `known:` 行がそうした文をページとともに一つずつ挙げます。

ほかの場合：

- `::` による修飾（9.0）は、構文解析ではなく解析が報告します（`crates/cobaltite-interp/tests/micro_focus.rs` の `qualification_with_colons`）。
- 10.0 が 9.0 から外した構文（`PERFORM VARYING` の `THROUGH` の後の定数と[上](diagrams.md#micro-focus-diagrams)に挙げるほかの構文、およびパラメーター化セクション）は、レベル 23（`MF:VC-10.0`）で報告します。文法の印 `MF<23 MF>=24` と `MF=23`（`=` は一つのレベルだけの印です）によります。11.0 と 12.0 の英語のページ（レベル 24）がまた描いているからです。9.0 より前のレベルも、どのページにもないので報告します。
- 3.0 より前の言語リファレンスは一部しかなく、構文図もすべて画像です（[上記](diagrams.md#micro-focus-diagrams)を参照）。レベル 19 より前は予約語、変更一覧（下記）、文法の印に従い、厳格モードは 2.1 より前の版では ◐ のままです。2.1 からは版ごとに測っています。各版が報告する数と出典のある例外は[版の表](../compatibility/README.md)の注 4 にあります。
- Enterprise Developer 2.1 から 2.3 Update 2（レベル 16 から 18）は、後のレベルと同じように確かめます（[下記](#micro-focus-2x)）。
- すべてのレベルで：`FLAG"BS2000"`、`"MVS"`、`"SAA"` を `FLAGAS"S"` または `"E"` と使うと、それを表すアイコンがないため拒否し、`FLAGCD` も拒否します。

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 から 2.3

レベル 16 から 18 も後のレベルと同じように測ります：Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3 と、Visual COBOL と Enterprise Developer 2.3 Update 1 と 2（レベル 16、16、17、18、18、18、18）。これらの版の図はどれも扱いが決まっています（`crates/cobaltite-parser/tests/diagrams.rs` の `MICRO_FOCUS` の `settled`）。どの図族も、その版を挙げるか、後の版から始まるか、その前に終わっています。厳格モードは ✔ です（[注 4](../compatibility/README.md)）。

- 仕様がこれらの版を名指すのは、その版のフォルダー（`reference/micro-focus/enterprise-developer-<v>-ja`）の図が、書き写した 3.0 の画像の構文を描いている場合だけです。`@2.1-…` の仕様を含めて、2.1 と 2.2 では 678 の図族のうち 549、2.2 Update 1 では 560、2.2 Update 2 では 566、2.3 では 574、2.3 Update 1 では 576、2.3 Update 2 では 578 です。テストがこの数を出力します。
  - これらの図の多くは 3.0 の画像と同じバイト列で、2.x のページ名が違う場合も同じです（たとえば `PERFORM` の `lrpdfb13.gif` は、2.x では `HRLHLHPDFB01`、3.0 では GUID-FF194F09 にあります）。
  - 残りは日本語で描き直されたものです（報告書作成機能の `atrwri01.gif` が `HRLHLHRWRI01IMG` に、リポジトリ段落の `lrpdf216.gif` がその 9 つの仕様に対応）。1 つずつ仕様と照らして読み、仕様の `#` 行に図の名前を書きました。
  - 2.1 と 2.2 のページは比較演算子の表 `Lrpdf616.gif` から `Lrpdf623.gif` にリンクしていますが、最初のダウンロードにはありませんでした。サイトは `lrpdf…` の名前で提供しており、バイト列は 3.0 の画像と同じです（reference/README.md）。
- これらの版のレベルは、その仕様の各文を受け付け、後の版がそれを超えて描く構文を報告しなければなりません。
- 各版は自分の `known:` 行を持ち、例外の根拠となる 2.1 から 2.3 Update 2 のページまたは変更一覧の項目を記します。レベル 19 の行がほかのレベルを兼ねることはありません。
- `by_level` と `before:` は 2.1 から始まります。2.x にない図族はどれも `before:` を持ち、その値は 2.1 から 2.3 Update 2 のレベルでも確認します。`before: accepted from <version>` は構文が入った版を示します：XML GENERATE の `NAME`、`TYPE`、`SUPPRESS` は 2.2 Update 2 から（GUID-117DEEB2、GUID-846684AB）、フィールドの `CONSTANT` は 2.2 Update 1 から（GUID-E062B05B）で、12.0 の Cumulative Changes の 84 ページと 88 ページによります。
- 2.1 より後に入った構文には文法の印があります（根拠：[evidence.md](../../evidence/README.md)、「amc に残る 2.1 から 2.3 の英語の図」）。
  - レベルによる印（`Cobol.kg`、`Directives.kg`、テスト `micro_focus_2x_later_syntax_by_level`）：
    - 19 から：マネージドの contains 式、`[x:y]` とプロパティの初期化、`READ` で `NOT` のない指定より前の `NOT AT END` や `NOT INVALID KEY`（順序どおりなら報告しない。2.1 から 2.3 Update 2 の HRLHLHPDFB03 と英語 2.1 の HRLHLHPDFB02 は順序を固定して描く）。
  - レベル 20 と 21 の印（テスト `micro_focus_syntax_of_levels_20_and_21`）：
    - 20 から、5.0 から 11.0 が描き、2.1 から 4.0 が描かない構文：`COMPUTE` で `ON SIZE ERROR` の前に書く `NOT ON SIZE ERROR`（HRLHLHPDF816IMG）、`OF` のない `GOBACK GIVING ADDRESS`（HRLHLHPDF912IMG）、ファイル記述の `STATIC` と `VOLATILE`（HRLHLHPDF301IMG）、`XML GENERATE` の `SUPPRESS` 指定で `WHEN` のない identifier-8（HRLHLHPDFC0G）。
    - 20 から：`INSPECT` の `BEFORE` と `AFTER` の後に `OR` でつなぐ複数の作用対象（7.0 からの HRLHLHPDF90C）。3.0 から 6.0 の HRLHLHPDF917IMG から 920IMG の作用対象は 1 つだけですが、5.0 と 6.0 にはメッセージ COBCH0753「INSPECT BEFORE/AFTER 文内の OR 句」（HRERRHSERRJG）があり、誤りだと述べるページもないので、この 2 つの版では報告しません。
  - マネージ構文の印と製品の印（テスト `micro_focus_syntax_by_product`）：
    - 2.2 から：`PARAM` と `PARAMETER`、パラメーターの既定値（Cumulative Changes 12.0、p. 92）、`PERFORM USING`（COBCH1660、2.2 の GUID-2AE60433。2.1 のどのページにもない）。
    - 2.3 から：コレクションの `DELETE` で定数のキーまたは値の後の `INVALID KEY`、`NOT INVALID KEY`、終わりの標識（GUID-D45B9275）、型も値もない定数フィールド（GUID-AD6B1202）、`SET` で `TO` の代わりの `=`（GUID-EB68BB01）、`SERIALIZABLE`（GUID-FCE41781）、`SEPARATE` のない `NUMERIC SIGN TRAILING`（GUID-120E9C49）、`BINARY(n)`、`COMP-4(n)`、`COMP-5(n)`（GUID-19C46888）、`ATTRIBUTE-ID` と `[ANY]`（Cumulative Changes 12.0、p. 81）。
    - 2.3 Update 1 から：`VOLATILE` とジェネリックの反復子（Cumulative Changes 12.0、p. 75）、`ACCEPT FROM DATE-AND-TIME` と `DAY-AND-TIME`。2.3 Update 1 からの予約語の表にはどちらもあります（HRLHLHARES01U005）。2.1 から 3.0 の lrpdf802 は描きませんが、4.0 の HRLHLHPDF801 は描きます。
    - 2.3 Update 2 から：プロパティまたはイベントの `FINAL`、`OVERRIDE`、`REDEFINE`、`FOR`（GUID-AD6B1202）。
    - 3.0 まで：`SHARING WITH READ ONLY`（3.0 の lrpdf206 から 209。テスト `micro_focus_by_the_diagrams_of_3_0`）。
    - 4.0 から：`ACCEPT FROM ENVIRONMENT`（書き方 6）、`CHAIN` の `ON EXCEPTION` と `ON OVERFLOW`、`COMPUTATIONAL(n)`、`SET` の `UP` と `DOWN` の前の `ADDRESS OF`、`INVOKE` で `OF` のない `ADDRESS` と `LENGTH`、`IS` のない `SIZE`（2.1 から 3.0 の lrpdf922 は下線を引き、4.0 は引かない）、`SET CONTENT` の値の並びの中の一意名と式（値が 1 つだけでも同じ）、`ACCEPT` と `DISPLAY` で `AT` と一緒に書く `POSITION NUMBER` と `POSITION IS`（2.1 の HRLHLHPDF804IMG、805、821、822 ではそこは `COLUMN` と `COL` だけ）。
    - 7.0 から：`DYNAMIC LENGTH` と `SET LENGTH OF`（HRLHLHPDFC03）、`TEST-DATE-YYYYMMDD` と `TEST-DAY-YYYYDDD`（Cumulative Changes 12.0、p. 45）。
    - 9.0 から：`OCCURS ... COUNT IN`（HRLHLHPDF40F）。`PREPROCESS(PREXML)` があれば XML 構文なので、どの版でも受け付けます（BKDIDIXMLES007）。9.0、11.0、12.0 にあって 10.0 にない：`CONTENT-OF`（GUID-1DA1E20E）と、パラメーター化セクションおよびその引数（GUID-B01D26E1、GUID-BDFEB990）。
    - 2.1 からのどの版にもある：`ATTACH`、`DETACH`、委譲の `RUN`、`+` と `-` による委譲の結合（英語 2.1 の HRLHLHCPRO01U944）、コレクションの `READ` で定数のキーの後の `INVALID KEY` と `END-READ`（GUID-07B98262 の例）、手続き部の見出しのないコンストラクターの文（GUID-AD6B1202 の例）。
    - 4.0 から：`ITERATOR-ID SELF`（GUID-A1AEE158）。
    - 6.0 から：`NULLABLE`（GUID-40C97453）。
    - 7.0 から：`PERFORM VARYING AUTO`（7.0 から 11.0 の GUID-F371F594 と Visual COBOL 8.0 の GUID-6F526207 の例）と `CALL` の `AS FIXED LENGTH`（7.0 から 11.0 の HRLHLHPDF804 の規則、12.0 の図）。
    - 9.0 と 12.0：`TABLE OF` の `SIZE` の後の算術式（GUID-CF0C407E。ほかの版が描くのは GUID-0B8BD1F7）。
    - 12.0 だけ：`TYPE TO`（GUID-BAE7479C）、反復子の `EXTENSION`（GUID-CCCCC604）、プロパティの指定の後の `ABSTRACT`（GUID-718D1097）、`NOT INSTANCE OF` と `NOT CONTAINS`（GUID-8A3CA9A1）、`ULENGTH` の argument-2 と argument-3、`ENTRY` の `CONSTANT`、`SET LENGTH OF … UP BY`、`JSON GENERATE` の `COUNT BYTES` と `COUNT CHARACTERS`、制御リテラル。
  - 製品による印：2.3 Update 1 または 2 が描き、2.3 が描かない構文で、三つともレベル 18 です（テスト `micro_focus_2_3_updates_by_product`）。`MF:LEVEL-18` はこのレベルの最新の製品 2.3 Update 2 を表し、`MF:VC-2.3` と `MF:VC-2.2-U2` はこれらを報告します。
    - 2.3 から：`ACCEPT` と `DISPLAY` で `AT`、`COLUMN`、`COL` の後の英数字定数、`POSITION` の前の `AT`、`ACCEPT` の `ON EXCEPTION` の後の `NEXT SENTENCE`（RM/COBOL の章、GUID-279929B9 と HRLHLHDRMF07IMG。2.1 の HRLHLHPDF805IMG と 822 にはどれもない）。`AT` のない `POSITION` は、後に定数を書く形も含めて、2.1 の章にもあります。
    - 2.3 Update 1 から：比較条件の左辺の直後で、`>=`、`<=`、`GREATER THAN OR EQUAL TO`、`LESS THAN OR EQUAL TO`、`EQUALS`、`EXCEEDS` の前の `NOT`（GUID-5654E958。2.1 から 2.3 の HRLHLHPDF605IMG にはない）。`AND` と `OR` の後の `NOT` は論理演算子で、2.1 にもあります（HRLHLHPDF60Q）。`START` には `NOT` を描く専用の図があります（HRLHLHPDFC17IMG）。
    - 2.3 Update 2 から：`METHOD-ID` で `STATIC` または `EXTENSION` と一緒に書く `FINAL`（間にほかの指定があっても同じ）と、`FOR TYPE`（GUID-E8D2C1D1。2.1 から 2.3 Update 1 の GUID-8A2449BE は択一と `FOR interface-name` を描く）。`COMPUTE` の `EQUALS`（2.3 Update 2 の表記のページ HRLHLHNOTN は、それを含むブールの `COMPUTE` を例として描く（GUID-DAF10DD2）。2.3 Update 1 の表記のページにはない。2.1 から 2.3 の HRLHLHPDF816IMG と GUID-AC747432 は `=` と `EQUAL` だけ）。算術式の前の `EQUALS` は 5.0 から（HRLHLHPDF816IMG）。項目または関数だけの前では、ブール式でもありうるので、2.3 Update 2 から 4.0 も受け付ける。
    - レベル 24 から：`OBJECT` 段落で終止符のない `IMPLEMENTS`（英語 11.0 と 12.0 の HRLHLHPDZ114IMG。11.0 までの日本語のページは終止符を描く）と、手続き部の見出しで `AS` のないパラメーターまたは返却項目の後の `CUSTOM-ATTRIBUTE IS`（英語 11.0 と 12.0 の GUID-A39F9673。それより前の HRLHLHDPF602 はこの句を `AS` 指定の中だけに描く）。
    - 2.3 Update 1 から：DBCS と KANJI の字類テスト（ED23U1、ED23U2、VC23U2 の HRLHLHDBCS0ZU903 が GUID-30277FCB を描き、ED21 から ED23 のこのページは「サポートされない」と書きます）。JAPANESE はそれより古く、すべてのレベルに残ります。
    - 同じく 2.3 Update 1 から：`$REGION` と `$END-REGION`。2.3 Update 1 のページには記述がないため、後のマニュアルである 12.0 の Cumulative Changes（75 ページ）によります。ED23U1 の GUID-9D3EA245 は 404 を返し、その HRLHLHCOMP0J は `$IF`、`$ELSE`、`$END`、`$DISPLAY` だけを挙げます。このページが最初にあるのは ED23U2 と VC23U2 です（GUID-C858519F）。
    - 2.3 Update 2 から：レベル 78 の項目の値 `TRUE` と `FALSE`（ED23U2 と VC23U2 の HRLHLHPDF402 が 3.0 の HRLHLHPDF310IMG を描きます）。
  - ページ付きの `known:` 行。文法がその版の別のページから同じ語を受け付ける場合、または変更一覧が年代を示す場合です：`RECORD DELIMITER`（2.1 のファイル管理記述項の書き方 1）、算術式を伴う `CALL BY CONTENT` と `BY VALUE`（2.1 の `CALL` の書き方 2）、`USAGE BIT` と RM の章の `BINARY`、`COMP-3`、`COMP-4`、`COMP-5`（2.1 の GUID-BA7A2ACD）、ネイティブの `SET` の書き方の `=` と 2.3 からの `(n)`（2.3 のページ）、`SET` の複数の受け取り側項目（2.1 の書き方 1）、定数を伴う `ENTRY` と `SET ... TO TRUE` の繰り返し（2.1 の英語の図）、`PERFORM VARYING` とコレクションの `READ`、`WRITE`、`REWRITE`、`DELETE` の `KEY` と `VALUE`（Cumulative Changes 12.0、p. 101）、リストの `WRITE`（2.1 の `WRITE` の書き方 1 と 3）、`VALUE` だけの定数フィールド（2.1 の書き方 4）、反復子の宣言（VS 10.0 の Cumulative Changes、p. 90）、`ITERATOR-ID` のアクセス修飾子と属性句（2.1 のマネージ COBOL リファレンスのメソッドの見出し、GUID-CCCCC604、その版だけのバイト）、`METHOD-ID` で単独の `AS`、アクセス修飾子、`OVERRIDE`、`REDEFINE`、`FINAL`、`ABSTRACT`（2.1 の `HRLHLHPDFX06`）、17 からのメソッドのシグネチャ（Cumulative Changes 12.0、pp. 87、88）、RM の章の `ACCEPT` と `DISPLAY` の `AT` 一意名、`MODE IS BLOCK`、`WITH` と画面の指定、`ON EXCEPTION`（2.1 の `ACCEPT` の書き方 5 と `DISPLAY` の書き方 3）。さらに、そこで `AT` のない `COLUMN` と `COL`（同じ書き方は一意名の前の `AT` にだけ下線を引く）、2.2 から 2.2 Update 2 の `PERFORM USING`（COBCH1660、2.2 の GUID-2AE60433）、ブールの `COMPUTE` の `EQUAL`（2.1 の GUID-AC747432）、`METHOD-ID` の指定の任意の順序（`method-id Min using T static`、2.1 の GUID-C9A2889E）、コンストラクターのアクセス修飾子（2.1 の GUID-09EFFEEC）。
  - これらのレベルだけの欠けはありません。出典なしで受け付ける構文はレベル 19 も受け付け、同じ `known:` 行によります。
  - ある版の amc サイトにだけあり、その版の読めるページが名指さない図だけでは、構文の年代を決めません。
- 3.0 と違う構文を描く 2.x の図には専用の仕様を作り、16 から 18 で必要な文法の印を付けます：通信記述名による修飾（`lrclan20.gif`、`lrclan26.gif`）、`>=` と `<=` の前の `NOT` も `NOT EQUALS` も `NOT EXCEEDS` もない比較条件（`lrpdf605.gif`）、算術式のない添え字（`lrclan24.gif`）などです。
- どの図族も 2.1 を名指すか、2.x 用の仕様を持つか、`before:` を持ちます（2026-12-22）。2.1 の英語ページが参照する図は、2.1 のサイト（ED21）が返すものなら 2.1 の根拠になります。PM が 2026-12-25 に ED21 を認めました。Wayback Machine が保存した 140 の図のうち 139 が保存と同じバイト列だからです。ED22U1、ED22U2、ED23 では、図のバイト列だけでは根拠にしません。amc はこれらのバンドルで 3.0 のファイルを返すからです。バンドルの読めるページが名指し、`reference/` に保存した図は、その版の根拠になります（PM 2026-12-25）：
  - GUID-F9CE37EA、JVM COBOL の `STRING`。ED23 のページ GUID-0BD5F787 が名指します（2.3）。
  - GUID-7FC564F6、コレクションの `REWRITE`。ED23 のページ GUID-54161CCB が名指します（2.3）。
    - その `FROM` のリテラルは、`KEY` のリテラルと同じくレベル 16 から受け付けます。GUID-54161CCB の例が 2.1 から書き、2.2 から 2.2 Update 2 の COBCH1644（GUID-CE0C473B）が正しい書き方として挙げるからです（PM 2026-12-25）。
- `ENUM-ID` の PARTIAL、FINAL、ABSTRACT、CUSTOM-ATTRIBUTE はレベル 16 と 17 でだけ受け付けます（2026-12-25）。2.1 から 2.2 Update 1 の日本語版 HRLHLHPDFX13 がこれらを描き（lhpdfx15）、日本語のページが根拠です。英語版 2.1 と 2.2 Update 2 以降はこれらのない ENUMID2010IMG を描くので、今はどの仕様にもありません（テスト `micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17`）。
  - ED21 により、`OPERATOR-ID`（`B-NOT`、`B-LEFT`、`B-RIGHT`、`EXTENSION` を含むので、文法はすべてのレベルで受け付けます）、`ITERATOR-ID`、`STOP ITERATOR`、`INSPECT` の書き方 5、`USE FOR DEBUGGING`、ネイティブの `CLASS-ID`、`XML PARSE` の 3.0 の仕様が 2.1 を名指し、描くものが少ない日本語の 2.x の仕様は削除しました。2.1 の `XML GENERATE` は 2.2 から 2.2 Update 2 の図です。
  - テスト `micro_focus_operators_from_2_1_operatoridext2010img` が、16 以降のすべてのレベルでこれらの演算子を固定します。
- 2.x のページが挙げ、3.0 と同じバイト列の 15 枚の図（`reference/micro-focus/enterprise-developer-3.0-ja` に保存）は、そのページの本文と照合しました：11 枚は一致します。4 枚（マネージ COBOL リファレンスの DISPLAY、EXIT、メソッド、MOVE）は一部が図だけに頼り、仕様にそう書いています。2.1 の本文が同じ項目を指すとき、2.x の仕様は 3.0 の被演算子名を使い（HRLHLHPDF60B と 60C の比較条件）、RM/COBOL バージョン 2.0 の章の ACCEPT と DISPLAY の波括弧を 3.0 と同じく読みます。そのため、名前や描き方だけで異なる検査はありません。
- 2.x のマネージド COBOL リファレンス（www.amc.rocketsoftware.co.jp/manuals/ED21 から ED23）も同じように確認します。その各図族は、描いている 2.x の版を名指すか、`@2.1-2.2U2` などの仕様を持つか、`before:` を持ちます（docs/evidence/README.md）。

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 のレベルは 11.0 と同じ 24 ですが、製品の印が両者を区別するので、`MF:VC-11.0` は 12.0 が加えた構文を報告します。その言語リファレンスと JVM COBOL リファレンスの構文の画像はすべて 2026-12-20 までに仕様と突き合わせ、653 個の仕様ファイルが 12.0 を持ちます。厳格モードは、どちらにも欠落がないので両方とも ✔ です（[版の表](../compatibility/README.md)の注 4）。

英語の言語リファレンスを 11.0 のものと比べた方法（571 の画像それぞれの `data-hash` による）：

- 556 は 11.0 とバイト単位で同じです。6 は新しく、5 は変わり、2 はなくなりました。
- 467 の仕様の版に 12.0 を加えました。432 は 12.0 の画像が 11.0 と同じで、仕様が書き写した日本語の画像と同じ大きさのもの、35 は大きさの違う 82 の画像のうち構文がその仕様と同じものです（下を参照）。
- 新しい図と変わった図の 11 には 12.0 の仕様があります（`@12.0`。新しい名前の 7 つの画像は `lists/b12.tsv`）。

文法が 12.0 で受け付け、それより前の版（11.0 も）で報告するもの：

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
- `OCCURS ... COUNT IN data-name`（OCCURS の書き方 4）は 9.0 から。最初に描くのは 9.0 の英語のページで、7.0 と 8.0 のページにはありません（The OCCURS Clause、GyHFf_dA_o7BdlHw5wlU5w、HRLHLHPDF40F）。変更の一覧には載っていません。同じレベル 22 の `MF:VC-8.0` は報告します。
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
- 10.0 で消えた 9.0 の図 11 個を、11.0 と 12.0 の英語のページがまた描いています（JVM COBOL の PERFORM は 12.0）：パラメーター化セクション、CONTENT-OF、CALL の書き方 2（ON EXCEPTION 付き、`@12.0`）、ENTCOBOL の翻訳群、修飾と一意名の書き方 1。文法はそれらをレベル 24 からまた受け付け、PERFORM の指定と同じくレベル 23 で報告します。

文法がレベル 24 で受け付けるもの：算術式を持つ VALUE、定数式の `**` とビット演算子、POINTER TO typedef-name、METHOD-ID の ASYNC、SET の書き方 20 の条件式。12.0 だけ：`[IS] [NOT] CONTAINS`、`NOT INSTANCE OF`。

### 変更一覧による

変更一覧は Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0（以下 CC）と、Net Express から Visual COBOL for Visual Studio 10.0 までの同じ一覧（以下 VS）で、両者は一致します。2010 R4 はレベル 16、つまりその製品（2.1）があると分かる最初のレベルとします。一覧に挙がるものは、厳格モードでは前のレベルで報告します。

レベル 16 から：

- メソッドの `SYNC` 修飾子（2010 R4、CC 104 ページ、VS 95 ページ。Enterprise Developer 2.1 から 4.0 の lrpdf109 はどの版でも同じ画像で、ネイティブのメソッド見出しのページであり、これらの版のマネージ構文を持ちません）。
- `LIST` と `DICTIONARY` とともに入った `CREATE`、`RESET` と、`READ`、`WRITE`、`REWRITE`、`DELETE`、`PERFORM VARYING` の `KEY` と `VALUE` 指定（2.0、CC 101 ページ。この二つは型の名前で、予約語ではありません）。
- 角括弧の添字（2.0、CC 102 ページ）。
- メソッドグループの前の `METHOD`（2.1、VS 88 ページ。JVM では 2.1 Update 1、CC 95 ページで、これはターゲットであって構文ではありません）。
- 名前付き引数の前の `PARAM` と `PARAMETER`。名前と `=` だけの形は、カスタム属性が前から持っていたので残します。省略可能なパラメーター（2.2、CC 92 ページ。同じレベル 16 の `MF:VC-2.1` は報告します）。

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

これらの一覧の 2010 R4 から 10.0 までの言語項目（CC pp. 32 から 104）は、2026-12-17 にすべて調べました。合わせて 52 項目で、`docs/dialects/compatibility-notes/mf-item7.tsv` にそれぞれの版、レベル、ページ、種類、扱いを挙げています。残っている項目はありません。

### 条件付きコンパイルの定数

9.0 以降、コンパイラは条件付きコンパイルの定数を自ら定義する。いずれも値なしで定義され、`$IF ... DEFINED` で使う：

- コンパイルするプラットフォームの `__unix` または `__windows`。
- 生成するコードの `__dotnet`、`__jvm` または `__native`。

出典：Visual COBOL と Enterprise Developer 9.0 の `$IF` と `$DISPLAY` のページ、HRLHLHCOMP0N、HRLHLHCOMP0K。CC p. 37 と VS は 9.0 で追加されたものに挙げている。

定義する版：

- `MF:VC-9.0` 以降、`MF:LEVEL-22` と `MF` で定義し、同じレベル 22 でもページにこれらがない `MF:VC-8.0` では定義しない。
- 8.0 のページにはない。11.0 と 12.0 の英語のページにはあり（F_OHIvRdNqw_07PRG8U6Yw、92iUBR5~NysOsdQ2WkhOnw）、ないのは 10.0 と 11.0 の日本語のページだけである。

値の決め方：

- プラットフォームは規則のもの（`platform = "windows"` または `"unix"`）で、Cobaltite が動いているコンピューターではない。`-D __windows` または `-D __unix` でも与えられる（そのときもう一方は定義しない）。
- わからないときは、それを使う `$IF`、`$ELIF`、`>>IF`、`>>WHEN` の条件と `>>DEFINE` を両方のプラットフォームについて求める。同じ結果ならそれを取り、違えばプラットフォームの与え方を示してプログラムを拒否する（[ガイド](../../using/directives.md#if-と-if-の条件)）。
- `>>IF` がこれらの定数を知るかどうかを述べたページはない。プラットフォームが与えられていれば、`$IF` と同じようにそこでも有効である。
- `run`、`compile` などのコマンドはネイティブコード、`cobaltite java` は `__jvm` とする。ここには .NET のコードがないので `__dotnet` は定義しない。
- `-D` で与えた名前も併せて定義される。
- 条件の名前は下線で始まってよい（Micro Focus のみ）。以前は `$IF __native DEFINED` が不明な条件になり、両方の分岐がコンパイルされていた。

ほかに確認したが何も増えなかったもの：8.0、10.0、11.0 の同じ 2 ページ（amc の VC80、VC100、VC110 と Enterprise Developer 11.0）。microfocus.com の英語ページは自動のリクエストを拒否する。

テスト：`crates/cobaltite-parser/tests/dialects.rs` と `crates/cobaltite-backend/tests/backend.rs` の `constants_which_micro_focus_defines`、`crates/cobaltite-interp/tests/micro_focus.rs` の `compiled_as_native_code` と `platform_constants_not_known`、`apps/cobaltite-cli/tests/input.rs` の `compiled_for_the_jvm_or_natively`。

<a id="note-5"></a>

## 注 5：Micro Focus の各バージョンの予約語

各バージョンは自分の製品の予約語の表を使います（`words/mf`）。ソースの `MF"n"` はその表のそのレベルまでの語を選びます（HRCDRHCDIR4E）。バージョンのレベルより上のレベルは、その働きを述べたマニュアルがないので拒否します。

表：

- COBOL 3.2 の言語リファレンスの付録 D（HP による MPE/iX 5.0 向けの再版）を、そのリリースノート（`changes.1`）で訂正したもの（[dialect-versions.md](../dialect-versions.md#mf-3-2-version)）。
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

### どの表も予約しない語

あるバージョンの表が予約しない語は、データ名が書ける場所ではどこでも名前であり、他の方言がそれをキーワードとしていても同じです。テスト `words_which_are_names_elsewhere` は各バージョンと各レベルについて文法のすべての語を試します。まだどこかでキーワードになる語は `crates/cobaltite-parser/tests/names_elsewhere.tsv` に挙げてあり、この一覧が変わるとテストは失敗します。

- `DISPLAY` と `ACCEPT` の画面の指定（`BLINK`、`BELL`、`HIGHLIGHT`、`REVERSE-VIDEO`、`AUTO`、`SECURE`、色など）は、下線付きで必須の `WITH` の後でだけ認識します（`DISPLAY` 形式 3、HRLHLHPDF80D。`ACCEPT` 形式 5、HRLHLHPDF801。Server Express 4.0 SP2 の `lhpdf80d` 形式 3 の "a WITH phrase"）。`WITH` がないとき、プログラムがその語を宣言していれば別の作用対象です。その場合 `DISPLAY A BLINK` は項目 `BLINK` を表示します。宣言していなければ、厳格モードは `BLINK` を `WITH` のない指定として報告します。`PREPROCESS"window1"` のとき、`WITH` が要らないのは `ACCEPT` の `BEFORE TIME` だけです（BKUIUIWNSYS003F001）。テスト `micro_focus_screen_phrases_after_with_hrlhlhpdf80d`。
- `BOLD`、`BLINKING`、`UNDERLINED`、`COLOR`、`COLOUR`、`SCROLL` は `WITH` の後でも Micro Focus の指定ではありません。どのバージョンの構文図にもなく（HRLHLHPDF80D、HRLHLHPDF801）、予約語表も ACUCOBOL-GT の語としてだけ挙げています（2.3 Update 2 の HRLHLHARES01U005 の ACU の列）。`DISPLAY A WITH BLINK BOLD` は `A` に続けて項目 `BOLD` を表示します。プログラムにその項目がなければ、厳格モードはこの指定を報告します。テスト `micro_focus_words_which_are_no_phrases_after_with_hrlhlhpdf80d`。
- `NEW`、`DECIMAL`、`RAISE`、`END-TRY`、`CONDITION-VALUE` と、2.3 Update 1 以降の `CREATE`、`DECLARE`、`END-SYNC` は、マネージ COBOL でだけ予約されます（HRLHLHARES01U005 の MGD の列。2.3 Update 1 より前は NET の列）。`CONSTANT`、`EXCEPTION-OBJECT`、`BIT` は `ISO2002` のときだけ予約されます（I2 の列）。一部の語はあるレベルからすべてのプログラムで予約されるので、ここで述べるのはそれより低いレベルです。`AWAIT` はどの表にもありません。
  - コードをマネージにするのは、.NET COBOL では指令 `ILGEN` または `DOTNET`、JVM COBOL では `JVMGEN` です。どれも `$SET` では使えないため（2.3 Update 2 の HRCDRHCDIRBL、HRCDRHCDIRCR、GUID-A042F670）、原始プログラムだけではどちらか分かりません。既定は `NODOTNET`、`NOJVMGEN` で、.NET COBOL では 2.3 Update 2 以降 `ILGEN"MAIN"` です（2.3 Update 1 までは `NOILGEN`）。
  - これらの指令がないとき、このような名前の項目、ファイル、指標、段落を定義するプログラムはネイティブとみなし、その語はプログラム全体で名前です。マネージ COBOL の語については、これはマニュアルから導かれます。このような語は "only when the appropriate dialect-control directive is present" のときだけ予約されます（2.1 の HRLHLHNOTN）。`CONSTANT`、`EXCEPTION-OBJECT`、`BIT`、`AWAIT` については推論です。マネージのプログラムがこれらを定義できないと述べるページはありません。
  - 定義しないプログラムでは、これらの指令の有無にかかわらず、マネージの文のキーワードです。`RAISE`、`END-TRY`、`END-SYNC` という名前の段落は数えません。`RAISE.` は文でもあるからです。このような名前がそれだけの場合は、文として読まれます。
  - 原始プログラムの外から `ILGEN`、`DOTNET`、`JVMGEN` を指定すると、厳格モードは、そのバージョンの表の MGD（または NET）の列にある語を名前とする項目を報告します。`BYTE` は 4.0 以降、`ATTACH` と `NULLABLE` は 6.0 以降、`PARENT` は 2.3 Update 1 から 5.0 までこの列にあります。
  - テスト `micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005`、`micro_focus_managed_words_as_keywords_hrlhlhares01u005`、`micro_focus_managed_words_of_each_version_hrlhlhares01u005`。
- `END-EXEC` はどの表にもありません。`EXEC` がその終わりで使うだけです。`VALIDATE` は `ISO2002` のときだけ予約され（I2 の列）、Micro Focus には `VALIDATE` 文がないので、この語で文は始まりません。テスト `micro_focus_end_exec_is_a_name_hrlhlhares01u005`。
- `MS"2"` のとき、表はどのレベルでも `SCREEN` を予約します（HRLHLHARES01U005 の MS(2) の列）。そのためレベル 3 未満でも画面節を受け付けます。`MS"1"` では受け付けません。テスト `micro_focus_screen_section_with_ms2_hrlhlhares01u005`。
- NetCOBOL と ILE COBOL の画面の指定も同じです。`ACCEPT` と `DISPLAY` の形式 2 では `WITH` に下線があり（NetCOBOL V12.2 Language Reference の 492 ページと 495 ページ）、ILE では `WITH` が with-phrase の主線上にあります（ILE COBOL 7.3 Language Reference の 267 ページと 312 ページ）。RM/COBOL は違います。マニュアルの例が `WITH` を省いているので（311 ページと 400 ページ）、これらの語は項目の後でキーワードのままです。テスト `fujitsu_and_ile_screen_phrases_after_with`。
- NetCOBOL では、項目の後の指定（位置、`FROM CRT` または `UPON CRT`、`MODE IS BLOCK`、`WITH`）を任意の順序で書けます。`ACCEPT` も `DISPLAY` も同じです（V12.2 Language Reference の 493 ページと 496 ページ、形式 2 の規則 3。V10.2 の 471 ページと 473 ページにも同じ規則があります）。テスト `fujitsu_screen_phrases_in_any_order_p493_p496`。
  - `ACCEPT A AT 0101 AT 0202` のように同じ指定を 2 回書いても、厳格モードは報告しません。形式では各指定は 1 回だけです。`DISPLAY` でも、Micro Focus と RM/COBOL でも同じです。
  - Micro Focus の実行規則では、`cobaltite run` は 2 つ目の位置を拒否します。NetCOBOL の規則だけでは、プログラムの実行方法が分からないため、すべてのプログラムを拒否します。テスト `a_second_position_is_refused`。
- ある方言にない構文の語は、その方言では名前です。NetCOBOL の `EXECUTE`（`EXEC` の代わり）、`POS`、`NESTED`、`XML`、`ALLOCATE` などです。厳格モードはその構文を報告します。テスト `words_of_syntax_which_a_dialect_does_not_have`。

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

◐：レベル 13 から 15 はこれらの追加語の一覧によります。Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0、Visual COBOL R1 の表が、`lhares01.htm` も `HRLHLHARES01.html` も見つからないためです（2026-12-17、2026-12-18 に再確認。探した記録は [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-13-15)）。

### Server Express 4.0、5.0、5.1

- Server Express 5.0 の表は Net Express 5.0 の表です（Wayback Machine の `supportline.microfocus.com/Documentation/books/sx50/` の `lhares01.htm`。2006 年から 2012 年の 7 つのキャプチャはダイジェストが同じ）。amc のミラーの `SE50` と `SE51` の日本語の `lhares01.htm`（2006 年）は Net Express 4.0 の表で、4.0 SP1 の `NESTED` がないため、更新されていないものとみなします。
- サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません。これらの製品の表は手に入らないので、このままとします（2026-12-17。探した記録は [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-server-express)）。

### 10.0 から 12.0

12.0 は docs.rocketsoftware.com にあるその言語リファレンスの Reserved Words Table を使います（Visual COBOL 12.0 for Eclipse (Windows) の `jutqn6Ry1JwIvl3NwdEOsg`、2026-12-02 版、英語。Enterprise Developer 12.0 for Eclipse と Visual COBOL 12.0 for Visual Studio でも同じ。`reference/micro-focus/visual-cobol-12.0-en/`）。

- そのレベルは 24 までで、12.0 の `LANGLEVEL` のページ（「24: Visual COBOL and Enterprise Developer 11.0 or later」）のとおりなので、`MF:LEVEL-24` と `MF` は 12.0 です。
- 6.0 から 9.0 の表と違い、21 に `CONSTANT`、`LOC`、`UTF-8`、22 に `BOOL`、`BYTE-LENGTH`、23 に `CODEPAGE`、24 に `CONDITION-VALUE`、`IGNORING`、16 に `VALIDATING` があり、`FIXED` はありません。`CHAR-VARYING` は 6.0 以降と同じく入れません。
- 3.0 以降の表と同じく 13 に `DISJOINING`、`JOINING`、`PREFIXING`、`SUFFIXING` があり、`DATA-POINTER` はありません。

10.0 と 11.0 も docs.rocketsoftware.com の英語の表を使います（Visual COBOL 10.0 for Eclipse (Windows) の `ts_AAzlpNLhEtIU66aNXAg`、2026-11-10 版。11.0 の `FS3BfOSjm3z70o3SWTOicQ`、2026-11-25 版で、12.0 のものと同じ。`reference/micro-focus/visual-cobol-10.0-en/`、`visual-cobol-11.0-en/`）。amc の日本語の表は使いません：

- 10.0 と 11.0 の amc の日本語の表は 8.0 のファイルとバイト単位で同じで（VC80、VC100、VC110 の `HRLHLHARES01U005` が同じ。それぞれ 2024-10-28 と 2025-12-17 にアップロード）、23 と 24 に語がひとつもありませんが、同じフォルダーの指令のページは既定値を `MF"23"`（VC100）、`LANGLEVEL"24"`（VC110）としています（HRCDRHCDIR4E）。
- 10.0 のリリースノート（2024-06-26）は「a new default level (MF"23") of reserved words」と「a number of reserved and context-sensitive words have been added」（666134）を述べ、11.0 のリリースノート（2025-09-05）は `JSON PARSE` の `IGNORING` 句とネイティブコードの `CONDITION-VALUE` を、Visual Studio 版は「a new LANGLEVEL (LANGLEVEL"24")」を述べています。
- microfocus.com が 2025 年に載せていた 9.0 の英語の表（Wayback Machine、`vc90/EclUNIX`、2025-03-20）は docs.rocketsoftware.com のものと語ごとに同じなので、そこの表は再公開で変わっていません。
- それと比べて 10.0 は 16 に `VALIDATING`、21 に `CONSTANT`、`LOC`、`UTF-8`、22 に `BOOL`、`BYTE-LENGTH`、23 に `CODEPAGE` を加え、`FIXED` を文脈依存語としてだけ持ち、11.0 は 24 に `CONDITION-VALUE` と `IGNORING` を加えます。

10.0 と 11.0 のその年の英語の表は見つかりませんでした（探した記録は [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-10-11)）。そのため個々の語はその年の表では日付が確かめられませんが、日付のあるものはすべてこれらの表と合い、amc の表とは合いません（2026-12-18）。

### 厳格モードなしで名前として使われる 9.0 の語

- `--strict` なしでは、9.0 が新たに予約する八つの語（`ALLOCATE`、`FREE`、`JSON`、`END-JSON`、`JSON-CODE`、`JSON-STATUS`、`DECLARE`、`POINTER-32`；HRLHLHARES01U005）の一つを名前として使うと、名前の位置に一度だけ警告が出て、`run`、`compile`、`java`、`check`、`lint` が表示し、何も止めません。警告はその語と ppu1743704978514 の方法を示します：六つの語には `$SET REMOVE"word"` か `$SET MFLEVEL"18"`、`FREE` と `ALLOCATE` には `$SET REMOVE"word"` だけです。`MFLEVEL"18"` は、9.0 の文法が `MOVE FREE TO X` を `MOVE` と `FREE TO X` として読むのを止めないからです。その版の表が語を予約していないとき（2.3 Update 2 以前、`MF:LEVEL-18`）は警告は出ません。6.0 からの表が `JSON-CODE`、`JSON-STATUS`、`DECLARE` を、8.0 の表が `POINTER-32` を加えます。
- 厳格モードは、`defined_names` が覆うようになった位置のあらゆる予約語を報告します：`DECLARE` の局所名、`FUNCTION-ID`、`RD` と報告グループ、クラス、インターフェース、メソッド、プロパティ、デリゲート、列挙、イテレーター、値型、属性の名前、プログラム、関数、呼び出しプロトタイプの名前（`DECLARE ACCESS AS BINARY-LONG.`、`CLASS-ID. ACCESS.`、`RD ACCESS.`、`ITERATOR-ID. ACCESS.` は以前 `--strict` で黙っていました）。厳格モードの文面自体は変わりません：`{WORD} is a reserved word of {title}.`
- 未定義の名前が `JSON`、`END-JSON`、`DECLARE`、`POINTER-32` の一つなら、理由と方法を示します：宣言し、`$SET REMOVE"word"` か `$SET MFLEVEL"18"` を書きます。`MOVE FREE TO X` や `ADD FREE TO X` の `TO` は `FREE`、その前の動詞、そして `01 FREE` と `$SET REMOVE"FREE"` という方法を示します（ppu1743704978514）。`JSON-CODE` と `JSON-STATUS` はレジスターで、`FREE` と `ALLOCATE` は文に分かれるため、未定義名のメッセージは出ません。
- 9.0 のみで、`ASSIGN TO` に宣言していない語があるときの `UFI027` のメッセージは、コンパイラがその語のために `PIC X(255)` の項目を作り、プログラムが `OPEN` の前に値を入れる必要があることと、リテラル、宣言した項目、`EXTERNAL` の三つの方法を示します（eci1743705375553、HRLHLHPDF209）。2.3 Update 1、2.3 Update 2、6.0 は語の名前のファイルを開き、ほかの版は従来のメッセージのままです。
- 9.0 以下では、ポインタ逆参照のメッセージは 9.0 の What's New（`GUID-66AAEFB6`）を引きます。ポインタを逆参照するときに `::` を使えると述べていますが、9.0 のページはその形式を示しません（Cumulative Changes 12.0、32 頁と 36 頁）。拒否は 10.0 より前と同じです。
