# Pro*COBOL の SQLCA と回答

[English](../../../using/input/sqlca.md) · [简体中文](../../../zh/using/input/sqlca.md) · 日本語

この文書は英語版 [`docs/using/input/sqlca.md`](../../../using/input/sqlca.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

MODE=ORACLE と ANSI13 では、状態は SQLCA にあり、SQLCA は SQL 文の有効範囲になければなりません（G 2-7、2-20。8.0.5 から 26 までの各版の Programmer's Guide で同じ）。自分の `SQLCODE` だけで SQLCA のないプログラムは拒否されます。別のことをほのめかすのは 8-9 だけ（「if you have explicitly declared SQLCODE and not included SQLCA」）で、それは SQLGLM の話です。

- NESTED=YES（既定）では、`EXEC SQL INCLUDE` による SQLCA、ORACA、SQLDA は GLOBAL なので、自分のものを持たない入れ子のプログラムにもあります（2-17、14-23）。
- プログラムが自分で宣言したものは書かれたとおりで、NESTED=NO ではどれも GLOBAL ではありません。
- `EXEC SQL INCLUDE SQLCA.ANX` は EXTERNAL の SQLCA を与えます（2-20）。この名前のファイルは `SQLCA.cpy` より先に見つかります。

## ORACA

ORACA=YES では、各文の後に ORACA が埋められます（8-17 から 8-21）。このとき ORACA は文の有効範囲に `EXEC SQL INCLUDE ORACA` によってなければならず（14-24）、なければプログラムは拒否されます。ORACA=YES と NO は下のほかのオプションと同じように指定でき、ソースの `EXEC ORACLE OPTION` にも書けます。その場合はそこからファイルの終わりまで有効です（14-6）。

- ORASTXTF は文のテキストをいつ保存するかを決めます：0 は保存しない、1 は SQLERROR のとき、2 は SQLERROR か SQLWARNING のとき、3 は常に（8-19）。マニュアルに説明のないほかの値ではプログラムは止まります。
- ORASTXTC には `CALL "SQLGLS"` が返すバイトが最大 70 入り、ORASTXTL はテキスト全体のバイト数です（19, 8.4.5.8, 8-22：「At most, the first 70 characters of text are saved」、入る先は Figure 8-3 の PIC X(70)）。
  - したがって、エンコーディングで二つのコードを持つ文字はソースのコードを保ち、テキストは文字の前で切られます。インタープリタ、コンパイル済みプログラム、Java で同じです（T0315）。
  - そのバイトが分からないとき、または NLS_LANG の文字セットにない文字があるときは、SQLGLS のように拒否せず、フィールドが不明になります：文は実行され、それを読むプログラムが止まります。そのような文字が 70 バイトより後にあるときは ORASTXTL だけが不明です。それらを含む ORASTXT と ORACA 全体も不明です（テスト `oraca_groups_with_orastxtc_not_known_8_22`）。Java もそこで止まりますが、グループではなくフィールドの名前を示します（Java は未対応）。
  - テスト：`orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` と `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、tests/compile/sql-oracle-orastxtc-sjis.cbl（cobaltite-cli、コンパイルしても `run` と同じ）、`oraca_text_not_known_stops_a_compiled_program_8_22`（cobaltite-cli tests/compile.rs：コンパイル済みプログラムはその文で止まります）。
- CONNECT、FETCH、COMMIT、ROLLBACK は Pro\*COBOL が解析するので、テキストは保存されません（8-20）。EXECUTE IMMEDIATE、PREPARE、EXECUTE、OPEN と、そのほか Oracle に送られる文は保存します。方法 2 と 3 のサンプルは、EXECUTE や OPEN が失敗した後に準備した文のテキストを表示します（9-11 から 9-17）。CLOSE、DESCRIBE などについては Oracle が解析するかどうかをマニュアルが述べていないので、その後のテキストのフィールドは不明になります。
- ORASFNMC はソースファイルの名前（フォルダーなし）で最大 70 バイト、ORASFNML は格納したバイト数です（19, 8.4.5.9, 8-23：「At most, the first 70 characters are stored」）。ORASLNR は `EXEC SQL` が始まる行です（マニュアルでは「at (or near)」、8-20）。
  - バイトは名前のソースのエンコーディングでのバイトで、リテラルと同じく、文字の前で切ります。SQLLIB が ORACA を埋めるときに名前を持つのは Pro\*COBOL が生成したプログラムだけなので、NLS_LANG は関係しません。どのバイトかはガイドに書かれていません。インタプリタ、コンパイルしたプログラム、Java は同じです（T0319）。
  - 70 バイトに入る文字がそのエンコーディングにコードを持たないか、複数持つ（≒、Shift_JIS の X'81E0' と X'8790'）場合、両フィールドは不明です。文は実行され、それを読むプログラムは止まります。Java は、UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII 以外のエンコーディングで ASCII 以外の名前を拒否します。
  - テスト：`orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、`orasfnmc_in_the_encoding_of_the_source_compiled_8_23`（cobaltite-cli tests/compile.rs、Shift_JIS の 顧客更新.cbl、コンパイルしても `run` と同じ）。
- カーソル・キャッシュの統計（ORAHOC、ORAMOC、ORACOC、ORANOR、ORANPR、ORANEX）は SQLLIB がデータベースとしたことの結果で、ここにはデータベースがありません。それを設定する COMMIT や ROLLBACK の後（8-20）、これらは不明になります。
- ORACCHF、ORADBGF、ORAHCHF は SQLLIB に自己検査をさせるだけなので、ここでは何もしません。
- ORACAID と ORACABC はプログラムの値のままです。SQLLIB がいつ設定するかをマニュアルが述べていないためです。

コンパイルしたプログラムではバイトを不明と印せないので、そこでこれらのフィールドを読むプログラムは、そのフィールドが不明になるところで理由を示して止まります。

## 警告と切り詰めたテキスト

回答は SQLCA の SQLWARN2 から SQLWARN5 のフラグを設定でき（8-8、8-9）、そのとき SQLWARN0 も設定されます：

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # グループ関数が NULL を無視した
```

- SQLWARN1 はテキストが切り詰められたときに設定されます。SQLWARN5 は[コンパイルできない PL/SQL の単位](sql.md)のもので、SQLWARN6 と 7 は使われていません。
- `WHENEVER SQLWARNING` は SQLWARN0 のときも、`sqlcode = 0` でも働きます（8-11）。
- ホスト変数より長いテキストは切り詰められ、その長さが標識変数に入ります。`PIC N` と `PIC G` ではどちらも文字数で数えます（4-30）。

## 数値

- ホスト変数に対して大きすぎる数値は Oracle のエラーで、SQLSTATE 22003、ORA-01438 または ORA-01455 です（4-31、Table 8-4、8-24）。ガイドはどちらかを区別していないので、回答で `sqlcode` と `sqlstate` として与えなければならず、そのような数値のある行は拒否されます。
- `PIC N` が送るのはその文字です。
- 文字のホスト変数（`PIC X`、`VARCHAR`、そして `EXEC SQL VAR` の CHAR、CHARF、LONG、LONG VARCHAR、VARCHAR、VARCHAR2）への数値はその文字になり、左詰めで空白を詰めます。入りきらなければ、ガイドの例のとおり科学表記にします：123456789 を 6 文字に入れると `1.2E08` です（12.2 の 4-8。Precompilers 1.8 のガイドから 26 まで同じ）。
- `COMP`、`COMP-4`、`COMP-5`、`BINARY`、`COMP-3`、`PACKED-DECIMAL` のホスト変数（ガイドはこれらを INTEGER と DECIMAL として宣言します。12.2 の Table 4-6、4-12）より小数の桁が多い数値は、その小数を失います：「digits after the decimal point are truncated」（4-5、4-6）。
- `rows` の数値とデータベースからの数値は、Oracle の NUMBER と同じく 38 桁まで、指数は -130 から 125 まで持てます（SQL Language Reference 23、2-12）。それを超えるものは拒否します。

ガイドが示していないものは拒否します：

- 数値を文字にするとき：-1 と 1 の間の数の小数点の前に 0 があるか、違いが出るときに省く桁を丸めるか切り捨てるか、3 桁の指数、例の形 `d.dEdd` より短いホスト変数、そして終端文字が長さに入るかもしれない CHARZ と STRING。
- 数字の `DISPLAY` 項目の小数の切り捨て。ガイドが示していません。

## 文字セット

Pro*COBOL はホスト変数のテキストを NLS_LANG の文字セットで受け取り、`PIC N` のテキストは NLS_NCHAR の文字セットで、NLS_NCHAR が設定されていなければ NLS_LANG の文字セットで受け取ります（12.2、4.9.7、4-33 と 4-34）。

- 記述はそれらを `environment` で与えます。たとえば `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }` です。`NLS_LANG = false` は設定されていないことを表し、そのとき値は AMERICAN_AMERICA.US7ASCII です（Database Globalization Support Guide 19 と 23、「Choosing a Locale with the NLS_LANG Environment Variable」）。
- ホスト変数のバイトは、ソースのエンコーディングにかかわらず、その文字セットで読み書きします。ASCII だけのテキストにはどちらも要りません。
- 文字セットは US7ASCII、AL32UTF8、UTF8（U+FFFF を超える文字は拒否）、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE、そして NLS_NCHAR 用の AL16UTF16 です。各言語の既定の文字セットは使わないので、NLS_LANG には文字セットを書かなければなりません。
- ここでは `PIC N` は UTF-16 を持つので、その文字セットは AL16UTF16 でなければならず、ほかは拒否します。

`PIC N` のホスト変数は NVARCHAR2（各国語文字のテキスト）としてデータベースに送り、データベースがその各国語文字セットに変換します。デフォルトで、受け付ける唯一の値である CHARSET_PICN=NCHAR_CHARSET は、「the PIC N bind or define buffer」をサーバー側の各国語文字セットに従って変換します（Developer's Guide 26、14.8.5、12.2、4.9.6.2、4-34）。

- そのため、その文字はどれもデータベースに届きます。NLS_LANG の文字セットにない文字、たとえば JA16SJIS での é や U+1F600 も届きます。PL/SQL ブロックが返す値もそのまま戻ります。
- PL/SQL インタプリタ（そこではバインド変数は NVARCHAR2 で、`INSERT ... VALUES (:K)` のようなブロック内の SQL でも同じ）、コンパイルしたプログラム、Java（`setNString`）でも同じです。
- COBALTITE_DATABASE_LOG のログは、その値を AL16UTF16 のバイト `["bytes","00E9"]` として、種類 `National` とともに書きます。
- 拒否するもの：PL/SQL ブロックの中の `PIC N` のホスト表。各国語文字のテキストの PL/SQL 表はまだバインドしないためです。記述子の項目の DATA に `PIC N` の項目を使うこと。TYPE が何であっても拒否します。Table 11-2（10.2、11-12）は `PIC N` に Oracle の型を割り当てていないためです。文字の型は `PIC X(n)` のため、NUMBER（2）はそのバイトを持つ `PIC X(n)` のためのものです。
- `PIC N` の項目を受け取るのはバインド変数だけなので、その文字が NLS_LANG の文字セットの文字として使われることはありません。プリコンパイラは、LOB FILE SET の DIRECTORY と FILENAME（13-7、13-15）、SET DESCRIPTOR の CHARACTER_SET_NAME（10-12、10-13）、VAR、したがって VAR ... IS BOOLEAN（4-34）に `PIC N` を使うことを拒否します。
- テスト：`national_texts_are_al16utf16_4_32` と `texts_are_bytes_of_the_connection_guid_372a5104`（sql/database.rs）、`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` と `pic_n_is_refused_where_no_bind_takes_it_14_8_5`（cobaltite-interp tests/sql/cases.rs）、Oracle Database Free を使う `pic_n_goes_as_nvarchar2_14_8_5`（sql/oracle.rs、JA16SJIS で接続）、tests/oracle/picn-nvarchar2.cbl（run、コンパイル、データベースと並べた PL/SQL インタプリタ、Java）と tests/oracle-refused/picn-table-block.cbl、picn-descriptor-number.cbl。

データベースが `PIC N` のホスト変数に入れる値も各国語文字セットで来ます。CHARSET_PICN=NCHAR_CHARSET が PIC N のバッファをそれで定義するためです（26、14.8.5、12.2、4-34 の 4.9.6.2）。そのため VARCHAR2 の é や U+1F600 はそのまま来ます。NLS_LANG の文字セットなら別の文字に置き換わります（JA16SJIS は é を `e` に、U+1F600 を X'8148' にします）。

- SELECT INTO と FETCH：`PIC N` に入る列はどれも NVARCHAR2 として定義し、データベースが各国語文字セットに変換します。データベースが文字にする DATE、RAW、BINARY_FLOAT も同じです。カーソルでは、プログラムのどれかの FETCH が `PIC N` に入れる列を OPEN が定義します。
- その NVARCHAR2 の大きさは文字数で、列のバイト数と同じです（Java：テキストのバインドの大きさ）。そのため VARCHAR2(2 CHAR) の é と U+1F600（UTF-16 で 3 コード）は切れません。
- PL/SQL のブロックまたはストアド・プロシージャが開くカーソル変数は「as you would from a static cursor」取り出します（10.2、6-25）。その列はブロックが定義したため、最初の FETCH が行を取り出す前に、`PIC N` に入れる列を定義し直します。開き直すと最初からやり直します。
  - Rust：パッチを当てた `oracle` クレートの `ResultSet::define`（vendor/oracle/README.cobaltite.md）。
  - Java：ドライバは CHAR データをデータベースが変換した Unicode の文字で与え、`getNString` がそれを読みます。ドライバはカーソル変数の列を定義し直しません（「ORA-17028: Cannot do new defines until the current ResultSet is closed」、ojdbc11 23.26.4 で実測）。そこで DATE、BINARY_FLOAT、BINARY_DOUBLE はそのままデータベースに送り返し、データベースが CAST で NVARCHAR2 に変換します。RAW は Java が 16 進数字にします（`CobolDatabase.convertedCell`、[java.md](../../translation/java.md)、T0344）。
  - COBALTITE_DATABASE_LOG のログは、カーソルとその列のリストを付けて `nationals` と書きます。
- RETURNING ... INTO `PIC N`：NVARCHAR2 のバインド変数。Java は各国語の form of use（`setFormOfUse`）の VARCHAR として登録し、`getNString` で読みます。JDBC ドライバはここで NVARCHAR を拒否するためです（ORA-17068、ojdbc11 23.26.4 で実測）。そのため JA16SJIS のデータベースでも NVARCHAR2 列の é はそのままで、`run` と同じです。
- データベースと並べた PL/SQL インタプリタ、コンパイルしたプログラム、Java（各国語の form of use 付きの `defineColumnType`、`getNString`）で同じです。データベースの文字でないバイトは Oracle の変換どおりに来ます：AL32UTF8 の X'FF' は U+FFFD です（Oracle Database Free 23.26.4 で実測）。COBALTITE_DATABASE_LOG のログは、そのような列があるとき `open` にその列のリストを加え、`returning` のそのような列を `National` と書きます。
- 何も取り出す前に拒否するもの：
  - `PIC N` への LONG、LONG RAW または CLOB。各国語文字として定義されず、NLS_LANG の文字セットで来るためです（TO_NCHAR で各国語文字になります）。Rust と Java で同じメッセージです；
  - 同じカーソルの別の FETCH が `PIC N` に入れる列を `PIC X` に入れる FETCH。OPEN がそれを NLS_LANG のバイトではなく各国語文字で受け取ったためです；
  - 別の FETCH が `PIC N` に入れるカーソルから ANSI 記述子または SQLDA への FETCH。理由は同じです；
  - カーソル変数の後の FETCH で、最初の FETCH が `PIC N` に入れた列を `PIC X` に入れるもの。カーソルと同じです；
  - NLS_LANG の文字セットがデータベースの文字を欠く（Unicode でもデータベースの文字セットでもない）ときに、カーソル変数の後の FETCH で、最初の FETCH が `PIC N` に入れなかった列を `PIC N` に入れるもの。その列は各国語文字として定義されず、NLS_LANG の文字セットで来るためです。
- 来たときに拒否するもの：NLS_LANG の文字セットがデータベースの文字を欠くときに、GET DESCRIPTOR が ANSI 記述子の CHAR データを `PIC N` に入れること。記述子はその TYPE のとおりその文字セットで受け取っており（10.2、10-4）、Oracle がすでにその文字を置き換えています。Java も同じで、ドライバが NLS_LANG の文字セットで与える CHAR データのテキストに印を付けます。
- 該当しないもの：方法 4 は SELDVTYP が示す外部データ型のバイトを SELDV の項目に書きます（11-12、表 11-2）。その表に各国語のコードはないため、そこで `PIC N` のホスト変数として受け取るものはありません。
- テスト：`pic_n_is_fetched_in_the_national_character_set_14_8_5`（sql/oracle.rs、JA16SJIS で接続）、tests/oracle/picn-receive.cbl（SELECT INTO、FETCH、RETURNING。run、コンパイル、データベースと並べた PL/SQL インタプリタ、Java）、tests/oracle-refused/picn-clob.cbl、picn-longraw.cbl、picn-fetch-mixed.cbl、picn-descriptor-mixed.cbl、picn-descriptor-char.cbl、picn-variable.cbl、picn-variable-mixed.cbl、picn-variable-clob.cbl（Java でも）、tests/oracle/picn-curvar.cbl（ブロックとストアド・プロシージャのカーソル変数、2 回の FETCH、開き直し。run、コンパイル、Java）と picn-curvar-date.cbl、picn-curvar-raw.cbl、picn-curvar-bfloat.cbl、picn-curvar-bdouble.cbl（NLS 書式の DATE、16 進数字の RAW、1.5E+000 の BINARY_FLOAT と BINARY_DOUBLE。Java でも同じ）、picn-binary.cbl（カーソルと SELECT INTO の BINARY_FLOAT と BINARY_DOUBLE、NULL）、JA16SJIS のデータベースでの tests/oracle-sjis/picn-8790.cbl（VARCHAR2 の X'8790' を `PIC N` に入れると U+2252。NLS_LANG のバイトでは X'81E0' と区別できません）、picn-variable-8790.cbl（同じことをカーソル変数経由で）と picn-returning.cbl（é を持つ NVARCHAR2 の RETURNING）。run、コンパイル、Java。
- ホスト変数のために切り詰めるテキストはクライアント文字セットの文字の前で切り、標識変数にはその文字セットのバイト数で長さが入ります。実際の Oracle と同じです（tests/oracle/nls.cbl）。
- SQLERRMC にはエラーのメッセージの先頭、SQLERRML にはその長さが入り、どちらもその文字セットのバイトで数え、文字の前で切ります。`CALL "SQLGLM"` の MSG-TEXT と MSG-LENGTH も同じです（19、8.3.4.4、8-11。10.2、8-9、8-10）。ASCII でないメッセージには記述ファイルの NLS_LANG が要ります（テスト `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`）。
- ほかのプリコンパイラでは、UTF-8 以外のエンコーディングで ASCII でないテキストは拒否します。

Globalization Support Guide は日本語の文字セットの対応表を示しておらず、JA16SJISTILDE と JA16EUCTILDE が JA16SJIS と JA16EUC と異なるのは波ダッシュとチルダの対応だけだと述べるのみです（19 と 23、Table A-4、GUID-9529D1B5）。19 のガイドは Oracle が "does not document individual code page layouts" と述べています（GUID-344E34CA）。そこで Oracle AI Database 26ai Free 23.26.4.0.0 の対応を、すべてのコードと BMP のすべての文字について取得して使います（UTL_I18N で。一部は NLS_LANG を設定した SQL*Plus でも）：

- JA16SJISTILDE は Windows の Shift_JIS で、NEC と IBM の拡張文字、利用者定義文字（X'F040' から X'F9FC'、U+E000 から U+E757）を持ちます。JA16SJIS も同じですが、X'8160' が U+FF5E ではなく U+301C です。
- JA16EUC は JIS X 0208、半角カタカナ、JIS X 0212 を持ち、X'A1C1' は U+301C（JA16EUCTILDE では U+FF5E）、X'A1C2' は U+2016、X'A1DD' は U+2212 で、NEC と IBM の行はありません。
- 文字はそのコードになり、いくつかの文字は Oracle と同じく似た文字のコードになります（U+FF5E と U+301C はどちらも X'8160'、U+2016 は X'8161'、U+00A5 は X'5C'、U+00C0 は X'41'）。それ以外の文字は代替文字 X'8148' または X'A1A9' になります。文字でないバイトは U+FFFD になります。
- 次のものは拒否します：Shift_JIS の X'EAA5' から X'EAFC'（その一部に対して Oracle Free は対応ではない文字を返します）と、Oracle Free がそれらのバイトにする文字（U+00EA など）、そして JA16EUC で 1 つのコードにならないバイトです。後者は測っていません。Oracle は文字セットのコード配置を公開していないためです（GUID-344E34CA）。
- 第 2 バイトのない JA16SJIS の第 1 バイトは、Oracle が変換するとおりに扱います。NLS_LANG が JA16SJIS、データベースが AL32UTF8 のときに OCI 経由で 55 個すべての第 1 バイトについて測ったもので、サーバーが JDBC 向けに UTF-8 へ変換するときも同じです（GUID-B53EF51C）。PL/SQL インタプリタと記述ファイルの応答が受け取るのはこのテキストで、Java が文字として送るのも同じです（`CobolSql.sjisLeadWithoutTrail`、T0337）。Java はほかの文字セットのデータベースでも、Oracle が NULL にする単独のものを拒否します（tests/oracle `sjiscut`）。NLS_LANG と同じ文字セットのデータベースではバイトがそのまま残るため、そこで PL/SQL インタプリタを使うとこのテキストは拒否します（GUID-372A5104）。
  - 後に続けられないバイト（X'00' から X'3F'、X'7F'、X'FD' から X'FF'）の前では、2 バイトで 1 つの U+FFFD になります：X'822041' は U+FFFD A です。
  - テキストの末尾では落とされます：X'4182' は A です。
  - PICX=VARCHAR2 の `PIC X`（と `EXEC SQL VAR` の VARCHAR2、STRING）の末尾の空白の前の第 1 バイトは、空白を取り除くと末尾になるので落とされます。Cobaltite はバイトから空白を取り除いてから文字を読みます。Pro\*COBOL が送る前に空白を取り除くのと同じです（PICX=VARCHAR2、10.2、4-23、14-25）。`PIC X(4)` の X'82A08220' はあ、`PIC X(2)` の X'8220' は単独の X'82' になります（T0342）。
  - 送られる空白、つまり PICX=CHARF（既定）の `PIC X`、`EXEC SQL VAR` の CHARF、長さの範囲内の VARCHAR の空白の前では（4-23、T0352）、後に続けられない他のバイトの前と同じく、第 1 バイトは最初の空白とともに 1 つの U+FFFD になります。AL32UTF8 のデータベースでは、Oracle は `PIC X(2)` の X'8220' を X'EFBFBD'、`PIC X(4)` の X'41822020' を X'41EFBFBD20' として格納します（tests/oracle `sjiscut`）。NLS_LANG の文字セットのデータベースはバイトをそのまま保持し、Cobaltite はそのようなデータベースにバイトをそのまま送ります。PL/SQL インタプリタは JA16SJIS の U+FFFD をすべて拒否するので（T0249）、どのデータベースでもこのようなテキストを拒否します。NLS_LANG の文字セットのデータベースのそばでは、U+FFFD が X'8148' として格納されることになるため、文はそれより前に拒否されます（`as_they_are`、GUID-372A5104）。Cobaltite は送られるバイトを送られるとおりに読みます（sql/nls.rs の `decode_sent`、CobolSql.java の `decodeSent`、T0453）。
  - 拒否：単独の第 1 バイト（Oracle は NULL にしますが、NLS_LANG の文字セットのデータベースは保持します）と、空白が送られるかどうか分からないテキストの末尾の空白の前の第 1 バイトです。SQLLIB が自分で保持する、ホスト変数の記述子名（10.2、10-12）などがそうです。ホスト変数の動的 SQL 文のテキストは、後に空白があってもなくても、第 2 バイトのない第 1 バイトをすべて拒否します。そのコードがテキストとともに送られるためで、SQLLIB が空白を取り除くかどうか（12.2、9-5 は空白で埋めることしか述べていません）はそこでは結果に影響しません。
  - PL/SQL インタプリタでは、後に続けられないバイトの前の第 1 バイトも拒否します。X'822041' は U+FFFD A で、AL32UTF8 のデータベースでは Oracle が X'EFBFBD41' として格納しますが（tests/oracle `sjiscut`）、NLS_LANG の文字セットのデータベースは X'822041' のまま保持し、文字を持つインタプリタにはそのバイトが分からないためです。テスト：tests/oracle-refused の `sjiscut-fffd-interpreter` と `sjiscut-fffd-block-interpreter`（T0342）。
  - テスト：`a_first_byte_without_its_second_t0335`（sql/nls.rs）、`blanks_go_before_the_characters_are_read_14_25`（インタプリタと Java）、tests/oracle の `sjisend` と `sjispad`（PL/SQL インタプリタでも）、`sjislead`、`sjiscut`（PICX=CHARF では `PIC X(2)` の X'8220' と `PIC X(4)` の X'41822020' に U+FFFD）、`a_first_byte_before_blanks_not_known_to_go_10_12`（インタプリタと Java）、`a_first_byte_before_sent_blanks_for_the_interpreter_4_23`（cobaltite-interp）、`a_first_byte_before_sent_blanks_with_the_interpreter_t0453`（tests/oracle_sjis.rs）（[根拠](../../evidence/sql.md#ja16sjis-first-byte)）。
- データベースと NLS_LANG がどちらも JA16SJIS のとき、Shift-JIS の表ごとに違うコード（X'8160'、X'815F'、X'817C'、X'8191'、X'8192'、X'81CA'）、利用者定義文字 X'F040' と X'F9FC'、文字でないバイトは、SQL で入れてもホスト変数から入れても、取り出すと `run` とコンパイルしたプログラムでは元のバイトのままで、データベースが保存するとおりです（GUID-372A5104）。Java は問い合わせの CHAR と VARCHAR2 の列からはそれらをそのまま受け取り、サーバーから得ます（UTL_RAW.CAST_TO_RAW、GUID-E837A246、T0337）、SQL 文ではホスト変数のバイトを RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送ります（T0350）。RETURNING、ブロック、LONG の列からはまだ文字として受け取り、そこではテキスト末尾の第 1 バイトはまだ見えません。サーバーが JDBC ドライバ向けに UTF-8 へ変換するときに落とすためです（GUID-B53EF51C）。テスト：tests/oracle-sjis の `round-*`、`invalid-*` と `raw-*`、`jdbc_gets_what_the_server_converts_guid_b53ef51c`（[根拠](../../evidence/sql.md#ja16sjis-round-trip)）。

## セッションの言語と地域

データベースがあるとき、各セッションは CONNECT の後に記述ファイルの NLS_LANG の言語と地域に、NLS_LANG がなければインスタンスのものになります。Rust でも Java でも同じです。OCI が読むプロセスの環境も、JDBC ドライバが使う JVM のロケールも関係しません。CONNECT の後の一つのブロックでこれらを設定し（`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`）、データベースの文字セットを問い合わせます。

- これらはデータベースのメッセージの言語、曜日と月の名前、日付と数値のデフォルトの書式を決めます（Database Globalization Support Guide 19、「Choosing a Locale with the NLS_LANG Environment Variable」、GUID-86A29834。「Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session」、GUID-7ADAF88C）。
- NLS_TERRITORY は NLS_DATE_FORMAT、NLS_NUMERIC_CHARACTERS、NLS_CURRENCY も決めるので、SQL での日付のテキストや、テキストと数値の間の変換は記述ファイルの地域に従います。数値のホスト変数は NUMBER として送るので、地域の影響を受けません。
- 言語がないとき（`_JAPAN.JA16SJIS`）はマニュアルのとおり AMERICAN、文字セットだけのとき（`.JA16SJIS`）は AMERICAN_AMERICA です（Oracle の NLS_LANG FAQ 項目 5。SQL*Plus User's Guide 19、11.2）。
- NLS_LANG が設定されていない（`false`）か、記述ファイルにないとき：インスタンスの値、つまり NLS_INSTANCE_PARAMETERS の NLS_LANGUAGE と NLS_TERRITORY です。クライアントがこれを上書きするのは「the client is OCI-based and the NLS_LANG client setting (environment variable) is defined」のときだけです（Database Reference 19、NLS_LANGUAGE GUID-0DD64F19、NLS_TERRITORY GUID-161ABCAF。「Overriding Language and Territory Specifications」、GUID-1344B558）。JDBC ドライバなら JVM のロケールを使います（Installation Guide 19、GUID-78A71337）。
- 地域がないとき（`JAPANESE.JA16SJIS`、`JAPANESE_.JA16SJIS`）は拒否します。マニュアルは地域が「is derived from the language value」とするだけで、どの地域かを示すマニュアルはありません（[evidence.md](../../evidence/sql.md#procobolセッションの言語と地域t02492026-12-23)）。
- マニュアルの Table A-1 と A-3 の名前は英字と空白だけです。引用符やピリオドを含む名前は拒否します。
- テスト：`session_language_and_territory_from_nls_lang_guid_86a29834`（crates/cobaltite-description）、および Oracle Database Free での apps/cobaltite-cli/tests/oracle/nlssession.cbl。

## データベースと同じ文字セット

Cobaltite は、OCI が Pro\*COBOL のためにするのと同じく NLS_LANG の文字セットで Oracle Database に接続し、ホスト変数のバイトをそのまま送り、そのまま受け取ります。その文字セットがデータベースのものと同じとき、Oracle は何も変換しません。バイトをそのまま格納し、データベースにあるバイトをそのまま返します（Database Globalization Support Guide 19、「Should the NLS_LANG Setting Match the Database Character Set?」、GUID-372A5104）。違うときはデータベースが変換します。

- その文字セットで送受信するもの：文のテキスト、CHAR、VARCHAR2、LONG と CLOB のデータの値（バインド変数、PL/SQL 表にバインドするホスト表の要素、行、ブロックと RETURNING が返す値、LOB READ と WRITE の各部分）、DESCRIBE の列名（Method 4 の SQLDA にもこの文字セットで入る、11-9）、エラーのメッセージ（ODPI-C `dpiCommonCreateParams.encoding`、[vendor/oracle/README.cobaltite.md](../../../../vendor/oracle/README.cobaltite.md)）。NCHAR、NVARCHAR2 と NCLOB のデータ、および NVARCHAR2 として送る `PIC N` のホスト変数（[文字セット](#文字セット)を参照）は UTF-8 のままです。
- 文字から戻すと同じバイトにならないコードも、そのままデータベースに届きます。NEC 13 区の X'8790'（U+2252 で、X'81E0' も同じ文字）、X'ED40'（U+7E8A で、X'FA5C' も同じ）、文字でないバイトです。ホスト変数の値と LOB WRITE の断片は項目のバイトで送ります。LOB WRITE は AMOUNT 文字分のバイトを送ります（10.2、13-17）。テスト：`lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33`（cobaltite-interp tests/sql/cases.rs）、`the_bytes_of_the_first_characters_13_17`（sql/nls.rs）、Oracle Database Free で tests/oracle/lobvarchar.cbl（AL32UTF8：VARCHAR の AMOUNT 1 で あ の 3 バイトが入り、LENGTH は 1、DUMP で確認）。
- そのバイトの文字（CLOB への LOB WRITE の AMOUNT が数える文字、10.2、13-17）は、文字セットがそれを読む文字です（`run`。Java ランタイムも同じく読みます）。JA16SJIS の X'4182' は一文字 A です。Oracle はテキスト末尾の先頭バイトを捨てるためです（Oracle Database Free で実測、`tests/oracle_sjis.rs`、T0335）。そのため AMOUNT 1 は A を書き、AMOUNT 2 はバッファにある文字より多いので拒否します。文字セットがそのバイトを拒否するときだけ、各コードを一つの U+FFFD とし、Java は CLOB ではこれを拒否します（`samecharset-lobwrite.cbl`）。Oracle Database Free でのテスト：tests/oracle-sjis/lobwrite-4182.cbl（`run` とコンパイル。Java はそこで WRITE を拒否します。JDBC ドライバは CLOB を文字としてしか受け取らず、X'4182' をそのまま送れないためです。T0454）。
  - X'822041' は U+FFFD A の二文字なので、AMOUNT 2 は三バイトすべてを送ります。JA16SJIS のデータベースは ORA-22921（入力バッファが要求した量より短い）を返し、何も格納しません（Oracle Database Free 23.26.4 で実測、T0471）。これが SQLCODE です。Java は X'8220' を U+FFFD として送ることになるので WRITE を拒否します。テスト：tests/oracle-sjis/lobwrite-822041.cbl。
- データベースから返るものもバイトのままです。行と FETCH の CHAR データ、ブロックと RETURNING が返す値、LOB READ の断片、DESCRIBE の列名、SQLERRMC と CALL "SQLGLM" のエラーのメッセージです（12.2、4-33；10.2、8-9）。
  - `PIC X` と VARCHAR のホスト変数、文字の外部データ型は、そのバイトをそのまま受け取ります。文字セットがコードを読むとおりに文字の前で切り、文字の途中では切りません（4-19）。標識変数と SQLERRML はバイトで数えます。バイトをそのまま保つ JA16SJIS のデータベースでは X'8790' は X'8790' で返ります。AL32UTF8 のデータベースは U+2252 を格納しており、X'81E0' で返ります（`texts_go_as_bytes_guid_372a5104`）。
  - 数値、EXEC SQL VAR の NUMBER、VARNUM、DATE は文字を受け取り、厳密に読みます。文字でないバイトや、その文字の唯一のコードでないコードは拒否します。文字が分からないためです。
  - Cobaltite の内部で、バイトを表す文字はもうありません。私用面 15 と 16 の文字は普通の文字で、それを持たない文字セットでは、Oracle の変換どおり置換文字になります（JA16SJIS の X'8148'）。Oracle Database Free 23.26.4 で U+100041、U+F0000、U+1F600、U+0E01 について、UTL_I18N.STRING_TO_RAW と JA16SJIS の接続の両方で実測しました（[証拠](../../evidence/sql.md#plane16-ja16sjis)）。テスト：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）。
  - CHARSET"EBCDIC" では、データベースのテキストが ASCII なら記述ファイルのテキストと同じく EBCDIC に変換し、そうでなければ拒否します。テスト：`texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t`（given.rs）。
  - PL/SQL 表にバインドしたホスト表で、ブロックが返す要素も、OCI が返すとおりのバイトです（10.2、6-10 から 6-13）。Oracle Database Free でのテスト：tests/oracle/samecharset-table.cbl（AL32UTF8、PICX=VARCHAR2：VARCHAR2 列の X'E38182FF' がそのまま要素に入り、あい として送った要素は送ったとおりに戻ります。`run` とコンパイル後で同じ）。ここで拒否するもの：Java では JDBC ドライバが要素を文字で返すため（`tableTexts`）、データベースの横で PL/SQL インタープリタを使うときは、インタープリタが文字で動くため（tests/oracle-refused/samecharset-table-interpreter.cbl）。
  - テスト：`bytes_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33` と `messages_in_the_bytes_of_nls_lang_8_9`（sql.rs）、`texts_go_as_bytes_guid_372a5104`（sql/oracle.rs）、Oracle Database Free で tests/oracle/nchar-plane16-picx.cbl と nchar-plane16-picn.cbl（NVARCHAR2 の U+100041 は `PIC X` で X'8148'、`PIC N` でその UTF-16）。
- NLS_LANG がないか、サポートしない文字セットのとき、接続は UTF-8 です。CHAR データとエラーのメッセージは文字で返り、ASCII でないものは拒否します。Pro\*COBOL がどのバイトを渡すか分からないためです。Oracle Database Free でのテスト：tests/oracle-refused/nls-not-told-char.cbl（SELECT UNISTR('\3042') INTO `PIC X`）と nls-not-told-message.cbl（SQLERRMC）。
- EXEC SQL VAR ... IS ROWID のホスト変数は ROWID のテキストを持ち、それは ASCII です（SQL Language Reference 23、"ROWID Pseudocolumn"）。ほかのバイトがあれば、そのバイトを示して拒否します。テスト：`var_rowid_of_pro_cobol_is_ascii_4_7`（cobaltite-interp tests/sql/cases.rs）。
- 静的な文のテキストはソースのエンコーディングから変換しません。Pro\*COBOL はソースのバイトを送り、Oracle はそれを NLS_LANG の文字セットのバイトとして受け取ります（Database Globalization Support Guide 19、GUID-50BE1BB8。Pro\*C/C++ は GUID-302CBDBC）。一方 Cobaltite が持つのは文字です。そのため、データベースに送るテキストに ASCII 以外の文字があるときは、NLS_LANG のバイトがソースのバイトと同じ場合だけ実行します（T0301）。
  - 実行するもの：Shift_JIS のソースと JA16SJIS または JA16SJISTILDE、EUC-JP のソースと JA16EUC または JA16EUCTILDE、ASCII だけのテキストはどの文字セットでも。
  - UTF8 または AL32UTF8 では、ソースが何であっても（UTF-8 でも）拒否します。"Pro*COBOL does not support source code written with Unicode"（Programmer's Guide 19、4.9、GUID-E8EED541）。
  - ほかの文字セット（US7ASCII も）では拒否します。そのときバイトがどうなるかを述べたページがないためです（[根拠](../../evidence/sql.md#procobol-sql-text-not-nls)）。
  - 記述ファイルに NLS_LANG がないときも拒否します。データベースがなくても同じで、文字セットが分からないためです。
  - 調べるのはデータベースに送るテキストです。ホスト変数と INTO を除いた静的なテキスト（CALL も）、OPEN のカーソルの問合せ、PREPARE と EXECUTE IMMEDIATE のリテラル。ホスト変数にある動的 SQL のテキストとホスト変数の値は NLS_LANG の文字セットのバイトで（GUID-50BE1BB8、GUID-1AEFC772）、ソースのエンコーディングを理由には拒否しません。
  - テスト：`static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`（cobaltite-interp tests/sql/cases.rs、Java でも）、Oracle Database Free で tests/oracle-refused/twocodes.cbl（Shift_JIS、AL32UTF8）と sqltext-other-set.cbl（Shift_JIS、JA16EUC）、`run`、コンパイル後、Java で。
- 静的な文のテキストと、OPEN が開くカーソルの問合せは、ソースのエンコーディングで複数のコードを持つ文字について、ソースのコードで送ります（`Sql::codes`）。読み込み時にそのような文字のコードを記録し（T0276）、下位変換で文字セットが与えるものと異なるコードを残します。NEC 13 区の X'8790' は X'8790' のまま、X'81E0' もそのままデータベースに届きます。
  - テスト：`static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも応答で実行）、Oracle Database Free では `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-cli tests/oracle.rs。INSERT、SELECT、OPEN の問合せがログで X'8790'。データベースで直接実行し、データベースの横のインタプリタでも実行）。
- データベースの文字セットが NLS_LANG のものと同じとき拒否するもの：ソースでのコードがわからない文。ソースのエンコーディングのファイルから読んでいないテキスト（エディタが渡すものなど）と、1 つの文で 1 つの文字が 2 つのコードを持つもの（X'8790' と X'81E0'、X'ED40' と X'FA5C'）です。後者を区別するのはそのようなデータベースだけで、それ以外ではその文字は動的 SQL のテキストと同じく文字として送ります。メッセージはその文字とコードを示します。
  - Pro\*COBOL はテキストをソースのバイトで送り、そのようなデータベースはそれをそのまま保存します。Cobaltite には文字しかありません。Shift_JIS で ≒（U+2252）は JIS X 0208 の X'81E0' か NEC 13 区の X'8790'、纊（U+7E8A）は X'ED40' か X'FA5C' です。
  - データベースの文字セットが NLS_LANG と異なり、NLS_LANG のバイトがソースのバイトと同じとき（Shift_JIS なら JA16SJIS か JA16SJISTILDE、EUC-JP なら JA16EUC か JA16EUCTILDE）は実行します。データベースはどちらのコードも同じ文字に変換するからです。記述ファイルの応答でも実行します。応答は文字に対するものです。NLS_LANG のバイトがソースのバイトと異なるときは、上の規則が先にテキストを拒否します。≒ を含む Shift_JIS のソース、NLS_LANG が AL32UTF8、データベースが JA16SJIS なら拒否します。
  - テスト：`statement_text_with_two_codes_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、Oracle Database Free では tests/oracle-refused/twocodes2.cbl（1 つの文に X'8790' と X'81E0'、両側とも AL32UTF8。`run`、コンパイル後、Java）。
