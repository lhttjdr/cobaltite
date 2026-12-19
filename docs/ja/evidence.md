# 探した記録

[English](../evidence.md) · [简体中文](../zh/evidence.md) · 日本語

文書がページやマニュアルを手に入らないとしているところについて、どこを探したかの記録をこのファイルに残します：試したフォルダー、ミラー、URL、その応答、日付です。結論は [compatibility.md](compatibility.md) と [compatibility-notes.md](compatibility-notes.md) にあり、ここの各節は、それが属する段落からリンクしています。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

ページ Pointer Dereferencing（Visual COBOL 10.0 の GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）とその例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）はどこでも読めません（2026-12-17）。結論：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` の 55 のフォルダーにも、Visual COBOL と Enterprise Developer 10.0、11.0 の日本語ヘルプ全体の目次（`toc.tsv`）にもありません。
- amc の VC100、VC110、ED100、ED110 は 404 です。
- microfocus.com（www、www なし、origin-www、パス vc100、vc110、ed100）は 404 か 444 で、自動取得には 403 です。
- 10252761.microfocus.com はもう名前解決できません。
- Wayback Machine には 39 の URL のどれも保存がありません。
- docs.rocketsoftware.com にもページはありません。
- archive.today はキャプチャを求めるので試していません。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：レベル 13 から 15 の予約語の表

Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0、Visual COBOL R1 の表は見つかりませんでした。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

2026-12-17 に探した場所：

- microfocus.com：`documentation/` の `net-express/nx60`、`nx60sp1`、`nx60sp2`、`nx51ws02` から `nx51ws06`、`server-express/sx51`、`sx51ws05`、`sx60`、`sx60sp1`、`studio-enterprise-edition/see60`、`visual-cobol/vcr1`、`vcr2`、`reuze/51`、`60`、`60sv` の `lhares01.htm` は 404。
- Wayback Machine：`supportline.microfocus.com/documentation/books/` の `nx51ws02` から `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` から `vcr3`、`vc20` から `vc22`、`ed20`、`ed21`、`mx31` から `mx40` の `lhares01.htm` と `HRLHLHARES01.html` はなく、ほかのページはある infocenter `com.microfocus.eclipse.infocenter.studee60ux` にもありません。
- amc：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23` のみ。

2026-12-18 に次も調べましたが、何も見つかりませんでした：

- docs.rocketsoftware.com にある 7.0 から 12.0 の 44 冊の「Resolving conflicts between reserved keywords and data item names」のトピック。これらはガイドの一覧を載せる（Visual COBOL の本）か、一覧がない（Enterprise Developer の本）かです。
- docs.rocketsoftware.com には 7.0 より前の本がなく（map の一覧）、9.0 より後の日本語の本もありません。
- amc は `VC20` から `VC23`、`VC22U1`、`VC22U2`、`VCR3`、`VCR4`、`VC2010`、`VC2010R4`、`VC110U1`、`NX60SP1`、`NE60SP1`、`SX60SP1`、`SEE60SP1`、および `VC120`、`VC12`、`ED120`、`ED12` に 404 を返します。
- Wayback Machine では、microfocus.com/documentation の下の予約語のページは Net Express 3.0 と 3.1、Server Express 1.0 と 2.0 のものだけです。`supportline.microfocus.com/documentation/books/nx60/` には `lhares01` がなく（`lha` のページは `lhacha01` だけ）、`nx60sp1`、`sx60`、`sx60sp1`、`nx51ws05`、`sx51ws05` には `lh` のページがまったくありません。
- Studio Enterprise Edition 6.0 SP1 と SP2 のヘルプファイル（`SEWin60SP1.chm` など）は 5 MiB で切れていて、言語リファレンスの前で終わっています。
- 6.0 SP1 の `MF` 指令（その HRCDRHCDIR4E）のレベルは 12 までです。
- microfocus.com はドキュメントのページを opentext.com に転送します。

<a id="mf-reserved-words-server-express"></a>

## Micro Focus：Server Express 4.0 と 5.1 の予約語の表

サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません（2026-12-17）。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

- Wayback Machine には supportline にも microfocus.com にも `sx40`、`sx40sp1`、`sx51`、`sx51ws02` の `lrares.htm` や `lhares01.htm` がありません。
- amc では、`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` から `VCR4`、`ED20` の下の `lhares01.htm`、`SE40`、`SE51`、`SE60` の `books/` の下の同じファイル、`SE60`、`VCR1`、`ED20` の `html/` の下の `HRLHLHARES01.html` はいずれも 404 です。
- 応答するのは `SE40`（4.0 SP1）、`SE50`、`SE51` だけで、注 5 に挙げた表です。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 と 11.0 のその年の英語の予約語の表

10.0 と 11.0 のその年の英語の表は見つかりませんでした（2026-12-18）。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

