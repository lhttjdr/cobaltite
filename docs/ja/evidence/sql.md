# 探した記録：Pro\*COBOL、OpenESQL、COBSQL、T-SQL

[English](../../evidence/sql.md) · [简体中文](../../zh/evidence/sql.md) · 日本語

この文書は英語版 [`docs/evidence/sql.md`](../../evidence/sql.md) の翻訳です。正式なのは英語版です。

[探した記録](README.md) の一部です。関連：[文書の目次](../README.md#文書の目次)

<a id="mf-cobsql"></a>

## Micro Focus：COBSQL、コンパイラが動かすプリコンパイラ

`PREPROCESS(cobsql)` が Pro\*COBOL とどう動くかはマニュアルに書かれており、未記載は数点だけです。2026-12-21 と 2026-12-22 に探しました。結論：[compatibility.md](../dialects/compatibility/README.md#cobsql-of-micro-focus)。

探した場所：

- `reference/micro-focus/`：COBSQL のページは Visual COBOL と Enterprise Developer の全バージョン（3.0 から 12.0、日本語と英語）、日本語の Enterprise Developer 2.1 から 2.3、Net Express 3.0 から 5.1、Server Express 2.0 から 5.1、Object COBOL 4.1 にあります。リファレンスのノードの英語ページ（PREPROCESS(cobsql)、COBSQL のオプション、CSQL のメッセージ）はもとからありました。
- COBSQL の章全体が 1 ページ（`BKDBDBCSQL`）にあるのは日本語の Enterprise Developer 2.1 から 2.3 だけです。3.0 からは章が複数のページに分かれており、それらはダウンロードしていませんでした。
- docs-be.rocketsoftware.com の bundle `visualcobolvs_ug_120`（Visual COBOL 12.0 for Visual Studio）：2026-12-22 に `/api/bundle/<bundle>/page/<page>` で章の 13 ページを取得し、`reference/micro-focus/visual-cobol-12.0-en/` に保存しました（`sources.tsv`）。ページは COBSQL (Known Issues)、COBSQL、Setting the COBSQL Preprocessor and Compiler Directive Options、Building COBSQL Applications、Troubleshooting、Using the CP Preprocessor、Oracle Considerations、Migration and Development、Oracle 8 and Rocket COBOL、Database Access Preprocessors、Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET、COBSQL の SQLCA の 2 ページです。
- Oracle：Pro\*COBOL Developer's Guide 26ai（G44201-03、付録 F.1.4 "The COBSQL Command"）、Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows（A96113-04、2-3 と 2-4）、Programmer's Guide 10.2（3-12）と 26ai（3.5、失敗したプログラムのトランザクションはロールバックされる）。
- 経緯：Object COBOL 4.1（1996、`fhorac.htm`、"Interface to Oracle DBMS"）がすでに COBSQL を指しています。Server Express 2.0 の COBSQLTYPE は ORACLE、SYBASE、INFORMIX-NEW で、Server Express 4.0 SP2 で ORACLE8 が加わりました。
- GnuCOBOL（cobc 3.2、2026-12-22 に計測）：`$SET X=1` と `$SET CSQLT=ORA NOSEG` は `-std=default` でも `-std=mf` でも "syntax error, unexpected =" となり、何もコンパイルされません。そのため GnuCOBOL でも `$SET` の `NAME=value` は拒否します。

書かれていないこと：

- `$SET` に UNIX の例の `==` を書けるか（`cob -C "p(cobsql) csqlt==ora …"`）。`==` は `cob` のコマンド行にしか出てきません。今は拒否します。
- `$SET` の Pro\*COBOL オプションと、コマンド行や `pcbcfg.cfg` のオプションとの順序：比べているページはありません。
- COMP から COMP-5 への既定の変換が Pro\*COBOL のオプション COMP5 によるか。MAKESYN のページは述べず、KEEPCOMP のページは `comp5=yes` を挙げ、CP のページは `comp5=yes` なら MAKESYN が SQLCA を変換すると述べています。DECLARE_SECTION と MODE=ANSI にもより、これらは変換を Declare Section に限ります（wsr1742952511382）。`comp5=yes` なら BINARY の項目も変換されます（znh1742952511316）。Oracle のガイドは COBSQL では MAKESYN が「自動的に指定される」と述べ（Pro\*COBOL 26ai、F.1）、MAKESYN のページ（fcx1742952535182）の、既定では MAKESYN も NOMAKESYN も指定されないという記述と合いません。COMP5 自体は[下記](#procobol-comp5-format)を参照してください。
- 入れ子のプログラム：Known Issues のページは受け付けないとしますが、同じバージョンの Migration and Development は Pro\*COBOL 8 に移す方法を述べています。
- CSTOP がないとき、異常終了で Micro Focus の実行時が何をするか：書かれていません（調べたもの：CSTOP のページ kzt1742952534548。Visual COBOL 11.0 と 12.0、Enterprise Developer 11.0 と 12.0 で同じです。CSTART のページ ozg1742952534466 と Building COBSQL Applications のページ zir1742952510930）。ここでは結論に影響しません：Oracle は「異常終了した」（terminates unusually）プログラムがコミットしなかったものをロールバックし（Pro\*COBOL Developer's Guide 26、3.5、3.6、3.9）、ここではどの実行方法も CSTOP の有無にかかわらずそう終わります。そのため CSTOP は Windows では受け付け、そこでは何も変えません（テスト `cstop_abnormal_end_rolls_back_kzt1742952534548`、[互換性](../dialects/compatibility/README.md#cobsql-of-micro-focus)）。CSTOP のページの Comments の節には "This directive is not available on UNIX" とあり、UNIX で COBSQL がそれをどう扱うかは書かれていないので、UNIX と、規則がプラットフォームを示さないときは拒否します。
- CSTART（ozg1742952534466）にも、Visual COBOL 11.0 と 12.0、Enterprise Developer 11.0 と 12.0 で同じ Comments「This directive is not available on UNIX」があるので、CSTOP と同じく UNIX とプラットフォームなしでは拒否します。ほかの COBSQL オプションのページ（vso1742952352784 と各オプションのページ、同じ 4 つの版。SQLBGP は Enterprise Developer だけ）には UNIX のことは書かれていません。
- Pro\*COBOL 8 以降が受け付けない項目のうち「Constants in a Value clause」が何を指すか（Oracle 8 and Rocket COBOL、usv1742952511467、Visual COBOL 12.0）：T0448 で探しましたが、述べたマニュアルはありません（[検索記録](README.md#cobsqlconstants-in-a-value-clauset04482026-12-25)）。決定（PM、2026-12-25）：このページの拒否はすべて残します。コピーブック外のレベル 78 の定義と、VALUE 句の中の定数名も含みます（cobaltite-interp のテスト `cobsql_constant_in_value_refused`）。
  - 定数（literal）と表意定数ではありません：Oracle のマニュアルはホスト変数を `VALUE "SCOTT"` と `VALUE ZERO` で初期化しています（Pro\*COBOL Programmer's Guide 8.0.5、3-18 と 2-17）。
  - Micro Focus の用語で読むと、この項目はレベル 78 の記述項（「The VALUE clause defines the value of constants」、t62PrCl8FDmbM3_1MLt2iA）にも、定数（literal）の代わりに使う定数名（sCuf~87RxfV~V5EqX8y_MQ）にも当てはまります。どちらかを裏付けるページはありません。
  - Oracle のサンプル `orathrd2.pco` には、レベル 78 の記述項、ポインター、EXTERNAL 項目、Thread-Local-Storage Section があります（Pro\*COBOL Programmer's Guide 8.1.6 の 12-15、19 と 26 の 12.5、12-12）。これは procob が直接プリコンパイルするもので、Micro Focus の一覧は COBSQL を通るプログラムについてのものなので、拒否を解く根拠にはなりません。ユーザーが別に決めることもあり得ます。

<a id="procobol-the-refused-statements-in-the-manuals-on-docsoraclecom"></a>

## Pro*COBOL：docs.oracle.com での拒否する文についてのマニュアル

2026-12-21 に、[input.md](../using/input/sql.md#拒否する-procobol-の文)で拒否する三つの文と、二つ以上の表の副問合せを DML の表にする文のために調べました。すべて Oracle の docs.oracle.com にある公式マニュアルのページで、ほかのサイトは使いませんでした。

- **名前を引用符で囲まない `WHENEVER ... DO CALL`。**
  - Pro\*COBOL Programmer's Guide 26ai、Error Handling and Diagnostics、WHENEVER Directive：`EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`、「The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive」、例 `WHENEVER SQLERROR DO CALL "SQL-ERROR"`。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai、Embedded SQL Statements and Precompiler Directives、WHENEVER の `subprogram_name`：「The subprogram to be executed. It may have to be inside quotes」。
  - 21c、19c（E96466-02）、12c（https://docs.oracle.com/database/121/LNPCB/pco08err.htm）、11.2（e10826）、9.2（A97385_01/a96109.pdf）のガイドも同じ文です。
  - Pro\*FORTRAN Supplement 21c、Error Handling and Diagnostics、WHENEVER：`EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`、例 `DO CALL INSERR`。名前は FORTRAN の副プログラムです。https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ には DO CALL がありません。
  - COBOL で引用符のない名前が何かを述べたものはありません。
- **`RETURNING ... INTO` のホスト表。**
  - Pro\*COBOL Programmer's Guide 26ai、Embedded SQL、DML Returning Clause：`{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`、「The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause.」ホスト表や複数行には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai、Host Tables：「You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements」、「Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed.」RETURNING には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai、Host Arrays：INSERT、UPDATE、DELETE と SELECT、FETCH INTO について同じ文、混用について同じ文で、RETURNING には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai、Embedded SQL、DML Returning Clause：「Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL.」https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai、INSERT、returning_clause：「When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays.」https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html（UPDATE と DELETE も同じ）。
  - Oracle Call Interface Programmer's Guide、Binding and Defining in OCI、「Array Interface for DML RETURNING Statements in OCI」：OCI のインタフェースで、Pro\*COBOL のものではありません。
  - `RETURNING ... INTO` でホスト表をどう使うかを述べたものはありません。
- **二つ以上の表の副問合せを INSERT、UPDATE、DELETE の表にする文。**
  - SQL Language Reference 26ai、Using Subqueries：「You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements.」https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai、CREATE VIEW、Notes on Updatable Views（キー保存表）、DELETE：結合ビューの DELETE は最初のキー保存表を使い、なければ ORA-01752。https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c、24.1.5 DML Statements and Join Views（24.1.5.1 の規則：基表は一つだけ、UPDATE の規則と 24.1.5.3.1 の ORA-01779、DELETE の規則、INSERT の規則と 24.1.5.3.3 の ORA-01776、24.1.5.2 Key-Preserved Tables）。https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - これらの規則はデータベースのキーによるので、文は拒否しません：その答えかデータベースが決めます（crates/cobaltite-ir/src/sql.rs の not_updatable、tests/oracle/subquery.cbl）。

<a id="procobol-comp5-format"></a>
## Pro*COBOL：オプション COMP5 と FORMAT

[input.md](../using/input/procobol-options.md#comp5-と-format)（台帳 T0069）のために 2026-12-21 と 2026-12-22 に調べました。

- **ローカルのマニュアル `reference/oracle/` で COMP5、COMP-5、FORMAT=、TERMINAL、VARIABLE、pcbcfg を検索。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0（A89865-01）、9.2（A96109-01）、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（PDF）と 26 の日本語 HTML：COMP5 はどのオプションの表にもありません。ガイドにあるのは、byte-swapped プラットフォームについての注（10.2 の 14-7）、「Byte-Order of Binary Data」（10.2 の A-2；26 の A.1.7、GUID-1DC74BAF）、byte-swapped プラットフォームでの SQLDA と INTEGER のバッファーの COMP5（10.2 の 11-3 と Table 11-2；26 の GUID-BD97527B と GUID-55C667BD）、26 からの「not supported on SPARC Solaris 64 bit」（GUID-AFBB4EE2）と「not available on SPARC Solaris 64 bit」（GUID-2A80FF01）だけです。
  - FORMAT：8.0.5 から 10.2 は `{ANSI | TERMINAL}`、TERMINAL は 8.0.5 では「columns 1 through 6 are omitted, making column 7 the left-most column」（3-2）、8.1.5 からは「can begin in column 1 (the left-most column), or column one can be the indicator area」（8.1.5、2-12；9.0、9.2、10.2 も同じ）、11.1 からは `{ANSI | TERMINAL | VARIABLE}`（11.1、14-17；26、GUID-B054DAC4）。「Flexible B Area Length」は 11.1 から（11.1、5-16；26、GUID-B871F7A4）。
  - Windows 版 Getting Started 8.1.6（A73024-01、2-3）、9.0.1（A90168-01、2-3）、9.2（A96113-01、2-3）、10.1（A96113-03）、10.2（A96113-04、2-2）と、10.1（B13655-01）、10.2（E05651-01、`build.htm#sthref64`）の日本語版：このオプションを説明する唯一の場所で、`pcbcfg.cfg` の `COMP-5= yes | no` と YES、NO の働きが書かれています。8.1.6 には Fujitsu COBOL の場合（「comp5 must be set to yes」）もあります。
  - Pro\*COBOL Supplement 1.8（A42524-1、第 1 章 Coding Area；第 4 章 SQLDA）：TERMINAL は 1 から 6 桁目を落とします。byte-swapped プラットフォームでは SQLDA に COMP5 を使います。Programmer's Guide to the Oracle Precompilers 1.8（A42525-1、第 6 章）：COMP5 は「on byte-swapped platforms that use MicroFocus COBOL」のもの、`FORMAT={ANSI|TERMINAL}`。
  - 12.1 から 23 の Release Notes：「Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)」（12.2 と 23、修正された不具合）。11.1 の README（日本語、E05740-04）の修正された不具合：453141、comp5=yes でも COMP-4 が COMP-5 に変わらなかった（つまり COMP-4 も変換される）；470161、一部のプラットフォームで COMP-5 のかわりに COMP5 が生成された；707568、FORMAT=TERMINAL で 1 桁目から始まる行がプリコンパイラ・エラーになった；804021、format=terminal で生成される sql-runtime-vars が 0 桁目ではなく 7 桁目に置かれた。どれも、どの項目が変換されるかは述べていません。
  - IRECLEN、2026-12-22：どのリリースも `IRECLEN=integer`、既定値 80、「Cannot be entered inline」、「should not exceed the value of ORECLEN」、最大値は「system-dependent」：Precompilers 1.8（A42525-1、第 6 章）、8.0.5（7-25）、9.2（14-25）、10.2（14-19）、11.1（14-20）、26（14.8.25、GUID-251BA944）。ORECLEN の既定値は 80（26、GUID-0CB1B401）。IRECLEN 桁目より後のテキストがどうなるかを述べるページはありません。
- **Web、2026-12-22。**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5（A67993-01）第 2 章、https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm ：Fujitsu と Micro Focus の表は同じです。8.1.5 の構成ファイルは「has the following option: comp5=yes」。オプション自体の既定値はありません。
  - COMP5 を含む Linux と UNIX 版の Administrator's Reference を検索：見つかりません。ある検索結果が My Oracle Support note 412258.1 を挙げています：Linux x86-64 と Solaris x86-64 の 10.2.0.1 から 10.2.0.4 では、COMP5 でプリコンパイルすると「PCB-S-0001: CMD-LINE: Option does not exist: comp5」になる、とのことです。この note はログインが必要で、読んでいません。
  - www.bnl.gov にある Getting Started 8.0.4（a55974）のミラーは別のホストにリダイレクトされ、たどっていません：Oracle のサイトではありません。
- **FORMAT=ANSI での 73 から 80 桁目、2026-12-22。** 触れているのは 8.0.5 だけです：「You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)」（Programmer's Guide 8.0.5、3-2）。8.1.5、9.2、10.2、11.2、12.2、19、23、26 のガイドは B 領域が 12 から 72 桁目であること（10.2、2-8；26、GUID-776F3ADD）だけを述べ、73 から 80 桁目には触れません。Cobaltite は 8.0.5 に従い、注意を出さずに無視します。
- **どの項目が「potential host variables」か：** DECLARE_SECTION=NO ではすべての宣言、YES では Declare Section の中の宣言です。
  - DECLARE_SECTION は「specifies whether or not only declarations in a Declare Section are allowed as host variables」（Programmer's Guide 26、14.8.12 と 2.3.2；10.2、14-13 と 2-14）。
  - Micro Focus もこの変換について同じことを述べ（Visual COBOL 12.0、wsr1742952511382）、BINARY も変換されるとしています（znh1742952511316）。
  - SQLCA、ORACA、SQLDA、SQLCODE：YES が変換するかどうかは、DECLARE_SECTION の値にかかわらず、ページからは決まりません。点 `UDT053` です。COBSQL のときは、YES でも COMP のままであることが CP のページで決まります。SQLCA、SQLDA、ORACA、COMP5、`sqlca5` を、Programmer's Guide 10.2 と 26、Windows 版 Getting Started 8.1.6 から 10.2、Net Express 3.0 から 5.1、Enterprise Developer 2.1 から 2.3 Update 1（日本語）、Visual COBOL 12.0 の COBSQL のページで探しました。見つかったもの：
    - 変換する側：「All COMP data items (if they are potential host variables)」（Getting Started 10.2、2-2）と、DECLARE_SECTION=NO での「all COMP, BINARY or COMP-4 data items」（wsr1742952511382）。
    - 変換する側：「Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)」（19c、F.1.2、GUID-5EBBE48C）。
    - 「The SQLCA must be declared outside the Declare Section」（10.2、8-5；26、8.3.2）。
    - `sqlca5.cob`、`oraca5.cob`、`sqlda5.cob` は、これらのファイルの COMP-5 版（Getting Started 10.2、Table 1-2；26、1.7.1）。
    - 「For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA」（10.2、11-3；26、GUID-55C667BD）。
    - 「If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5」（変換しない側：Visual COBOL 12.0、cpe1742952510998；Net Express 3.0 から 5.1、`dbcsql.htm`；Enterprise Developer 2.1 から 2.3 Update 1、`BKDBDBCSQL.html`）。CP は、Pro\*COBOL がソースを読む前に SQLCA を展開します。
  - COPY の登録集の項目は変換されません。「Copy statements are not parsed by Pro*COBOL」とあるためです（26、2.2.8、GUID-0499C071）。
- **小数桁を持つバイナリ項目：** ページが一致しません。ホスト変数として「scaled binary numbers are not supported」（10.2、Table 4-6 の注 6、4-13）ですが、wsr1742952511382 はすべての項目を変換するとします。
- **どれも述べていないこと：** NO が COMP-5 のホスト変数をどうするか、オプションを指定しないとどうなるか、COMP5 をインラインで指定できるか、IRECLEN 桁より後のテキストがどうなるか。

<a id="procobol-var-length-field-byte-order"></a>

## Pro\*COBOL：EXEC SQL VAR の長さフィールドのバイト順（T0445、2026-12-25）

[sql.md](../using/input/sql.md) のために検索しました。VARCHAR、VARRAW、LONG VARCHAR、LONG VARRAW の長さフィールドはマシンのバイト順です。それを持つ COMP の項目を COMP5=YES なしでプリコンパイラが変換するかどうかは書かれていません（点 USQ053）。ほかの形のグループをどう扱うかも書かれていません（点 USQ054）。

- **ローカルのマニュアル `reference/oracle/` で "Little Endian"、"byte-swapped"、MAKESYN、COMP-5、"length field" を検索。**
  - Programmer's Guide 19c、F.1.2（GUID-5EBBE48C）："MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)"。F.1.1 と F.1.3（GUID-68A666E6、GUID-33EAECC5）は `MAKESYN "COMP-5" = "COMP"` でプログラムをビルドします。23 と 26 のガイドも同じで、Getting Started for Windows 10.2（2-2、2-3）も同じです。Programmer's Guide 10.2 にはこの付録がありません。
  - 19c、4.1.2.11（GUID-98DB158D）、4.1.2.12（GUID-E2CC1BD7）、4.1.2.19（GUID-967EC0BE）、4.1.2.22（GUID-2B8C56B9）と VAR（4-38、4-39）：2 または 4 バイトの長さフィールドで、VAR の長さはそれを含みません。LONG VARCHAR のグループの例は `05 UC-LEN PIC S9(9) COMP` です。長さフィールドのバイト順を示したものはありません。
  - 19c、4.1.2.8 INTEGER（GUID-282854D2）："The order of the bytes in a word is platform-dependent."
  - Getting Started for Windows 10.2、2-2：`COMP-5=yes` では "All COMP data items (if they are potential host variables) are converted to COMP-5"。それがどの項目かは[上記](#procobol-comp5-format)のとおりです。
- **ほかの形のグループ（点 USQ054）。** 上のページと 10.2 の 4-35 は、VARCHAR のグループを長さフィールドとその後のテキストフィールドとして述べています。項目が一つ、三つ以上、または最初の項目が長さフィールドの大きさの 2 進項目でないグループを SQLLIB がどう扱うかは、どれにも書かれていません。
- **ほかのプラットフォーム。** F.1.2 は Windows（Net Express）の付録にあります。10.2、19c、23、26 のガイドで "Endian"、"byte order"、Linux、Solaris を検索しました。Linux と Windows をリトルエンディアン、Solaris をビッグエンディアンと書くのは 23 の 4.14「Platform Endianness Support」だけで、それも PIC N についてだけです（オプション PICN_ENDIAN）。SQLLIB が Linux でも長さフィールドをマシンのバイト順で読むというのは、「machine format」からの推測です。
- **ANSI 動的 SQL と `CALL "SQLADR"` のバッファ（T0500、2026-12-25）。** F.1.2 を F.1.1、F.1.3、F.1.4 とともに読み直しました。SQLLIB が読む 2 進数について述べており、EXEC SQL VAR に限っていないので、TYPE が 9、15、94、95 の `PIC X(n)` の DATA の長さフィールドも同じ順で扱います。10.2 と 19c のガイドで "endian"、"byte order"、"length field" を検索し直しました。長さフィールドは述べています（10.2 の 4-21 と第 4 章のデータ型。11-12 の Table 11-2 はそこを参照し、その注 2 は "Include the n-byte length field"）が、バイト順は述べていません。バイト順を述べるのは 19c の 4.13 "Platform Endianness Support" だけで、PIC N についてです。COMP の項目で始まる `CALL "SQLADR"` のバッファは EXEC SQL VAR と同じ未解決の問いを持つので、これも点 USQ053 です。
- **Method 4 の標識変数（T0632、2026-12-26）。** 10.2、11-3："For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"。21 の 64 ビットの図では SEL-DI と BND-DI が COMP-5 です。そこで COMP の標識変数が何を受け取るか、プリコンパイラがそれを変換するかは、どのページも述べていません。長さフィールドと同じ問いなので、同じ点 USQ053 です。
- **どれにも書かれていないこと：** VAR のホスト変数の長さフィールドである COMP の項目をプリコンパイラが変換するかどうか。ほかの形のグループを SQLLIB がどう扱うか。

<a id="openesql-odbc"></a>

## Micro Focus：ODBC を通した OpenESQL

2026-12-22 に [ODBC を通したデータベース](../using/input/openesql.md#odbc-を通したデータベース) のために調べました。OpenESQL がデータベースを決める方法、CONNECT の書き方、ドライバーのエラーの SQLCODE と SQLSTATE、ホスト変数のバインドです。

- **`reference/micro-focus/visual-cobol-11.0-ja/` にあったもの：** CONNECT（HRDBRHESQL07）、SQL/COBOL データ型マッピング（HRDBRHESQL13）、SQLCA（HRDBRHESQL15）、SQLSTATE 値（HRDBRHESQL16）、SQLCODE 値（HRDBRHESQL17）、DB、DBMAN、TARGETDB、ALLOWNULLCHAR、AUTOFETCH（HRDBRHSQLO0G、0H、12、04、07）、WHERECURRENT（GUID-DC52546D）、DBMAN ユース ケース（GUID-0CF47CF6）、COBES0201 と COBES0208。
- **2026-12-22 に `visual-cobol-11.0-ja/` へ取得**（`https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>` から）：ODBC（GUID-59EAB9A1）、ODBC ドライバーとデータ ソース名（GUID-48A46C68）、ODBC での OpenESQL の使用（GUID-B2350B0D）、OpenESQL のデータベース接続（GUID-CFEF4211）と JDBC のもの（GUID-0FF2CB36）、データベース ファイル ハンドラーの 2 ページ（GUID-40748F62、GUID-2B444A32）。後者の接続文字列は MFDBFH のもので、`EXEC SQL` のものではありません。
- **`tools/mf-manuals/rocket.js` でバンドル `visualcobolvs_ug_120` から `visual-cobol-12.0-en/` へ取得：** OpenESQL Preprocessor Options（lnp1742952472170）、DBMAN Use Case Scenarios（hib1742952472498）、Database Connections（nbj1742952474252）、ODBC の下のページ（ivi1742952477591、SQL Error Mapping rzl1742952189757 を含む）、COBOL Program Migration Support（xva1742952473999）、Database Management Systems（txg1742951277566）、および日付時刻、固定長文字列、カーソル、ストアド プロシージャ、データ型マッピング、既知の問題のページ。CONNECT（bcj1764777205979）、TARGETDB（qqt1742952490982）、データ型マッピング（uie1742952528511）はすでにありました。
- **バンドル `vcedmessages_rg_120` から `vcedmessages-12.0-en/` へ取得**（12.0 の OpenESQL Messages のページ npf1769159809345 が指すもの）：SQLSTATE Values（fne1742952527671）と SQLCODE Values（hqm1742952528237）。推測したバンドル名 10 個（`visualcobol_msgs_120` など）は 404 でした。名前は npf1769159809345 のリンクにありました。
- **`enterprisedevelopereclwin_ug_120` から `enterprise-developer-12.0-en/` へ取得：** HCOSS の DIALECT（tko1742951800123）と HCOPG の DIALECT（ogr1742952786371）、HCOSS（fic1742951274375）と HCOPG（yst1742952179873）の下のページ。
- **ドライバーのエラーの SQLCODE。** SQLSTATE のページは、`01` と `IM` 以外のすべてのクラスを -10000 としています。Server Express 5.1 WP2（rhesql16）、Visual COBOL 11.0（HRDBRHESQL16）、12.0 のメッセージ（fne1742952527671）です。SQLCODE のページは Visual COBOL 8.0 から「データベース提供の SQLCODE 値」と書きます（3.0 から 7.0 の HRDBRHESQL17 は値を挙げますがこの文はありません）。それでも ODBC のエラーに挙げる値は -10000 だけです。クラス `IM` の SQLCODE を挙げるページも、ODBC のネイティブ エラーが SQLCODE に入るとするページもありません。
- **Web**（2026-12-22）：「-10000」でメッセージのリファレンスを検索し、上の microfocus.com と docs.rocketsoftware.com のページ、および Rocket コミュニティのスレッドが見つかりました。スレッドはマニュアルではありません。
- **見つからなかったもの：** データベースを選ぶ指令やオプション。ダイアログのないときの `CONNECT WITH PROMPT` の動作。ODBC の診断情報の何が `SQLERRD(1)` と `SQLERRD(2)`（"SQL server error number"、"SQL server severity"：12.0 の iaf1742952518103、Server Express 5.1 WP2 の rhesql15）に入るか。`INIT` の失敗のときの SQLSTATE。`NOALLOWSERVERSELECT` で OpenESQL が認識する `SELECT`。Oracle、Db2、SQL Server 以外のデータベースでの OS 認証。
- **レビューで記した食い違いと欠け（2026-12-22）：** HRDBRHSQLO0G では `DB` が ODBC DSN ですが、GUID-CFEF4211 では `INIT` がデータ ソース名、`DB` がデータベースを指定します。11.0 の `WHERECURRENT` のページは HTML のコメントに「Windows 環境にのみ該当」とあり、表示されません。12.0 の hff1742952527287 にはありません。「Visual COBOL にはこのオプションがない」の根拠は、Visual COBOL 12.0 のオプションの一覧（iog1742952486558）に `DIALECT` がないことだけです。同じ日にこの 4 点を調べ直しました（下記）。

### 調べ直し：WITH NO PROMPT、INIT と DB、WHERECURRENT、DIALECT、文のプレフィックス

2026-12-22（T0131）に、不明な点を範囲を広げて（他のバージョン、他の言語、Web）調べるようにとのユーザーの依頼で調べました。

- **`WITH NO PROMPT`：どこにも説明がありません。`WITH PROMPT` はプラットフォームで違います。**
  - ローカルの `reference/micro-focus/`：Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0（`dbembe.htm`）と 5.1 WP2（`rhesql07.htm`）、Visual COBOL と Enterprise Developer 3.0 から 11.0 の英語と日本語（`HRDBRHESQL07`）、12.0（`bcj1764777205979`）の CONNECT のページ。どれも構文に `WITH [NO] PROMPT` があり、説明は `WITH PROMPT` だけです。日本語のページは同じ文の訳です。
  - Server Express 2.0 から 4.0 の `dbembe.htm`：「The WITH PROMPT option has no effect in a UNIX environment.」Server Express 5.1 WP2 ではこの注記がなくなりました。
  - `dbesql.htm` の Oracle OCI の下：Net Express 5.0、5.0 WS3、5.1 WP1、6.0 と Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2（日本語の `classic/dbesql.htm` も）、5.0、5.1 WP2 に「WITH PROMPT parameter on CONNECT statement (not available on UNIX)」。Net Express 4.0 は括弧のない「WITH PROMPT parameter on CONNECT statement」です（レビューで訂正、2026-12-22）。Net Express 3.0 と 3.1 にはこの一覧がありません。
  - ローカルに `NOPROMPT`、`SQL_DRIVER_`、`SQLDriverConnect` を含むページはありません。
  - docs.rocketsoftware.com の検索 API（`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`、2026-12-22 に見つけました。`/api/bundle` と `/api/bundles` は 404）：「CONNECT WITH NO PROMPT OpenESQL」「SQLDriverConnect」「NOPROMPT ODBC connection OpenESQL」で見つかったのは上の CONNECT のページと OpenESQL Assistant のページだけです。
  - bundle `netexpress_ug_51wrappack1_html` に `rhesql07.htm` はありません（404）。
  - Web（英語、日本語）：Microsoft の SQLDriverConnect のリファレンス、Db2 CLI、MariaDB Connector/ODBC が説明するのは ODBC の `SQL_DRIVER_NOPROMPT` で、OpenESQL ではありません。Rocket コミュニティのスレッド（2012、「sql error 19703 in connect command ...」）はサンプルで `CONNECT TO :svr USER :usr-pass WITH NO PROMPT` を使いますが、説明はありません。microfocus.com の `server-express/sx11/books/dbembe.htm` は 404、Visual COBOL 4.0 のページは opentext.com の 404 にリダイレクトされます。
  - Wayback Machine（`archive.org/wayback/available`、CDX）は 2026-12-22 に「Temporarily Offline」でした。
  - レビューで（2026-12-22）、`WITH PROMPT` のない書き方がプロンプトを出すかを調べ直しましたが答えはなく、文書では Cobaltite の決定として書きました：
    - `reference/micro-focus/` で `NO PROMPT`、`NOPROMPT`、「prompt(ed) for the connection, login, password or user」を grep：見つかったのは cbl2xml の `-noprompt`（Server Express 4.0 SP2 の `dixmls.htm`）と SQL ユーティリティーの終了確認（Server Express 5.0 の `rhsqup0h.htm`）だけです。
    - Net Express 3.0 と 3.1 の `dbesql.htm`、サンプル connect.app：「Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog.」どのテストがどの構文を使うかは書かれておらず、サンプルのソースは `reference/` にありません。
    - Visual COBOL 11.0 の日本語の HRDBRHESQL07 は `WITH PROMPT` の 1 文を訳しているだけで、それ以上はありません。
    - 検索 API：「WITH PROMPT CONNECT」で見つかったのは Server Express 5.1 WP2 の rhesql07 と Enterprise Developer 10.0 の CONNECT（cne1764778501751）だけ。「SQL_DRIVER_COMPLETE」「ODBC driver prompt connection dialog」「prompt connection details」は Rocket のほかの製品（Vertica、Cypress、SB/XA）のページでした。
    - Web 検索 `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL`：Visual COBOL 4.0 と Server Express 1.1、2.0 の CONNECT のページ、OpenESQL Assistant のページ HCOMDBSASSS022（現在のデータ ソースから「a CONNECT statement」を生成するとあるだけで、どの句かは書かれていません。`reference/` に Enterprise Developer 2.3 の日本語版があります）。microfocus.com の `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` は 301。
- **INIT と DB：オプションのページで解決。**
  - Net Express 3.0 の `dbesql.htm`（supportline nx30books の Wayback のコピー）、7.4 Database Connections：「the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option.」
  - `DB` が「The name of the data source to connect to」：Net Express 3.0、3.1、4.0 と Server Express 2.0 から 4.0 SP2 の `dbesql.htm`、Server Express 5.1 WP2 の `rhsqlo0g.htm`、Enterprise Developer 2.2 と 2.3 の日本語版の `HRDBRHSQLO0G`。「An ODBC DSN」：VC 11.0 の HRDBRHSQLO0G、12.0 の njx1742952484881。
  - `INIT` は名前を与えません：`INIT[={[PROT|P]}]`（12.0 の ibk1742952485065、8.0 の HRDBRHSQLO0P）。Db2 プリプロセッサーの `INIT`（pev1742952501134）とその `DB`（「the name of the database」、vlq1742952498715）は別のオプションです。
  - ibk1742952485065（11.0 も、3.0 から 11.0 の英語と日本語の HRDBRHSQLO0P も）の Comments が挙げる `INIT=S` と `INIT=X` は、この Db2 の `INIT` の値です：`INIT[={[PROT|P] | S | X}]`、共有モードと排他モード（11.0 と 12.0 の pev1742952501134、3.0、10.0、11.0 の日本語の HRDBRHDB2O10）。OpenESQL の構文にはどのバージョンにもありません：`INIT[={[PROT|P]}]`（ibk1742952485065、HRDBRHSQLO0P）、`[NO]INIT`（Server Express 4.0 SP2 の `dbesql.htm`、5.1 WP2 の `rhsqlo0p.htm`）。
  - 検索 API で「INIT - to identify the data source name」が見つかるのは概要のページ Database Connections だけです：Enterprise Developer 8.0（GUID-CFEF4211）、Visual COBOL 9.0（bxw1743705254836）、Enterprise Developer 10.0（qek1743377705641）と 12.0（nbj1742952474252）。
- **WHERECURRENT の「Windows のみ」：古い注記で、取り下げられています。**
  - `reference/micro-focus/` の GUID-DC52546D：注記は Visual COBOL 4.0 と Enterprise Developer 4.0（日本語）で表示されます。5.0、6.0、7.0、8.0、10.0、11.0 の日本語のページでは `<!-- -->` の中、9.0 の日本語のページと 5.0 から 8.0 の英語のページにはありません。検索 API では Enterprise Developer 8.0、Visual COBOL 9.0、Enterprise Developer 10.0 と 12.0 にあり、どれも注記はありません。
  - `visualcoboleclux_ug_120` と `enterprisedevelopereclux_ug_120`（Linux/UNIX の Eclipse 版 Visual COBOL と Enterprise Developer 12.0）の目次に `WHERECURRENT`（hff1742952527287）があります。`tools/mf-manuals/rocket.js` で `reference/micro-focus/visual-cobol-12.0-eclux-en/` に、そのマニュアルの CONNECT、DB、INIT、Database Connections とともに取得しました。
  - Linux/UNIX 版のマニュアルとして試した bundle 名：`visualcoboleclipseunix_ug_{90,100,110,120}`、`visualcobolunix_ug_120`、`enterprisedevelopereclunix_ug_120`、`visualcoboleclipselinux_ug_120`、`enterpriseserverunix_ug_120` は 404。`visualcoboleclux_ug_120` と `enterprisedevelopereclux_ug_120` は 200。検索 API には `visualcoboleclipseux_ug_90`、`_100`、`entdeveclipseux_ug_100` も出ます。
- **DIALECT：Enterprise Developer だけ。**
  - SQL コンパイラ指令オプションの一覧 iog1742952486558 は Visual COBOL と Enterprise Developer の 11.0、12.0 で同じページで、どちらにも `DIALECT` はありません。
  - Enterprise Developer 12.0 は `DIALECT` を「SQL Compiler Directive Options - HCOSS」（rtw1742951807493）と「- HCOPG」（aod1742952786018）の下に置きます。Visual COBOL 12.0 の Visual Studio 版（`visualcobolvs_ug_120`）と Linux/UNIX の Eclipse 版（`visualcoboleclux_ug_120`）の目次にはどちらもありません。Enterprise Developer 12.0 の Linux/UNIX 版には `DIALECT`（tko1742951800123）があります。
  - rme1742952214503（Enterprise Developer 12.0、Developer: My Application Uses DB2）：「Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server.」`enterprise-developer-12.0-en/` に取得しました。
  - Enterprise Developer 2.2 Update 1、2.2 Update 2、2.3（日本語、GUID-CC2FB14F）の既定値は `DIALECT=MAINFRAME`、12.0 は `DIALECT=NONE` です。
- **文のプレフィックス。**
  - omn1742951800388（HCOSS）：`[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]`。pul1742952785439（HCOPG）：`[MAINFRAME]`、`[NODIALECT]`。
  - yke1742951800539、Application Progression from DB2 to SQL Server、ステージ 4、`DIALECT` は `NONE`：「Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice.」
  - Visual COBOL に `NOPLAN` を含むページはありません（ローカルの grep、検索 API「NOPLAN statement prefix」で見つかるのは Enterprise Developer 7.0、10.0、12.0 だけ）。
  - omn1742951800388 と pul1742952785439 の Dependencies：「Statement prefixes must be used in conjunction with the DIALECT compiler directive option.」omn1742951800388 の `[NOPLAN]`：「not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time」。その Example 1 はバインド スクリプトと `ACCESS` のストアド プロシージャも挙げます。こうした文の結果がプレフィックスのない文とどう違うかを書いたページは見つかりませんでした（レビューで調査、2026-12-22：上のページ、tko1742951800123、yke1742951800539）。
  - HCOPG の `DIALECT` のページは `NONE` にプレフィックスを挙げず（ogr1742952786371）、qqt1742952490982 は「When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME」とします。`TARGETDB` が PostgreSQL のときの `NONE` に 2 つの `DIALECT` のページのどちらが当てはまるかを書いたページはありません。

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL：マルチバイト文字と桁、IRECLEN と ORECLEN

2026-12-22 に [input.md](../using/input/procobol-options.md#procobol-ireclen) のために調べました（台帳 T0139）。Pro\*COBOL が入力行の桁（12 から 72、73 から 80）と IRECLEN をバイトで数えるのか文字で数えるのかを述べた Oracle のページはなく、タブに触れたページもありません。Oracle が Pro\*COBOL の行について単位を示すところでは単位はバイトです。11.1 からガイドは Unicode のソースをサポートしません。ほかのマルチバイト文字セットについては何も書いていませんが、README の修正済みバグは Pro\*COBOL がそれらで使われていることを示しています（シフト・ベースの文字セット、半角かな）。

- **ページの内容。**
  - 11.1 から：「Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code.」（Programmer's Guide 11.1、B28428-03、4-30、「Unicode Support for Pro*COBOL」；11.2 から 23 も同じ；26、4.10、GUID-E8EED541；日本語版 26：「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」）。8.0.5 から 10.2 にはありません。
  - Pro\*COBOL 1.7.3/1.6.9 で修正されたバグ 265143：「Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns.」（8.0.5 に付く Pro\*COBOL 1.8.27 の README；10.1 の日本語 README、B56292-13 も同じ）。生成される行の話で、以後はバイトで区切られます。
  - Pro\*COBOL 1.8.27 と 8.0.5 で修正されたバグ 606918（10.1 の日本語 README にもあります）：「In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors.」文字の途中で改行しないようにしたもので、修正後の単位は書かれていません。
  - Pro\*COBOL 8.0.3 で修正されたバグ 495491：「Source lines longer than IRECLEN usually resulted in spurious errors.」、8.0.4 で修正されたバグ 547565：「Pro*COBOL would hang when IRECLEN was exceeded.」（Pro\*COBOL 8.0.5 の README）。修正後に長い行がどうなるかは書かれていません。
  - 8.1.6 で修正されたバグ 706465（10.1 の日本語 README）：オプション EOL_PADDING=FALSE で 72 桁目より後のコードを受け付け、そのとき IRECLEN をその行の長さより大きくする必要があります。単位はありません。
  - 11.1 の日本語 README（E05740-04、`reference/oracle/pro-cobol-11.1-readme-ja/`）の修正済みバグ：652497（8.1.5）、シフト・ベースのマルチバイト・キャラクタ・セットのアプリケーションに対して不正なコードを生成；616759（8.1.5）、識別子に英数字以外のマルチバイト・キャラクタがあると擬似的なエラー；750712（8.1.5）、マルチバイト・キャラクタを含むプログラムに無効なコードを生成；1885390（9.2.0）、日本語半角かな文字を含む SQL が最大のリテラルより長いと、その SQL を保持する充填文字の長さが正しく生成されない。どれも桁の単位は示していません。
  - IRECLEN と ORECLEN：どのリリースも「Specifies the record length of the input file」／「of the output file」で、単位はありません（26、GUID-251BA944 と GUID-0CB1B401；日本語版「入力ファイルのレコード長を指定します」）。「The IRECLEN and ORECLEN parameters do not have maximum values」（Administrator's Reference for Linux and UNIX 19、第 6 章、「Value of IRECLEN and ORECLEN parameters」）。
  - コーディング領域は「can be overridden by your compiler's rules」、また「The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.」（26、GUID-776F3ADD と GUID-B054DAC4）。
- **他製品、Pro\*C/C++ 9.2（A97269）の COMP_CHARSET：**「It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)」；「in the second byte of a double-byte character」の円記号（バックスラッシュ）をエスケープする；「The need for this feature is common when developing in a Shift-JIS environment」；「This option has no effect when NLS_LANG is set to a single-byte character set.」このオプションは生成される C コードについてのものです。Oracle のプリコンパイラがソースを NLS_LANG の文字セットのバイトとして読むというのはここからの推論で、ページの文ではありません。Pro\*COBOL にはこのようなページはありません。
- **調べて見つからなかったもの。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（`reference/oracle/` の PDF）、11.1 から 26 の日本語 HTML、10.1 と 10.2 の日本語 PDF：IRECLEN、ORECLEN、multibyte、multi-byte、NLS、NCHAR、PIC N、DBCS、column、character set、tab。マルチバイトのページはホスト変数（NLS_LOCAL、PIC N と PIC G、空白埋め）の話で、行の話ではありません。
  - Pro\*COBOL Supplement 1.8（A42524-1）と Programmer's Guide to the Oracle Precompilers 1.8（A42525-1）：同じ。1.8 のガイドの CHAR と VARCHAR2 の幅「in bytes, not characters」はデータベースの列のことです。
  - Release Notes 12.1 から 23、Getting Started for Windows 8.1.6 から 10.2（10.1 の日本語版を含む）：サンプルのバッチ・ファイルの `ireclen=132` だけ。
  - Globalization Support Guide 19 の「Programming with Unicode」（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html）と `reference/oracle/dl-nls/`：プリコンパイラのソースについては何もありません。
  - 2026-12-22 の英語と日本語の Web 検索（Pro\*COBOL IRECLEN multibyte；全角 72桁 バイト；IRECLEN 漢字 シフトJIS）：上のページと、他社のコンパイラのマニュアルだけ。
  - Pro\*C/C++ 19 のガイドの PDF（https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf）とその globalization のページ：空の応答と 404。
  - docs.oracle.com の 10.1、10.2、11.2 の英語 README（`readmes.112/e41331`、`readmes.102/b14227`、`readmes.101/b12813`）：404。Wayback Machine にもありません。
- **ページの場所。** 1.8.27 と 8.0.5 の README は Brookhaven にある Oracle 8.0.5 ドキュメントのミラー（https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm と w28.htm）、10.1 の日本語 README は https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm と https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm、Pro\*C/C++ 9.2 は https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm、UNIX のリファレンスは https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html から読みました。
- **Cobaltite にとっての意味。**
  - UTF-8 として読み、ASCII 以外の文字を含むソースは、桁がどうであれ 11.1 から 26 のサポート外です。そこで UTF-8 のバイトを数えることには、どのページの根拠もありません。
  - Shift_JIS、EUC などのマルチバイト文字セット（`--encoding`）のソースを拒否するページはなく、README はそれらが使われていることを示しています（652497、1885390）。Oracle が Pro\*COBOL の行について示す単位はバイト（265143）で、推論では Pro\*C はソースを NLS_LANG の文字セットのバイトとして読み、ガイドは行の形式をコンパイラに任せています。入力の桁と IRECLEN については間接的で、直接そう書いたページはありません。
  - タブ：どのリリースのページにもありません。

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL：ブロック内の領域の境目、タブ、COPY とホスト変数名、WHENEVER DO PERFORM

2026-12-22 に確認（台帳 T0189、T0194 で反映）。EXEC SQL のブロックで A 領域が関係するのは、EXEC キーワードの始まる位置だけです（PCB-00403）。コメント行と SQL のコメントは、7 桁目より後のどの領域の境目にも左右されません。Pro\*COBOL は COPY を解析しません。DO PERFORM の飛び先がなければ COBOL コンパイラが報告します（COBCH0348）。タブを何桁と数えるかを書いたページはありません。Cobaltite の扱いは [input.md](../using/input/procobol-options.md#procobol-block-area-ends) にあります。

- **見つかったもの。**
  - Pro\*COBOL 26：GUID-776F3ADD、GUID-EA15DD4C、GUID-11119814、GUID-0499C071、GUID-1F3428EE、GUID-3B5CE55B、GUID-97E271FE、GUID-CA276F71、GUID-0B66770E（`reference/oracle/pro-cobol-26-programmers-guide-ja/`）。
  - Pro\*COBOL 19c E96466-02：2-9/2-10、2-12、2-17 から 2-19、4-18、8-14 から 8-17、14-6。
  - Database Error Messages 9.2 A96525-01、pp. 43-9 と 43-19、11.2 E17766-03、p. 108-15：PCB-00223、PCB-00224、PCB-00403。8.0.5 と 10.2 にもあります。
  - Visual COBOL/ED Messages 12.0、COBCH0348（ovb1742952362934、docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/ から取得）。
  - SE 4.0 SP2 classic/emsynt.htm と utcsin.htm、Object COBOL Developer Suite 4.2 cyadir.htm（CHANGE-MESSAGE）。
  - Visual COBOL 12.0 for VS cpe1742952510998（CP）。
- **探したが見つからなかったもの。**
  - Programmer's Guide 8.0.5、8.1.5、9.2、10.2、11.1、11.2、12.1、12.2、18、19、21、23、26（`reference/oracle/` の PDF のテキスト）：tab、tab stop、2.2.4 以外の area A/B、PCB-。タブについても、領域の境目のマルチバイト文字についても記述はありません。
  - Database Error Messages 12.1、12.2、18、19、21：PCB の章がありません（PCB-00403 は 0 件）。
  - docs.oracle.com/en/error-help/db/pcb-00403/、pcb-00224、pcb-00223：404。ora-01403 は 200 を返すので、PCB のコードがないだけです。
  - Visual COBOL 12.0 for VS の COBSQL のページ（`reference/micro-focus/visual-cobol-12.0-en/` の 13 ページ）：タブの規則はありません。
  - MF のメッセージ一覧：0348 の重大度はありません。
  - 2026-12-22 の Web 検索："Pro*COBOL precompiler tab character source line column" は HP/Compaq COBOL のタブ位置、Actian Ingres ESQL、Sun f77 のタブ形式、MF の 73 から 80 桁目だけでした。"Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" は IBM のページだけでした。"Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" は手元の Oracle のガイドだけでした。
- **生成コードがホスト変数をどう書くか（2026-12-22 追記）。** Pro\*COBOL はホスト変数を `CALL "SQLADR" USING <item> IN <group> ...` として渡し、解析した宣言の集団項目で修飾します。
  - バグ 634854（8.0.4/8.0.5 で修正。11.1 の日本語 README、E05740-04、`reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`；10.1 の日本語 README、ch09.htm）：MODE=ANSI で宣言節が `01 EMP-REC-VARS. 10 EMP-REC.` の下から始まるとき、修正後は `EMP-NAME-LEN IN EMP-NAME` で、宣言節の外の集団項目は入りません。
  - バグ 693570（同じ README）：`01 EMP-REC` に FILLER の集団項目があると `TEST-NUMBER IN EMP-NUMBER IN EMP-REC` が生成され、コンパイルエラーになりました。
  - バグ 631374（8.0.5 の README、`reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`；11.1 の日本語 README）：`01 EMPNAME. 49 EMPNAME-LEN` が `EMPNAME-LEN` と生成されていたのを `EMPNAME-LEN IN EMPNAME` に修正。
  - コンパイラ側：「The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name」（Object COBOL 4.1 LR 2.6.5.1、lrclan.htm；Enterprise Developer 2.1、HRLHLHCLANU045F001；Net Express 5.1 WP1 lhclan.htm）。
  - 推論で、明記はありません：01 レベルのホスト変数は修飾なしで生成される。COPY の登録集の集団項目は修飾の連なりに入らない（GUID-0499C071）。
  - 探したが見つからなかったもの：Programmer's Guide 8.0.5 から 26（生成コードの SQLADR、"generated code"、SQ0001、SQLCTX、qualif、IN/OF。26 の 5.8.1.1 の SQ0001 FILLER リテラルと WHENEVER STOP の注記だけ）；Pro\*COBOL Supplement 1.8 ch1.htm（SQL 側の `:GROUP.ITEM` は完全修飾、8.0.5 から削除）；Getting Started for Windows 10.1 と 10.2；Database Error Messages 9.2 と 11.2（PCB-00223/00224 は COBOL の有効範囲に触れない）；2026-12-22 の Web 検索 "CALL "SQLADR" USING" "IN" Pro*COBOL generated code（Oracle のガイド A58232 ch04、A96109 とそのミラーだけ）。Oracle support はログインが必要で、試していません。

<a id="procobol-tab-in-sql-text"></a>

## Pro\*COBOL：EXEC SQL の行のタブ、USQ052（T0405、T0408、2026-12-25）

Pro\*COBOL がタブをどう数えるかを書いた Oracle のページはありません。ガイドは入力行の書式を COBOL コンパイラに委ねているため、ブロックの行のタブは点 `USQ052`（[マニュアルが定めない動作](../unspecified-behaviour.md#exec-sql-の点)）です。既定では拒否し、`unguaranteed` ではコンパイラのタブ位置で行を読みます。Cobaltite が知っているのは Micro Focus のタブ位置（SOURCETABSTOP）だけです。

- **コンパイラへの委任。**
  - Coding Areas：「These guidelines for source code format can be overridden by your compiler's rules.」…「Consult your COBOL compiler documentation for your own platform to determine the actual acceptable formats for COBOL statements.」（26、2.2.4、GUID-776F3ADD；19c E96466、2.2.4、p. 2-9/2-10）。
  - FORMAT：「The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.」（26、14.8.19、GUID-B054DAC4；19c、p. 14-20；日本語版 26 も同じ）。8.0.5（p. 7-21）はシステム固有の Oracle マニュアルだけを挙げます。
  - システム固有のマニュアル Database Administrator's Reference 19c for Linux and UNIX、6.4.5 FORMAT Precompiler Option（GUID-455A7B49-DAE8-4C10-9AE6-FEDC578E0F1E）：TERMINAL は 1 から 6 桁目を落とします。タブについては何もありません。
- **コンパイラの側。** Micro Focus の SOURCETABSTOP、既定で 8 桁ごと（HRCDRHCDIRCE）、バイトで数えます（◐、[micro-focus.md](micro-focus.md#mf-tab-stops-in-bytes)）。
  - COBSQL のみ：「COBSQL supports only a SOURCETABSTOP value of 8」（CSQL-I-049；Visual COBOL 9.0 ja GUID-B8B69057-9E0A-4AFF-A4B6-D40298210748、9.0 en adh1743705326097、ED 12.0 en aqq1742952538749）。9.0 から現れ、Cobaltite が拒否する COBSQL についてのもので、procob 単体のことではなく、誰がタブを展開するかも書いていません。
- **検索して見つからなかったもの（2026-12-25、台帳 T0405）。**
  - `reference/oracle`：Programmer's Guide 8.0.5、10.2、11.1、11.2、12.1、12.2、19、23、26（tab、tabs、white space、input lines）；日本語版 HTML 11.1 から 26 と PDF 10.1、10.2（タブ）；Getting Started for Windows 8.1.6 から 10.2；Release Notes 12.1 から 23；Precompilers 1.8 のガイドと Pro\*COBOL 1.8 の補足；8.0.5、10.1 ja、11.1 ja の README；Error Messages 11.2（PCB-00403 のほかにタブや桁の PCB メッセージはない）；procobol-samples（タブのバイトはない）。
  - Web：docs.oracle.com の Database Administrator's Reference 19c 第 6 章（タブはない）；"Pro*COBOL" "tab characters" の検索（HP COBOL、RM/COBOL、ACUCOBOL、Actian だけ）と procob とタブ、PCB-00400、PCB-00401 の検索（CSQL-I-049 だけ。Rocket コミュニティ KM000011842、要ログイン）。
  - `reference/micro-focus`：CSQL-I-049 は Visual COBOL と Enterprise Developer 9.0 から 12.0 だけ。ED 2.3 から 8.0 ja、VC 3.0、5.0、8.0 ja にはなく、VC 2.3 ja と 2.3 Update 2 ja には CSQL のページがありません。
  - 台帳 T0412（2026-12-25）：Micro Focus のコンパイラのページと、Pro\*COBOL を Micro Focus と使うページを改めて検索：タブについては何もありません。

<a id="tsql"></a>

## T-SQL：COBOL が OpenESQL を通して呼ぶストアド プロシージャ

2026-12-22 に [T-SQL インタープリター](../using/input/interpreters.md#t-sql-インタープリター) のために調べました（台帳 T0068）。まだ何も実装していません。OpenESQL のプログラムが T-SQL に触れるのは、ストアド プロシージャの `CALL` か `EXECSP` だけです。単独で呼ぶか、カーソルの問い合わせとして呼びます。返ってくるのは出力パラメーター、戻り状態、結果セット、メッセージです。インタープリターはそのプロシージャの本体を実行し、PL/SQL インタープリターと同じく、中の SQL 文をデータベースか回答に渡します。対象は SQL Server 2017、2019、2022、2025 です。Microsoft Learn の Transact-SQL リファレンスの版であり、Visual COBOL 12.0 の OpenESQL がテストされた版です。

- **OpenESQL が呼ぶもの**（Visual COBOL 12.0、`reference/micro-focus/visual-cobol-12.0-en/`）：
  - `CALL` 形式 1：`[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`。パラメーターはリテラル、DECLARE CURSOR（"only with Oracle 8 or later"）、または `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]` で、INPUT が "(default)" です。`result_hvar` は "A host variable to receive the procedure or function result" です（iaq1742951816041）。
  - `CALL` 形式 2、`CALL function_name (parm_list) INTO :result_hvar` は "A *ProCOBOL database function" 用で（iaq1742951816041）、SQL Server 用ではありません。
  - `EXECSP` は "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server" です。パラメーターはリテラルか `[keyword =] :param_hvar [OUT | OUTPUT]` で、`WITH RECOMPILE` は "Is ignored and has no effect" です（gmc1742952483983）。
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement"。その後 OPEN と FETCH をします。SQLCODE 100 の後、`GET NEXT RESULT SET` は "makes the next result set available" で、"If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000" です（qez1742952484255）。次の結果セットがあるときに 0 を返すことは暗に示されているだけで、ページにも例にも書かれていません（yiw1742952217328、qez1742952484255）。DECLARE CURSOR は "A valid stored procedure call which returns a result set" を取ります（vrs1742952484075）。
  - 配列："The stored procedure "sees" one call for each "row" of parameters"（yiw1742952217328）。
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。Net Express 3.0（dbesql.htm、7.12、1998）にも同じ一覧があり、"Return a result" と "Currently OpenESQL supports only a single result set" があります。
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025"（txg1742951277566）。
  - COBOL で書いた SQL CLR ストアド プロシージャ（SPDISPLAY、SQLCLRTRANS など yiw1742952217328 の下のページ）は SQL Server の中の .NET で動きます。T-SQL ではないので対象外です。
- **SQL Server が返すもの**（Microsoft Learn、2026-12-22 に `reference/microsoft/sql-server-tsql/` に取得、`sources.tsv` を参照。ページ ID は URL の中のページ名）：
  - "SQL Server stored procedures have four mechanisms used to return data"：SELECT ごとの結果セット、出力パラメーター、カーソルの出力パラメーター、"an integer return code" です。"Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications"（processing-stored-procedure-results、SQL Server Native Client、moniker は 2017 と 2019）。
  - RETURN："Stored procedures can return an integer value to a calling procedure or an application"。"If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned"（return-transact-sql）。この警告が OpenESQL のプログラムにどの SQLSTATE や SQLCODE をもたらすかを示すページはないため、インタープリターは拒否します（下の拒否するものを参照）。
  - メッセージ："PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000."（processing-statements-that-generate-messages、SQL Server Native Client）。OpenESQL の SQLSTATE のページ（fne1742952527671）と合わせると、PRINT は SQLCODE 1、重大度 11 以上の RAISERROR は SQLCODE -10000 です。
  - THROW："When THROW is used to initiate the exception, the severity is always set to 16"。番号は 50,000 から 2,147,483,647 です（throw-transact-sql）。テキストを渡した RAISERROR はエラー 50000 を起こし、"Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated" です（raiserror-transact-sql）。
  - TRY...CATCH は "catches all execution errors that have a severity higher than 10 that don't close the database connection" ですが、同じレベルのコンパイル エラーと名前解決のエラーは捕まえません。"Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER、ERROR_SEVERITY、ERROR_STATE、ERROR_PROCEDURE、ERROR_LINE、ERROR_MESSAGE がエラーを返します（try-catch-transact-sql）。
  - データベースが実行した文のエラーには、ドライバーが番号（SQL_DIAG_NATIVE）と SQL_DIAG_SS_SEVERITY、SQL_DIAG_SS_MSGSTATE、SQL_DIAG_SS_PROCNAME、SQL_DIAG_SS_LINE を返します（SQL Server Native Client の sqlgetdiagfield）。これが ERROR_* の返すものです。
  - 2022 と 2025 についての推論：出力パラメーターが最後に返ること、PRINT（01000）、RAISERROR（42000）、診断フィールドについての上のページは SQL Server Native Client のページで、版の指定は 2017 と 2019 だけです。OpenESQL は 2022 と 2025 でもテストされていますが（txg1742951277566）、この二つの版についてこれらの規則を述べたページは見つかりませんでした。そこでも成り立つというのは推論です。
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table."（create-table-transact-sql）。
  - `SELECT @v = ...`："If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value."（select-local-variable-transact-sql）。
  - EXECUTE："Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"。"A parameter isn't part of a transaction"。DEFAULT はパラメーターの既定値を渡し、既定値がなければエラーです（execute-transact-sql）。
- **版。**
  - Learn の Transact-SQL リファレンスのページには moniker sql-server-2017、sql-server-ver15（2019）、sql-server-ver16（2022）、sql-server-ver17（2025）があり、新しい要素には "Applies to" の行があります。
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation"、"SQL Server 2014 (12.x) Transact-SQL content is only available offline"（previous-versions-sql-server）。読んだページには SQL Server 2016 の moniker がありません。
  - 各版で加わったもの。その版の "What's new" のページから：

| 版（`kind`） | Learn moniker | 加わった言語要素（ページの記載どおり） |
| --- | --- | --- |
| 2017（`"sqlserver:2017"`） | sql-server-2017 | CONCAT_WS、TRANSLATE、TRIM、STRING_AGG の WITHIN GROUP。グラフ テーブルと MATCH |
| 2019（`"sqlserver:2019"`） | sql-server-ver15 | APPROX_COUNT_DISTINCT。UTF-8 の照合順序。スカラー UDF のインライン化（結果は変わらない） |
| 2022（`"sqlserver:2022"`） | sql-server-ver16 | WINDOW 句、IS [NOT] DISTINCT FROM、DATE_BUCKET、GENERATE_SERIES、FIRST_VALUE と LAST_VALUE の IGNORE/RESPECT NULLS、ISJSON、JSON_PATH_EXISTS、JSON_OBJECT、JSON_ARRAY、APPROX_PERCENTILE_CONT と _DISC、GREATEST、LEAST、DATETRUNC、LEFT_SHIFT、RIGHT_SHIFT、BIT_COUNT、GET_BIT、SET_BIT。既存の関数の新しい引数：STRING_SPLIT の `enable_ordinal`、LTRIM と RTRIM の characters、TRIM の LEADING、TRAILING、BOTH |
| 2025（`"sqlserver:2025"`） | sql-server-ver17 | REGEXP_LIKE、_REPLACE、_SUBSTR、_INSTR、_COUNT、_MATCHES、_SPLIT_TO_TABLE。JSON_OBJECTAGG、JSON_ARRAYAGG、json 型。長さなしの SUBSTRING。DATEADD の bigint。UNISTR、PRODUCT、CURRENT_DATE、EDIT_DISTANCE、EDIT_DISTANCE_SIMILARITY、JARO_WINKLER_DISTANCE と _SIMILARITY、BASE64_ENCODE と _DECODE、`\|\|`。vector 型と関数 |

2022 のページは STRING_SPLIT、LTRIM、RTRIM、TRIM を新機能に挙げていますが、関数そのものはそれ以前からあります（TRIM は 2017 の行）。それぞれのリファレンスのページが "SQL Server 2022 (16.x) and later" としているのは新しい引数だけです（string-split-transact-sql、ltrim-transact-sql、rtrim-transact-sql、trim-transact-sql、2026-12-22 に取得）。版による制限が拒否するのはこれらの引数で、関数ではありません。

- **設計への収まり方**（提案。[input.md](../using/input/interpreters.md#t-sql-インタープリター) のとおり）：
  - 独自の crate `crates/cobaltite-tsql` で、Transact-SQL リファレンスと SQL Server のエラーに従います。`cobaltite-plsql` のモードではありません。埋め込み SQL の枠組み（ホスト変数、SQLCA、回答）は共有します。
  - `[database] tsql = "database" | "interpreter" | "mock"`。`plsql` と同じです。[ODBC を通したデータベース](../using/input/openesql.md#odbc-を通したデータベース) が名前を後回しにしているキーです。`"interpreter"` には `kind = "sqlserver:V"` が要り、V は 2017、2019、2022、2025 のどれかです。それ以外の V、または V なしは、一覧を添えて拒否します。
  - 本体の出どころ：プログラムが `EXEC SQL` で実行する `CREATE PROCEDURE`（PL/SQL と同じくセッションに保持）と、記述ファイルに挙げた T-SQL のファイル（新しいキー `[database] procedures`）です。どちらにもないプロシージャの `CALL` は、`connect` があればデータベースに渡し、なければ拒否します。
  - 本体の SQL 文（SELECT、INSERT、UPDATE、DELETE、MERGE、CREATE TABLE #t、トランザクション）は、`connect` があればデータベースに、なければ回答に渡し、ローカル変数はパラメーターにします。自前の SQL エンジンはありません。
  - インタープリターは上のページの規則を守ります。戻り状態（NULL の RETURN は拒否、下記）、出力パラメーターは最後の結果セットの後、SELECT の結果セットは順に、PRINT と RAISERROR は SQLSTATE 付きの診断として、TRY...CATCH は重大度で、`SELECT @v` は最後の行を保持、一時テーブルはそのプロシージャの終わりに削除、32 レベルです。
  - インデクサーには、COBOL プログラムの先にあるプロシージャの制御フローとデータ フローも渡せます（優先度 1）。データベースがあってもなくても同じです。
- **各結論を固定するテスト**（名前は実装タスクが決めます。各テストはページを名指しします）：
  - `:RC = CALL P(:A IN, :B OUT)` は戻り状態を RC に、出力を B に入れる（iaq1742951816041、return-transact-sql）。
  - `EXECSP P :A, :B OUT` も同じ。`WITH RECOMPILE` は何も変えない（gmc1742952483983）。
  - NULL の `RETURN` は拒否され、メッセージは return-transact-sql と欠けている SQLSTATE を名指しする。
  - `DECLARE C CURSOR FOR CALL P` で、プロシージャに SELECT が二つ：FETCH が 100 まで、`GET NEXT RESULT SET` が 0（暗示、上記を参照）、その後 100 と `02000`（yiw1742952217328、qez1742952484255）。
  - PRINT と重大度 10 の RAISERROR：SQLSTATE 01000、SQLCODE 1。重大度 16 の RAISERROR：42000、SQLCODE -10000、エラー 50000（processing-statements-that-generate-messages、fne1742952527671、raiserror-transact-sql）。
  - BEGIN TRY の中のエラーは ERROR_NUMBER と ERROR_MESSAGE を持って CATCH ブロックへ行く。エラーを起こし直さない CATCH ならプログラムは SQLCODE 0（try-catch-transact-sql）。
  - 複数行に対する `SELECT @v = col` は最後の値、0 行なら元の値を保つ（select-local-variable-transact-sql）。
  - プロシージャで作った `#t` は戻った後にはなく、入れ子のプロシージャからは見える（create-table-transact-sql）。
  - 33 段目の入れ子の EXECUTE は失敗する（execute-transact-sql）。
  - `"sqlserver:2019"` で 2022 の関数、`"sqlserver:2022"` で 2025 の関数を使うと拒否。`"sqlserver:2019"` での STRING_SPLIT の `enable_ordinal` も拒否し、それなしの STRING_SPLIT は実行する（各 what's new のページ、string-split-transact-sql）。
  - `tsql = "interpreter"` で、版なしの `kind = "sqlserver"` や `"sqlserver:2016"` は版の一覧を添えて拒否（previous-versions-sql-server、txg1742951277566）。
  - 同じプログラムを `tsql = "database"` で SQL Server に対して動かした場合とインタープリターで動かした場合で、SQLCA、ホスト変数、結果セットが同じになる。
- **最初から拒否するものと理由：**
  - NULL の RETURN：SQL Server は警告とともに 0 を返しますが（return-transact-sql）、その警告がプログラムにどの SQLSTATE や SQLCODE をもたらすか、OpenESQL がそもそも報告するかを示すページはありません。
  - カーソルの出力パラメーター："cannot be called by ODBC applications"（processing-stored-procedure-results）。
  - `DECLARE CURSOR` で呼んだプロシージャの出力ホスト変数：SQL Server は最後の結果セットの後にしか送らず、OpenESQL がいつホスト変数に入れるかを書いたページがありません（yiw1742952217328 の SQL CLR の注意は SQL CLR だけのものです）。
  - THROW の後の SQLSTATE と、インタープリター自身が起こすエラー（ゼロ除算、変換）の後の SQLSTATE：ドライバーがそれらに返す SQLSTATE を示すページがありません。SQLCODE は -10000 です。重大度が 10 より大きいので、クラスは 01 でも IM でもないからです（fne1742952527671）。PRINT と RAISERROR の SQLSTATE はわかっています（上）。
  - データベースなしでインタープリターが起こしたエラーの後の `SQLERRMC` と `MFSQLMESSAGETEXT`：テキストはドライバーが前に付けるもので始まり、それは例でしか見えません。
  - 重大度 20 から 25 の RAISERROR：接続を閉じます。
  - データベースなしでのテキストの比較と並べ替え（バイナリの照合順序を除く）：結果はデータベースの照合順序で決まり、インタープリターには自前の照合順序がありません。
  - テーブル変数、T-SQL のカーソル（本体の中の DECLARE CURSOR）、データベースなしの動的 SQL（文字列の EXEC、sp_executesql）、SQL CLR プロシージャ：後のユニットで扱い、それまでは拒否します。
  - CALL 形式 2（`INTO`）：Pro\*COBOL の関数で、SQL Server のものではありません（iaq1742951816041）。
- **探して見つからなかったもの。**
  - Visual COBOL 12.0 のストアド プロシージャ、CALL、EXECSP、DECLARE CURSOR、GET NEXT RESULT SET、SQLCA、SQLSTATE と SQLCODE の値のページ：カーソルの CALL の出力パラメーターがいつホスト変数に届くかも、CALL の後に OpenESQL が SQLERRD(3) に何を入れるかも、どのページにもありません。
  - Microsoft Learn：SQL Server のエラー番号から ODBC Driver 17 または 18 for SQL Server の SQLSTATE への対応表は見つかりませんでした。メッセージのページは SQL Server Native Client のページで（moniker は 2017 と 2019 だけ）、Native Client は SQL Server 2022 から削除されています（"What's new in SQL Server 2022"、Platform）。ODBC Driver for SQL Server が別の SQLSTATE を返すと書いたページもありません。
  - SQL Server 2014 以前のアーカイブされた T-SQL リファレンス：オフラインでのみ入手できます（previous-versions-sql-server）。Visual COBOL 12.0 はそれらの版でテストされていないので、ダウンロードしていません。
  - プログラム：このリポジトリのコーパスには、`EXECSP`、`BEGIN TRY`、`RAISERROR` を含む OpenESQL のプログラムがありません（`*.cbl`、`*.cob`、`*.sql`、`*.toml` の `grep`、2026-12-22）。プログラムが実際に使う要素は測っていません。上の範囲はタスクの説明とページに基づきます。

<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL：Oracle での COMP、COMP-4、BINARY の項目

**2026-12-22 に調査（台帳 T0185）。** 2 進項目の COMP-5 への変換を実装できるほど正確に書いたページはありません。どの項目、どの節を、どのプログラムが変換するかでページの記述が食い違っています。ただしどれも USAGE COMP、COMP-4、BINARY に限っているので、COBSQL のプログラムの拒否はそうした項目を持つプログラムに狭められます。結論：[compatibility.md](../dialects/compatibility/README.md#cobsql-comp-items)。

- **読んだもの、ローカルの `reference/`**（すべて既存、ダウンロードなし）：
  - MAKESYN、fcx1742952535182（Enterprise Developer 11.0 と 12.0、英語）と HRDBRHCSQL09（Visual COBOL 3.0、英語）：MAKESYN では Declare Section の COMP と COMP-4、MAKESYN も NOMAKESYN もないときは「all variables in Working-Storage defined as COMP or COMP-4」が COMP-5 になる。「Default: None」。
  - KEEPCOMP、vue1742952535100（Enterprise Developer 11.0）と GUID-180AA399（Visual COBOL 3.0）：「Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified」。MAKESYN より優先。
  - Migration and Development、wsr1742952511382（Visual COBOL 12.0）：DECLARE_SECTION=NO では「Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5」。DECLARE_SECTION=YES、MODE=ANSI、または COMP5=NO と MAKESYN で Declare Section に限られる。x86 では NOMAKESYN による COMP のホスト変数は「incompatible with the native byte order expected by Oracle」。
  - Oracle Considerations、znh1742952511316（Visual COBOL 12.0）：BINARY のホスト変数は COMP として扱われ、「converted to COMP-5 when the Pro*Cobol comp5=yes option is used」。
  - PREPROCESS(cobsql)、qfm1742952511753（Enterprise Developer 12.0）：END-C と ENDP の間に `comp5=yes` を書く例だけで、COBSQL が Pro\*COBOL にどの COMP5 の値を渡すかの記述はない。
  - Server Express 4.0 SP2 の `dbcsql.htm`（と `classic/dbcsql.htm`）：MAKESYN は「Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5」だが、同じページに「Default: NOMAKESYN」。sqlca.cob、oraca.cob、sqlda.cob は COMP の項目を持ち、comp5=yes では MAKESYN が SQLCA を変換する。トラブルシューティングの「COMP/COMP-5 Conflicts」はベンダーの文書を見よとだけ言う。
  - Net Express 3.0 から 5.0、Server Express 2.0 と 5.1 の `dbcsql.htm`：「if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5」。節の指定はない。
  - Object COBOL 4.1 の `fhorac.htm`（Oracle 7）：「If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly.」 後のマニュアルは逆のことを言っており、そちらが優先する。
  - Pro\*COBOL Getting Started for Windows 10.2（A96113-04、2-2）：COMP-5=yes は「All COMP data items (if they are potential host variables)」を変換し、COMP-5=no は「ignores COMP-5 host variables」、「Precompiled files generally do not run on Intel platforms」。回避策は `MAKESYN "COMP-5" = "COMP"`。
  - Pro\*COBOL Developer's Guide 26ai（G44201-03）、F.1：COBSQL では「The MAKEYSYN directive is provided automatically」。F.1.2：「MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)」、そのため `MAKESYN "COMP-5" = "COMP"`。
- **どれにも書かれていないこと：** 変換が Linkage、File、Local-Storage Section と Pro\*COBOL が開かないコピーファイルに及ぶか。COBSQL と Pro\*COBOL のどちらが変換するか。指定がないとき COBSQL がどの COMP5 の値を渡すか。Server Express 4.0 SP2 のページの二つの既定値のどちらが正しいか。COMP-5、COMP-X やほかの用途を変換するページはない。
- **探して見つからなかったもの：** `reference/micro-focus/` 全体（Enterprise Developer 2.1 から 12.0、Net Express 3.0 から 5.1、Object COBOL 4.1、Server Express 2.0）で `comp5=yes`：上のページとその写しだけ。`reference/` に Server Express 4.0 SP2 のページがあるので、amc.rocketsoftware.co.jp のミラーは不要だった。

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL：第 14 章のオプション、CWH_SQL99、PREFETCH の範囲、PREPROCESS(cobsql) とほかの場所の両方にあるオプション

2026-12-22 に [input.md](../using/input/procobol-options.md#procobol-のオプション) のために調べました（台帳 T0201、T0203、T0202）。ガイドは `reference/oracle` の Programmer's Guide 8.0.5 から 23 と Developer's Guide 26（G44201-03）で、pdftotext で読みました。

- **第 14 章のオプション。** 各ガイドの Table 14-2 と、26 の 14.8.1 から 14.8.60 のページ。表にある名前はすべて `cobaltite_rules::oracle`（`OPTIONS`）で決めています。どの表にもほかの名前はありません。26 の 14.3（10.2 の 14-3、8.0.5 も同じ）は「unless the abbreviation is ambiguous」で名前の省略を認め、YES か NO をとるオプションには TRUE か FALSE、1 か 0 も認めます。この文は調べたすべてのガイドにあります（8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26 の `pdftotext`、Precompilers 1.8 の `ch06.htm`）。欠けているリリースはありません（2026-12-22）。各オプションのリリースは、その構文が最初に載るガイドです。CHARSET_PICX と CHARSET_PICN は 10.2、DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE は 11.1、CWH_SQL99 は 11.2、PLAN_ のオプションは 12.1 です。
- **調べたが見つからなかったもの。** HOST=COB74 が「COB74 refers to the 1974 version」のほかに何を変えるか（26、14.8.21。8.0.5 から 26 のどこにもない）。PREFETCH のオプションのページにある最大値（どのガイドにもない）。DBMS=NATIVE で MODE=ORACLE のときのホスト表の切り捨て、26 の 7.4.6 以外（ない）。
- **CWH_SQL99。** 11.2 から 26 にだけあります。11.2 What's New xxvii（「By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior」）、Table 14-2 と E-18 DECLARE CURSOR、26 の Table 14-2 と E.14 です。オプションのページはどのガイドにもなく、Table 14-2 にアスタリスクはなく、E-18 は「command-line option」と呼びます。11.1 以前にはありません。
- **PREFETCH。** 8.0.5 にはなく、8.1.3 で加わりました（9.2、xli；8.1.5、A-2）。8.1.5 から 10.2 では第 5 章に 0 から 9999 とする節が 1 つです（8.1.5、5-20；9.2、5-18；10.2、5-13）。11.1 以降はスクロール可能カーソルの下に 0 から 65535 とする 2 つ目の節があり（11.1、5-16；26、5.6.3）、1 つ目の節（11.1、5-13；26、5.5.9）と並びます。日本語の 11.1（pco05sql.htm）と 26（LNPCB370、LNPCB378）も同じ組です。オプションのページはどのガイドでも範囲を示しません（8.1.5、14-36；10.2、14-26；11.1、14-29；26、14.8.50）。Pro\*C/C++ 9.2（pc_10opt.htm）は 0 から 65535 としますが、別の製品です。
- **PREPROCESS(cobsql) とほかの場所の両方にあるオプション。** Enterprise Developer 11.0 の qfm1742952511753 と「cobsql」を含むページ（55 ページ）、1 か所に置くよう勧めるだけの Visual COBOL 12.0 の vpw1742952351254、COBSQL 自身の読む順序を定める Server Express 4.0 SP2（日本語）、Net Express 5.0、Server Express 5.1 の dbcsql.htm、レベルの順序を定める Pro\*COBOL 26 の 14.3.1、ウェブ検索 1 回（Visual COBOL 4.0 から 7.0 と Enterprise Developer 4.0 の BKDBDBCSQLS005、Oracle 9.2 と 10g の pco14opt）。同じオプションが 2 回与えられたときにどちらが効くかを述べるものはありません。
## OpenESQL：BEHAVIOR=UNOPTIMIZED、AUTOCOMMIT、TRANSACTION=AUTO、ESQLVERSION=2.0（T0234、2026-12-23）

これらのオプションの動作は [input.md](../using/input/openesql.md#openesql) にあります。以下は読んだページと、まだ分からないことです。

- Enterprise Developer 11.0（日本語）：HRDBRHSQLO08（`BEHAVIOR`：UNOPTIMIZED は「未確定カーソルの更新およびスクロールが可能」。プリミティブ指令の表には OPTIMIZED、MAINFRAME、JCL、ANSI、CICS の列しかない）、GUID-A6D23CA1 と GUID-773F494B（UNOPTIMIZED では `CLOSE_ON_COMMIT` と `CLOSE_ON_ROLLBACK` を無視し、カーソルは開いたまま）、HRDBRHSQLO05（`ANSI92ENTRY` はトランザクションの終わりに HOLD でないカーソルを閉じる）、HRDBRHESQL0Y（`SET SCROLLOPTION` には UNOPTIMIZED が必要。既定は DYNAMIC、`ESQLVERSION=2.0` では KEYSET、ドライバーに DYNAMIC がなければ FORWARD）。
- Enterprise Developer 2.3（日本語）：GUID-643BE97C（「読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能」）と GUID-F83D3B45（SET CONCURRENCY、SET SCROLLOPTION、SET CURSORTYPE、COMMIT の後の FETCH を含むプログラムに UNOPTIMIZED）。
- Enterprise Developer 11.0（日本語）：HRDBRHSQLO06（`AUTOCOMMIT`：すべての文をコミット。`SET AUTOCOMMIT` が上書き。`BEGIN TRANSACTION` は次の COMMIT か ROLLBACK までのトランザクションを開始）、GUID-89019343（`TRANSACTION=AUTO` も同じ）、HRDBRHSQLO0K（`ESQLVERSION=2.0` は AUTOCOMMIT と CURSORCASE、SET CONCURRENCY=OPTCC、SET SCROLLOPTION=KEYSET を設定）。
- 見つからなかったもの：UNOPTIMIZED で `FOR READ ONLY` と宣言したカーソルがスクロールするか（それをスクロールする `FETCH` は拒否）、UNOPTIMIZED の後のプリミティブ指令が何をするか（拒否）、ANSI92ENTRY と UNOPTIMIZED のどちらが優先するか（拒否）、オートコミット モードのコミットで開いているカーソルが閉じるか（そのときの `FETCH` には専用の応答が要る）。GEN-SQLCA：次の節を参照。

<a id="openesql-gen-sqlca"></a>

## OpenESQL：GEN-SQLCA（T0237、T0322、2026-12-23）

GEN-SQLCA は、SQLCA、SQLCODE、SQLSTATE のどれも自分で持たないプログラムに `EXEC SQL INCLUDE SQLCA` の SQLCA を与えます。何をするかは [input.md](../using/input/openesql.md#openesql) にあります。プログラムが SQLCODE か SQLSTATE を自分で宣言したときどうなるかは、複数のマニュアルを合わせると分かります（T0322）。生成される SQLCA はその二つのフィールドをプログラムが使えない名前で持ち、`EXEC SQL` 文ごとにその値をプログラムの項目にコピーします。T0325 から Cobaltite はこのとおりに実行し、ピクチャは Db2 の規則に従います（テスト `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。

- GUID-F3AFCCF2（Enterprise Developer 7.0 と 8.0 英語版、3.0 から 11.0 日本語版。英語で同じ文は 9.0 の tlz1743705309072、10.0 の rdc1743377755734、11.0 と 12.0 の yez1742952524397）：「アプリケーション プログラムでコーディングする EXEC SQL INCLUDE SQLCA 文と同等の SQLCA を生成します」。説明：SQLCODE（SQLSTATE）がアプリケーションで定義されている場合、「生成されたコピーブックは、SQLCODE を定義し、…SQLCODE が適切に更新されるようにします」、定義されていない場合は「生成されたコピーブックによって定義されます」、「メインフレーム DB2 z/OS 上の STDSQL(YES) と同等です」。
- HRDBRHSQLE01（Enterprise Developer 11.0 日本語版）：COBES0003「プログラムに <トークン> の定義が複数含まれています」（SQLCA、SQLCODE、SQLSTATE）、COBES0004 は入れ子プログラムとマルチソース プログラムを使用できないというもの。
- HRDBRHESQL15（Visual COBOL 11.0 日本語版）：SQLCA のレイアウト。136 バイトで、Cobaltite が持つコピーブックと同じです。
- BKDBDBESQLS015（Visual COBOL 11.0 日本語版）：`INCLUDE SQLCA` がなくてもコンパイラはプログラムからアクセスできない SQLCA を割り当て、プログラムが宣言した同じ名前の項目にその SQLCODE と SQLSTATE をコピーします。
- BKDBDBDATAS003 と BKDBDBDATAS004（SQLCODE 変数と SQLSTATE 変数）：GEN-SQLCA へのリンクのほかには何もありません。
- GEN-SQLCA と `EXEC SQL INCLUDE SQLCA` を一緒に使う場合と、プログラムが SQLCA のほかの名前（SQLERRD、SQLWARN0 など）を自分で宣言する場合：ページは追加される SQLCA を "equivalent to coding an EXEC SQL INCLUDE SQLCA statement" と述べるので、そのとき SQLCA またはその名前は二度宣言され（SQLCA なら COBES0003）、名前がどちらを指すかはどのページも述べていません。拒否します（テスト `gen_sqlca_of_open_esql_guid_f3afccf2`）。

GEN-SQLCA とプログラム自身の SQLCODE、SQLSTATE（T0322）。GUID-F3AFCCF2 が同等とする STDSQL(YES) は Db2 for z/OS に書かれており、`reference/ibm/` に入れました。

- Db2 12 for z/OS SQL Reference、SC27-8859-02（2017）、"SQL standard language"（db2z_sqlstandardlanguage）、334-335 ページ：
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE"："Db2 assigns the value in SQLCADE to SQLCODE"、"Db2 assigns the value in SQLSTAT to SQLSTATE"。どちらも宣言がなければ SQLCADE が SQLCODE に入ります。
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." INCLUDE SQLCA は警告付きで無視され、手で書いた SQLCA、SQLCADE、SQLSTAT はコンパイル時に生成されたものと衝突します。
- Db2 12 for z/OS Application Programming and SQL Guide、SC27-8845-02（2017）：
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL"（db2z_definesqlcommunicationcobol）、323-324 ページ："For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE は "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP"、SQLSTATE は "as PICTURE X(5)" で宣言します。"Do not declare an SQLSTATE variable as an element of a structure."
  - 195 ページ："If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - 表 141（db2z_descriptionprocessingoptions）、928 ページ：STDSQL(YES) は "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"。NOFOR を含意します。
- ibm.com/docs の Db2 13 for z/OS（SSEPEK_13.0.0、同じ二つのトピック）は、要約する取得ツール経由でしか読めませんでした。規則は同じです。ダウンロードはできません（403）。
- プログラムの項目へのコピーは OpenESQL と同じくらい古いものです。Net Express 3.0 `dbesql.htm`（OpenESQL）："if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement"。Server Express 4.0 SP2 `dbesql.htm` に同じ文があり、Visual COBOL 11.0 の BKDBDBESQLS015 は同じことを日本語で述べています。
- Net Express 3.0 `dbedb2.htm`（DB2 ECM）：同じコピーで、"provided for ANSI compatibility"。
- Net Express 3.0 `dbesql.htm` と BKDBDBESQLS015（注）：SQLCA、SQLCODE、SQLSTATE はホスト変数として宣言する必要がありません。

読み方：

- 名前 `SQLCODE`（`SQLSTATE`）はプログラム自身の項目を指します。生成される SQLCA はそのフィールドを別の名前（Db2 では SQLCADE、SQLSTAT）で持つので、二つ目の定義（COBES0003）にはなりません。
- `EXEC SQL` 文ごとに、その後で項目は SQLCA のフィールドの値を受け取ります：GUID-F3AFCCF2 "updated appropriately on every SQL statement"、BKDBDBESQLS015「各 EXEC SQL 文の実行後」、Db2 "After each SQL statement executes"。
- 二つのうちプログラムが宣言しないほうは、生成される SQLCA が定義します（"If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"）。Db2 ではそのとき SQLSTATE そのものがありませんが、OpenESQL については Micro Focus のページが優先します。
- ほかのフィールド（SQLERRD、SQLWARN0、SQLERRM など）は INCLUDE SQLCA のときと同じ SQLCA のフィールドです。Db2 が名前を変えるのは SQLCODE と SQLSTATE だけです。
- PICTURE と用途：Micro Focus のページには書かれていません。「同等」が指すのは Db2 の規則です。SQLCODE は `PIC S9(9)` で BINARY、COMP、COMP-4 か COMP-5、SQLSTATE は `PIC X(5)`、どちらも集団項目の中には置きません。それ以外の宣言は拒否のままです。
- Db2 が STDSQL(YES) で求める DECLARE SECTION は要りません。Micro Focus はこれらの項目がホスト変数である必要はないとしています。
- 拒否のままのもの：SQLCADE か SQLSTAT の参照（名前を変えたフィールドの名前を述べる Micro Focus のページはありません）、GEN-SQLCA と `EXEC SQL INCLUDE SQLCA` の併用（Db2 は警告付きで無視しますが、そう述べる Micro Focus のページはなく、COBES0003 は二つ目の SQLCA をエラーとします）、プログラムが宣言するほかの SQLCA の名前（どちらのマニュアルも触れていません）。
- したがってこのコピーを実装する根拠はあります。対象は、上の Db2 の PICTURE を持つ 01 か 77 レベルの SQLCODE と SQLSTATE です。

見つからなかった検索（2026-12-23）：

- ibm.com/docs、Db2 13 と 12（`/docs/api/v1/content/SSEPEK_13.0.0/...`、`/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`、`db2z_13_sqlrefbook.pdf`、トピックの URL）：curl にはブラウザーのヘッダーの有無にかかわらず 403。
- web.archive.org（`db2z_sqlstandardlanguage` の availability API と CDX）："Temporarily Offline"。
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`：404。
- publib.boulder.ibm.com `epubs/pdf/`：`dsnsqo00`、`dsnapo00`、`dsnsqq00`、`dsnapq00`、`dsnsqp03`、`dsnapp03` は 404。そこで見つかったのは、保存した二冊のほかに DB2 10（`dsnsqm00`、`dsnapm00`）、DB2 11（`dsnsqn00`、`dsnapn00`）、Db2 12 の -00 版と -01 版です。保存したのは Db2 12 の最新版（-02）です。
- `reference/micro-focus/` の全バージョンの Micro Focus のページでの `STDSQL`、`SQLCADE`、`SQLSTAT`：GUID-F3AFCCF2 とその英語版だけで、SQLCADE はどこにもありません。
- BKDBDBDATAS003、BKDBDBDATAS004：SQLCODE や SQLSTATE の PICTURE については何もありません。

<a id="openesql-numbers-into-characters"></a>

## OpenESQL：文字のホスト変数への数値

`PIC X` のホスト変数が数値から何を受け取るかを述べたページはないため、拒否します（[openesql.md](../using/input/openesql.md)）。

- Visual COBOL 12.0：SELECT INTO（ahi1742952516498）に "The data type and length of the host variable must be compatible with the value assigned to it" とあります。SQL/COBOL Data Type Mappings（uie1742952528511）で数値に対応するのは数値のホスト変数だけです。
- Visual COBOL 12.0 と Enterprise Developer 10.0 のほかの OpenESQL のページを "conversion" と "compatible" で調べましたが、数値を文字として書くことについては何もありません。
- Net Express 3.0、5.0、6.0 と Server Express 4.0 SP2 のデータ型の章（`dbdtyp.htm`）を "convert"、"conversion"、"compatible" で調べました。OpenESQL で "are converted to character representations" とあるのは日付と時刻だけで、ほかの型には "directly onto them" 対応するホスト変数を宣言します。"the database engine is able to perform some sort of conversion" は COBSQL についてだけです。
- ウェブ（ブラウザー）：Bing（英語、日本語、中国語、`site:docs.rocketsoftware.com`）に OpenESQL のページはありませんでした。Yahoo! JAPAN で見つかったのは同じ章の日本語版です。Google と DuckDuckGo は、人による検索かどうかの確認を求めました。

<a id="procobol-configuration-files"></a>

## Pro*COBOL：構成ファイル

ガイドは、ファイルの名前、場所、順序と、1 行に 1 つのオプションを書くことを定めています。このファイルにコメントを書くガイドも、1 行の 2 つ目のオプションがどうなるかを述べるガイドもありません（[構成ファイル](../using/input/procobol-options.md#procobol-configuration-files)）。

- Programmer's Guide 8.0.5 から 26（26 では 14.3.1、14.3.2、14.4.3、14.8.8）：順序、1 行に 1 つのオプション、入れ子の禁止。1.8 のファイルを `pccob.cfg` と呼んでいます。
- Precompilers 1.8 の第 6 章とその Table 6-2、Getting Started for Windows 8.1.6 から 10.2（2-2 または 2-3）：`pcccob.cfg`。両者が一致するため、これを採ります。"If the file is not found, you get a warning but the precompiler continues processing"（1.8、第 6 章）。
- Developer's Guide to the Oracle Precompilers 26（`running-Oracle-precompilers.html`、Table 6-2 とその後の文章）：多くの UNIX システムで `pcbcfg.cfg` は "usually located in the $ORACLE_HOME/procob directory" とあり、Pro\*COBOL の Programmer's Guide の `precomp/admin` と違います。後者を採るため、8.0 からは `procob` のファイルを読みません。CONFIG= で指定できます。
- Getting Started for Windows 8.1.6 から 10.2：付属の `pcbcfg.cfg` に `COMP-5=` と `include=` があります。
- Pro\*C/C++ には "Any options entered on a line after the first option are ignored" とありますが、別のプリコンパイラなので Pro\*COBOL の根拠にはしません。

<a id="procobol-include-levels"></a>

## Pro*COBOL：複数のレベルの INCLUDE=

コマンドラインの INCLUDE= のフォルダーが構成ファイルのものに加わるのか置き換えるのか、加わるならどの順に探すのかを述べたページはありません（T0248、2026-12-23）。そのため、三つの読み方がすべて同じファイルを見つける場合だけメンバーを受け付けます（[input.md](../using/input/procobol-options.md#procobol-include-option)）。

- Programmer's Guide 19c：14.7.24 INCLUDE（GUID-FEDE115B）と 2.3.3.2 Search Paths（GUID-29FE45D4）が順序を定めるのは "on the command line" の複数の INCLUDE= だけです。14.3.1 はオプションの値のレベル（コマンドラインがユーザーとシステムの構成ファイルに優先）を定めます。14.4.3 Configuration Files（1 行に "one option, with its associated value or values"）は INCLUDE に触れていません。26 も同じです（14.8.24）。
- Programmer's Guide 8.0.5 から 26 と Precompilers 1.8（第 6 章）：INCLUDE の文章は同じで、オプションについての "accumulate"、"cumulative"、"multiple INCLUDE" はありません。
- Getting Started for Windows 8.1.6、9.0、9.2、10.1、10.2（2-2 または 2-3）：`pcbcfg.cfg` に `include=ORACLE_BASE\ORACLE_HOME\precomp\public` があり、付属の `.cob` ファイルを "without an explicit INCLUDE= option at the command line" で取り込めます。どちらの読み方にも合います。
- Pro\*C/C++ Programmer's Guide 9.2 の INCLUDE：別のプリコンパイラで、`INCLUDE=(path_1,...)` と SYS_INCLUDE があります。Pro\*COBOL の根拠にはしません。

## Pro\*COBOL：セッションの言語と地域（T0249、2026-12-23）

Cobaltite の動作は [input.md](../using/input/sqlca.md#セッションの言語と地域) にあります。以下は読んだ資料と、まだ残っている点です。

- Database Globalization Support Guide 19 と 23（`reference/oracle/dl-nls/setting-up-19.html`、`-23.html`）：GUID-86A29834（NLS_LANG の構成。「If the language is not specified, then the value defaults to AMERICAN」、「If the territory is not specified, then the value is derived from the language value」、`_` がないとき値は「is parsed as a language name」）、GUID-1344B558（「If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters」。9.2 と 10.2 も同じ）、GUID-7ADAF88C（ALTER SESSION で上書き）、GUID-372A5104（文字セットが同じときは変換しない）。
- Database Reference 19 の NLS_LANGUAGE（GUID-0DD64F19）と NLS_TERRITORY（GUID-161ABCAF）、23 と 26 も同じ：インスタンスの値は「is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined」。
- Database Installation Guide 19、GUID-78A71337：「Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings」。JDBC Developer's Guide 19：NLS_LANG は JDBC には「has no effect」。
- Oracle の NLS_LANG FAQ（oracle.com、faq-nls-lang）：項目 5、`.WE8MSWIN1252` は AMERICAN_AMERICA。項目 4、`ITALIAN_.WE8MSWIN1252` は ITALY。項目 7、NLS_LANG がなければ NLS_INSTANCE_PARAMETERS の値。SQL*Plus User's Guide 19、11.2（GUID-EABC3386）：デフォルトの言語の地域は AMERICA。
- Oracle8i NLS Guide 8.1.5（1999）：「If territory is not specified, the value defaults to America」。9.2 からは「derived from the language value」で、新しいマニュアルを採ります。

見つからなかったもの：

- 各言語からどの地域が導かれるか：`setting-up-19/23.html`、`loc-appendix-A-locale-data.html`（言語と地域の一覧のみで、名前は英字と空白だけ）、Globalization Support Guide 19 の「Customizing Locale Data」（Locale Builder はデフォルトを示さない）、8.1.5 の付録、NLS_LANG FAQ（ITALIAN から ITALY のみ）。そのため地域のない NLS_LANG は拒否します。
- Pro\*COBOL Programmer's Guide 19（データ型とホスト変数）：NLS_LANG が設定されていない場合の記述はありません。Administrator's Reference 19 for Linux and UNIX：NLS_LANG のデフォルトはありません。
- 404：`19/jjdbc/JDBC-and-globalization-support.html`、`19/nlspg/programming-in-multilingual-environment.html`、`19/lnoci/oci-globalization-support.html`、`19/nlspg/database-globalization-support-guide.pdf`、`19/ladbi/setting-language-preferences-for-client-connections.html`。
- 未確認：Java のロケールから Oracle の言語と地域への対応（GDK LocaleMapper）。Cobaltite は CONNECT の後で自分でセッションを設定するので、これは使いません。

## Pro\*COBOL：データベースと同じ文字セットでのバイトのそのままの受け渡し（T0251、2026-12-23）

ODPI-C はホスト変数のバイトをそのまま渡せます。接続が NLS_LANG の文字セットをエンコーディングとして持ち、以後の入出力のテキストはすべてその文字セットのバイトになります。JDBC にはその方法がないので、Java は [input.md](../using/input/sqlca.md#データベースと同じ文字セット) の拒否を続けます。crate oracle にはそのための関数があります（`vendor/oracle/README.cobaltite.md`）。Rust のランタイムは T0252 からそれを使っています。以下は調べた内容です。

- ODPI-C（odpi-c.readthedocs.io、`structs/dpiCommonCreateParams.html`）：`encoding` は「Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected」、`nencoding` は NCHAR について同じです。既定値は `dpiContextCreateParams.defaultEncoding` で、設定がなければ「UTF-8」です（`structs/dpiContextCreateParams.html`）。crate oracle 0.6.3（`vendor/oracle/src/context.rs`）は既定値のままなので、Cobaltite は現在 UTF-8 で接続しています。
- ODPI-C でそのエンコーディングになるテキスト：`dpiConn_prepareStmt` の SQL（「as a byte string in the encoding used for CHAR data」、`functions/dpiConn.html`）、ユーザー名とパスワード、`dpiQueryInfo.name`（列名）、CHAR の値の `dpiBytes.ptr`、および `dpiErrorInfo.message`。その `encoding` は「For OCI errors ... is the CHAR encoding used when the connection was created」です（`structs/dpiErrorInfo.html`）。`dpiVar_setFromBytes` は与えられたバイトをそのまま受け取ります（`functions/dpiVar.html`）。
- crate oracle 0.6.3 はこれらをすべて UTF-8 として読み（`src/lib.rs` と `src/sql_value.rs` の `String::from_utf8_lossy`、`src/sql_type/lob.rs` の CLOB の `str::from_utf8`）、`encoding` を設定する手段もありません。バイトを渡すにはパッチが必要です：コネクタのエンコーディング、バイトからの文、バイトとしての CHAR の値と CLOB、バイトとしてのエラーメッセージと列名。
- データベースの文字セットは CONNECT の後で初めて分かります（T0249 のセッションブロック）が、エンコーディングは ODPI-C の接続時に決まります。したがって接続は常に NLS_LANG の文字セットを使う必要があり、これは Pro\*COBOL の OCI と同じです。データベースの文字セットが異なれば、Cobaltite の変換表ではなく Oracle が変換します。
- JDBC Developer's Guide 19、4.4.3「Class oracle.sql.CHAR」（GUID-CFA6BCB6）：「All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set」。GUID-98B72A83：「oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String」。第 19 章「Globalization Support」：NLS_LANG は「has no effect」。したがって JDBC では CHAR データのデータベース上のバイトは得られません。RAW にキャストする SQL（UTL_RAW）なら得られますが、文が変わってしまいます。データベースの文字セットの CHAR については T0292 が別の結果を測りました（[下記](#jdbc-bytes)）。
- テスト用の JA16SJIS データベース：gvenzl/oracle-free（`tools/oracle-db.sh` のイメージ）のデータベースは作成済みで、文字セットを設定する手段はありません（README に記載なし）。oracle/docker-images の `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free` は download.oracle.com の RPM から Oracle Free を構築し、その `createDB.sh` は `oracle-free-26ai configure` でデータベースを作る前に `ORACLE_CHARACTERSET`（既定値 AL32UTF8）を `oracle-free-26ai.conf` の `CHARSET` に書き込みます。したがってこのイメージの初回起動で `-e ORACLE_CHARACTERSET=JA16SJIS` を指定すれば JA16SJIS のデータベースが得られます。2026-12-23（T0253）に試しました：`tools/oracle-db.sh` は `COBALTITE_ORACLE_CHARSET=JA16SJIS` のとき、コミット e8be1c6e0738 と RPM 23.26.4（`--build-arg INSTALL_FILE_1`）でイメージを作り、NLS_DATABASE_PARAMETERS の NLS_CHARACTERSET は JA16SJIS になります。tests/oracle-sjis はこれに対して実行します。

<a id="jdbc-bytes"></a>

## Java の Pro\*COBOL：JDBC での CHAR と VARCHAR2 のバイト（T0292、2026-12-23）

Oracle JDBC ドライバは、ガイドがすべての文字データは UCS2 を通ると書いているにもかかわらず、バイトを保持できます。ただしそれは AL32UTF8 のデータベースでのことで、JA16SJIS のデータベースでは保持しません（T0293、下記）。データベースの文字セットの `oracle.sql.CHAR` はそのバイトのまま送られ、`getBytes` と `getCHAR` は列のバイトを返します。T0292 から Java ランタイムはホスト変数のバイトをこの方法で送り、T0314 から CHAR データのバイトを `getBytes` で受け取ります。NLS_LANG と同じ文字セットのデータベースでは、そのようなコードを持つ文のテキストは引き続き拒否します（[input.md](../using/input/sqlca.md#データベースと同じ文字セット)）。

- 読んだもの：JDBC Developer's Guide 19 と 23（`reference/oracle/jdbc-{19,23}-developers-guide/`）、両版で同じ文です。
  - 4.4.3「Class oracle.sql.CHAR」（GUID-CFA6BCB6）：すべてのドライバは文字データを UCS2 で扱い、CHAR は「does not prevent conversions」。唯一の用途は「character data in the form of raw bytes encoded in an Oracle Globalization Support character set」です。
  - 第 19 章「Globalization Support」（GUID-CE02B998）：NLS_LANG は効果がなく、他の文字セットには orai18n.jar が必要です。
  - CHAR の列の `getBytes` が何を返すか、データベースの文字セットの CHAR を `setCHAR` が変換するかは、どちらにも書かれていません。
- 実測：Oracle Database Free 23.26.4（AL32UTF8 のデータベース）、ojdbc11 23.26.2 と 23.26.4（テスト `jdbc_keeps_the_bytes_of_the_set_of_the_database`、cobaltite-cli tests/oracle.rs）：
  - UTF-8 ではないバイトの `new CHAR(X'8790', AL32UTF8)` を `setCHAR` すると 87,90 が格納されます（DUMP）。`getBytes` と `getCHAR().getBytes()` は X'8790'、`getString` は U+FFFD U+FFFD です。
  - VARCHAR2 への `setBytes` は RAW をバインドし、データベースは 16 進文字 `8790` として格納します。
  - 他の文字セットの CHAR は UCS2 を通ります：`new CHAR(X'8790', JA16SJIS)` も X'81E0' も U+2252（e2,89,92）、X'ED40' と X'FA5C' はどちらも U+7E8A、X'85' は拒否されます（ORA-17154）。orai18n.jar がなければ JA16SJIS の CHAR は拒否されます（ORA-17056）。クライアントでは `new CHAR("≒", JA16SJIS)` は X'81E0' です。
- JA16SJIS のデータベースで実測（T0293、`tools/oracle-db.sh` のポート 1522、Oracle Database Free 23.26.4、ojdbc11 23.26.4。テスト `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`、cobaltite-cli tests/oracle_sjis.rs）：そこではドライバはバイトを保持しません。
  - orai18n.jar がなければ JA16SJIS の CHAR は、その文字セットのデータベースでも拒否されます（ORA-17056）。
  - orai18n.jar があると、JA16SJIS の CHAR の `setCHAR` は文字を通して変換します：X'8790' も X'81E0' も 81,e0、X'ED40' は fa,5c として格納されます。
  - `getBytes` と `getCHAR().getBytes()` は orai18n.jar の有無にかかわらず列を UTF-8 で返します（81,e0 は X'E28992'、fa,5c は X'E7BA8A'）。したがって Java は列の X'8790' と X'81E0' を区別できません。
  - つまり `setChars`（T0292）と `getBytes` による取得（T0314）がバイトを保持するのは AL32UTF8 のデータベースだけです。採用（T0323）：Java はドライバがバイトを保つのを AL32UTF8 だけとみなし（`CobolDatabase.DRIVER_KEEPS`、実測した唯一の文字セット）、JA16SJIS のデータベースではテキストを文字として送受信し、`run` と異なる結果になるものを拒否します。tests/oracle-sjis の各プログラムは Java で `run` と同じ動作をするか拒否されます。
- 使用（T0292）：NLS_LANG と同じ文字セットのデータベースでは、Java はバイトが ASCII でないホスト変数のテキストを、そのバイトの oracle.sql.CHAR としてバインドします（`CobolDatabase.java` の `Bind.sent`、`setChars`）。ログはそのバイトと、コード付きの文のテキストを ODPI-C のログと同じく書きます（`dynamic_text_with_other_codes_in_java_guid_372a5104`）。そこで引き続き拒否するもの：文のテキストのコード、PL/SQL ブロックのホスト変数。
- 使用（T0314）：CHAR、VARCHAR2、LONG の列、RETURNING のテキスト（`getReturnResultSet`）、ブロックと CALL の OUT バインド変数（`CallableStatement.getBytes`）の `getBytes` を `Value.chars` として使います。tests/oracle/samecharset-bytes.cbl が 1521（AL32UTF8）でそれぞれを `run` と比べます。
- 文のテキストをバイトで渡す方法を探した（T0314）：JDBC Developer's Guide 19 と 23（`reference/oracle/jdbc-*`、4 章と 19 章）には `java.lang.String` を受け取る `prepareStatement` と `prepareCall` しかなく、すべてのドライバは文字データを UCS2 で扱うとあります（GUID-CFA6BCB6）。バイトのテキストはないので、NLS_LANG と同じ文字セットのデータベースではそのコードは引き続き拒否します。

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL：JA16SJIS にない文字（T0289、2026-12-23）

Oracle は JA16SJIS にない文字を、私用面 15 と 16 の文字も含めて、代替文字 X'8148' に変換します。Cobaltite の表も同じなので、これらの面に対する拒否は残しません。

- 先に調べたもの：Database Globalization Support Guide 19 と 23 には JA16SJIS の対応表がなく（Table A-4 は文字セット名だけ）、補助文字をそれに変換する規則もありません。
- Oracle AI Database 26ai Free 23.26.4（gvenzl/oracle-free:23-slim、AL32UTF8、NCHAR は AL16UTF16）で実測、2026-12-23：

| 文字 | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041（面 16） | 8148 | 81,48 |
| U+F0000（面 15） | 8148 | |
| U+1F600（絵文字） | 8148 | |
| U+0E01（タイ文字、BMP） | 8148 | |
| U+3042（対照） | 82A0 | |
| U+E000（BMP の私用領域） | F040 | |

- 面 16 の文字の `TO_CHAR` も X'8148' になるので、AL16UTF16 からデータベースの文字セットを経る変換も同じです。
- テスト：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）が JA16SJIS の接続で同じ測定を繰り返し、Cobaltite の表と比べます。

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL：ソースのエンコードが NLS_LANG の文字セットでないときの SQL テキスト（T0301、2026-12-23）

Pro\*COBOL は SQL テキストをソースのエンコードから変換しません。Oracle のページは文が NLS_LANG のクライアント文字セットにあるとしており、Pro\*COBOL にはソースのエンコードを指定するオプションがありません。NLS_LANG が UTF8 または AL32UTF8 のとき、ASCII を超える文字を含むソースは Pro\*COBOL のサポート範囲外です。そのほかの文字セットの組み合わせでどうなるかを述べる Pro\*COBOL のページはありません。ホスト変数は NLS_LANG の文字セットのバイトとして扱われ、Oracle が変換します。

- **Pro\*COBOL と Unicode。** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code."（Programmer's Guide 11.1、B28428-03、4-30。11.2 から 23 も同じ。19、4.9、GUID-E8EED541。26、4.10）。日本語 19：「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」。8.0.5 から 10.2 にはありません。ページの言葉は "locale" で、NLS_LANG ではありません。UTF8 という名前は Oracle の文字セット名です。
- **文はクライアント文字セットにある。** "On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set."、および "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly."（Database Globalization Support Guide 19、E96349-17、"NCHAR String Literal Replacement"、GUID-50BE1BB8。10.2 の B14225-02 と 23 のページ G43222-10 も同じ）。定数は接頭辞 N の有無にかかわらず文のほかの部分と同じ文字セットです。
- **別製品の Pro\*C/C++。** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable."（Globalization Support Guide 19、"Pro*C/C++ Programming with Unicode"、GUID-302CBDBC。9.2 の A96529-01、10.2 の B14225-02、23 のページにも同じ文）。9.2、10.2、19、23 の Globalization Support Guide はどこにも COBOL を挙げていません。Pro\*COBOL の SQLLIB も同じだというのは推論です。
- **NLS_LANG はラベルであり、変換しない。** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion."（Oracle、NLS_LANG FAQ）。データベースの文字セットと同じときは "character set validation or conversion may not be performed. This can lead to corrupt data"（Globalization Support Guide 19、GUID-372A5104）。
- **ホスト変数。** 4.9.7 "Working With New Options" の表では、PIC X の "character set of host variables" は NLS_LANG、NLS_NCHAR が設定され CHARSET_PICX=NCHAR_CHARSET のときは NLS_NCHAR です（Programmer's Guide 19、GUID-1AEFC772）。CHARSET_PICX："the PIC X bind or define buffer is converted according to server-side Database Character Set"（19、14.7.4、GUID-580951D4。CHARSET_PICN は 14.7.5、GUID-974C52A4）。ホスト変数をソースのエンコードから変換するページはありません。VALUE の定数は COBOL コンパイラがソースのバイトから作ったものです。
- **オプション。** 第 14 章のオプション（19：ASACC から XREF、CHARSET_PICX、CHARSET_PICN、NLS_LOCAL、PICX、PICN_ENDIAN を含む）にソースのエンコードを指定するものはありません。NLS_LOCAL はマルチバイトのホスト変数の空白埋めの話です（14.7.35）。Pro\*COBOL に NLS_CHAR はありません（Pro\*C のもの）。
- **調べたが見つからなかったもの。**
  - Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19、26（`reference/oracle/` の PDF）と日本語 19 の HTML で NLS_LANG、Globalization、character set、Unicode、code page、source、convert を検索：上記のページのみ。4.8 "Globalization Support"（GUID-77DA3012）は NLS_LANG の文字セットが "specifies the encoding scheme used for the terminal" とし、4.9.2（GUID-B1D97B84）は N'...' の書き方だけです。
  - Globalization Support Guide 19 "Supporting Multilingual Databases with Unicode"（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html）：プリコンパイラについての記述なし。
  - OCI Programmer's Guide 19 "OCI Programming Basics" と "Statement Functions"（`lnoci/OCI-programming-basics.html`、`lnoci/statement-functions.html`）：OCIStmtPrepare2 は文のテキストと長さだけで、文字セットはありません。
  - "Programming with Unicode" の 26 の URL（`.../26/nlspg/programming-with-unicode.html`）は 23 の URL と同じバイトを返します。
  - 2026-12-23 の Web 検索："Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" と「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」：Programmer's Guide、COBLANG についての Micro Focus のページ、NLS_LANG FAQ のみ。My Oracle Support はログインが必要なため試していません。
- **ページの場所。** `reference/oracle/dl-nls/` に保存：`programming-with-unicode-19.html`、`-23.html`、`-10.2.htm`、`-9.2.htm`、`faq-nls-lang.html`（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html、23 の同じアドレス、https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm、https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm、https://www.oracle.com/database/technologies/faq-nls-lang.html から）。
- **Cobaltite にとっての意味。**
  - SQL テキストをソースのエンコードから NLS_LANG の文字セットへ変換しない：そうするページはありません。
  - NLS_LANG が UTF8 または AL32UTF8 で、別のエンコードのソースから来た文に ASCII を超える文字がある：GUID-E8EED541（と GUID-302CBDBC）を挙げて拒否。
  - そのほかの組み合わせ（たとえば EUC のソースと NLS_LANG JA16SJIS）：文は NLS_LANG の文字セットのバイトとして扱われる（GUID-50BE1BB8）ので、ソースのバイトをその文字セットとして送るのがページの述べることですが、その文字セットで無効なテキストはどこにも述べられていません。二つの文字セットが違うときに ASCII 以外の文のテキストを拒否するのが安全な読み方です。
  - ホスト変数：バイトをそのまま、NLS_LANG の文字セットとして渡す（GUID-1AEFC772）。T0251 と同じです。

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL：ORASFNMC のファイル名のバイト（T0319、2026-12-23）

ORASFNMC がファイル名をどのバイトで持つかを述べる Pro\*COBOL のページはありません。Cobaltite は名前のソースのエンコーディングでのバイト（リテラルと同じ）を取り、文字の前で切ります。コードがない文字や複数ある文字があれば、フィールドを不明とします（[input.md](../using/input/sqlca.md#oraca)）。

- **ガイドの記述。**「This string field holds the filename. At most, the first 70 characters are stored.」、ORASFNML は「holds the length of the filename stored in ORASFNMC」（Programmer's Guide 19、E96466-02、8.4.5.9、8-23）。Figure 8-3（8-20）では PIC X(70)。日本語版 19（F16159-02、`error-handling-and-diagnostics.html`）：「先頭から最長70文字分が保存されます」。
- **NLS_LANG でない理由。** プリコンパイルしたファイルの名前であり、SQLLIB が ORACA を埋めるときにそれを持つのは生成されたプログラムだけです。データベースのデータは関係せず、プログラム自身のデータを NLS_LANG に変換するページもありません。
- **探したが見つからなかったもの。** Programmer's Guide 19（英語 PDF と日本語 HTML）：「ORASFNM」「filename」「file name」「INAME」「NLS_LANG」。名前を持つ生成コードにも、そのエンコーディングにも触れていません。

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL：Shift-JIS の表ごとに違う JA16SJIS のコードと、文字でないバイト（T0328、2026-12-23）

データベースが JA16SJIS で NLS_LANG も JA16SJIS のとき、Oracle は文字でないバイトも含めてすべてのバイトをそのまま保存し、`run` とコンパイルしたプログラムも同じです。Java はサーバーが UTF-8 に変換したものを受け取るので、知りえない値は拒否しますが、テキスト末尾で落とされた第 1 バイトは見えません。

- 最初に調べたのは Database Globalization Support Guide 19（E96349-17）で、`reference/oracle/dl-nls/` に保存しました：
  - 表 A-4 "Recommended ASCII Database Character Sets"（GUID-9529D1B5）：JA16SJIS は "Shift-JIS 16-bit Japanese"、MB、ASCII、UDC。JA16SJISTILDE は "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode"。23 のガイドも同じです。
  - 付録 A の "Character Sets"（GUID-344E34CA）："Oracle Database does not document individual code page layouts"。文字の集合とコードポイントは Oracle Locale Builder で見ることになっています。したがって X'815F'、X'817C'、X'8191'、X'8192'、X'81CA' のマッピングはどのガイドにもなく、実測したものです（`sql/nls.rs`、T0251）。
  - "Character Sets with User-Defined Characters"（GUID-EB114CE0）：Shift-JIS はユーザー定義文字に 1880 のコードポイント X'F040' から X'F9FC' を確保し（表 12-1）、JA16SJIS は 1880（表 12-2）。"User-Defined Character Cross-References Between Character Sets"（GUID-F40ADCD2）："the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000"。
  - "Data Conversion for Thin Drivers" の表 7-6（Programming with Unicode、GUID-B53EF51C）：データベースの文字セットが US7ASCII、WE8ISO8859P1、WE8DEC、WE8MSWIN1252 でないとき、CHAR データは "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- JA16SJIS の Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` のポート 1522）で実測。各コードを `UTL_RAW.CAST_TO_VARCHAR2` とホスト変数で入れ、取り出しました（tests/oracle-sjis の `round-*`、`invalid-*`）：

| バイト | 保存 | `run`、コンパイル | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | 同じ | 同じ | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | 同じバイト |
| F040 F9FC | 同じ | 同じ | U+E000 U+E757 | 同じバイト |
| 81CA | 81CA | 81CA | U+FFE2 | 拒否：X'EEF9'、X'FA54' もある |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | 拒否 |
| 81AD | 81AD | 81AD | U+FFFD | 拒否 |
| 8220 | 8220。ホスト変数からは空白が除かれて 82（PICX=VARCHAR2） | 同じ | U+FFFD | 拒否 |
| EAA7 | EAA7 | EAA7 | U+4953 | 拒否 |
| 4182 | 4182 | 4182 | U+0041 | X'4120'：未対応 |
| 82 | 82 | 82 | NULL | 未対応 |

- JDBC が受け取る文字は、`sql/nls.rs` が UTL_I18N で取ったものと同じです。試したコードのうち CP932 と JA16SJIS が違うのは X'8160' だけです。
- 欠陥：サーバーは UTF-8 に変換するとき、テキスト末尾の JA16SJIS の第 1 バイトを落とし、それだけなら NULL にします。Java は受け取った値からそれが分かりません。上の表の Java の列は T0328 のときのものです。いまは問合せがサーバーから格納されたバイトを受け取り（T0337）、ホスト変数のテキストは `UTL_RAW.CAST_TO_VARCHAR2` の中の RAW として送ります（T0350）。そのため `invalid-*` は Java でも `run` と同じで、tests/oracle_sjis.rs の `JAVA_NOT_YET` は空です。RETURNING とブロックがホスト変数に返す値もそのバイトとして受け取ります（DUMP、UTL_RAW.CAST_TO_RAW、T0353）。包みが届かない LONG の列、カーソル変数の列、ブロックが返すホスト表、テキストを持つ CALL は、ドライバが文字としてしか返さないので拒否します（[java.md](../translation/java.md)）。
- テスト：`two_codes_of_one_character_in_ja16sjis` と `jdbc_gets_what_the_server_converts_guid_b53ef51c`（apps/cobaltite-cli tests/oracle_sjis.rs）。

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Java の Pro\*COBOL：JA16SJIS のデータベースで CHAR データの格納バイトを JDBC で得る方法（T0334、2026-12-23）

thin ドライバーには、JA16SJIS のデータベースで CHAR データの格納バイトを得る設定がありません。サーバーなら得られます。問合せの CHAR、VARCHAR2 の各列を `UTL_RAW.CAST_TO_RAW` で囲むと、X'4182'、X'82'、X'8790' を含め、格納されたバイトがすべて返ります。

- 調べたもの、Oracle Database JDBC Developer's Guide 19：
  - 21.2.3 "About Defining Column Types" の表 21-1（GUID-4E1011BD）：CHAR、VARCHAR2 の列は CHAR か VARCHAR にしか定義できず、バイナリ型にはできません。`defineColumnType` は 12.1 から非推奨です。
  - 19 "Globalization Support"（GUID-CE02B998）と 4.4.3 "Class oracle.sql.CHAR"（GUID-CFA6BCB6）、`reference/oracle/jdbc-19-developers-guide/` に保存済み：クライアントの文字セットを決めるプロパティはありません。
  - `oracle.jdbc.OracleConnection` の Javadoc（19 と 23）：クライアントの文字セットについて文書化されたプロパティはありません。クラスにはプロパティ `JDBCDriverCharSetId` がありますが、Javadoc にはありません。
- サーバー側で調べたもの：PL/SQL Packages and Types Reference 19、UTL_RAW の "CAST_TO_RAW Function"（GUID-E837A246）："The data itself is not modified in any way, but its datatype is recast to a RAW datatype"。また SQL Language Reference 19：
  - DUMP（GUID-A05793C9）：`start_position` と `length` で内部表現のバイトを選びます。
  - SUBSTR（GUID-C8A20B57）：SUBSTRB はバイトで数えます。
  - SELECT（GUID-CFA006CA）：列別名のリスト付きの `subquery_factoring_clause`。
- JA16SJIS の Oracle AI Database Free 23.26.4（ポート 1522）で、ojdbc11 23.26.4 を使い、orai18n.jar なしとありで測定：

| 方法 | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes、getBinaryStream、getAsciiStream | 41 | NULL | E28992（UTF-8） |
| defineColumnType VARBINARY、BINARY、RAW | 41 | NULL | E28992 |
| プロパティ `JDBCDriverCharSetId=832` | orai18n.jar なしで ORA-17056、ありで 41 | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`、`DUMP(col, 16)` | 4182 | 82 | 8790 |

- サーバー側の方法の制限（実測）：
  - SQL の RAW は最大 2000 バイトです。それより長い値の CAST_TO_RAW は ORA-06502 になり、それに対する UTL_RAW.SUBSTR も同じです。
  - SUBSTRB は両端で切れた半分の文字を空白にするので、値を分割するのには使えません。第 2000 バイトをまたぐ X'8790' は、両半分とも X'20' になって返ります。
  - `DUMP(col, 16, start, length)` は正確なバイトを返します。その文字列は 3996 文字で黙って切れるので、1 回あたり約 1300 バイトまでです。開始位置が末尾を越えると NULL です。
  - CHAR 列は末尾の空白付きで返り、NULL は NULL のまま、NUMBER はその文字列になります。
- 列が分からない問合せは `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W` で包めます。列は実行前に `getMetaData` で得ます。ランタイムは DATE と RAW のためにすでにそうしています。実測：
  - 同じ名前の 2 列、`SELECT *`、問合せ自身の WITH、UNION ALL、ORDER BY（行は順序を保つ）、FETCH FIRST、バインド変数で動きます。
  - WITH の中の FOR UPDATE は ORA-00907 です。外側の問合せの後なら動きます。
- 包み方のその他、T0337 のプローブで両方のデータベース（ポート 1521 と 1522）で実測、2026-12-23：
  - 外側の問合せの後の、表の列の FOR UPDATE OF は ORA-00904 です。別名（Ci）の OF なら動きます。NOWAIT、SKIP LOCKED、WITH の中の ORDER BY と外側の FOR UPDATE も動きます。
  - LONG の列は WITH を通ります。WITH の中の CURSOR 式は ORA-22902 です。
  - NULL の DUMP はテキスト `NULL` です。バイトは小文字の 16 進で、先頭のゼロはありません（`Typ=1 Len=2: a,41`）。
  - `getPrecision` は VARCHAR2(10 BYTE) にも VARCHAR2(10 CHAR) にも 10 を返すので、列のバイト数はそこからはわかりません。
  - tests/oracle-sjis の `raw-long`、`raw-cursor`、`raw-dynamic`、`raw-forupdate` で固定しています。`raw-forupdate` は 2 つ目の接続から NOWAIT で、`run` で結合の FOR UPDATE OF がどの行をロックするかを確かめます。Java はこれを拒否します。
- ブロック、RETURNING、送信（実測）：
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` でバイトが得られます。ブロック内の CAST_TO_RAW でも同じです。
  - VARCHAR2 の OUT バインドを VARBINARY で登録すると、16 進として読まれます（ORA-06502）。
  - `setBytes` で `UTL_RAW.CAST_TO_VARCHAR2(?)` に送ったバイトはそのまま格納されます：X'8790'、X'4182'、X'82'。
- テスト：`jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`（apps/cobaltite-cli tests/oracle_sjis.rs、プローブ tests/jdbc/SjisRaw.java）。Java ランタイムは T0337 から、問合せの CHAR と VARCHAR2 の列にこの方法を使います（`CobolDatabase.raw`）。

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL：第 2 バイトのない JA16SJIS の第 1 バイト（T0335、2026-12-23）

第 2 バイトのない JA16SJIS の第 1 バイトを、Oracle は 55 個すべての第 1 バイトについて同じ規則で変換します。後に続けられないバイトの前では 2 バイトで 1 つの U+FFFD、テキストの末尾では落とされ、単独ではテキストが NULL になります。`sql/nls.rs` も同じにしますが、単独の第 1 バイトと末尾の空白の前の第 1 バイトは拒否します。

- 先に調べたもの：Database Globalization Support Guide 19 はマルチバイト文字セットで文字でないバイトについて何も書いておらず、Oracle は "does not document individual code page layouts" としています（GUID-344E34CA）。`sql/nls.rs` の対応は UTL_I18N で取ったもので（T0251）、UTL_I18N は末尾の第 1 バイトをエラーにするため、これまで「不明」として拒否していました。
- T0328 は JA16SJIS のデータベースで、サーバーが JDBC thin ドライバ向けに UTF-8 へ変換した結果を測りました（Table 7-6、GUID-B53EF51C）：X'4182' は A、X'82' は NULL、X'8220' は 1 つの U+FFFD です（[前節](#ja16sjis-round-trip)）。
- ここで測ったのは Pro\*COBOL が得るものです：NLS_LANG が JA16SJIS の OCI がホスト変数を AL32UTF8 の Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` のポート 1521）に送り、保存されたバイトを RAWTOHEX で読みました（tests/oracle の `sjisend`、`sjislead`、`sjiscut`）：

| ホスト変数のバイト | 保存結果 | 対象 |
| --- | --- | --- |
| X'41' と第 1 バイト | 41 | 55 個すべての第 1 バイト |
| 第 1 バイト、X'00' から X'3F'・X'7F'・X'FD' から X'FF' のバイト、A | EFBFBD41 | 3740 個すべて（55 × 68） |
| それ自体が文字でない X'85'・X'86'・X'EB'・X'EC'・X'EF'、そのようなバイト、A | EFBFBD、そのバイト（X'FD' から X'FF' は EFBFBD）、41 | 340 個すべて |
| `PIC X(1)` の X'82' | NULL | |
| `PIC X(2)` の X'8220' | NULL：空白が先に取り除かれ（PICX=VARCHAR2、10.2、14-25）、そのあと X'82' が落とされる | |
| X'82A082' | E38182 | PL/SQL ブロックから送っても同じ |

- `sql/nls.rs` が拒否するもの（メッセージにこれらの測定を書きます）：単独の第 1 バイト。NLS_LANG の文字セットのデータベースはこれを保持し（GUID-372A5104）、前に文字がないため、どのバイトが変わるかを示せません。末尾の空白の前の第 1 バイト。Pro\*COBOL は送る前に `PIC X` の空白を取り除きますが、Cobaltite は先に文字を読むため（sql.rs の `host_text`）、2 つの規則を合わせると Oracle が NULL にするところで U+FFFD になってしまいます。
- T0453（2026-12-25）：空白が送られるところでは、空白の前の第 1 バイトを拒否しなくなりました。CHARF、VARCHAR（長さの範囲内）、LONG は空白を送り（Pro\*COBOL Programmer's Guide 10.2、4-23、14-25）、Oracle は後に続けられない他のバイトの前と同じく、第 1 バイトを最初の空白とともに U+FFFD に変換します。CHARF の `PIC X(2)` の X'8220' は X'EFBFBD'、`PIC X(4)` の X'41822020' は X'41EFBFBD20' として格納されます（tests/oracle `sjiscut` の 3 行目と 9 行目）。Cobaltite はそのバイトを送られるとおりに読みます（`decode_sent`）。
  - 拒否のまま：空白が送られるかどうか分からないテキスト。SQLLIB が自分で保持する、ホスト変数の記述子名（10.2、10-12）などです。
  - ホスト変数の動的 SQL 文のテキストは未解決のケースでした。これはこの規則に届きません。コードごとに読まれ（`decode_coded`）、後に空白があってもなくても、第 2 バイトのない第 1 バイトをすべて拒否するためです。マニュアルはホスト文字列を空白で埋めることと、その中の null が文の一部になること（12.2、9-5。8.0.3 と Precompilers 1.8 も同じ）しか述べておらず、SQLLIB が空白を取り除くかどうかは書いていません。
  - テスト：`blanks_go_before_the_characters_are_read_14_25`、`a_first_byte_before_blanks_not_known_to_go_10_12`（インタプリタと Java）、`a_first_byte_without_its_second_t0335`（sql/nls.rs）。
- 測っていないもの：JA16EUC は拒否のままです（GUID-344E34CA）。PL/SQL インタプリタは U+FFFD を含むテキストをすべて拒否するため（sql/interpreted.rs）、`sjislead` はデータベースとだけ実行します。
- テスト：`a_first_byte_without_its_second_t0335`（sql/nls.rs）、tests/oracle の `sjisend`（`sjisend.interpreter` 付き）、`sjislead`、`sjiscut`。

## Pro\*COBOL：マニュアルが決めていない EXEC SQL の点（T0362、2026-12-24）

`crates/cobaltite-rules/unspecified/sql.toml` の `USQ001` から `USQ047` の 27 点は、T0362 より前からページを引いて拒否していたものです。T0362 はそれを登録簿に移し、どの箇所も達しない `USQ013` を廃止しました（unspecified-behaviour.md）。T0362 が自分で確かめたことと、確かめ直さずに引き継いだことを分けて記します。

- **T0362 が読んで確かめた** Pro\*COBOL Programmer's Guide 26（G44201-03）：
  - 13.4.14 OPEN：同時に開ける LOB は 32 まで。BFILE を READ WRITE で開くこと、READ ONLY のあと書くことはエラー。開いている LOB や BFILE をもう一度 OPEN することは書かれていない（`USQ006`、`USQ007`）。
  - 13.4.17 WRITE と 13.4.19 ポーリング：ポーリングは FIRST で始め、NEXT で続きを書き、LAST で最後の部分を書く。LOB WRITE NEXT にオフセットは要らない。ポーリング中の ONE や FIRST、FIRST のない NEXT、オフセット付きの NEXT と LAST は書かれていない（`USQ001` から `USQ003`）。
  - 5.3.3 DML Returning Clause：句とホスト変数だけ。行が返らないときは書かれていない（`USQ013`）。
- **T0362 が語句で検索した** `reference/oracle/` の 8.0.5 から 26 のガイドのテキスト："already open" はカーソルと PL/SQL の例にしか出ない。"without flushing" はバッファー INSERT（26、7.15）にしか出ない。ほかの語句（"SQLDNUM"、"RETURNED_LENGTH"、"02112"、"ORA-01405"、"SQLROWIDGET"）はヒット数を数えただけで、読んではいない。
- **引き継いだもので、T0362 は確かめ直していない**：各拒否のテキストが書かれたときに引いたページ。Pro\*COBOL Programmer's Guide 10.2（13-5、13-11、13-16、8-9、8-20、10-11 から 10-19、11-5 から 11-9、14-30）、23（7-6、8-9）、Programmer's Guide to the Oracle Precompilers 1.8、Error Messages のマニュアル（`USQ017`）、Db2 for z/OS SQL Reference（`USQ029`）、Visual COBOL 11.0 の OpenESQL の各ページ（`USQ033`、`USQ044`、`USQ046`、`USQ047`）。
- **残り**：それらのページをほかのリリースで読むこと、docs.oracle.com で LOB の点を検索すること。
- **T0380 で測定（2026-12-25）**：タスクのコンテナーの Oracle Database Free 23.26.4 で、SQL\*Plus の DBMS_LOB と、データベースにつないで動かしたプログラム（`lob_points_measured_usq006_usq007_usq008`）で測定しました。`USQ006` から `USQ008` の値は [マニュアルが定めていない動作](../unspecified-behaviour.md#exec-sql-の点) にあります。あわせて測定したこと：BFILE の二度目の OPEN は SESSION_MAX_OPEN_FILES で一つと数える（10：ほかに九つのロケーターを開くと十番目が ORA-22290）、DBMS_LOB.GETLENGTH は開いていない BFILE の長さも返す。開いていない BFILE では、終わりより後からの DBMS_LOB.READ（5 バイトのファイルのオフセット 6 と 20）は ORA-22289 FILEREAD、オフセット 20 からの量 3 の LOADFROMFILE は ORA-22289 LOADFROMFILE を返した。量 0 の LOADFROMFILE は開いているかどうかにかかわらず ORA-21560。開いている BFILE の終わりより後からの READ は NO_DATA_FOUND。どのファイルも開いていないときの DBMS_LOB.FILECLOSEALL は ORA-22289（FILECLOSEALL）。
- **T0471（2026-12-25）**：量 0 の LOAD FROM FILE と、BFILE が開いていないときの FILE CLOSE ALL のエラーは文書に書かれており、定められていない動作ではありません。
  - Pro*COBOL Programmer's Guide 10.2、13-4、Table 13-1：これらの文は「a functional equivalent to the PL/SQL interface」で、LOAD FROM FILE は LOADFROMFILE()、FILE CLOSE ALL は FILECLOSEALL() に当たります。13-12 と 13-14 はこの二つの場合に触れていません。
  - PL/SQL Packages and Types Reference 19、DBMS_LOB（`reference/oracle/plsql-packages-19/DBMS_LOB.html`）：FILECLOSEALL は UNOPENED_FILE "No file has been opened in the session" を上げます（GUID-027FBE8C）。LOADFROMFILE は量が 1 未満なら INVALID_ARGVAL を上げ（GUID-25F5EE35）、量は正のゼロでない値だけが許されます（Rules and Limits、GUID-4D20E628）。UNOPENED_FILE は 22289、INVALID_ARGVAL は 21560 です（Exceptions、GUID-35960696）。
  - Oracle Database Free 23.26.4 で測定（タスクのコンテナー、SQL\*Plus）：FILEOPEN と FILECLOSE の後、もう一度その後、失敗した FILEOPEN（ORA-22288）の後、ROLLBACK の後のいずれも FILECLOSEALL はエラーになりませんでした。`lob_points_measured_usq006_usq007_usq008` のプログラムでも、ただ一つ開いていた BFILE を閉じた FILE CLOSE ALL の後の 2 回目の FILE CLOSE ALL はエラーになりませんでした。つまり「opened in the session」は書かれたとおりの意味です。
  - Pro*COBOL のプログラムが呼ぶ OCI 関数（OCILobLoadFromFile2、OCILobFileCloseAll）は `reference/` にありません。ガイドが挙げるのは DBMS_LOB のルーチンで、`run` がデータベースに送るのもそれです。
- **T0481（2026-12-25）**：量 0 の COPY も記載があり、どのエラーが先かを測定しました。
  - PL/SQL Packages and Types Reference 19、DBMS_LOB、COPY Procedures（GUID-092C14BA）：量が 1 未満なら INVALID_ARGVAL。COPY() は LOB COPY に対応するルーチンです（Pro*COBOL Programmer's Guide 10.2、13-4、Table 13-1）。
  - Oracle Database Free 23.26.4 で測定（タスクのコンテナー、SQL\*Plus の DBMS_LOB のブロック、各ケースはロールバック）：

    | 呼び出し | 結果 |
    | --- | --- |
    | COPY、量 0、FOR UPDATE でロックした行へ | ORA-21560（position 3）、コピー先は変わらない |
    | COPY、量 0、READ ONLY で開いた LOB へ | ORA-21560（position 3） |
    | COPY、量 2、READ ONLY で開いた LOB へ | ORA-22294 |
    | COPY、量 0、ロックしていない行へ | ORA-21560（position 3） |
    | COPY、量 2、ロックしていない行へ | ORA-22920 |
    | COPY、量 0、dest_offset 0 | ORA-21560（position 4） |
    | LOADFROMFILE、量 0、ないファイルから | ORA-21560（position 3） |
    | LOADFROMFILE、量 2、ないファイルから | ORA-22289（LOADFROMFILE） |
    | LOADFROMFILE、量 0、READ ONLY で開いた LOB へ、BFILE は開いていてもいなくても | ORA-21560（position 3） |
    | LOADFROMFILE、量 2、READ ONLY で開いた LOB へ、BFILE は開いている | ORA-22294 |
    | LOADFROMFILE、量 0、ロックしていない行へ | ORA-21560（position 3） |

  - つまり量 0 の検査はロック、モード、ファイルの検査より先です。オフセットの検査はそれより前ですが、Cobaltite はオフセット 0 をすでに拒否します。ORA-22294 と ORA-22920 は DBMS_LOB のページになく、READ ONLY で開いた LOB への書き込みについては「an error is returned」とだけあります（OPEN、Note）。そのため量がそれより大きいとき、応答はこれらを拒否していました。T0508 でこれらを点 `USQ060` と `USQ061` にしました（下記）。
  - RELEASE 付きの COMMIT や ROLLBACK は「logs off the database」です（Pro*COBOL Programmer's Guide 10.2、COMMIT は 3-11、ROLLBACK は 3-12）。次の CONNECT までの文にはセッションがありません。応答はそこで FILE CLOSE ALL を拒否します。以前は ORA-22289 を返していました。そのとき SQLLIB が何を返すかは測定していません。プリコンパイラーは許された測定元ではないからです。
- **`USQ060` から `USQ062`、T0508（2026-12-25）**：量が 0 より大きい COPY と LOAD FROM FILE で、書き込み先の LOB が READ ONLY で開かれているもの、行がロックされていないもの、または READ ONLY で開いた一時 LOB であるもの。どのページもエラーを特定していないので、3 つとも点です（[未規定の動作](../unspecified-behaviour.md#exec-sql-の点)）。値はここで測定しました。
  - 検索した箇所：Pro*COBOL Programmer's Guide 10.2、13-5（行はロックが必要）、13-10 と 13-14（COPY と LOAD は元の終わりでエラーなしに止まる）、13-15（READ ONLY で開いた LOB への WRITE はエラー）。PL/SQL Packages and Types Reference 19、DBMS_LOB：OPEN（GUID-28A86576、Note：「an error is returned」）、Operational Notes（GUID-04F68159：「you must lock the row」）、COPY（GUID-092C14BA）と LOADFROMFILE（GUID-25F5EE35）。例外の表はどちらのエラーも挙げていません。
  - Oracle Database Free 23.26.4 で測定（task コンテナー、SQL\*Plus で DBMS_LOB のブロック、各ケースはロールバック）：

    | 呼び出し | 結果 |
    | --- | --- |
    | COPY、量 2、READ ONLY で開いた LOB へ、CLOB と BLOB | ORA-22294。LOB は開いたまま、内容も変わらない |
    | COPY、量 2、ロックしていない行へ、CLOB と BLOB | ORA-22920 |
    | COPY、量 2、READ ONLY で開いていて行もロックしていない LOB へ | ORA-22294 |
    | COPY、量 2、空の元から、または元の末尾より後から、READ ONLY の LOB またはロックしていない行へ | ORA-22294 または ORA-22920 |
    | COPY または LOADFROMFILE、量 2、READ ONLY で開いた一時 LOB へ | ORA-24823 |
    | LOADFROMFILE、量 2、READ ONLY で開いた一時 LOB へ、BFILE は開いていない | ORA-24823 |
    | LOADFROMFILE、量 2、READ ONLY の LOB またはロックしていない行へ、BFILE は開いていないかファイルがない | ORA-22289 |
    | LOADFROMFILE、量 2、ロックしていない行へ、BFILE は開いている | ORA-22920 |
    | LOADFROMFILE、量 2、READ ONLY で開いていて行もロックしていない LOB へ、BFILE は開いている | ORA-22294 |
    | 5 バイトのファイルから 10 バイトの LOADFROMFILE、またはオフセット 6 か 20 から | ORA-22993 または ORA-22994。READ ONLY の LOB やロックしていない行へでも同じ |
    | COPY、量 2、FOR UPDATE なしで取得したロケーターへ、その行への SELECT ... FOR UPDATE または UPDATE の後、ロケーターの取得の前でも後でも | エラーなし、コピーされる |
    | 同じだが SELECT ... FOR UPDATE が別の行 | ORA-22920 |

  - つまりモードはロックより先、開いていない BFILE は両方より先です。READ ONLY で開いた一時 LOB は別のエラーで、いちばん先に来ます。ロックは LOB を書くときの行のロックで、トランザクションのどの文が取ったかは問いません。応答はロケーターを取得した文しか知らないので、行をロックしたかもしれない別の文の後では、どのレベルでも拒否します。テキストの一部しか分からない動的な文の後も同じで、実行時コンテキストはそれぞれ自分の接続を持つので（12-6）、コンテキストごとに記録します。応答は `measured` で ORA-22294、ORA-22920、ORA-24823 を取り、COPY では元に残りがない場合も同じです（ファイルの末尾より後からの LOAD FROM FILE は先に ORA-22994 を返します、T0524）。ガイドは元の終わりに達してもエラーにならないとしか書いておらず（13-10、13-14）、モードとロックはやはりエラーだからです（13-15、13-5）。
  - ほかに見えたもの：ファイルの残りより多い LOADFROMFILE は ORA-22993 と ORA-22994 になりました。データベースを使う `run` は先に長さを聞き、残りだけを送ります（13-14）。ORA-22994 は T0524 で取り入れました（下記）。
- **元の末尾より後のオフセットからの ORA-22994、T0524（2026-12-25）**：元のオフセットが元の末尾より後の LOB COPY と LOAD FROM FILE。Database Error Messages がこのエラーを原因とともに示しているので、点ではありません。これまで応答は何もコピーせず（ただし書き込み先のオフセットまで埋め字を書き）、データベースを使う `run` は何も送っていませんでした。
  - Database Error Messages 19（E95938-07）84-38：ORA-22994 "source offset is beyond the end of the source LOB"、原因 "The source offset for a LOB COPY or LOB LOADFROMFILE is beyond the end of the source LOB"。ORA-22993（原因 2："the end of the source LOB/FILE value was reached before the specified input amount was copied/loaded"）は取りません：Pro\*COBOL Programmer's Guide 10.2 の 13-10 と 13-14 は、そのとき COPY と LOAD がエラーなしで止まるとしています。
  - PL/SQL Packages and Types Reference 19 DBMS_LOB：COPY（GUID-092C14BA）"It is not an error to specify an amount that exceeds the length of the data in the source LOB"、LOADFROMFILE（GUID-25F5EE35）"There is an error if the input amount plus offset exceeds the length of the data in the BFILE"。どちらも末尾より後のオフセットには触れていません。
  - Oracle Database Free 23.26.4 で測定（task コンテナ、SQL\*Plus、書き込み先は FOR UPDATE でロックした行、各ケースはロールバック）：

    | 呼び出し | 結果 |
    | --- | --- |
    | COPY、量 2、XYZ のオフセット 4 または 20 から、ABCDE のオフセット 3 または 10 へ | ORA-22994。変化なし |
    | COPY、量 2、空の CLOB または BLOB のオフセット 1 から、オフセット 10 または 3 へ | エラーなし。長さ 5、埋め字なし |
    | COPY、量 2、空の CLOB のオフセット 2 から | ORA-22994 |
    | COPY、量 5、XYZ のオフセット 2 から、オフセット 10 へ | エラーなし。`ABCDE    YZ`、BLOB はゼロバイト |
    | COPY、量 9、XYZ のオフセット 3 から、オフセット 10 へ | エラーなし。長さ 10 |
    | COPY、量 2、オフセット 20 から、行をロックしていない書き込み先へ | ORA-22920 |
    | COPY、量 2、オフセット 20 から、一時 CLOB へ。READ ONLY で開いたとき | ORA-22994。ORA-24823 |
    | LOADFROMFILE、量 2、HELLO のオフセット 6 から、開いた BFILE | ORA-22994 |
    | LOADFROMFILE、量 2、空のファイルのオフセット 1 または 2 から | ORA-22994 |
    | LOADFROMFILE、量 2、オフセット 6 から、BFILE は開いていない | ORA-22289 |
    | LOADFROMFILE、量 2、オフセット 6 または 20 から、READ ONLY で開いた一時 LOB へ、BFILE は開いていても開いていなくても | ORA-24823 |

  - したがって COPY は書き込み先のモードとロックを先に、LOADFROMFILE は元を先に調べます（T0508：READ ONLY で開いた LOB やロックしていない行へも ORA-22994）。応答はこれらの場所で ORA-22994 を返し、データベースを使う `run` は COPY をそのまま送り、残りのない LOADFROMFILE は求められた量で送ります。
- **OPEN READ WRITE での ORA-22292、T0523（2026-12-25）**：行をロックしていない表の LOB の OPEN READ WRITE。Database Error Messages がこのエラーを原因とともに示しているので、点ではありません。応答はデータベースと同じにこれを返します。
  - Database Error Messages 19（E95938-07）84-11 と 10.2 の 14-43：ORA-22292 "Cannot open a LOB in read-write mode without a transaction"、原因 "An attempt was made to open a LOB in read-write mode before a transaction was started"、処置 "issuing a SQL DML or SELECT FOR UPDATE command"。"Opening the LOB in read-only mode does not require a transaction"。
  - Pro\*COBOL Programmer's Guide 10.2 の 13-14（OPEN）と PL/SQL Packages and Types Reference 19 DBMS_LOB の OPEN（GUID-28A86576）はこれを挙げていません。
  - Oracle Database Free 23.26.4 で測定（task コンテナ、SQL\*Plus で DBMS_LOB のブロック、OPEN の前に DBMS_TRANSACTION.LOCAL_TRANSACTION_ID を表示、各ケースはロールバック）。ことわりのない限り、ロケータは FOR UPDATE なしで取得しました：

    | OPEN READ WRITE の前 | トランザクション ID | 結果 |
    | --- | --- | --- |
    | 何もなし。CLOB と BLOB | なし | ORA-22292 "cannot open a LOB in read/write mode without a transaction" |
    | 別の表の行の UPDATE | あり | 開いた。その後の COPY は ORA-22920 |
    | 別の行の SELECT ... FOR UPDATE | あり | 開いた |
    | その行の SELECT ... FOR UPDATE（ロケータを取得した文） | あり | 開いた |
    | SAVEPOINT | あり | ORA-22292 |
    | どの行も更新しない UPDATE | あり | ORA-22292 |
    | LOCK TABLE ... IN ROW SHARE MODE | あり | ORA-22292 |
    | SET TRANSACTION READ ONLY | あり | ORA-22292 |
    | 失敗した INSERT（ORA-00001） | なし | ORA-22292 |
    | 行の UPDATE の後に CREATE TABLE と DROP TABLE | なし | ORA-22292 |
    | CREATETEMPORARY、その OPEN READ WRITE と WRITEAPPEND | なし | 一時 LOB は開いた。その後 ORA-22292 |
    | 同じ LOB の OPEN READ ONLY | なし | ORA-22292、ORA-22293 より先 |

  - したがって、メッセージのいうトランザクションは行を変更またはロックしたものです。トランザクションの終わり以降に行をロックしうる文がなければ（`lob::cannot_lock`、T0508）、応答はそのようなトランザクションがないとわかるので ORA-22292 を返します。そのような文の後は、どのレベルでも拒否します。
- **`USQ070`、T0518（2026-12-25）**：`EXEC SQL VAR ... IS RAW` または `LONG RAW` の固定長のホスト変数が、それより少ないバイトの RAW またはテキスト（VARCHAR2 の列が返すものなど）から何を受け取るか。どのページにも書かれていないので点とし（[未規定の動作](../unspecified-behaviour.md#exec-sql-の点)）、どのレベルでも拒否します。ホスト変数を埋めるのは SQLLIB なので、Oracle Database Free では測定できません。
  - 検索：Pro*COBOL Programmer's Guide 10.2、4-6（RAW と LONG RAW は「fixed-length binary data」）、4-8（VARRAW）、4-31 の Table 4-9、4-18（「Fetching Truncated Values」）と 4-19（標識変数の値）は長い値のことしか述べていません。23、4.1.2.15（RAW）と 4.1.2.22（VARRAW）。OCI Programmer's Guide 19c、Data Types（RAW、VARRAW：出力の埋め方の記述なし）。
  - 同じページで決まっているので点ではないもの：長い RAW はエラーなしで警告とともに切り詰め、標識変数にその長さが入ります（4-18、4-19。DBMS=V7 または V8 では 7-4）。
- **`USQ078`、T0541（2026-12-25）**：`EXEC SQL VAR ... IS VARRAW` または `LONG VARRAW` のホスト変数が入る量より少ないバイトを受け取ったとき、データの残りが何になるか。どのページにも書かれていないので点です（[マニュアルが決めていない動作](../unspecified-behaviour.md#exec-sql-の点)）。そのバイトは不明で、それを使うプログラムはそこで終わります。
  - 検索：Pro*COBOL Programmer's Guide 10.2、4-8（VARRAW：「to get the length of a VARRAW variable, simply refer to its length field」）、4-6（LONG VARRAW）、4-18 と 4-19（長い値のことだけ）、5-3、7-4、4-31 の Table 4-9。19、4.1.2.22 と 4.6.4.2（出力の VARCHAR：「Pro*COBOL sets the length field」、残りのことはなし）。8.0.5、4-13 から 4-19。受け取ったバイトの後のバイトが何になるかはどれにも書かれていません。
  - T0541 より前は、ゼロのバイト（`PIC X(n)`）または空白（テキストを受け取ったグループ）にしていましたが、それを述べるページはありません。
- **`USQ055`、T0144 で検索（2026-12-25）**：AUTOCOMMIT なしの OpenESQL の実行が正常に終わるとき、COMMIT も ROLLBACK も終えていない変更がどうなるか。どのページにも書かれていません。
  - Visual COBOL 12.0 で "rolled back" を含む OpenESQL のページ：ROLLBACK（gmp1742952484448）、SET AUTOCOMMIT（obl1742952483734）、SQLCLRTRANS（enc1742952483561）、OPTION（pdc1742951808147）、Embedded SQL statements（wmr1742952513950）、SAVEPOINT（xtr1742952483652）。どれも実行の終わりの話ではない。
  - INIT（ibk1742952485065）：PROT は "protects the database when an application terminates abnormally"、つまり異常終了だけ。
  - Database Connections（nbj1742952474252）：INIT のロールバックは異常終了のため。暗黙の接続では "OpenESQL automatically disconnects from the data source when the program terminates" とあるが、開いたトランザクションをコミットするかロールバックするかは書かれていない。
  - Visual COBOL 11.0（日本語版）：AUTOCOMMIT（HRDBRHSQLO06）、ESQLVERSION（HRDBRHSQLO0K）。TRANSACTION（GUID-89019343）は amc.rocketsoftware.co.jp にページがなかった。
  - Server Express 4.0 SP2 と Net Express 4.0（`dbesql.htm`）、Server Express 2.0（`dbembe.htm`）：AUTOCOMMIT と ROLLBACK だけ。
  - トランザクションが何を変えたか（T0521、2026-12-25）：PostgreSQL は行をロックするだけの `SELECT ... FOR UPDATE` にもトランザクション ID を与えるので、`txid_current_if_assigned` ではロックと書き込みを区別できません。メッセージは「行を書いたかロックした」と言います。MySQL は定義文の前後でコミットします（"Statements That Cause an Implicit Commit"、MySQL 8.4 Reference Manual 15.3.3、https://dev.mysql.com/doc/refman/8.4/en/implicit-commit.html、2026-12-25 に読んだ）：DDL と GRANT、REVOKE、TRUNCATE TABLE。TEMPORARY 付きの CREATE や DROP TABLE は除きます。
- **`USQ058`、T0509 で検索（2026-12-25）**：CONNECT RESET（または DISCONNECT）が、その接続の COMMIT も ROLLBACK も終えていない変更をどうするか。どのページにもありません。
  - CONNECT（Visual COBOL 12.0 Linux/UNIX 版の bcj1764777205979）："Resets (disconnects) the specified connection"。トランザクションには触れていません。
  - DISCONNECT（Enterprise Developer 12.0 の iij1742952484981、Visual COBOL 11.0 日本語版の HRDBRHESQL0D、Server Express 5.1 WrapPack 2 の `rhesql0d.htm`）："Closes the connection(s) to a database. In addition, all cursors opened for that connection are automatically closed"。トランザクションには触れていません。
  - データベース接続（nbj1742952474252）：INIT=PROT のロールバックは異常終了のときだけ。
  - Server Express 4.0 SP2（`dbesql.htm`、`dbembe.htm`）：例は COMMIT のあと、またはエラーのあとに切断し、変更がどうなるかは書いていません。
  - ODBC 3 リファレンスの SQLDisconnect：トランザクションが開いていると、ドライバーは SQLSTATE 25000 を返して接続を保つか、ドライバー次第です。
- **`USQ059`、T0509 で検索（2026-12-25）**：-19701 の 2 つのテキスト（"NULL connection name" または "Connection name not found"）と -19702 の 2 つ（"Connection name not found" または "Attempt to close non-existent connection"）のどちらがいつ来るか。どの版も "or" で両方を並べ、ほかのページは触れていません。
  - SQLCODE 値：hqm1742952528237（Visual COBOL と Enterprise Developer 12.0 のメッセージ）、dxt1743377759522（10.0）、dnw1743705313671（9.0）、HRDBRHESQL17（Visual COBOL 3.0、5.0〜8.0、Enterprise Developer 7.0、8.0）、`rhesql17.htm`（Server Express 5.1 WrapPack 2）。
  - Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2（`dbdata.htm`）。
- **`USQ063`、T0510 で検索（2026-12-25）**：結果セットを返す準備済みの文を EXECUTE すると何が返るか。どのページもできないと言うだけです。
  - EXECUTE："Only statements that do not return results are permitted"（Visual COBOL 12.0 の xhp1742952515067、Visual COBOL 11.0 と 3.0、5.0、8.0、10.0 の日本語版の HRDBRHESQL0G、Server Express 5.1 WrapPack 2 の `rhesql0g.htm`）。
  - PREPARE："If the prepared statement is used by an EXECUTE statement, :hvar cannot contain a SQL statement that returns results"（jmt1742952515913、HRDBRHESQL0M）。
  - 動的 SQL（Server Express 4.0 SP2 と 5.1 WrapPack 2 の `dbdyna.htm`）："If a dynamic SQL statement returns a result, you cannot use the EXECUTE statement. Instead, you must declare and use a cursor."
  - SQLCODE 値（hqm1742952528237）：対応するコードはありません。結果の扱いを書いているのは EXECUTE IMMEDIATE だけです：破棄し、行があれば +1（ezh1742952515167）。
- **`USQ064`、T0510 で検索（2026-12-25）**：動的 SQL のテキストが許されないものを持つとき、または USING のホスト変数の数がパラメーター マーカーの数と違うとき何が返るか。ページは何が許されないかを言い、何が起こるかは言いません。
  - PREPARE（jmt1742952515913、HRDBRHESQL0M）：ホスト変数と注釈、SELECT INTO、埋め込み SQL 専用のキーワードは持てません。
  - EXECUTE IMMEDIATE（ezh1742952515167、HRDBRHESQL0H）：パラメーター マーカーとホスト変数は持てません。
  - EXECUTE（xhp1742952515067、HRDBRHESQL0G）と OPEN（xth1742952515813、HRDBRHESQL0L）：数は "must match"。
  - SQLCODE 値（hqm1742952528237）：-19199 "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement" はキーワードを挙げず、-19313 "Too few host variables" はいつ返るかを書いていません。-19957 "Statement text not found or empty" は空のテキストが受け取ります。
  - Server Express 4.0 SP2 と 5.1 WrapPack 2 の `dbdyna.htm`：同じ規則だけです。
- **`USQ065`、T0510 で検索（2026-12-25）**：現在の接続が PREPARE のときの接続と違うとき、EXECUTE または準備済みの文のカーソルの OPEN がどちらの接続で動くか。どのページにもありません。
  - PREPARE（jmt1742952515913、HRDBRHESQL0M）、EXECUTE（xhp1742952515067、HRDBRHESQL0G）、OPEN（xth1742952515813、HRDBRHESQL0L）：接続には触れていません。
  - DECLARE CURSOR（HRDBRHESQL08）：`AT db_name` で宣言したカーソルだけが、それを参照する文でその接続に切り替わります。
  - SET CONNECTION（HRDBRHESQL0W）、CONNECT（bcj1764777205979）：どれが現在の接続かだけで、準備済みの文には触れていません。
  - Server Express 4.0 SP2 と 5.1 WrapPack 2 の `dbdyna.htm`：やはりありません。
- **`USQ057`、T0473 で検索（2026-12-25）**：Pro\*COBOL の SQLERRD(1)、(2)、(4)、(6) に SQLLIB が何を残すか。どのガイドもこれらを将来の使用のために確保しており、値を示していません。
  - Pro\*COBOL Programmer's Guide、8.3.4.5 "SQLERRD"："SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use."、(4)、(6) も同じ。8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19（p. 8-9）、23（p. 8-9）、26；日本語版 19 と 26、GUID-FC85E714。Programmer's Guide to the Oracle Precompilers 1.8 第 8 章 "SQLERRD" も同じです。
  - 図 8-2 は `SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL` を VALUE なしで宣言します。SQLERRD(3) は処理した行数、SQLERRD(5) は解析エラーのオフセットです（19、8.3.3.4）。
  - Oracle Database Free で Pro\*C プリコンパイラを動かして SQLLIB が書く値を見ることを提案しましたが、採用されませんでした：プリコンパイラは許された情報源ではありません（ユーザー、2026-12-25）。そのため `measured` レベルはありません。
  - Db2 for z/OS 側の SQLERRD(1) を含む完全な記録は[検索記録](README.md#sqlerrd1procobol-と-db2-for-zost04732026-12-25)にあります。
- **`USQ067`、T0522 で検索（2026-12-25）**：COMMIT または ROLLBACK ... RELEASE のあと、CONNECT の前の文が何を返すか。ガイドは、RELEASE がログオフすることと、プログラムがデータを問い合わせたり変更したりする前にログオンしなければならないことしか書いていません。
  - Pro\*COBOL Programmer's Guide 10.2：3-1（"must log on to Oracle before querying or manipulating data"）、3-11 と 3-12（RELEASE は "logs off the database"）、3-14（Using the RELEASE Option、プログラムの終わりについてだけ）、9-10（Method 2："you log off and reconnect" のあとは PREPARE し直す）、Table 8-4（8-23〜8-26：SQLSTATE 08003 "connection does not exist" に Oracle エラーがない）、Table E-2（E-3：各文の目的）、12-6（ENABLE THREADS は最初の実行文）と 12-8（CONTEXT ALLOCATE を CONNECT の前に実行する例）。AUTO_CONNECT（14-10）は最初の実行文のときだけ接続します。19c も同じ文です。
  - Oracle Database Error Messages 8.0.5（15-73）、19 と 21（72-15）：ORA-01012 "not logged on"。原因はホスト言語のプログラムがログオンせずに Oracle の呼び出しをしたことで、OCI の言葉（OLON、OLOGON）で書かれ、プリコンパイラの文のことではありません。SQLLIB のメッセージ SQL-02100〜SQL-02140 にも該当するものはありません（SQL-02125 は接続がないときのエラーのテキストの話です）。
  - SQLLIB は Pro\*COBOL を持たない Oracle Database Free では測定できません。
- **`USQ081`〜`USQ088`、T0512 で検索（2026-12-25）**：OpenESQL が値を切り詰めるとき、下記の場合のホスト テーブル、`COMP-1` を超える倍精度数で何が起きるか。ページは通常の場合を決めていますが、これらは決めていません。
  - `reference/micro-focus/` で検索：Visual COBOL 8.0（英）、11.0（日）、12.0（英）の OpenESQL のページ、"truncat"（8.0、12.0）か「切り捨て」（11.0）を含むすべてのページ、"indicator variable" か「標識」を含むすべてのページ。
  - 切り詰め（`USQ081`〜`USQ084`）：The SQLCA Data Structure（12.0 の iaf1742952518103、11.0 と 8.0 の HRDBRHESQL15）は切り詰めの `SQLWARN1` と 1 つの SQLCODE と SQLSTATE を示します。SQLSTATE Values（HRDBRHESQL16）は `01004`、SQLSTATE（12.0 のメッセージの fne1742952527671）はクラス 01 の SQLCODE +1 とドライバーのメッセージを示します。SELECT INTO（HRDBRHESQL0T："If data is truncated, the value of sqlwarn1 is set to 'W'"）と Variable-length Character Strings（BKDBDBDTYPU015："the data is truncated and the SQLWARN1 flag ... is set"）は値を切り詰めると述べますが、文字のどこで切るかも、標識変数が何を得るかも述べていません。固定長バイナリ、VARBINARY、BLOB のページ（GUID-54084BF1、GUID-F8175EF7、GUID-A4949848）もバイトについて同じです。GET DIAGNOSTICS（GUID-4A30C0B6）は切り詰めた列ごとにレコードを持ちますが、標識変数には触れません。EXTENDEDINDICATOR（GUID-8984903C）と FETCH（HRDBRHESQL0I）は切り詰めた値の長さを示しません。切り詰めが 2 行の SELECT INTO の 21000 と `SQLWARN4`（CHECKSINGLETON、HRDBRHSQLO0B）と重なるとき、どの SQLCODE と SQLSTATE になるかを述べるページはありません。
  - ホスト テーブル（`USQ085`〜`USQ087`）：SELECT INTO（HRDBRHESQL0T）は "either the maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest" まで埋め、テーブルでないホスト変数の SELECT INTO が捨てた行には `SQLWARN4` を示しますが、テーブルでも同じかは述べず、見つかった行が少ないときの SQLCODE も示しません。INSERT（HRDBRHESQL0K）、UPDATE（HRDBRHESQL11）、DELETE（HRDBRHESQL0B）は "once for each set of array elements" 実行され、PARAMARRAY（HRDBRHSQLO0V）はそれらをパラメーター配列としてバインドします。あるセットが失敗したとき何が起きるかを述べるページはありません。
  - `COMP-1`（`USQ088`）：SQL/COBOL Data Type Mappings（12.0 の uie1742952528511、11.0 の HRDBRHESQL13）は `SQL_REAL` を `COMP-1` に、`SQL_DOUBLE` を `COMP-2` に対応させます。SELECT INTO（HRDBRHESQL0T）は "The data type and length of the host variable must be compatible with the value assigned to it" と述べますが、そうでないとき何が起きるかは述べていません。SQLCODE の一覧（hqm1742952528237）にも対応するコードはありません。
  - Micro Focus は実測できないので、これらに値はありません。
- **`USQ098`〜`USQ102`、T0637 で検索、`USQ103`、T0601 で検索（2026-12-26）**：OpenESQL の `SET OPTION` が定めていないところ、行や列のないレコードの `ROW_NUMBER` と `COLUMN_NUMBER`、`FOR` が 0 以下の文の SQLCODE。どれもページは決めていません。
  - `reference/micro-focus/` で検索：SET OPTION（11.0 と 12.0 の zao1742952516965、2.1〜10.0 の HRDBRHESQL0X。日付と時刻のオプションは 3.0 から）には値と "see the equivalent SQL Compiler Directive Options topic" があり、範囲も `DEFAULT` と `EXTERNAL` の説明もありません。指令 DATE（gxg1742952483267。その `EXTERNAL` は Oracle の形式）、TIME（lnr1742952483182、`EXTERNAL` なし）、DATEDELIM（erg1742952523196）、TIMEDELIM（ica1742952526758）、TSTAMPSEP（kih1742952526947）、DETECTDATE（xcz1742952523748）は "Behavior at run time: Source file" です（GUID-710A224F）。SET TRACELEVEL（dkf1742952517148）は自分の `DEFAULT` が何をするかを述べています。CONNECT（bcj1764777205979）は `APPLICATION` と `HOST` に触れていません。GET DIAGNOSTICS（ykl1742952515265、GUID-4A30C0B6）は "The row number associated with the diagnostic record" です。
  - `FOR`：ホスト配列（Visual COBOL 11.0 と Enterprise Developer 2.3 の BKDBDBHOSTU002。Net Express、Server Express、Reuze の `dbhost.htm`、"The FOR Clause"）によれば、処理する要素の数は、`FOR` のあるどの文でも、次元と `FOR` のうち最小のもので、0 以下なら行を処理しません。INSERT、FETCH、SELECT INTO、UPDATE、DELETE、EXECUTE、CALL の各ページと SQLCODE の一覧（hqm1742952528237）は 0 に触れていません。
  - 値の根拠とした ODBC：Microsoft の SQLGetDiagField で、`SQL_NO_ROW_NUMBER` と `SQL_NO_COLUMN_NUMBER` は -1、`SQL_ROW_NUMBER_UNKNOWN` と `SQL_COLUMN_NUMBER_UNKNOWN` は -2 です。`APPLICATION` と `HOST` のキーワードは、Microsoft の "DSN and connection string keywords and attributes"（`APP`、`WSID`）、IBM Db2 11.5 の `ClientApplName` と `ClientWrkStnName`、psqlODBC の `pqopt` です。
  - ウェブ（Playwright 経由）：Google は 429、DuckDuckGo は確認画面、Bing は英語でも中国語でも使える結果がありませんでした。Yahoo! JAPAN（英語、日本語、中国語）では、`SET OPTION` は amc.rocketsoftware.co.jp の Enterprise Developer 2.3 の索引ページと 3.0 の DETECTDATE、`ROW_NUMBER` は Visual COBOL 4.0 の GET DIAGNOSTICS、`FOR` は Visual COBOL 6.0 のホスト配列、`SE/books/dbhost.htm`、`reuze/60d/dbhost.htm`、そして docs.rocketsoftware.com の COBOL-IT の手引き（開いても本文なし）が見つかりました。
  - Micro Focus は測定できません。`unguaranteed` の値と、2 つの点に値がない理由は [unspecified-behaviour.md](../unspecified-behaviour.md#exec-sql-の点) にあります。
- **`USQ091`、`USQ092`、`USQ094`、T0624 で検索（2026-12-26）**：OpenESQL の `SET :h = OPTION ...` が何を返すか、`GET DIAGNOSTICS` がページの書いていないところで何を返すか。`USQ094` は正常に終わった文のメッセージです。どれもページは定めていません。
  - `reference/micro-focus/` で検索：SET host_variable（11.0 と 12.0 の dvh1742952516867、Visual COBOL 3.0〜11.0 と Enterprise Developer 3.0〜11.0 の英語版と日本語版の GUID-AA126AF6）は "Provides information about OpenESQL connections and databases" と、`CURRENT CONNECTION` と `CURRENT DATABASE` が返すものを述べます。`OPTION` は構文と 2 つの例にだけあります。SET OPTION（zao1742952516965、HRDBRHESQL0X）はこの文に触れません。SQL Error Mapping（12.0 の rzl1742952189757、11.0 の GUID-7736738D）はエラー マップをレコードにも適用し、`~` では空白にします。GET DIAGNOSTICS（12.0 の ykl1742952515265、2.2〜11.0 の GUID-4A30C0B6）："The message text associated with the diagnostic record"（例が各レコードについて表示します）、"In most cases when a statement executes successfully, only one record is generated"、"has no effect on the SQLCA or SQLSTATE, SQLCODE"、そして `INSERT`、`UPDATE`、`DELETE`、`FETCH` の `ROW_COUNT`。WHENEVER（HRDBRHESQL12）は "after running an Embedded SQL statement" に SQLCODE によって働きます。FETCH、位置指定と探索の `UPDATE` と `DELETE`、`INSERT` のページは GET DIAGNOSTICS を関連項目として挙げるだけです。
  - Web（Playwright 経由）：Google は 429、DuckDuckGo は人間確認を表示、Bing は英語では無関係なページ、中国語では結果なし。Yahoo! JAPAN は英語、日本語、中国語のどれでも amc.rocketsoftware.co.jp のページだけを見つけました：Enterprise Developer 3.0 の SET host_variable と GET DIAGNOSTICS、2.2 と 2.3 の目次、Visual COBOL 7.0 の OpenESQL エラー メッセージ、OpenESQL の紹介資料 2 件。
  - Micro Focus は測定できません。`USQ094` は `unguaranteed` で空白です。ほかの点に値がない理由は [unspecified-behaviour.md](../unspecified-behaviour.md#exec-sql-の点) にあります。
- **`USQ110`、T0616 で検索（2026-12-26）**：レベル 49 の 2 項目からなり、バイトがテキストでないか、バイナリ列に送る集団項目を、OpenESQL が `VARCHAR` として送るか `VARBINARY` として送るか。ページが決めているのは、何を受け取るかと、動的 SQL 文、`ALLOWNULLCHAR`、SQL TYPE のホスト変数がバイナリ列にデータを入れられること（tvg1742952540748）です。それらを使わない静的な文が何を送るかは決めていません。
  - `reference/micro-focus/` で検索：Variable-length Binary Strings（Visual COBOL 12.0 の tvg1742952540748、11.0 の GUID-F8175EF7）はこの集団項目を 3 つ目の形 `varbin-field3` とし、`SQL TYPE IS VARBINARY` を勧めています。Variable-length Character Strings（xmk1742952487196、BKDBDBDTYPU015）は同じ集団項目を `VARCHAR` に使います。SQL/COBOL Data Type Mappings（uie1742952528511、HRDBRHESQL13）は `SQL_VARBINARY` を `SQL TYPE VARBINARY(n)` だけに対応させます。Server Express と Mainframe Express Reuze の `dbdtyp.htm` と `dbhost.htm` はレベル 49 を `VARCHAR` 用としています。
  - Web（Playwright 経由）：Google は 429、DuckDuckGo は人かどうかの確認、Bing は無関係なページでした。Yahoo! JAPAN では、日本語と英語で Enterprise Developer 6.0 の OpenESQL アシスタントのオプション（GUID-94901744、`VARCHAR` 用の「Use level 49」）、`SE50/dbhost.htm`、`SE50/dbdtyp.htm`、Visual COBOL 8.0 の指令が見つかりましたが、どれにも `VARBINARY` はありません。中国語では何も見つかりませんでした。
  - パラメーターがバイナリかどうかはドライバーから分かります。「SQLDescribeParam returns the description of a parameter marker associated with a prepared SQL statement」（Microsoft の ODBC API reference）。すべてのパラメーターに同じ型を返すドライバーもあります。「If the SQLDescribeParam function is enabled, the SQL_VARCHAR data type is returned for all parameters」（Oracle Database Development Guide 19c、ODBC ドライバー）。MySQL Connector/ODBC のページは読めなかったので（2,275 バイト、本文なし）、`kind = "mysql"` では型を不明とします。
  - Micro Focus は測定できず、値も記録しません。テキストとしてはデータベースがバイトを変換するか拒否し、バイトとしては `VARCHAR` 列が受け取らないためです。
- **`USQ113`、T0616 で検索（2026-12-26）**：パラメーターがバイナリかどうかをドライバーが教えないとき、動的 SQL や `ALLOWNULLCHAR` のある静的な文が、レベル 49 の 2 項目からなる集団項目のテキストをどう送るか。決めているページはありません。
  - `reference/micro-focus/` で検索：上の `USQ110` のページ。ALLOWNULLCHAR（Visual COBOL 12.0 の amb1742952491182）は `PIC X` だけ、DESCRIBEVARCHAR49（sub1742952523574）は `DESCRIBE` と `PREPARE` だけについて述べています。`SQLDescribeParam` があるのは DETECTDATE（xcz1742952523748、2.2 から 9.0 の HRDBRHSQLO0J）だけで、`SERVER` は日付と時刻のために「Issues SQLDescribeParam calls to the DBMS」とあります。Server Express 2.0 の `dbodbc.htm` には「results in all parameters being described with a data type of SQL_VARCHAR」というドライバーがあります。
  - Web（Playwright 経由）：Google は 429、DuckDuckGo は人かどうかの確認、Bing には OpenESQL のページがありませんでした。Yahoo! JAPAN では、英語で上の GUID-94901744 と Visual COBOL 9.0 の DESCRIBEVARCHAR49、日本語で Net Express と Server Express からの Visual COBOL 8.0 の互換性ガイド（題名だけで、読んでいません）が見つかり、中国語では何も見つかりませんでした。
  - Micro Focus は測定できません。`unguaranteed` の `varchar` は、静的な文がこの集団項目を送る `VARCHAR` の形（xmk1742952487196）によります。
- **`USQ114`、2026-12-26 に検索**：呼び出しが戻り値と出力パラメーターのために返す行がないか 2 行以上あるとき、その呼び出しのカーソルの `CLOSE` でホスト変数に何が入るか。決めているページはありません。
  - `reference/micro-focus/` で検索：OPEN（Visual COBOL 5.0 から 11.0 の HRDBRHESQL0L、12.0 の xth1742952515813）によると、戻り値か出力パラメーター（または両方）と結果セットを返すプロシージャの出力ホスト変数は、`CLOSE` が更新します。CLOSE（HRDBRHESQL05）、Working with Stored Procedures and Result Sets（yiw1742952217328、BKDBDBESQLS017）、CALL（iaq1742951816041）、EXECSP（gmc1742952483983）、Net Express の `dbesql.htm` と `dbstpc.htm` は、行の数について述べていません。
  - Web（Playwright 経由）：Google は 60 秒以内に応答せず、DuckDuckGo は人かどうかの確認、Bing は無関係なページでした。Yahoo! JAPAN では英語と日本語で、Visual COBOL 8.0 の BKDBDBESQLS017、Mainframe Express Reuze 6.0d の `dbesql.htm`、Enterprise Developer 2.2 Update 2 の BKDBDBESQL、Enterprise Developer 2.3 Update 1 の既知の問題 GUID-1F1C4505 が見つかり、この 4 つは読みました。Visual COBOL 7.0 の GUID-D8BCDC19、Server Express の `dbembe.htm`、DECLARE CURSOR（vrs1742952484075）は見つかっただけで、Web では開いていません。中国語では Oracle の記事だけでした。
  - Micro Focus は測定できないので、値はありません。
- **`EXECSP` の方向、2026-12-26 に検索**：その `OUT` を `INOUT` パラメーターに使えるか。`CALL` のものと同じく使えます。
  - Net Express 5.1 の `dbesql.htm` と Enterprise Developer 2.2 Update 2 の BKDBDBESQL は、両方の文のパラメーターに同じ語を挙げています（「indicate the parameter type: IN, INPUT, INOUT, OUT, OUTPUT」）。`EXECSP` のページ（gmc1742952483983）には `OUT` と `OUTPUT` だけがあり、文法もこの 2 つだけを受け付けます。
- **PostgreSQL がどのルーチンを呼び出すか**：PostgreSQL 16 のドキュメントの「Function Type Resolution」（10.3）、「CALL」、「pg_proc」、「pg_cast」、「pg_type」、「Constants」（4.1.2）。`CALL` の `OUT` パラメーターの引数は評価されず、NULL を書くのが慣例です。
- **呼び出しの中の数値の型**：Visual COBOL 12.0 には整数型ごとにホスト変数を挙げたページがあります。Small Integer（jaa1742952539433、「a 2-byte integer」）と Integer（kpz1742952539497、「a 4-byte integer」）は `COMP`、`COMP-5`、`COMP-X`、`BINARY`、Big Integer（ocn1742952539566、「an 8-byte integer」）は `COMP-3` と `COMP-5` の `PIC S9(18)`、`COMP-5` と `COMP-X` の `PIC X(8)` です。SQL/COBOL Data Type Mappings（uie1742952528511）は、最初の 2 つに `COMP-5` だけを挙げ、`PIC S9(18) COMP-3` を `SQL_BIGINT` としますが、`COMP-3` は `SQL_DECIMAL` でもあります。ここでは `numeric` として送ります。`PIC S9(18) COMP` はどのページにもありません。
- **`USQ111`、T0513 で検索（2026-12-26）**：OpenESQL の `INIT` のあるプログラムが、EXEC SQL の文の実行のあとに始まるとき、または `ENTRY` を持つときに、接続がどうなるか。
  - `reference/micro-focus/` で検索：INIT（Visual COBOL 12.0 の ibk1742952485065、3.0 から 11.0 の HRDBRHSQLO0P）は「the first SQL program executed in a run unit」のためのもので、そうでなければ「could cause your program to terminate abnormally」とあります。DB（njx1742952484881）、PASS（kwt1742952485167）、Database Connections（nbj1742952474252）、Net Express の `dbesql.htm`（「the compiler inserts a call at the start of the program」）は、2 回目の開始も `ENTRY` も挙げていません。Net Express 4.0 の `bkmc.pdf` の 44 ページは、Db2 の `INIT` をアプリケーションで 1 回だけとしています。
  - 接続の失敗はページが定めているので、`UDI012` を廃止しました。SQLCODE は -1、「Autoconnect failure」です（hqm1742952528237）。
- **`USQ112`、T0513 で検索（2026-12-26）**：ストアド プロシージャがカーソルのない `CALL` や `EXECSP` に結果セットを返すときに、プログラムが何を得るか。
  - `reference/micro-focus/` で検索：Working with Stored Procedures and Result Sets（Visual COBOL 12.0 の yiw1742952217328、11.0 の BKDBDBESQLS017）は先にカーソルを宣言するように求めています。CALL（iaq1742951816041、HRDBRHESQL04）、EXECSP（gmc1742952483983）、GET NEXT RESULT SET（qez1742952484255）は、カーソルのない場合を述べていません。
- `USQ111` と `USQ112` の Web（Playwright 経由）：Google は 429、DuckDuckGo は人かどうかの確認、Bing は無関係なページで、中国語では何も見つかりませんでした。Yahoo! JAPAN では：
  - 英語：Mainframe Express Reuze 6.0d の `dbesql.htm`、Enterprise Developer 2.3 と Visual COBOL 8.0 の BKDBDBESQLS017、Enterprise Developer 2.2 Update 2 の BKDBDBESQL、Visual COBOL 7.0（GUID-D8BCDC19）と Enterprise Developer 2.3 Update 1（GUID-1F1C4505）の既知の問題。
  - 日本語：Server Express の `dbembe.htm` と、上の `bkmc.pdf`。
  - 既知の問題の内容は OPEN（5.0 から 11.0 の HRDBRHESQL0L）と同じです。`OPEN` で呼び出して結果セットを返すプロシージャの出力ホスト変数は、カーソルを閉じるときに更新されます。そのため、これは実装してあり、点ではありません。
- Micro Focus は測定できず、どちらの点にも値はありません。どの選択（最初の接続を残す、新しく接続する、エラーにする。行を捨てる、エラーにする）も推測になるためです。
- **`USQ090`、T0580 で検索（2026-12-26）**：OpenESQL の `OPEN` の `USING` にあるホスト テーブルが何をするか。ページが決めているのは `INSERT`、`UPDATE`、`DELETE`、`SELECT INTO`、`FETCH`、`CALL`、`EXECUTE` のホスト テーブルで、`OPEN` のものではありません。
  - `reference/micro-focus/` で検索：ホスト配列（Enterprise Developer 2.3（日本語）の BKDBDBHOSTU002 と、このために取得した Visual COBOL 11.0（日本語）の同じページ。Visual COBOL 9.0、10.0 と Enterprise Developer 11.0 も同じバイト）は、ホスト配列を `INSERT`、`UPDATE`、`DELETE` の入力と `SELECT`、`FETCH` の `INTO` に使い、「CALL、EXECUTE、INSERT、または UPDATE の複数操作」を実行できるとしています。`OPEN` は挙げていません。OPEN（ここにある 30 版の HRDBRHESQL0L、12.0（英語）の xth1742952515813）の `USING :hvar` は「パラメーター マーカーに対応する一つ以上の入力ホスト変数」で、配列も `FOR` もありません。一方 EXECUTE（xhp1742952515067）、EXECUTE IMMEDIATE（ezh1742952515167）、CALL（iaq1742951816041）、EXECSP（gmc1742952483983）には `FOR :host_integer`、「処理されるホスト配列要素の最大数」があります。ARRAYCHECK（hwn1742952522094）は標識変数の配列を調べるだけです。
  - Playwright でのウェブ検索：Google は 429、DuckDuckGo は確認画面、Bing は '"OpenESQL" "OPEN" cursor "USING" "host array"' と "OpenESQL OPEN USING 主机数组" に無関係なページ、Yahoo! JAPAN（"OpenESQL OPEN USING ホスト配列"）は上の Enterprise Developer 2.3 の ホスト配列 のページ、2.2 U2 の OpenESQL の概要、他の製品の Oracle と IBM のページ、（'"OpenESQL" "OPEN" "host array" USING'）は docs.rocketsoftware.com の FETCH のページと 404 を返す COBOL-IT のページを返しました。
  - Micro Focus は実測できないので、値はありません。
- **`USQ089`、T0576 で検索（2026-12-26）**：OpenESQL のホスト テーブルへの `FETCH` が行を取得したが、処理する要素より少ないときの SQLCODE。ページが決めているのは、行がもうないとき（100）と `SQLERRD(3)`（この `FETCH` の行数）で、この場合ではありません。
  - `reference/micro-focus/` で検索：FETCH（Visual COBOL 11.0（日本語）と Enterprise Developer 3.0〜11.0（日本語）の HRDBRHESQL0I（2.1〜2.3 は最初の文だけ）、12.0（英語）の wyi1742952484157）は「取得できる行がこれ以上ない場合は、SQLCODE が 100、SQLSTATE が「02000」に設定されます」「実行後は、処理された要素の数が SQLERRD(3) に含まれます。FETCH では、これは実際に取得した行の数になります」、`FOR :host_integer` は「処理されるホスト配列要素の最大数」です。Embedded ADO の FETCH（tjq1742952519083）も同じです。Visual COBOL 11.0（日本語）で ホスト配列、12.0（英語）で "host array" を含むすべてのページ：SELECT INTO（HRDBRHESQL0T。SELECT INTO の行を示し、この SQLCODE ではない）、INSERT（HRDBRHESQL0K）、ARRAYCHECK、PREFETCH、OpenESQL Assistant の配列 FETCH（HCOMTHESQL18、Auxiliary Code tab）。最後の短いバッチに触れるものはありません。
  - amc.rocketsoftware.co.jp の Server Express 4.0（日本語）：`SE/books/dbembe.htm`（FETCH、上と同じ内容）と `SE/books/dbdata.htm`（OpenESQL の `SQLERRD(3)` は「影響を受ける行の数」。そこにある FETCH の累計は DB2 のもの、5.1.6.2）。
  - Playwright でのウェブ検索：Google は 429、Bing は英語の検索に無関係なページ、中国語の検索（"OpenESQL FETCH 宿主数组 SQLCODE 100 SQLERRD"）に結果なし、DuckDuckGo は確認画面、Yahoo! JAPAN（"OpenESQL FETCH ホスト配列 SQLCODE 100 SQLERRD(3)"、'"OpenESQL" "array fetch" SQLCODE 100 last rows'）は ED 3.0 と 7.0 の FETCH ページと docs.rocketsoftware.com（同じ内容）、上の Server Express の本、Oracle Pro*C（累計）と Db2 for z/OS（行セットに足りないときの +100）のページを見つけましたが、これらはほかの製品です。
  - Micro Focus は実測できないので、値はありません。
- **`USQ077`、T0552 で検索（2026-12-25）**：開いていないカーソルの FETCH と CLOSE が何を返すか。閉じたカーソルの CLOSE は決まっています。その FETCH と、一度も開いていないカーソルの CLOSE は決まっていません。
  - Pro\*COBOL Programmer's Guide 10.2：5-11（"You cannot fetch from a closed cursor because its active set becomes undefined"）、E-10（"Rows cannot be fetched from a closed cursor"）、14-22（MODE=ANSI："You cannot open a cursor that is already open or CLOSE a cursor that is already closed"）、3-16（COMMIT 後の FOR UPDATE のカーソルの FETCH は "generates a Fetch out of Sequence error"）、Table 8-4（8-24：ORA-01001〜ORA-01003 と SQL-02114 は SQLSTATE 24000）。FETCH のエラーは書かれていません。19 と 26 も同じ文です。
  - Oracle Database Error Messages 19（154-2）と 21（158-2）：SQL-02114 "Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor"、"An attempt was made to CLOSE a cursor that was already CLOSEd with MODE={ANSI|ANSI14}. A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}."。これで CLOSE のやり直しは決まりますが、一度も開いていないカーソルについては何も言っていません。
  - Oracle Database Error Messages 19（72-13）と 21（72-14）：ORA-01001 "invalid cursor"。原因はホスト言語の呼び出しでの無効なカーソルで、プリコンパイラの文ではなく OCI（OOPEN、OLON）の言葉で書かれています。
  - Programmer's Guide to the Oracle Precompilers 1.8（1997）：Table 6-4 "close an already CLOSEd cursor"：MODE=ANSI では error -2114、MODE=ORACLE では no error；第 4 章（"You cannot fetch from a closed cursor"、MODE={ANSI|ANSI14} では COMMIT がすべての明示カーソルを閉じる）；付録 F の CLOSE（"Rows cannot be fetched from a closed cursor"）。FETCH のエラーはここにもありません。
  - Pro\*C/C++ Programmer's Guide 19c、"Datatypes and Host Variables"："You cannot FETCH from a CLOSEd cursor variable"、エラーは書かれていません。
  - SQLLIB は Oracle Database Free では測定できません。Pro\*COBOL がないからです。
  - T0547 のブラウザ検索（Yahoo! JAPAN、docs.oracle.com、Oracle のエラー・ヘルプ）：それ以上はなし（[検索の記録](README.md#exec-sql-browser-search-t0547)）。
- **開いているカーソルの OPEN、T0559 で確認（2026-12-25）**：決まっており、未規定の点ではありません。MODE=ORACLE では開き直し、MODE=ANSI、ANSI14 と ANSI13 では SQL-02117、SQLSTATE 24000 です。
  - Oracle Database Error Messages 19（154-3）と 21（158-3）：SQL-02117 "Invalid SQL Cursor usage: trying to OPEN an OPENed cursor"、"An attempt was made to OPEN a cursor that was already OPENed with MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE."
  - Programmer's Guide to the Oracle Precompilers 1.8（1997）：Table 6-4 "open an already OPENed cursor"：MODE=ANSI では error -2117、MODE=ORACLE では no error（DBMS=V7 と V6）。
  - Pro\*COBOL Programmer's Guide 10.2：14-22（MODE=ANSI："You cannot open a cursor that is already open ... (When MODE=ORACLE, you can reOPEN an open cursor to avoid re-parsing.)"）、5-11（"When MODE=ANSI, you must close the cursor before reopening it"）、C-5（開き直しは Oracle の拡張）、8-24 の Table 8-4（SQL-02117 の SQLSTATE は 24000）。ガイドは MODE=ANSI だけを挙げ、Error Messages は ANSI14 と ANSI13 も挙げており、矛盾するページはありません。
  - 決まっていないこと：REQUEST BEGIN または END が閉じたかもしれないカーソルがまだ開いているか（26、5.10）。そのため MODE=ANSI、ANSI14 または ANSI13 ではその OPEN を拒否したままです。
- **`USQ072`、T0511 で検索（2026-12-25）**：どの接続でもない名前への SET CONNECTION がどの SQLCODE になるか。どのページにもありません。
  - SQLCODE Values（hqm1742952528237）：-19701 は "NULL connection name" または "Connection name not found"、-19702 は "Connection name not found" または "Attempt to close non-existent connection"。どちらも "occur when a program refers to a connection which does not exist"。
  - SET CONNECTION：Visual COBOL 12.0 の yfj1742952516683、Visual COBOL 3.0 から 11.0 と Enterprise Developer 2.1 から 11.0 の HRDBRHESQL0W（`reference/micro-focus/`）：エラーを挙げていません。
  - Net Express 4.0 の `dbesql.htm`：接続についての文で SET CONNECTION に触れるだけで、エラーはありません。
- **`USQ071`、T0525（2026-12-25）**：TYPE が RAW の型で DATA のない ANSI の項目を GET DESCRIPTOR ... DATA で別の種類のホスト変数に入れること、または別の TYPE の項目を RAW のホスト変数に入れること。検索（読んだうえで、各版のガイドのテキストを語句で検索）：
  - Pro\*COBOL Programmer's Guide 10.2：10-4（FETCH の後に GET DESCRIPTOR が返されたデータを受け取る）、10-11 と 10-12（GET DESCRIPTOR の Usage Notes：「For both input and output, you must set the type to be the external type of your host variable」）、4-31 ページの表 4-9（列とホスト変数の間の変換。RAW を文字のホスト変数に入れると 16 進文字、注 3）、11-12 ページの表 11-2（コード）。ある型の項目から別の型のホスト変数へ GET が何を渡すかは、どれも述べていません。
  - 12.2、19、26 のガイドの同じ Usage Notes（`reference/oracle/pro-cobol-*-programmers-guide.pdf`、語句 "external type of your host variable"）。それ以上の記述はありません。
  - この変換はデータベースではなく SQLLIB が行います。Oracle Database Free では実測できないので、この点に元はありません（スコープ `SQL`）。
  - 同じページで決まり、点ではないもの：RAW の型の項目はバイトを保ちます（10-12 と表 4-9）。SELDVTYP が RAW の型の SQLDA のバッファもバイトを受け取ります。「These codes determine how Oracle data is converted when stored in the data buffers」（10.2、11-7）だからです。
  - T0547 のブラウザ検索（Yahoo! JAPAN、docs.oracle.com、Oracle のエラー・ヘルプ）：それ以上はなし（[検索の記録](README.md#exec-sql-browser-search-t0547)）。
- **`USQ093`、T0561（2026-12-26）**：NATIONAL_CHARACTER が 2 で DATA のない ANSI の項目の RETURNED_OCTET_LENGTH が、どの文字セットのバイト数か。どのページも述べていません。
  - Pro\*COBOL Programmer's Guide 10.2、10-12：Table 10-4「Length of the returned data in bytes」、Usage Notes「The fields OCTET_LENGTH and RETURNED_OCTET_LENGTH are the lengths in bytes」。手元にある 8.1.5 から 26 までの 16 版のガイドで同じです（テキストを語句で検索）。8.0.5 には ANSI 動的 SQL がありません。
  - Pro\*COBOL Developer's Guide 26、4.10.7（この表は 11.1 以降のガイドにあります）：データの文字セットは、PIC X か PIC N か、CHARSET_PICX、CHARSET_PICN、NLS_NCHAR の設定の有無によって NLS_LANG か NLS_NCHAR になります。DATA のない項目にはホスト変数がありません。
  - Pro\*C/C++ Programmer's Guide 18、19、26、「ANSI Dynamic SQL」、GET DESCRIPTOR（`docs.oracle.com/en/database/oracle/oracle-database/<version>/lnpcc/ANSI-dynamic-SQL.html`）：同じ文で、文字セットの記述はありません。
  - 数えるのはデータベースではなく SQLLIB です。Oracle Database Free では実測できません（スコープ `SQL`）。
  - 検索エンジン：Google の `/sorry/`（429）と DuckDuckGo（画像認証）は回避していません。Bing は英語の検索に「returned」の辞書ページだけを返しました。Yahoo! JAPAN で英語、日本語、中国語の 6 回の検索（`"RETURNED_OCTET_LENGTH"` に Oracle NCHAR、Pro\*COBOL character set bytes、`site:docs.oracle.com`、各国語文字 バイト単位、国家字符集 字节 描述符など）：上の Pro\*COBOL と Pro\*C のガイドと、他製品（Fujitsu、ECPG、GaussDB）のガイドが見つかり、後者は証拠になりません。
- **`USQ095`、T0632（2026-12-26）**：2 バイトの 2 進数でない Method 4 の標識変数（PIC S9(9) COMP の表など）が何を受け取るか。どのページも述べていません。SELDI/BNDDI の標識変数が 2 バイトの整数であることは、同じ検索で確定しました。
  - Pro\*COBOL のガイド 1.8（Supplement）と 8.0.3 から 26、手元の日本語版（11.1 を除く。ここにあるものには Method 4 の章がありません）：「Declare the SQLDAs」の例はすべて `SEL-DI PIC S9(9) COMP` です（10.2、11-18。26、GUID-6F093975）。ほかはすべて `PIC S9(4) COMP`：Figure 11-1（10.2、11-4。21 の 64 ビットの図は COMP-5）、11-29、Sample Program 10（11-32、11-33。GUID-C057FFDB。`procobol-samples/sample10.cbl`）。SELDI と BNDDI は「the addresses of data buffers that store indicator-variable values」を持ち（11-8。GUID-50504330）、5-3 は 2 バイトの整数としています。
  - Pro\*C/C++ Programmer's Guide の第 15 章、9.2、10.2、11.2、19、21、23、26：同じフィールドは `short **I`（19、15.2.3、GUID-54CB400D）、`FOR :array_size` では `short` の配列です（15.6.19、GUID-94EB52EA）。
  - リリース ノート、readme、Getting Started：記述なし。Error Messages 8.0.5 から 19：PCC-00024 と PCB-00229「Indicator variables must be defined as 2-byte integers」、宣言した標識変数だけの話です。OCI 7.3、19、26：`sb2`。
  - 32767 を超える長さの -2 は標識変数についての記述で（5-3）、Method 4 の章にはどの版にもありません。
  - 標識変数を読み書きするのはデータベースではなく SQLLIB です。Oracle Database Free では実測できません（スコープ `SQL`）。
  - ウェブ：WebSearch は英語と日本語でガイドの写しだけを返しました。ブラウザ：Bing は英語 2 回、日本語 1 回、中国語 1 回で無関係なページ。Google の `/sorry/`（429）と DuckDuckGo（画像認証）は回避していません。GitHub のコード検索（`SEL-DI OCCURS`、`SELDI SQLADR COMP`、`BND-DI SQLADR`）：S9(4) のプログラムだけです。
- **`USQ096`、T0634（2026-12-26）**：ブロックか CALL が VARCHAR のホスト変数に、長さフィールドより長く宣言の長さに収まる値を与えたときにどうなるか。どのページも述べていません。
  - Pro\*COBOL Programmer's Guide 19c、6.1.2（GUID-9F511045）と 6.4.3（GUID-823348E3）：プログラムはブロックの前に長さフィールドを最大値にしなければなりません。6.8.2.2（10.2、6-16）：同じ考え方が CALL にも当てはまります。8.0.5 から 26 のガイドも同じです。
  - 6.1.3.2（GUID-EDB24807）と 6.5.2（GUID-DB2A26EF）：切り詰めた値は例外を起こさず、標識変数は元の長さを受け取ります。どの長さで切り詰めるかは述べていません。
  - Pro\*C/C++ 19c、5.1.4（GUID-6601390B）：VARCHAR へのポインターでは、SELECT と FETCH で長さメンバーが最大の長さです。7.3.3（GUID-41DF2AB2）：6.4.3 と同じ規則で、CHARZ と STRING にも適用されます。
  - 手元のマニュアルを "length field"、"length component"、"truncated"、"alen"、長さフィールドで検索：Pro\*COBOL のガイド 8.0.3 から 26、Supplement と Precompilers 1.8、readme とリリース ノート、Pro\*C 19、OCI 7.3、19、26、PL/SQL User's Guide 2.3、8.0.5、10.2、PL/SQL Language Reference 19 と 26、サンプル。Error Messages 8.0.5 から 21：ORA-01458、01459、01480、06502、06505、SQL-02xxx。短い長さフィールドについてのものはありません。
  - docs.oracle.com：Pro\*C 2.2、8.0.4、8.1.5、9.2、10.2、19、21、23、26、OCI 8.0.4 と 8.1.7、ORA-01406、01458、01459、01460、01480、06502、06505 のエラー ヘルプ。同じ文で、結果の記述はありません。
  - 開けなかったもの：`community.oracle.com/thread/536701` と community.hpe.com（403）、comp.nus.edu.sg のミラー（401）。My Oracle Support はログインが必要です。
  - WebSearch、英語 4 回、中国語 1 回、日本語 1 回：Oracle のガイドと、C#、JDBC、PHP のバインドのページ。ブラウザ：Yahoo! JAPAN は 4 回で、Oracle のガイドと別の話題の Ask TOM の質問。Bing は辞書のページ。Google の 429 と DuckDuckGo の認証は回避していません。
  - 何をバインドするかは SQLLIB が決めます。Oracle Database Free が示すのは、こちらで選んだバインドの結果だけです（スコープ `SQL`）。
- **`USQ097`、T0648（2026-12-26）**：COBOL が PICTURE で切る COMP のホスト変数に、Oracle がバイトにだけ収まる数値を入れた後、プログラムが何を見るか。何が入るかは決まっていますが、プログラムが何を見るかは決まっていません。
  - Pro\*COBOL Programmer's Guide 10.2（19c も同じ）：4-5、INTEGER は符号付きの 2、4、8 バイトの 2 進数。4-31、エラーになるのはバイトに収まらない数値だけ。9-2、Oracle は "gets the addresses of the host variables so that it can read or write their values"。Database Error Messages 10.2、12.2、19：ORA-01455 は整数の桁あふれ、ORA-01457 は COMP-3 についてで、PICTURE を挙げるものはありません。
  - Micro Focus：TRUNC（HRCDRHCDIR73。e_tGrNvvqQi1SuyfwFUsHw。Server Express 4.0 SP2 の cyadir.htm と prwrit.htm。COBOL for UNIX 5.0 の互換性ガイド）は、COBOL の文による格納についてです。TRUNC を含む手元の約 961 ページを検索しましたが、SQL や、外から来る PICTURE を超える値を挙げるものはありません。COBSQL（wsr1742952511382）は、COMP が COMP-5 になりうることだけを述べます。
  - IBM：Enterprise COBOL 6.4 Programming Guide、419、420 ページ：TRUNC(STD) は "applies only to USAGE BINARY receiving fields in MOVE statements and arithmetic expressions"。509 ページ、SQL のホスト変数："the data might not be valid because of the decimal truncation rules"。CICS TS 5.3 Application Programming Guide（SC34-7401-00）、26 ページ：そのような値には COMP-5。
  - ウェブ、2026-12-26：Google は `/sorry/`（429）、DuckDuckGo は画像の確認で、回避していません。Bing、英語と中国語：関係のないページで、最後の中国語の検索は読めませんでした。Yahoo! JAPAN、日本語と英語で 3 回：Raincode のユーザー ガイドだけで、自社のコンパイラーについてです。
- **符号のない項目の数値、T0647（2026-12-26）**：符号なし整数として、2 バイトは 0 から 65535、4 バイトは 0 から 4294967295 です。
  - Pro\*COBOL 8.0.5 の readme（w28.htm、"Support of additional datatypes"、2.0.2 以降）がその項目を挙げています："unsigned comp will be treated as a 2 or 4 byte unsigned integer"。10.1（ch09.htm）と 11.1 の日本語の readme も同じことを述べ、11.1 のものは 10.2 のガイドより後です。
  - COBSQL（wsr1742952511382）は、Pro\*COBOL 8.x 以降の型に `PIC 9(4)` の COMP、COMP-4、BINARY、COMP-5 を挙げています。
  - 反対の根拠：Programmer's Guide の注 4 "Only signed numbers (PIC S...) are allowed"（10.2、4-13）は、これらの readme より後の 19c（Table 4-6）と 26（Table 4-7）のガイドでも変わらず、BINARY、COMP、COMP-4、COMP-5 の行に付いています。したがって、これらのガイドはこの宣言を認めていません。
  - それでも readme に従う理由：ガイドはこのような項目がどうなるかを述べず、readme は述べています。両者が違う値を示すことはなく、読んだページにエラーになると述べるものもありません。Table 4-4 にも外部データ型 UNSIGNED、"2-byte or 4-byte unsigned integer" があります。
  - 8 バイト：readme が挙げるのは 2 と 4 だけなので、最大値は符号付き INTEGER のもの（4-5）で、それより大きいと、Oracle が渡すものも送るものも拒否します。
- **`USQ074` と `USQ075`、T0529 で検索（2026-12-25）**：OpenESQL の DESCRIBE が列の型ごとにどの SQLTYPE と SQLLEN を入れるか、日付時刻の既定。ページは SQLTYPE の値を名前で挙げ、SQLLEN は一部しか書いていません。日付の既定はページによって食い違います。
  - SQLDA データ構造体（Visual COBOL と Enterprise Developer 10.0、11.0 日本語版の HRDBRHESQL18、12.0 の fnw1742952544182）：SQLDA の構造、SQLTYPE の値（ESQL-CHAR 452 から ESQL-PICX-VARYING 1208）、SQLLEN は「値の長さ」、DECIMAL では最初のバイトが精度で次が位取り、派生列の SQLNAMEC は位置。
  - DESCRIBE（HRDBRHESQL0C）：既定は DATE-RECORD、TIME-RECORD、TIMESTAMP-RECORD、BEHAVIOR=OPTIMIZED では文字列。DESCRIBE BIND VARIABLES は「ほとんどのドライバーが完全には実装していない」。
  - DESCRIBE 文（BKDBDBDATAS022、amc.rocketsoftware.co.jp/manuals/ED110/Eclipse/ から取得）：「DESCRIBE の戻り値はデータ ソースに依存」、一般に NUMERIC と DECIMAL は COMP-3、整数は COMP-5、整数の SQLLEN は「1、2、4、または 18」。BKDBDBDATAS019 から BKDBDBDATAS021：SQLDA を使う PREPARE INTO、FETCH、OPEN、EXECUTE。
  - DESCRIBEDTCHAR（GUID-158F8CE2：「BEHAVIOR=OPTIMIZED は自動的に DESCRIBEDTCHAR を設定」）、DESCRIBEDTREC（GUID-D9FDAD96：既定 DESCRIBEDTREC）、DESCRIBEVARCHAR49（GUID-AE7E4012）、DESCRIBEVARCHARPICX（GUID-56744C9F：既定）、BEHAVIOR（HRDBRHSQLO08：既定 BEHAVIOR=OPTIMIZED、MAINFRAME も同じ）。
  - 見つからないもの：「18」以外の BIGINT の SQLLEN、日付時刻・浮動小数点・長い列・Unicode の列の SQLLEN、ODBC の W 型がそのまま OpenESQL に届くか。
- **`USQ076`、T0532 で検索（2026-12-25）**：解析エラーのオフセットについてのガイドが決めていないところで、Pro\*COBOL の SQLERRD(5) に何が入るか。
  - Pro\*COBOL Programmer's Guide 19、8.3.3.4 "Parse Error Offset"、p. 8-7 と 8-8："If Oracle finds an error, an offset is stored in the SQLCA variable SQLERRD(5) ... The offset specifies the character position in the SQL statement at which the parse error begins. The first character occupies position zero"、および "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero"。Programmer's Guide to the Oracle Precompilers 1.8 第 8 章 "SQLERRD" も同じです。
  - 10.2、8-20："Statements parsed by Pro\*COBOL, such as CONNECT, FETCH, and COMMIT, are not saved in the ORACA"。Oracle が解析しない文の後に SQLERRD(5) を設定するかはどのガイドにもありません。その文の範囲は `USQ028` と同じです。
  - ホスト変数のある文についてプリコンパイラが Oracle に送るテキスト（データベースのオフセットはその中で数えます）はどのガイドにもありません。ODPI-C の `dpiErrorInfo.offset` はクライアントが送ったテキストのバイトで数えます（`dpiStmt_executeMany` では行のオフセット）。ojdbc11 23.26.4.0.0 は `oracle.jdbc.OracleDatabaseException` の `getErrorPosition` を返し、ドライバーがテキストを書き換えたときは `isSqlRewritten` が真です（ビルドマシンで javap により確認）。
  - プリコンパイラは許された情報源ではありません（ユーザー、2026-12-25）。そのため `measured` レベルはありません。
- **DESCRIBE BIND VARIABLES FOR のパラメーターの SQLNAME、`USQ074`、T0546 で調査（2026-12-25）**：名前のない入力パラメーターに DESCRIBE BIND VARIABLES FOR がどの SQLNAME を入れるか。
  - DESCRIBE（Visual COBOL 11.0 日本語 HRDBRHESQL0C、英語 elf1742952514882。Enterprise Developer 11.0 と Visual COBOL 6.0 も同じ）：BIND VARIABLES FOR は「結果列に関する情報ではなく、入力パラメーターに関する情報」を返す。SQLNAME についてはなし。
  - SQLDA データ構造体（HRDBRHESQL18）：SQLNAMEC は「列名」、派生列では選択リストでの位置。パラメーターについてはなし。
  - BKDBDBDATAS019 から BKDBDBDATAS022（SQLDA の使用、Visual COBOL と Enterprise Developer 11.0 で同じバイト。`reference/` に保存）：DESCRIBE 後の SQLD、SQLTYPE、SQLLEN。SQLNAME についてはなし。
  - `reference/micro-focus/` の Visual COBOL 6.0、11.0、Enterprise Developer 11.0 の全ページを `BIND VARIABLES` で検索して、見つかるのは上の DESCRIBE のページだけ。T0547 のブラウザ検索でもそれ以上は見つかりませんでした（[検索の記録](README.md#exec-sql-browser-search-t0547)）。

## Pro\*COBOL：PL/SQL ブロックの CHARF、USQ051（T0384、T0387、2026-12-24）

ブロックの CHARF のホスト変数とホスト表は、マニュアルのとおりそのバイト数の CHAR としてバインドします。それより長い値をどうするかが点 `USQ051` です（[マニュアルが定めていない動作](../unspecified-behaviour.md#exec-sql-の点)）。

- **マニュアルが言うこと**：
  - Pro\*COBOL Programmer's Guide 19c（E96466-02）、4.1.2.2 CHARF（GUID-C6E97CC3）、21c、23c、26ai も同じ：入力では Oracle はホスト変数のバイトを読み、末尾の空白を残す。出力では空白を補い、長い値は切り詰め、標識変数がその長さを受け取る。
  - 同書 6.6 Host Tables and PL/SQL（GUID-F737A34F）と Table 6-1、10.2 から 26ai まで同じ：CHARF は「can only be mapped to PL/SQL tables of type CHAR」。
  - 同書 6.6.1 ARRAYLEN（GUID-FD098D13）、8.0.5、10.2、Precompilers 1.8（A42525-1、第 5 章）も同じ：ホスト表は宣言した次元でバインドされる。
  - 同書 6.1.3.2（GUID-EDB24807）と 6.5.2（GUID-DB2A26EF）：PL/SQL はホスト変数のために値を切り詰めても例外を出さず、標識変数を元の長さにする。これにはホスト項目より大きなバインドが要るが、どれだけ大きいかは書かれていない。
  - PL/SQL Language Reference 19c（E96448-09）、「How Blank-Padding Works」：CHAR の受け手は最大の大きさまで空白を補う。バインド変数の最大の大きさは書かれていない。
  - OCI Developer's Guide 19c（E96204-10）：CHAR の入力は `value_sz` バイトすべてを送る（GUID-B57A3BE0）。PL/SQL Indexed Table Binding（GUID-9603C427）はクライアント側の `value_sz` と `maxarr_len` だけを示す。Buffer Expansion During OCI Binding（GUID-2A4C92CD）と OCI_ATTR_MAXDATA_SIZE（GUID-AD86F080）は PL/SQL 変数の大きさを OCI の「best estimates」に任せる。26ai（G43197-06）も同じ。その属性のない OCI 7.3（A32546-1、1996）も書いていない。
  - Pro\*C/C++ 19c（E96467-01）7.5 Table 7-1：CHARF は CHAR の PL/SQL 表にだけ対応する。CHAR_MAP はブロックについて書いていない。Pro\*COBOL 19c 14.7.43 PICX（GUID-A4D334AC）はローカルの CHAR 変数のことで、バインドのことではない。
- **探したが見つからなかったもの**：`reference/oracle/` の Pro\*COBOL マニュアル 8.0.5、10.2、19c、21c、23c、26ai（CHARF、PL/SQL、blank-pad、declared dimension）。Precompilers 1.8 の第 5、6、10 章と付録 E。PL/SQL User's Guide 8.0.5、9.2、10.2。docs.oracle.com（2026-12-24）の OCI 19c と 26 のバインドとデータ型のページ（OCI 23 の URL は 26 にリダイレクト）、OCI 7.3 の第 2 から 6 章、Pro\*C 19c の 7 ページ。PL/SQL での SQLT_AFC の `value_sz` についての Web 検索では usenet のスレッドだけが見つかった（使っていない）。
- **測定**：Oracle Database Free 23.26.4、生の OCI と ODPI-C 経由（台帳 T0384-afc.c/.out、T0387-afcm.c/.out）、AL32UTF8 と JA16SJIS のデータベース：
  - クライアントがデータベースの文字セットのとき：PL/SQL にはデータ項目のバイト数が見える。短い値はそこまで空白を補われ、空白を補って比較される。長い値はブロックを ORA-06502 で終わらせる。
  - クライアントが別の文字セットのとき：PL/SQL にはバイト数に文字の幅を掛けた大きさが見える（4 バイトは AL32UTF8 で 12、JA16SJIS で 8）。長い値は切り詰められ、標識変数 0 で返る。
  - ODPI-C はすべての CHAR のバインドに OCI_ATTR_MAXDATA_SIZE を設定する（`dpiStmt__bind`）。OCI のマニュアルは PL/SQL にはそうしないよう勧めている。生の OCI で設定してもしなくても大きさは同じ。
  - Oracle はブロックのカーソルをセッションの間で共有する。より大きなバインドで解析された子カーソルはその大きさを保ち（V$SQL_BIND_METADATA：以前の CHAR(2000) のバインドの子は MAX_LENGTH 4000、新しいテキストでは 4）、小さくバインドした表は短い値でも ORA-06502「host bind array too small」になる。別の文字セットのセッションも同じ（`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`）。
  - CHAR のバインドに与えた値の末尾にある JA16SJIS の第 1 バイトだけのものは捨てられる（tests/oracle-sjis `blocktable-charf`、`block-4182`）。

<a id="procobol-a-text-bind-cut-usq056-t0455-2026-12-25"></a>

## Pro\*COBOL：クライアントのバインドまで切られるテキストのバインド、USQ056（T0455、2026-12-25）

NLS_LANG がデータベース文字セットでないとき、ブロックがテキストのバインド変数にクライアントのバインドより長い値を与えるとどうなるかは点 `USQ056` です（[マニュアルが定めていない動作](../unspecified-behaviour.md#exec-sql-の点)）。

- **マニュアルの記述**：上の `USQ051` の記録の OCI のページ Buffer Expansion During OCI Binding（GUID-2A4C92CD）と OCI_ATTR_MAXDATA_SIZE（GUID-AD86F080）は、PL/SQL 変数の大きさを OCI の見積もりに任せています。Pro\*COBOL Programmer's Guide 19c 6.1.3.2（GUID-EDB24807）はホスト変数より長い値の切り方で、クライアントのバインドのことではありません。
- **検索して見つからなかったもの**：`USQ051` と同じガイド。クライアントの文字セットが異なるときの PL/SQL での VARCHAR2 バインドの大きさを書いたものはありません。
- **実測**：Oracle Database Free 23.26.4、ODPI-C で 8191 文字の VARCHAR2 バインド、データベースは AL32UTF8 と JA16SJIS、NLS_LANG は AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE（`the_size_of_a_text_bind_in_each_character_set_t0455`）：
  - クライアントのバインドはその文字セットの 8191 文字：AL32UTF8 で 32764 バイト、UTF8 と JA16EUC で 24573、JA16SJIS で 16382、US7ASCII で 8191。
  - NLS_LANG がデータベース文字セット：PL/SQL はそのバイト数で、それより長い値は ORA-06502。
  - ほかの文字セット：PL/SQL は AL32UTF8 ではその 3 倍、JA16SJIS では 2 倍で最大 32767。クライアントのバインドとその大きさの間の値は、クライアントのバインドに収まる文字単位で切られてエラーなしに戻ります（NLS_LANG が US7ASCII なら `RPAD('a', 8192)` は 8191 バイト）。
- **データベースの経路**（T0506）：切られた値は、クライアントのバインドから NLS_LANG の 1 文字分（収まらなかった文字）を引いたバイト数より長く、ほかに跡を残しません。そのためデータベースから戻ったその長さの値はこの点で、それより短い値は切られていません（`a_text_bind_cut_usq056_with_the_database_t0506`。同じ実測テストで、Oracle が切った値がすべて捕まることを確認）。

<a id="procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25"></a>

## Pro\*COBOL：ホスト表の要素と各国語のバインドがクライアントのバインドに切られる、USQ056 と USQ068（T0535、2026-12-25）

NLS_LANG がデータベース文字セットでないとき、ブロック内の VARCHAR2 のホスト表の要素はテキストと同じように切られ（`USQ056`）、各国語のバインドはどの文字セットでも切られます（`USQ068`）（[マニュアルが定めていない動作](../unspecified-behaviour.md#exec-sql-の点)）。

- **マニュアルの記述**：上の `USQ056` と同じです。OCI は PL/SQL の変数の大きさをその見積もりに任せ（GUID-2A4C92CD、GUID-AD86F080）、Pro\*COBOL のガイドはホスト変数より長い値の切り方（19c、6.1.3.2 GUID-EDB24807）と PIC N が NVARCHAR2 として送られること（26、14.8.5）を述べますが、クライアントのバインドの大きさは述べません。
- **実測**：ODPI-C を通して Oracle Database Free 23.26.4 で、AL32UTF8 と JA16SJIS のデータベース、NLS_LANG なし、US7ASCII、UTF8、JA16SJIS（`host_tables_and_national_binds_in_each_character_set_t0535`）：
  - VARCHAR2(8000) の PL/SQL 表の要素、文字セットが違うとき：NLS_LANG の 8000 文字にエラーなしに切られます。AL32UTF8 では、US7ASCII で 8001 バイト以上が 8000、UTF8 で 32767 が 24000、JA16SJIS で 16001 以上が 16000 になります。JA16SJIS では、AL32UTF8 で 32767 が 32000、US7ASCII で 8001 が 8000 になり、16001 は ORA-06502 です。
  - 同じ文字セット：切られません（AL32UTF8 で 32767 バイトは ORA-06502、JA16SJIS で 16001 バイトは ORA-06502）。
  - 8191 文字の NVARCHAR2：どの文字セットでも ASCII の 16383 文字はそのまま、16384 文字は ORA-06502 です。U+30A2 の 10922 文字は、NLS_LANG なし、UTF8、JA16SJIS で 10921 文字（AL16UTF16 で 21842 バイト）で戻り、US7ASCII では 16383 文字が 10922 文字で戻りましたが、この実測テストは NLS_NCHAR なしで接続します。
  - run が PIC N のために接続するとおり NLS_NCHAR を AL16UTF16 にして、AL32UTF8 のデータベースで Oracle Database Free 23.26.4 で**実測**しました（`a_national_bind_cut_usq068_with_the_database_t0535`）。NLS_LANG が AL32UTF8、US7ASCII、UTF8、JA16SJIS のどれでも、U+30A2 の 16383 文字は 10921 文字（UTF-8 で 32763 バイト）で戻ります。32764 バイトに収まる文字までで、Java の切り方と同じです。

<a id="procobol-browser-search-t0424"></a>

## Pro\*COBOL：EXEC SQL のタブとホスト表の CHAR バインド、ブラウザによる再検索（T0424、2026-12-25）

ブラウザでの検索で、未収録のガイドが 1 つ見つかりました。Oracle8 8.0.3 の Pro\*COBOL ガイドです。これも 2 つの点については何も書いていません。どちらの結論も変わりません。SQL テキスト中のタブは拒否し（[上記](#procobol-areas-tabs-host-whenever)）、ブロック中の CHAR バインドの大きさは `USQ051` です（上の「PL/SQL ブロックの CHARF、USQ051」）。ブラウザの使い方：[micro-focus.md](micro-focus.md#mf-browser-search-t0424)。

- **新しい資料**：Programmer's Guide to the Oracle Pro\*COBOL Precompiler, Release 8.0, A54659-01（8.0.3）、UMBC のミラーの Wayback の写しから（`reference/oracle/pro-cobol-8.0.3-programmers-guide/`。はしがき、5 章、付録 C と E はアーカイブにありません）。
  - "Coding Area"（ch04）："You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)"。FORMAT=TERMINAL では "columns 1 through 6 are omitted, making column 7 the left-most column"。タブについては何もありません。
  - "Using Host Tables"（ch06）："By default, when binding such a host table, Pro\*COBOL use its declared dimension"。表 6-1 は CHARF を CHAR の PL/SQL 表にだけ対応させます。"PL/SQL does not raise an exception when a truncated string value is assigned to a host variable"。8.0.5 から 26ai と同じで、バインドの長さはありません。
  - ch03：マルチバイト NLS 変数の CHARF の入力は "is stripped of any trailing double-byte spaces"（PIC N のことで、この点とは別です）。
- **検索語**（q3、12、DuckDuckGo と Yahoo! JAPAN）："Pro\*COBOL tab character in EXEC SQL source"、"Pro\*COBOL precompiler tab expansion column"、"\"Pro\*COBOL\" tab stop source format TERMINAL ANSI"、"Pro\*COBOL タブ文字 EXEC SQL プリコンパイル"、"Pro\*COBOL 制表符 EXEC SQL 预编译"、"site:docs.oracle.com Pro\*COBOL tab character"、"procob tab character PCB-S error"、"Pro\*COBOL CHARF host table PL/SQL block bind length"、"Pro\*COBOL host table PL/SQL table CHAR ORA-06502 \"host bind array too small\""、"Pro\*COBOL PIC X host array PL/SQL table CHAR VARCHAR2 binding length"、"site:docs.oracle.com \"host bind array too small\""、"Pro\*COBOL ホスト表 PL/SQL 表 CHAR バインド 長さ"。
- **見つかったもの**：収録済みのガイド（8.0.5 A58232、9.2 A96109、11.2、12.1、18、19c、21c、23ai とその日本語版）、docs.oracle.com/cd/F25597_01 の 8.1.5（A62771-1）、9.0.1（J04180-01）、9.2（J06298-01）の日本語 PDF（英語版を収録済みの本の翻訳）、9.2 と 8.0.3 の Pro\*COBOL メッセージ（PCB、収録済み）、21c の "Running the Oracle Precompilers"（zzpre）、NEC の「COBOL SQL アクセス プログラミングの手引」（ほかのベンダー）、ORA-06502 "host bind array too small" についてのフォーラムの投稿（Stack Overflow、Experts Exchange、orafaq、Tek-Tips。証拠になりません）。タブの数え方も、PL/SQL でのホスト表の CHAR バインドの長さも、どれにも書かれていません。
- **AMC FAQ**（Micro Focus 側）：CB05007、SX03009、VC05001 は Oracle の実行時ライブラリ（`rtsora`、`ORASQL8`）の読み込みについてで、タブやバインドとは関係ありません。

<a id="openesql-cursor-options-t0539"></a>

## OpenESQL：どのページも定めない ODBC のカーソルのオプション（T0539、2026-12-25）

OPEN と位置指定文の五つの点は拒否する。検索した Micro Focus のページが、OpenESQL がそこで何をするかを述べていないためである。ブラウザによる Web 検索（T0547）でも、これらを定めるページは見つからなかった。したがって拒否のままとし、SCROLL と OPTIMISTIC の選択は T0545 から点 `USQ079` とする（[検索の記録](README.md#exec-sql-browser-search-t0547)）。ドライバーの選択肢からの選択と読み戻しは、psqlODBC では一部の場合にしか届かないため、記述ライブラリの単体テストで固定する（`scroll_and_optimistic_options_through_odbc_vrs1742952484075`、`attributes_read_back_through_odbc_vrs1742952484075`）。

- **スクロールオプションのない並行性**（`DECLARE C CURSOR LOCKCC FOR …`、FORWARD 型のカーソルの `UPD_CONCURRENCY`）：DECLARE CURSOR（vrs1742952484075）はオプションを挙げるが組み合わせは述べない。BEHAVIOR（HRDBRHSQLO08）は DBMS ごとの既定値だけを示す。RO_CURSOR、UPD_CONCURRENCY、UPD_CURSOR（BKDBDBESQL08F004、F005、F006）は「標準の ODBC の型」と言うだけである。ドライバーが並行性を変えたとき（psqlODBC は LOCK と VALUES を ROWVER に変える、01S02）どうなるかはどれも述べない。
- **NOCURSORCASE のときの ODBC カーソル名**：UPDATE (Positioned)（bmh1742952517431）と DELETE (Positioned)（fut1742952514698）は OpenESQL が「ODBC カーソル名を COBOL カーソル名と同じにする」と言う。CURSORCASE（HRDBRHSQLO0F）は COBOL カーソル名の比べ方を述べるが、ODBC 名をどの大文字小文字で設定するかは述べない。NOCURSORCASE のとき、DECLARE が名前を小文字で書くカーソルの WHERE CURRENT OF は拒否する。
- **ドライバーが複数のオプションを持つときの SCROLL と OPTIMISTIC**：DECLARE CURSOR（vrs1742952484075）は OpenESQL がドライバーの持つオプションを選ぶと言うが、どれかは述べない。一つならそれを取り、ゼロならカーソルを拒否する。複数なら点 `USQ079`（T0545）で、既定では拒否し、`unguaranteed` では `KEYSET`、`STATIC`、`DYNAMIC` のうちドライバーが持つ最初のもの、`OPTCC` を `OPTCCVAL` より先に取る。
- **kind = "sqlserver" で RO_CURSOR のない読み取り専用カーソル**：BEHAVIOR（HRDBRHSQLO08）の既定値は「FORWARD or IC_FH」で、RO_CURSOR（BKDBDBESQL08F004）は MARS のある接続では IC_FH が FORWARD になると言う。接続が MARS を持つかは入力の記述にないため、FORWARD とはせずカーソルを拒否する。
- **設定した属性をそのまま保たないドライバー**（設定後に読み戻す）：OpenESQL が OPEN を失敗させるか、変わった属性のまま進むかはどのページも述べない。拒否する。

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL：CLOSE_ON_COMMIT を指定しない MODE=ANSI14 で COMMIT と ROLLBACK が何を閉じるか（T0574、2026-12-25）

決着していない：8.0 から 26ai までのどの Pro\*COBOL ガイドでも Oracle のページどうしが食い違い、それを調停するページもない。MODE=ANSI14（または ISO14）で CLOSE_ON_COMMIT を指定しないとき、COMMIT や ROLLBACK は WITH HOLD で宣言していない明示カーソルをすべて閉じるのかもしれないし、FOR UPDATE と CURRENT OF のカーソルだけを閉じるのかもしれない。どちらかを定めるマニュアルはないので、点 `USQ080` である（[マニュアルが定めていない動作](../unspecified-behaviour.md#exec-sql-の点)、T0575。既定では拒否）。MODE=ANSI（すべて閉じる）と、MODE=ANSI13 および ORACLE（FOR UPDATE と CURRENT OF だけ）には疑いがない。

- **明示カーソルをすべて閉じる**（Pro\*COBOL Developer's Guide 26ai、G44201-03。括弧内は 19c E96466-02 のページ）：
  - 3.6 Using the COMMIT Statement（LNPCB-GUID-F6D78EC6、19c 3-11）："If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed." 続けて："When MODE={ANSI13 | ORACLE}, explicit cursors not referenced in a CURRENT OF clause remain open across commits."
  - 3.7 Using the ROLLBACK Statement（LNPCB-GUID-C323E4D2、19c 3-13）："If MODE={ANSI | ANSI14}, then all explicit cursors are closed."
  - 8.1.6 から 26ai まで、および日本語版 26ai ガイドでこの 2 文は同じ。8.0.3、8.0.5、8.1.5 は "MODE={ANSI|ANSI14}, closes all explicit cursors"。
  - Developer's Guide to the Oracle Precompilers、Release 26、G44321-01：6.7.47 MODE（ZZPRE-GUID-6D682FBD）は "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)" と言う。この文は "When MODE=ANSI" の下にある。ANSI14 がそこでこちら側に入るのは、括弧内が ANSI13 と ORACLE しか挙げないからにすぎない。4.4.4 Closing a Cursor（ZZPRE-GUID-9ABBDACE）は "when MODE={ANSI|ANSI14}, issuing a commit or rollback closes all explicit cursors" と言い、7.5（ZZPRE-GUID-73E5DA28）も ROLLBACK について同じことを言う。どちらも ANSI14 を明記している。7.4（ZZPRE-GUID-A4B199D5）の COMMIT の項目は "when MODE={ANSI13|ORACLE}, closes all explicit cursors" となっている。すぐ後の文はその逆を言い、1.8 の同じ項目は "MODE={ANSI|ANSI14}" なので、この項目は誤記である。
  - Programmer's Guide to the Oracle Precompilers 1.8（A42525-1、1997）は CLOSE_ON_COMMIT ができる前に書かれ、ch04（Closing a Cursor）、ch06（MODE）、ch07（COMMIT、ROLLBACK）で同じことを言う。
  - Pro\*COBOL 8.0.3 と 8.0.5 の CLOSE_ON_COMMIT の使用上の注意は "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)" と言う。8.1.5 から 10.2 では括弧内が "When MODE=ORACLE" になり、11.1 以降この文はない。
- **FOR UPDATE と CURRENT OF のカーソルだけを閉じる**：
  - 14.3.2 Macro and Micro Options（LNPCB-GUID-B8F5D2F9）、Table 14-1（19c 14-4）：行 "MODE=ANSI14 | ANSI13 | ISO14 | ISO13" は CLOSE_ON_COMMIT=NO、DECLARE_SECTION=YES、END_OF_FETCH=100 を設定する。日本語版 26ai の表も、8.0.5 以降の各ガイドの表（8.0.5 では Table 7-1）も同じ。
  - CLOSE_ON_COMMIT=NO の意味：14.8.6 CLOSE_ON_COMMIT（LNPCB-GUID-839B1E64、19c 14-14）は "When CLOSE_ON_COMMIT=NO (when MODE=ORACLE), issuing a COMMIT or ROLLBACK will close only cursors that are declared using the FOR UPDATE clause or are referenced in a CURRENT OF clause" と言う。5.5.4 Closing a Cursor（LNPCB-GUID-7EFA839A）も同じ。
- **どちらも優先しない理由**：
  - 8.0 以降どのガイドでも同じ版に両方が載っているので、新しいマニュアルを優先するという規則では決まらない。
  - 両方が成り立つのは、MODE=ANSI14 がマイクロ・オプションとは別にカーソルを閉じる場合だけである。8.0.3 の CLOSE_ON_COMMIT の注意は "the existing behavior which is associated with the MODE option" に触れている。しかし MODE=ANSI について、ガイドは CLOSE_ON_COMMIT=NO でカーソルが開いたままになると言う（5.5.1 Declaring a Cursor、LNPCB-GUID-925C6FC9："Setting CLOSE_ON_COMMIT=NO when MODE=ANSI results in performance improvement"）。つまりそこでは MODE はマイクロ・オプションとは別にカーソルを閉じない。ANSI14 が違うと言うページはない。
  - 14.8.6 と 5.5.4 は NO を MODE=ORACLE に、YES を MODE=ANSI に結び付け、ANSI14 には触れない。
  - SQL-02114（Database Error Messages 19 と 21）が MODE={ANSI|ANSI14} を挙げるのは、閉じたカーソルの CLOSE についてだけである。COMMIT が何を閉じるかは言わない。
  - Pro\*C/C++ には MODE=ANSI14 がない：Pro\*C 9.2 の Table 10-1 は ANSI と ORACLE だけを挙げる。
  - 実測できない。この動作はデータベースではなくプリコンパイラのランタイム（SQLLIB）にあり、Pro\*C は認められた情報源ではない。
- **探した範囲**：`reference/oracle/` のガイド、docs.oracle.com、Yahoo! JAPAN、Bing、WebSearch。Google と DuckDuckGo は認証が出て、通過しなかった。[README.md](README.md#procobol-ansi14-close-on-commit-t0574) を参照。

<a id="procobol-is-distinct-from-t0646"></a>

## Pro\*COBOL：Oracle の SQL の IS [NOT] DISTINCT FROM（T0646、2026-12-26）

26ai（G57157-02、2026 年 7 月 30 日）まで、Oracle のどの SQL Reference にもこの述語はない。したがって厳格モードは Pro\*COBOL のすべてのバージョンで報告する。結論は [sql.md](../using/input/sql.md)。

- **ローカル**。`DISTINCT FROM`、`T151`、`T152`、"DISTINCT predicate" を、行をまたぐものも含めてテキストで検索した：
  - SQL Reference 8.0.5、8.1.5、8.1.6、8.1.7、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26 と、PL/SQL Language Reference 23、26：どれにもない。"distinct from" は説明文（`SET` 関数）にだけ現れる。
  - 26 の表 6-1（第 6 章 3 ページ）は条件の一覧で、`IS [NOT] NULL|TRUE|FALSE` と `IS OF type` はあるが、`IS DISTINCT FROM` はない。
- **docs.oracle.com**、リリース 26：Conditions、Comparison Conditions、Null Conditions、Oracle Support for Optional Features of SQL/Foundation：200、どれにもない。最後のページは T141 の次が T172 である。
- **26ai の Error Help**、ORA-00908（`reference/oracle/database-error-help/ora-00908.html`）："Unexpected token string after IS or IS NOT, when expecting a predicate, like NULL or TRUE." 挙げているのは NULL、TRUE、FALSE、JSON、NAN、EMPTY で、DISTINCT はない。
- **サーバー**：マニュアルはサーバーより遅れることがあるので、テスト `is_distinct_from_is_refused_by_the_database_t0646` が Oracle Database Free に問い合わせる。23.26.4 での実測（2026-12-26）：どちらの形も ORA-00908 で、`DECODE` を使った同じ問合せは受け付けられる。厳格モードのメッセージは SQL Language Reference についてだけ述べる。
- **その他のページ**。マニュアルではないが、一致する：
  - modern-sql.com の `is-distinct-from`：Oracle には T151 も T152 もない。代わりに `DECODE(A, B, 0, 1) = 0` を挙げる。
  - www.cnblogs.com/xjnotxj/p/12734792.html（2020、中国語）：Oracle は対応していない。
- **読めなかったもの**：forums.oracle.com の、アドレスが `support-is-not-distinct-from-syntax-7785` の投稿：403。
- **検索エンジン**：
  - Yahoo! JAPAN、英語、日本語、中国語：上のページが見つかった。ほかは別のデータベースのもの。
  - Bing、英語と中国語：無関係な話題のページだけ。
  - Google（429）と DuckDuckGo は認証を求め、通過しなかった。

<a id="procobol-raw-bind-of-a-block-t0526"></a>

## Pro\*COBOL：ブロックのバインドの大きさとホスト変数の大きさ（T0526、2026-12-26）

Pro\*COBOL がブロックのホスト変数を項目の大きさでバインドするかどうかを書いたページはありません。違いが見えるのは、ブロックがより長い値を与えてブロックの中で読み返すときだけです。T0659 で決めます。

- **ページにあること**：バインドの大きさはプログラムが宣言します（OCI Programmer's Guide 19c、GUID-2A4C92CD）。長い値はホスト変数のために "with no exception" で切り詰められます（Pro\*COBOL Programmer's Guide 26、6.1.3.2）。ブロック自身が何を読むかは書かれていません。
- **調べたところ**（ブロックのバッファまたはバインドの大きさ）：Pro\*COBOL Programmer's Guide 10.2、19、23、26。VARCHAR の長さフィールド（10.2、6-1）、SQLDA と LOB のバッファ、CONVBUFSZ の変換バッファ（19、4.12.2.1）はありますが、この大きさはありません。
- **Cobaltite**：RAW は 32767 バイト、テキストは 8191 文字以上なので、ブロックは長い値をそのまま読みます。
- **実測**（Oracle Database Free 23.26.4）：ブロックがバインドより 1 バイト長い値を与えると、RAW は ORA-06502 です。NLS_LANG がデータベースの文字セットと同じならテキストも ORA-06502 で、ブロックがそのあと短い値に替えても変わりません。NLS_LANG が JA16SJIS でデータベースが AL32UTF8 のときは、PL/SQL の側のテキストの領域が大きく、ブロックは値の全体を読みます。
- **テスト**：`a_raw_bind_of_a_block_t0526` がこれらを固定します。

<a id="jdbc-plsql-tables-of-raw-t0656"></a>

## ブロックの中の RAW のホスト表：LONG RAW と JDBC ドライバ（T0656、2026-12-26）

RAW、VARRAW、LONG VARRAW のホスト表は RAW の PL/SQL 表です。LONG RAW のホスト表は拒否します。ブロックが全体を使うホスト表は Java が拒否します。

- **LONG RAW**：Pro\*COBOL Programmer's Guide 10.2（6-11）、19、23、26 の表 6-1 "Legal Datatype Conversions" には RAW、VARRAW、LONG VARRAW のホスト表の行があり、LONG RAW の行はありません。Pro\*C/C++ Programmer's Guide 19 の表 7-1 にもありません。
- **JDBC**："The database only exports a limited form of this to the client where the keys must be numeric, positive and dense and the values can be only numeric or string"（JDBC Java API Reference 19、`OraclePreparedStatement.setPlsqlIndexTable`）。同じページは `elemMaxLen` で RAW に触れていますが、ドライバがそのような表を受け付けるとは書いていません。
- **使わないもの**：`createOracleArray`（JDBC Developer's Guide 19、4.7）にはデータベースの型の名前が要りますが、プログラムのブロックはそれを与えません。
- **IN、OUT、IN OUT のどれか**：Oracle Database Free 23.26.4 では、ブロックが要素に値を与えるだけ（`:=`、INTO、USING OUT、OUT パラメータ）なら表は OUT、どこかで要素を読めば IN OUT です。OUT では、値を得た最後の要素より前の要素は NULL で戻り、それより後の要素には触れません。RAW、テキスト、数値のどれも、JDBC ドライバがバインドする表も同じです。
- **テスト**：`a_host_table_of_raw_in_a_block_t0656` と `a_host_table_which_a_block_only_gives_values_t0656`（両方のデータベース）、`raw_route_host_tables_of_blocks_t0358`（Java が送るテキスト）、`tests/oracle-refused/raw-table-block.cbl`。

<a id="jdbc-parameter-modes"></a>

## ルーチンのパラメータのモード：JDBC ドライバのために

JDBC ドライバは IN パラメータに渡した PL/SQL 表を返しません。そう書いたページはありません。そのため Java はブロックのテキストとデータ・ディクショナリからパラメータのモードを調べます。

- **ALL_ARGUMENTS**（Database Reference 19、2.72、GUID-1F535054）：IN_OUT は IN、OUT、IN/OUT です。POSITION は引数の位置で、ファンクションの戻り値は 0 です。OVERLOAD はパッケージの中のオーバーロードされたものの番号、DATA_LEVEL が 0 のものはパラメータ自体です。OWNER、PACKAGE_NAME、OBJECT_NAME で問い合わせます。その OBJECT_ID は NAME_RESOLVE のオブジェクト番号と同じとは限らないためです。DBMS_OUTPUT では 9149 と 9147 です（Oracle Database Free 23.26.4）。
- **DBMS_UTILITY.NAME_RESOLVE**（PL/SQL Packages and Types Reference 19、GUID-4A02342B）：名前を解決します（"including synonym translation and authorization checking as necessary"）。コンテキスト 1 は "PL/SQL (for 2 part names)"、型は 7（プロシージャ）、8（ファンクション）、9（パッケージ）です。データベース・リンクの名前では、オブジェクトではなく DBLINK を返します。
- **使わないもの**：同じマニュアルの DBMS_DESCRIBE.DESCRIBE_PROCEDURE にも同じモードがありますが、オーバーロードされたものをそれぞれ配列で返し、ALL_ARGUMENTS より多くは分かりません。
- **どのページにもないこと**：プログラムの呼び出しに対して、どのオーバーロードが選ばれるか。そのため、すべてが一致するときだけそのモードを使います。要素の代わりに式を置いてデータベースにコンパイルさせるとき、式は要素の型にし、数値では `TO_NUMBER('0')` にします。PL/SQL は NUMBER より先に PLS_INTEGER を探すためです（PL/SQL Language Reference 19、8、"Overloaded Subprograms"）。
- **テスト**：`the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`（tests/oracle.rs、両方のデータベース）。

<a id="java-block-bind-size-t0626"></a>

## Java でのブロックの中のテキストのバインドの大きさ（T0626、2026-12-26）

JDBC ドライバがテキストのバインドをどの大きさで宣言するか、PL/SQL が変数を自分の文にどの大きさでバインドするかを書いたページはありません。そのため Java のやり方は、ページではなくデータベースで確かめます。

- **ページにあること**：バインドの大きさはプログラムが宣言します（OCI Programmer's Guide 19c、GUID-2A4C92CD）。NVL は文字データに VARCHAR2 を返します（SQL Language Reference 23、"NVL"）。VARCHAR2 の `||` は 4000 文字まで、MAX_STRING_SIZE = EXTENDED なら 32767 文字までです（"Concatenation Operator"）。
- **調べたところ**：JDBC Developer's Guide 19 と 23 の `defineParameterType`（なし）と 32767（PL/SQL 表の要素についてだけ）、PL/SQL Language Reference 19 から 26。
- **実測**、Oracle Database Free 23.26.4（T0623）：ブロックの局所変数 VARCHAR2(32764) の値が 10 バイトのとき、文が受け取るバインドは最大 4000 バイトです。動的な文の `USING` にあるホスト変数は自分のバインドの大きさを文に渡し、PL/SQL の変数やパラメータは値の大きさを渡します（T0626）。
- **比較**、同じデータベースの AL32UTF8 と JA16SJIS で実測：局所変数の CHAR と JDBC ドライバの固定長 CHAR（`setFixedCHAR`）は、CHAR と空白を補って比較されます。`NVL(Q, :e)` と `COALESCE(Q, :e)` は補いません。`CASE WHEN :e IS NULL THEN Q END` は補いますが、上限は 4000 バイトのままです。4001 バイトの局所変数の CHAR は、それ自体で文の上限を大きくします。
- **長いテキストの比較**：同じ所で 10、1500、4000、4001、32000 バイトで実測。ドライバーの固定長 CHAR と、4000 バイトに制限されないローカルの CHAR では `f || 'X '` は `f || 'X'` と等しく、NVL では等しくありません。DUMP は 96 と 1 を示します。CONCAT、UPPER、CASE、FROM の副問い合わせ、LATERAL、APPLY、JOIN USING、NATURAL JOIN でも同じです。
- **行の比較**：UNION、DISTINCT、GROUP BY、ORDER BY は空白を補いません。空白が一つ多いだけの二つのテキストは、三つの書き方のどれでも 2 行です。
- **区切り文字**：LISTAGG の区切り文字と SYS_CONNECT_BY_PATH の文字（SQL Language Reference 23）はそのままで、NVL を付けません。
- **テスト**：`a_text_bind_in_sql_of_a_block_t0626`（tests/oracle.rs）が、run と Java の各形を比べます。

<a id="procobol-fetch-without-into"></a>

## Pro\*COBOL：INTO のない FETCH と Figure 7-2

Pro\*COBOL の FETCH には INTO か USING が必要です。INTO を省略可能とする構文図が 1 つありますが、DB2 の配列構文だけのものです。

- **FETCH**（Programmer's Guide 19c、5-11、E-37）："the INTO clause and list of output host variables are part of the FETCH statement"。構文図には INTO と USING を避ける道がなく、FETCH DESCRIPTOR の図にもありません。
- **Figure 7-2、"Additional Fetch Syntax"**（19c、7-20。11.1 から 26 のガイドも同じ）：INTO を省略できます。`DB2_ARRAY=YES` のときだけのもので（7-21）、このオプションは拒否します。このオプションを加えるときは、そのために INTO のない FETCH の拒否を外す必要があります。
- **テスト**：拒否は `two_hyphens_inside_the_name_of_a_cursor_2_2_6`。`EXEC ORACLE OPTION (DB2_ARRAY=YES)` はオプションのテストで拒否を確かめています（cobaltite-interp）。
