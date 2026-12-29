# Pro\*COBOL と OpenESQL

[English](../../../dialects/compatibility-notes/procobol.md) · [简体中文](../../../zh/dialects/compatibility-notes/procobol.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility-notes/procobol.md`](../../../dialects/compatibility-notes/procobol.md) の翻訳です。正式なのは英語版です。

[バージョンの表の注](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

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
- [Pro\*COBOL のオプション](../../using/input/procobol-options.md#procobol-のオプション)にあるオプション（ASSUME_SQLCODE、DBMS、PICX、SELECT_ERROR、COMMON_PARSER、DEFINE、NESTED、ORACA を含む）。ORACA=YES では各文の後に ORACA を埋めます：文のテキスト、ファイル、行。データベースがないので、COMMIT と ROLLBACK の後のカーソル・キャッシュの統計は不明です。
- SQLLIB のルーチン `SQLGLM`、`SQLGLS`、`SQLADR`、`SQLPRC`、`SQLPR2`、`SQLNUL`、`SQLROWIDGET`（実行時コンテキスト付き、または null アドレスか `BY VALUE` の 0 で既定のコンテキスト。[input.md](../../using/input/sql.md#sqlrowidget)）も呼び出せ、方法 4 とその SQLDA はコンパイルしたプログラムでも動きます。

理由を示して拒否するもの：

- マニュアルがエラーとしながらどのエラーかを述べていない LOB とカーソル変数の操作。
- マニュアルがサポートしない動的 SQL でのカーソル変数。
- [拒否する Pro\*COBOL の文](../../using/input/sql.md#拒否する-procobol-の文)にあるもの。そのうち初めの二つは 2026-12-21 に docs.oracle.com でも探しました（Pro\*COBOL 26ai から 9.2、Pro\*C/C++ 26ai、Pro\*FORTRAN Supplement 21c、SQL Language Reference 26ai、Administrator's Guide 19c、Oracle Call Interface Programmer's Guide）が見つかりませんでした（ページは [evidence.md](../../evidence/sql.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)）。二つ以上の表の副問合せを DML の表にする文は拒否せず、その答えかデータベースが決めます。

### PL/SQL ブロック

PL/SQL ブロックは `CALL` と同じくその答えで実行し、中の PL/SQL 自体は実行しません。その表とホスト変数の扱いを知るために、PL/SQL Language Reference 26 の第 14 章の構文図に従って構造を解析します（構文図に合わないテキストは unknown として報告します。[動的 SQL を見つける](../../using/input/README.md#動的-sql-を見つける)を参照）。

ブロック内の代入や制御構造もここでは実行しません。マニュアルはブロックをデータベースの側に置いているからです：

- プログラムは「an entire block」をサーバーに送ります（Programmer's Guide 10.2、6-2、C-2）。
- Oracle は「entering a PL/SQL block」のときに VARCHAR ホスト変数の長さフィールドを調べます（6-1）。
- プリコンパイルには SQLCHECK=SEMANTICS と USERID が必要で、Pro\*COBOL はデータベースに照らしてブロックを検査します（6-2）。

PL/SQL が何をするかは PL/SQL User's Guide and Reference によるもので、マニュアルはそれを参照しています。reference/oracle にはその各バージョンと、その後の PL/SQL Language Reference がありますが、それらに従って PL/SQL を実行することはまだ残っています。そのため、データベースの代わりとなる答えがブロックの動作を示します。

### データベースがあるとき

`[database]` があれば、代わりに Oracle Database がこれらの文とブロックを実行します（インタプリタでもコンパイルしたプログラムでも）。そこで何を実行し、何をまだ拒否するかは [Pro\*COBOL のデータベース](../../using/input/databases.md#procobol-のデータベース) にあります。テスト：`apps/cobaltite-cli/tests/oracle`、`tools/oracle-test.sh` で実行します。

### SQLERRD(3)

SQLERRD(3) は答えでもデータベースでも同じです：

- `OPEN` の後は 0（"zeroed after an OPEN statement"、Programmer's Guide 10.2、8-9；23、8-9）。
- PL/SQL ブロックの後は 1（"set to 1, not the actual number of rows fetched"、10.2、8-9；23、8-11、複数行を取り出すブロックについての記述）。
- `CONNECT`、`COMMIT`、`ROLLBACK`、`SAVEPOINT`、`PREPARE`、`CLOSE` の後は 0。これは解読であり、マニュアルには書かれていません。これらは行を処理せず、SQLERRD(3) は "the number of rows processed by the most recently executed SQL statement" だからです（調べたもの：Pro\*COBOL 8.0.5、9.2、10.2、12.2、23、Pro\*C/C++ 11.2、Precompilers 1.8）。
- データ定義文、`LOCK TABLE`、`SET TRANSACTION`、`GRANT` などの後は、同じ解読で 0。
- ホスト表を使う `INSERT`、`UPDATE`、`DELETE`、`FETCH`、`SELECT INTO` のエラーの後は、エラーの行より前の行数。`FETCH` と `SELECT INTO` はその行をホスト表に入れます（10.2、7-6、8-9）。
- そのほかの失敗した文の後は "undefined"（10.2、8-9；23、8-9）なので、値は不明です：`USQ118`。そのとき参照するプログラムは終わります（[エラーの後の SQLERRD(3)](../../using/input/sql.md#エラーの後の-sqlerrd3)）。
- `CREATE TABLE ... AS SELECT` の後は、処理した行数（10.1 と 11.1 の README、bug 414298）：応答の `row-count` です。データベースにつないだときは不明です。
- `CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT`、`EXPLAIN PLAN` の後は、どの行を数えるかをガイドが述べていません：`USQ119`。プログラムは同じように終わります。

Pro\*COBOL の残りの作業は作業台帳にあり、ここにはありません。

<a id="note-18"></a>

## 注 18：Pro\*COBOL の各バージョンにあるもの

各バージョンにあるものはマニュアルによって異なります：8.0.5 にはカーソル変数がありますが、LOB、`SQL-CONTEXT`、`SQL-ROWID`、ANSI 動的 SQL はありません。8.1.5 にはそれらと実行時コンテキストがありますが、「Multithreaded applications are not supported in Pro\*COBOL」と述べています。8.1.6 で `ENABLE THREADS` と THREADS=YES が加わりました。11.1 からは `COMMON_PARSER=YES` が `INTO` のコロンのないホスト変数を受け付けません。ここではその既定値 `NO` で扱いますが、`--precompiler-option COMMON_PARSER=YES` を与えると拒否します。DBMS=V7 または V8 では、標識変数のないホスト表に長すぎるテキストが来ると、8.1 から切り詰めます（8.1.5 から 26、10.2 の 7-4）。リリース 8.0 では、ガイドがこれを ORA-01406 としていますが（8.0.5、10-6）、未対応なので拒否します。

`--sql oracle:V` を指定すると、厳格モードは次のものを、それが加わる前のバージョンで報告します（各版のガイドの埋込み SQL 文の付録と「What's New」による）：

- 1.8（Precompilers 1.8、付録 F）と 8.0.5（表 F-1、F-2 と F-3）の 23 の文は同じです。カーソル変数の `ALLOCATE` は 1.7 からです（Pro\*COBOL 1.8 Supplement）。
- 8.0.5：`DECLARE CURSOR` の `WITH HOLD`（「Starting with Pro\*COBOL 8.0」、8.0.5 のガイド 8-5。Precompilers 1.8 には `HOLD` がない）。
- 8.1.5：`CALL`、`CONTEXT ALLOCATE`・`FREE`・`USE`、ANSI 動的 SQL の記述子（`ALLOCATE`、`DEALLOCATE`、`GET` と `SET DESCRIPTOR`、およびリテラル、ホスト変数、`SQL` の後で名前を付けた記述子）、`FREE` と LOB の文（8.1.5 のガイドの付録 F、F-1 から F-4）。独自のガイドがない 8.1.3 で加わった LOB の疑似型、`SQL-ROWID`、`RETURNING`、`IN SYSDBA MODE`（9.2 のガイド、xl、xli ページ）。`WHENEVER ... DO CALL`（xxxix ページ）。`SQL-CONTEXT`（8.1.5 のガイド 4-35）。Oracle の記述子、つまり `USING DESCRIPTOR BIND-DSC` のような COBOL のデータ項目は 8.0.5 にもあります（そのガイド 11-29）。
- 8.1.6：`ENABLE THREADS`（9.2 のガイド、xxxviii ページ）。
- 11.1：スクロール可能カーソル、つまり `SCROLL` と `FETCH` の方向（11.2 のガイド 5-14）、および Db2 の配列構文、つまり `INSERT` の `FOR :n ROWS` と `FETCH` の `ROWSET`（表 7-3、7-19）。COMMON_PARSER=YES のときの `SELECT`、`INSERT`、`DELETE`、`UPDATE`、`DECLARE CURSOR` の SQL99 の構文（11.1 のガイド 2-8 と 14-13）で、ガイドが名前を挙げるのは結合だけです：PL/SQL の外の `JOIN`。SQL99 のほかの形は各リリースの SQL Reference によって報告し、11.1 からは COMMON_PARSER=YES がなければ SQL99 で加わったものも報告します（[input.md](../../using/input/sql.md#procobol-の-sql-における-sql99)）。
- これらの文の中の Oracle 独自の SQL、各リリースの SQL Reference による：`SAMPLE`（8.1.5）、`ORDER SIBLINGS BY` と `INSERT ALL`（9.0）、`AS OF`（9.2）、`VERSIONS BETWEEN`、`MODEL`、`NOCYCLE` と `CONNECT_BY_ROOT`（10.1）、`LOG ERRORS`（10.2）、`PIVOT`、`UNPIVOT` と `SKIP LOCKED`（11.1）、再帰的な `WITH`（11.2）、`LATERAL`、`APPLY`、`FETCH FIRST`、`MATCH_RECOGNIZE`、`IS JSON` と `JSON_TABLE`（12.1）、`WINDOW`（20）、`GRAPH_TABLE`、`FROM` のない `SELECT`、`UPDATE` と `DELETE` の結合、`RETURNING` の中の `OLD` と `NEW`、`GROUP BY ALL`、`INSERT` の `SET`、`BY NAME`、`VALUES` の複数行（23）、`QUALIFY` と `JOIN TO ONE`（26）、`PARTITION FOR`（11.1）、`PERIOD FOR`（12.1）、`TABLE` のない表関数（18）、`FROM` の中の `VALUES`（23）（[input.md](../../using/input/sql.md#procobol-における-oracle-独自の-sql)）。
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

括弧の中に式だけがある呼出しは利用者の関数かもしれないので、`JSON_VALUE` と同じく句があるときだけ報告します（[input.md](../../using/input/sql.md#procobol-における-oracle-独自の-sql)）。`JSON_TABLE`、`JSON_OBJECTAGG`、`IS JSON`、`JSON_EQUAL`、`JSON_TEXTCONTAINS` は常に報告します。利用者の関数の呼出しにはこの形がないからです。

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

ソース中の Micro Focus の指令 `SQL` も OpenESQL を選びます。ネイティブ コードではその既定が `DBMAN=ODBC` だからです（HRDBRHSQLO0H）。そのオプションの働きは [input.md](../../using/input/openesql.md#openesql) にあります。

### 実行するもの

あれば、これらの文はほかの文と同じく記述の答えで実行され（[input.md](../../using/input/openesql.md#openesql)）、内蔵の `SQLCA` は SQLCA データ構造体（HRDBRHESQL15）のページのものです：

- `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND` と `UNBIND CONNECTION`、`SAVE TRANSACTION`、`COMMIT` と `ROLLBACK` の `TRAN`、`SET` の各設定は、`sqlcode` か `other-sql` の値を得ます。
- `SET :H = CURRENT CONNECTION`、`GET HDBC`、`CONNECT` の `RETURNING`、`OUTPUT` を持つ `INSERT`、`UPDATE`、`DELETE` の前の `INTO`、`:R = CALL` は 1 行を得ます。`EXECSP` と、名前や方向のあるパラメーターは `CALL` と同じです。
- カーソルはストアド プロシージャ、`QUERY ODBC`、`OUTPUT` のものでもよく、`KEYSET`、`DYNAMIC`、`STATIC` はスクロールし、`FORWARD` はしません（SET SCROLLOPTION）。
- `FOR` の後の `AT` はその文の `AT` で、`SELECT ... INTO` の前の `FOR` は Pro\*COBOL と同じく、表、`FOR`、行の数のうち最も小さい数の行を取ります（SELECT INTO）。
- `WHENEVER SQLWARNING` は SQLCODE +1 のときで、100 以外のほかの正の値はどの条件にも当たりません（WHENEVER）。
- 複数の行を見つけた `SELECT ... INTO` は最初の行を残し、`CHECKSINGLETON`、`NOCHECKSINGLETON`、`ANSI92ENTRY` がないときのとおり +1、`21000`、`SQLWARN4` を返します（SELECT INTO、CHECKSINGLETON）。
- `FETCH` は取得した行の数を `SQLERRD(3)` に入れます（FETCH）。
- `SQLERRD(1)` と `SQLERRD(2)` はサーバーのエラーの番号と重大度で、記述はそれを与えません。それを見るプログラムは拒否されます。
- 表のある `CALL` は、すべての行か `FOR` の数だけの行について、行ごとに 1 回ずつ呼ぶようにプロシージャを呼び、表である引数が 1 つあればほかの引数もすべて表になります（ストアド プロシージャおよび結果セットの操作）。一部の引数だけが表の `CALL` や、表と戻り値のある `CALL` は拒否します。
- `GET NEXT RESULT SET` は、ほかの結果セットがある間は 0、最後の後は 100 と `02000` を返します（GUID-B5756FC8。`OPEN` の答えの `result-sets` に書きます。[input.md](../../using/input/openesql.md#openesql) を参照）。その前の `AT` は拒否します。
- `SET AUTOCOMMIT ON` と `OFF`、および指令 `AUTOCOMMIT`、`TRANSACTION=AUTO`、`ESQLVERSION=2.0`。オートコミット モードでは `BEGIN TRANSACTION` までの各文の後でコミットします。それで開いているカーソルが閉じるかはどのページも述べていないため、そのカーソルの `FETCH` には専用の応答が要ります（HRDBRHSQLO06、GUID-89019343。[input.md](../../using/input/openesql.md#openesql) を参照）。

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