- Wayback Machine では microfocus.com の `vc100` に予約語表のページがなく、`vc110` と `ed110` には何もありません。
- 10.0 のヘルプファイルは 5 MiB で切れていて、言語リファレンスの前で終わっています。
- docs.rocketsoftware.com は中身のないページだけで、その API に以前の版はありません。

<a id="plsql-number-arithmetic"></a>

## PL/SQL：NUMBER の演算と Oracle Database Free 23.26 のエラー

Oracle AI Database 26ai Free（23.26.4）には、マニュアルに書かれていない、または書かれているのと違う振る舞いがあります。インタープリターはマニュアルに従い、マニュアルが黙っているところでは実測に従います。マニュアルが決めていて Oracle が違う動きをするケースには `oracle = false` を付けています（crates/cobaltite-plsql/tests/cases/number.toml）。

### すべてのエラーにある `Help:` 行

- エラーメッセージの末尾には必ず `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/` の行があり、NNNNN はメッセージの最初の ORA 番号です。ODPI-C が返すメッセージに含まれ、先頭 70 バイトが届くなら SQLERRMC にも入ります（apps/cobaltite-cli/tests/oracle/plsql.cbl）。
- 確認したもの：PL/SQL Language Reference 23 第 3 章と第 12 章、Pro*COBOL Programmer's Guide 26（docs.oracle.com/en/error-help/db/ へのリンクだけ）、Database Reference 26 の `ERROR_MESSAGE_DETAILS`（付け加えるのは値の詳細で、ORA-01722 に対する ORA-03302 のようなもので、この行ではありません）。この行を説明するマニュアルはありません。
- Free 23.26.4 で `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` を試しましたが、この行は消えませんでした（2026-12-19）。
- インタープリターはリリース 26 でこの行を書きます。メッセージの文面はすべて 26 のものです。

### 絶対値 1.0 × 10^126 以上の結果

- マニュアル：「If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error」（SQL Language Reference 23、NUMBER Data Type、2-12。SQL Language Reference 26 も同じ。SQL Language Reference 21、NUMBER Data Type）。PL/SQL Language Reference 21・23・26 は違うことを言っていません：NUMBER Data Types、Arithmetic Operators、PLS_INTEGER and BINARY_INTEGER Data Types のどこにもこの範囲のことはありません。
- Free 23.26.4 での実測（2026-12-19）：
  - SQL：`SELECT 1e125*1e125 INTO X FROM dual` は ORA-01426 numeric overflow になります。
  - PL/SQL のローカル変数ではエラーになりません：`X := 1e125; Y := 100; X := X*Y;`、`9e125 + 9e125`、`1e125 / 1e-5` はそのまま続き、例外ハンドラーも動きません。1e126 以上になった値を演算に使うと結果がおかしくなります：`(1e125*10)/1e125` は 10 ではなく 1e126、`1e125*10.001` は 1e126 です。
  - ちょうど 1e126 は 1e125*10 の結果として得られます。しかしリテラル 1e126 はコンパイル時に PLS-00569 numeric overflow or underflow になり、指数が負の 1e-131 は 0 です。
- 決定（2026-12-19）：絶対値 1.0 × 10^126 以上の結果はマニュアルと SQL に合わせて ORA-01426 numeric overflow とします。ちょうど 1e126 は許します。そう書いたケースは `oracle = false` です。

### `**` のオーバーフローと小数指数

- 実測：オーバーフローする `X ** E`（2**1000、10**127、10**126）、`0**-1`、`(-1)**0.5` は ORA-06502 PL/SQL: value or conversion error です。`2**-1` と `2**2**3` はコンパイルできません（PLS-00103）：指数の位置には primary しか置けません。
- 小数指数は exp と ln で計算され、最下位桁まで正しく丸められません：2**0.5 は 1.41421356237309504880168872420969807855（2 の平方根は ...7857）、4**0.5 は 1.999...99、9**0.5 は 3.000...01 です。アルゴリズムを書いたマニュアルはないので、インタープリターは今のところ小数指数を拒否します。
- 整数指数は二乗法で行い、積のたびに 100 進 20 桁に丸めます。

### 実測だけが根拠の規則