- どこで実行しても拒否するもの：静的な文のテキストや OPEN が送る問合せにある、ソースのエンコーディングの文字でないバイト。動的 SQL のテキストと同じです。テスト：`statement_text_with_two_codes_guid_372a5104`。
- データベースがあるとき拒否するもの：NLS_LANG の文字セットでその文字のコードでないソースのコード。Pro\*COBOL はそのバイトをその文字セットとして送ります（`nls::encode_coded`）。静的なテキストでは上の規則が先に拒否します。Shift_JIS のソースで NLS_LANG が AL32UTF8 なら、ASCII 以外の文字があることで拒否します（tests/oracle-refused/twocodes.cbl）。
- ホスト変数にある動的 SQL のテキスト（PREPARE、EXECUTE IMMEDIATE）は、ホスト変数のバイトのままデータベースへ送ります。Cobaltite はそれを文字として読み、文字セットで複数のコードを持つ文字についてはテキストが使っているコードを記録し、そのコードでテキストを送ります。
  - NEC 13 区の X'8790' は X'81E0' ではなく X'8790' のままデータベースに届きます。テストの AL32UTF8 データベースはそれを U+2252 に変換し、取り出すと X'81E0' になります。
  - 静的な文のテキストも、ソースのコードで同じように送ります（上記）。準備した文は、EXECUTE か OPEN が送るまでそのコードを保持します。
  - 拒否：文字セットの文字でないバイト（単独の X'85'）、NLS_LANG の文字セットでその文字のコードでないコード。
  - 1 つのテキストで 1 つの文字が 2 つのコードを持つもの（X'8790' と X'81E0'）は、データベースの文字セットが NLS_LANG と同じときだけ拒否します。そのデータベースは 2 つを区別するからです。それ以外ではデータベースが両方を同じ文字に変換し、記述ファイルの応答も文字に対するものなので、文字を送ります。
  - 記述ファイルの応答は文字に対するものです。PL/SQL インタプリタは文字を受け取ります。そのようなコードを含むテキストは、データベースの文字セットが異なれば実行し、NLS_LANG と同じなら拒否します。そのデータベースはバイトをそのまま保存するためです。
  - Java もコードを保持し（T0271 S4a）、静的・動的とも同じものを拒否しますが、JDBC にはテキストの文字を渡します。データベースが別の文字セットなら各コードをその文字に変換するので、Java は `run` と同じようにテキストを実行します。NLS_LANG と同じ文字セットのデータベースはコードをそのまま保持しますが、JDBC はコードを送らないので、Java はそのようなコードを持つテキストを拒否します（"not supported in Java"）。JDBC ドライバは文のテキストを `java.lang.String` としてしか受け取らず、バイトを保つのはバインド値だけだからです（[根拠](../../evidence/sql.md#jdbc-bytes)）。
    - テスト：`dynamic_text_with_its_codes_guid_372a5104` と `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも応答で実行）、Oracle Database Free で `dynamic_text_with_other_codes_in_java_guid_372a5104`（cobaltite-cli tests/oracle.rs、AL32UTF8 のデータベース）。
    - JA16SJIS のデータベースで（T0293）：tests/oracle-sjis/static-8790.cbl と dynamic-8790.cbl はインタプリタとコンパイル後で X'8790' を格納し、Java では拒否されます。dynamic-two.cbl（1 つのテキストに X'8790' と X'81E0'）は 3 つすべてで拒否されます。
  - `CALL "SQLGLS"` が返すテキストもこれらのコードを持ちます（T0300、上の SQLLIB ルーチンを参照）。
  - テスト：`statement_texts_with_their_codes_guid_372a5104`（sql/nls.rs。JA16SJIS、JA16EUC とその TILDE の文字セットの全コードも）、`dynamic_text_with_its_codes_guid_372a5104` と `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、Oracle Database Free では `dynamic_text_with_its_codes_guid_372a5104`（cobaltite-cli tests/oracle.rs、データベースで直接実行し、データベースの横のインタプリタでも実行）。
- `PIC N` のホスト変数は代わりに各国語文字を受け取ります（[文字セット](#文字セット)）。拒否するもの：ASCII でないユーザー名とパスワード。
- ODPI-C の文キャッシュは使いません。同じテキストを LOB ロケータありとなしで一度ずつ準備すると、もう一方の文が使われ、サーバーは ORA-03106 を返しました（Oracle Database Free 23.26.4 で実測）。
- PL/SQL インタプリタ（`plsql = "interpreter"`）はバイトでなく文字を扱うので、Cobaltite は以前どおり UTF-8 で接続します。そのうえで、データベースの文字セットが NLS_LANG のものと同じとき、Cobaltite は同じバイトのままにならない値を拒否します。送るときは、文字から戻すと同じバイトにならないもの。受け取るときは、その文字セットで複数のコードが読まれる文字（U+7E8A は X'ED40' と X'FA5C'）と U+FFFD。これはデータベースがホスト変数に入れる値だけが対象で、ORACA のテキストのようなプログラム自身のテキストは対象外です。Oracle Database Free でのテスト：tests/oracle-refused/samecharset-fffd-interpreter.cbl（インタプリタでの AL32UTF8 の U+FFFD）。
- PL/SQL インタプリタは、Oracle と同じようにプログラムのテキストを受け取ります。NLS_LANG の文字セットのバイトとして受け取り、厳密に読みます。そのようなバイトで持つ項目のない文字、つまり文のテキストの文字は、Oracle が変換するとおりにその文字セットに符号化し（`PIC N` の値は NVARCHAR2 で、すべての文字を保ちます）、その文字セットが受け付けないものは拒否します。その文字セットの文字でないバイトは拒否します。AL32UTF8 で自身のバイト（X'EFBFBD'）の U+FFFD は文字なので通ります。
  - JA16SJIS では é は e に、ā は X'8148'（？）になります。Oracle Database Free 23.26.4 の変換と同じです。US7ASCII（`NLS_LANG = false`）では é を拒否します。
  - テスト：`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、`the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104`（sql/interpreted.rs）。
- データベースのエラーのメッセージは、NLS_LANG の文字セットの文字として末尾の空白を除きます（U+3000 は JA16SJIS の X'8140'。テストは sql/nls.rs の `messages_without_the_white_space_at_their_end`）。
- Java も AL32UTF8 のこのようなデータベースではバイトをそのまま送り、受け取ります（JA16SJIS では不可、後述）。ガイドによれば JDBC ドライバはすべての文字データを UCS2 で扱います（JDBC Developer's Guide 19、4.4.3、GUID-CFA6BCB6）が、実際にはデータベースの文字セットの `oracle.sql.CHAR` のバイトをそのまま送り、`getBytes` で列のバイトを返します（実測、[根拠](../../evidence/sql.md#jdbc-bytes)）。
  - 送る側（T0292）：ホスト変数のバイトを `run` と同じく送ります。AL32UTF8 の X'E38182FF' のように、その文字セットの文字でないバイトも送ります（T0323、tests/oracle/samecharset-bytes.cbl）。PL/SQL ブロックの中では、変わってしまうものと文字でないものは引き続き拒否します。
  - 受け取る側（T0314）：行と FETCH の CHAR、VARCHAR2、LONG の列、RETURNING の値、ブロックや CALL がバインド変数に返す値を、`run` と同じホスト変数に入れ、同じホスト変数（PIC N、数値）では拒否します。
  - バイトが分からないため引き続き拒否：行の CLOB や LOB READ で読む CLOB と、ブロックが返すホスト表の要素（どちらもドライバは文字で返す）と、文のテキストのコード（上記）。
  - Oracle Database Free でのテスト（`run`、コンパイル、Java）：tests/oracle/samecharset-bytes.cbl（AL32UTF8 で X'E38182FF' を SELECT、FETCH、RETURNING、ブロック、VARCHAR、切り捨てで受け取る）、samecharset-paths.cbl（WHERE CURRENT OF、EXEC SQL VAR の CHARF と STRING、Method 4、文字の CLOB）、samecharset-ansi.cbl（ANSI 記述子）、samecharset-fffd.cbl、samecharset-bytes-picn.cbl（各国語文字セットで `PIC N` へ。X'FF' は Oracle の変換どおり U+FFFD）、tests/oracle-refused/samecharset-number.cbl。samecharset-clob.cbl と samecharset-lobread.cbl（U+FFFD を持つ CLOB）は Java だけが拒否します。
- データベースの文字セットは NLS_DATABASE_PARAMETERS の NLS_CHARACTERSET で、CONNECT のたびに、セッションを設定するブロックの中で問い合わせます。
- テスト：`bytes_as_they_are_guid_372a5104` と `codes_which_do_not_come_back_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33`（sql.rs）、`the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104`（sql/database.rs）、`a_user_name_or_password_which_is_not_ascii_dpi_common_create_params`（sql/oracle.rs）、`oracle_method_4` の JA16SJIS の名前（cobaltite-interp tests/sql/cases.rs）。AL32UTF8 の Oracle Database Free で：`texts_go_as_bytes_guid_372a5104` と `clobs_and_the_statement_cache`（sql/oracle.rs、JA16SJIS で接続するのでデータベースが変換）、tests/oracle/nls.cbl、samecharset-fffd.cbl（両側が AL32UTF8 で、U+FFFD はそのバイトで返る）、lobvarchar.cbl、nchar-plane16-picx.cbl と nchar-plane16-picn.cbl（NVARCHAR2 の U+100041）。
- 何も変換しない JA16SJIS のデータベース（`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`）でのテスト：tests/oracle-sjis（tests/oracle_sjis.rs）、インタプリタ、コンパイル後、Java（T0293）。インタプリタとコンパイル後はバイトを保持します。JA16SJIS は X'8790' と X'81E0' を同じ文字と読み、X'ED40' と X'FA5C' も同様です：
  - ホスト変数、ホスト表、RETURNING での戻り、SQL での格納による X'8790'、X'81E0'、X'ED40'、X'FA5C' は、格納しても取り出してもそのバイトのままです。
  - データベースのメッセージ（SQLERRMC、`CALL "SQLGLM"`）と ANSI 記述子の列名は X'8790' をそのまま持ちます。
  - PL/SQL ブロックはホスト変数のバイトを受け取ります。PL/SQL インタプリタでは拒否し、最初に変わるホスト変数を示します。
  - CLOB の列は例外です：データベースが変換するので、X'8790' はインタプリタとコンパイル後で X'81E0' として戻り、Java は取り出しを拒否します（実測。Globalization Support Guide 19「Programming with Unicode」は NCLOB について UCS-2 互換の形で保持すると書いています）。
  - Java はこれらのバイトを保てません：JDBC ドライバは JA16SJIS のデータベースでそれらを変換し、列を UTF-8 で返します（[根拠](../../evidence/sql.md#jdbc-bytes)）。そのためそこでは Java はテキストを文字として送受信し（orai18n.jar の有無によらず）、`run` と異なる結果になるものを拒否します（T0323）。
    - PL/SQL ブロックや CALL のホスト変数やホスト表の X'8790' と X'ED40'。それぞれ X'81E0' と X'FA5C' として格納されてしまうためです。SQL 文では RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送り（2000 バイトまで）、`run` と同じく格納されます（T0350、bind-8790、table-8790）。
    - エラーのメッセージのうち SQLERRMC や MSG-TEXT に入る部分、列名から来る ≒ や 纊 のような二つのコードを持つ文字。
    - ブロックが返すホスト表と CALL のすべてのテキスト、32767 バイトを超える LONG の列、スクロール可能なカーソルの LONG の列や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG の列、そのような列を持つカーソル変数。ドライバは文字としてしか返さず、末尾の第 1 バイトが跡を残さずに失われるためです（GUID-B53EF51C）。RETURNING とブロックがホスト変数に返す値はそのバイトとして受け取り（T0353、returning-4182、block-4182）、ほかの LONG の列とカーソル変数は DBMS_SQL で受け取ります（T0357、longcolumn-4182、curvar-4182、dbms-4182）。
  - Java でも、ホスト変数の X'81E0' と X'FA5C' は `run` と同じく格納します。U+2252 を持つ CLOB や NVARCHAR2 は Oracle の一つのコード X'81E0' で戻り、`run` と同じです（held-8790）。tests/oracle-sjis の各プログラムは Java で `run` と同じ動作をするか拒否されます（`<name>.java.out`）。