- 100 進 20 桁（10 進 40 桁）に、0 から遠い方へ四捨五入：1/3、2/3、1 + 5e-39 = 1.000...01、1 + 4.9e-39 = 1。積は先頭の 20 桁（100 進）を残します（123456789012345678901234567890123456789 * 12345）。
- アンダーフローは 0：1e-130/10 は 0。
- MOD(n, 0) は n。MOD の符号は n に従います。
- NUMBER(p,s)：SQL Language Reference 23 の表 2-2 のように 0 から遠い方へ四捨五入し、丸めた値が 10^(p-s) 以上なら ORA-06502 number precision too large。
- PLS_INTEGER：+、-、* は 32 ビットで行い、オーバーフローは ORA-01426。/ と ** の結果は NUMBER、MOD の結果は整数。PLS_INTEGER の範囲に収まる整数リテラルは PLS_INTEGER。NUMBER から PLS_INTEGER への変換は 0 から遠い方へ四捨五入し、範囲外は ORA-01426。SIMPLE_INTEGER は巻き戻り、NOT NULL（PLS-00218、NULL の代入は PLS-00382）。NATURAL、POSITIVE、SIGNTYPE は範囲外で ORA-06502（LR 23 第 4 章 表 4-3）。

<a id="plsql-datetime"></a>

## PL/SQL：Oracle Database Free 23.26 での日時と期間

インタープリターは SQL Language Reference 23（2-18 から 2-23、2-66 から 2-72）に従います。PL/SQL が違う動きをするところと、どのページも書いていないところは、Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-19）。ケースは crates/cobaltite-plsql/tests/cases/datetime.toml にあります。

- **PL/SQL の期間リテラルは SQL より少ない。**
  - DAY TO は DAY TO SECOND だけです。`DAY TO HOUR` と `DAY TO MINUTE` は PLS-00103 で、SECOND を期待しています。
  - DAY TO SECOND が受け付けるのは `D H:M:S[.f]` だけで、`'4 5'` と `'5:12:10'` は PLS-00166 です。
  - `HOUR TO MINUTE`、`HOUR TO SECOND`、`MINUTE TO SECOND` は表 2-15 のどの値でも PLS-00166 だったので、インタープリターは拒否します。
  - リテラルには精度を付けられません：`INTERVAL '123' YEAR(3)` は括弧のところで PLS-00103 です。各フィールドは 9 桁までです。
- **リテラル。**
  - DATE は時刻を持たず、TIMESTAMP は時刻が必須です（PLS-00166）。
  - フィールドは 1 桁でも 2 桁でも構いません（`DATE '2024-1-3'`）。
  - PLS-00166 は DATE、TIMESTAMP、INTERVAL の語の位置で報告されます。
- **演算。**
  - DATE に足す日数は、最も近い秒へ 0 から遠い方へ丸められます。
  - DATE − DATE は秒数を 86400 で割った NUMBER です。
  - INTERVAL の前の符号は PLS-00306 です。
  - 演算の PLS-00306 は左の被演算子の位置、比較のものは演算子の位置で報告されます。
- **1582-10-15 より前はユリウス暦。** SQL Language Reference 23 が書いているのは、ANSI の日付リテラルは「グレゴリオ暦でなければならない」こと（Date Literals、2-66）と、Oracle のユリウス日は紀元前 4712 年から数えること（Using Julian Days、2-18）だけです。`TO_CHAR(d, 'J')` での実測：
  - 1582-10-04 はユリウス日 2299160、1582-10-15 は 2299161 で、`DATE '1582-10-04' + 1` は 1582-10-15 です。
  - 1500-02-29 と 1000-02-29 は日付です（1582 年より前は 4 年ごとに閏年）。1700-02-29 は日付ではありません。
  - どちらの暦にもない 1582-10-05 から 1582-10-14 は、DATE リテラルでも TIMESTAMP リテラルでも `TO_DATE` でも 1582-10-15 になります。
  - 月を足すとこれらの日付がそのまま残り、ユリウス日は別の日のものになります：1582-09-10 に 1 か月足すと 1582-10-10 で、ユリウス日 2299166 は 1582-10-20 のものです。インタープリターは日数で数えるので、これを拒否します。
- **紀元前の年は拒否します。Oracle 自身がこれらの年について一貫していないためです。**
  - `DATE '-0001-01-01' + 365` は 0001-01-01 ですが、`DATE '0001-01-01' - 365` は -0001-01-02 です。
  - `DATE '0001-01-01' - 366` と `- 731` は同じ日付で、ユリウス日はどちらも 1720693 です。
  - -0001-12-31（ユリウス日 1721057）から 0001-01-01（1721424）の間でユリウス日が 367 跳びます。
  - 紀元前では -4-02-29 は日付ですが、-1-02-29、-5-02-29、-4712-02-29 は日付ではありません。
  - `DATE '-4712-01-01'` はユリウス日 1 で、さらに 1 日引くと ORA-01841、`DATE '-4713-01-01'` と `DATE '0000-01-01'` は PLS-00166 です。
  - 調べたが、これを説明しているものはなかった資料（2026-12-19）：
    - SQL Language Reference 12.2、19、21、23、26：Using Julian Days、表 2-4（年は「-4712 to 9999 (excluding year 0)」）、DATE Data Type（「January 1, 4712 BC, to December 31, 9999 AD」）。その注は、Oracle のユリウス日は天文学的な年の数え方で、紀元前 4713 年を -4712 とする、と言うだけです。
    - Globalization Support Guide（reference/oracle/dl-nls：Setting Up 19 と 23、Locale Data の付録）：暦法の一覧と、既定がグレゴリオ暦であることだけで、紀元前の日付や暦の切り替えについては何もありません。
    - 古い SQL リファレンスと外部データ型の DATE：世紀・年・月・日・時・分・秒の 7 バイト（docs.oracle.com：8.1.7 Concepts「Built-In Datatypes」、11.1 SQL Reference「Datatypes」）。Database Concepts は reference/ にありません。
- **まだしていないので拒否するもの：**
  - 秒の小数を持つ期間を DATE に足すこと。
  - INTERVAL を NUMBER で乗除した結果が月やナノ秒の整数にならないもの。丸め方を書いたページがないためです。
- **文の順序で決まる ORA-06502。** 一つのブロックで `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND` の後に `Y / 7 = INTERVAL '2' MONTH`（Y は 1-2 の INTERVAL YEAR TO MONTH）を実行すると ORA-06502 になります。どちらも単独では TRUE で、順序を逆にしても TRUE です。この振る舞いを書いたマニュアルはありません。インタープリターは TRUE を返し、ケースでは二つを分けて確かめています。

## PL/SQL：Oracle Database Free 23.26 での変換と書式モデル

インタープリターは SQL Language Reference 23 の Implicit Data Conversion（2-59 から 2-61）、書式モデルの Table 2-16 から 2-18（2-84 から 2-101）、第 7 章の TO_CHAR、TO_NUMBER、TO_DATE、TO_TIMESTAMP に従います。マニュアルに書かれていないことは Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-20）。ケースは crates/cobaltite-plsql/tests/cases/convert.toml と datefmt.toml にあります。

- **セッションの設定は Oracle Database Free の新しいセッションのものです。**
  - NLS_DATE_FORMAT は `DD-MON-RR`、NLS_TIMESTAMP_FORMAT は `DD-MON-RR HH.MI.SSXFF AM` です。
  - 数値文字は `.,`、通貨記号は `$` です。
  - 言語と日付言語は AMERICAN、暦は GREGORIAN です。
- **実測がマニュアルと異なる点。**
  - 書式のない NUMBER の TO_CHAR は、Table 2-16 の TM9 の 64 文字ではなく、最大 100 文字の固定小数点で書きます。それを超えると 100 文字の指数形式になります。
  - Table 2-17 では空白が一つですが、実際の結果では書式の桁位置ごとと符号に一つずつ空白があります。例えば `TO_CHAR(0, '99.99')` は `'   .00'` です。
- **数値書式。**
  - NLS パラメータなしの L では、結果を書式の長さ + 10 に右詰めします。
  - NLS パラメータがあると、先頭の空白を取り除きます。
  - EEEE の幅は固定です。指数の 3 桁目が先頭の空白の位置を使います：`TO_CHAR(1E+123, '9.9EEEE')` は `' 1.0E+123'` です。
  - PR は負の数を `<` と `>` で囲み、正の数の後に空白を一つ書きます。
- **書式つきの TO_NUMBER** は、テキストが書式に正確に従うことを求めます。`' 1234.5'` と `'1234.5'` に `'9,999.99'` は、詳細のない ORA-06502 です。
- **日時書式。**
  - PL/SQL では桁数のない FF は 9 桁を書きます。値が 6 桁に丸められた TIMESTAMP(6) 変数でも同じです。
  - FX があると、RR はちょうど 2 桁を取ります。
  - FX がなければ、TO_DATE は空白を飛ばし、要素より少ない桁数も受け付けます：`'31-JAN-2'` に `DD-MON-RR` は 2002-01-31 です。
- **暗黙の変換。**
  - `||` は NUMBER をテキストとして書きます（`12 || 'a'` は `'12a'`）。
  - DATE と比べるテキストは `DD-MON-RR` で読みます。
  - `'1,000' + 1` と `'1 2' + 1` は ORA-06502「character to number conversion error」です。
- **拒否するもの（Oracle の動作を書いたページがないため）：**
  - TO_DATE の YY、およびテキストに年や月がない場合。どちらも現在の日付の値を取ります。
  - AMERICAN 以外の NLS_DATE_LANGUAGE。
- **Oracle クライアントのテキストのバインド変数。** cobaltite-description はテキストを VARCHAR2(32767) としてバインドします。Oracle はこのバインドへの `:1 := DATE '2024-01-01'` を PLS-00382 で拒否します。4000 バイトを超えるバインドが LONG になるためと思われます。そのためケースでは日時をまず VARCHAR2 変数に代入しています。
