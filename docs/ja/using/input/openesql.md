# OpenESQL

[English](../../../using/input/openesql.md) · [简体中文](../../../zh/using/input/openesql.md) · 日本語

この文書は英語版 [`docs/using/input/openesql.md`](../../../using/input/openesql.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

`sql = "openesql"`（`--sql openesql`）とすると、Micro Focus のプリコンパイラ OpenESQL の文も実行されます。ソースに指令 `SQL` があるときも同じです。その既定が `DBMAN=ODBC` だからです（Visual COBOL 11.0 の HRDBRHSQLO0H）。組み込みの `SQLCA` にはやはり `sql = "openesql"` が要ります。

## 文の結果を変えるオプション

- `CHECKSINGLETON`、`NOCHECKSINGLETON`、`ANSI92ENTRY`（下記）。
- `CLOSE_ON_COMMIT=NO` と `CLOSE_ON_ROLLBACK=NO` は `COMMIT` と `ROLLBACK` の後もカーソルを開いたままにします（GUID-A6D23CA1、GUID-773F494B）。ただし `ANSI92ENTRY` は `WITH HOLD` でないカーソルを閉じます（HRDBRHSQLO05）。
- 開いているカーソルの `OPEN` は、それを閉じてからもう一度開き、`CHECKDUPCURSOR` があれば -19516 と `24000`、`ANSI92ENTRY` があれば -19516 と `07005` を、記述を見ずに返します（[カーソルのエラー、NULL、EXECUTE IMMEDIATE](#カーソルのエラーnullexecute-immediate)）。
- `PIC X` のホスト変数は最初の NUL までが送られ、`ALLOWNULLCHAR` があれば全体が送られます（HRDBRHSQLO04）。
- `CURSORCASE` があればカーソル名は書いたとおりに大文字と小文字を区別し、なければ区別しません（HRDBRHSQLO0F）。
- `BEHAVIOR` は、`SCROLL`、`KEYSET`、`DYNAMIC`、`STATIC`、`FORWARD` のいずれとも宣言していないカーソルがスクロールするかを決めます。既定の `OPTIMIZED` と `MAINFRAME` では `FOR UPDATE` でなければ読み取り専用、`ANSI` では `FOR READ ONLY`（または `DECLARE` の `READ ONLY`）でなければ更新可能です。読み取り専用のカーソルは前にしか進まず、更新可能なものは `KEYSET` か `DYNAMIC` でスクロールします（HRDBRHSQLO08、GUID-F656FCDD、GUID-0B03FC41）。
- `BEHAVIOR` と `TARGETDB` の後では、そのプリミティブ指令 `DEF_CURSOR`、`RO_CURSOR`、`UPD_CURSOR` がこれを変え、事前取り込み、並行性、分離のためのものはここでは何も変えません。それらより前に書いたものは、その後でしか動作しないため拒否します（RHDBRHSQLO09F008）。
- `BEHAVIOR=UNOPTIMIZED` は以前の製品の動作に戻します。読み取り専用と宣言していないカーソルはスクロールと更新ができ、カーソルは `CLOSE_ON_COMMIT` と `CLOSE_ON_ROLLBACK` の値にかかわらず `COMMIT` と `ROLLBACK` の後も開いたままです。これと一緒には次を拒否します。
  - `FOR READ ONLY` のカーソルをスクロールする `FETCH`。スクロールするかをどのページも述べていないため。
  - プリミティブ指令。`BEHAVIOR` の表に `UNOPTIMIZED` の列がないため。
  - トランザクションの終わりにカーソルを閉じる `ANSI92ENTRY`。どちらが優先するかをどのページも述べていないため。
  - `SET SCROLLOPTION`。このときに限り、後で宣言するカーソルがスクロールするかを実行時に決めるため（HRDBRHESQL0Y）。このとき後のカーソルを読み取り専用にする `SET CONCURRENCY READONLY` も同じです（HRDBRHESQL0V）。
  - これらのカーソルがスクロールするのは `SET SCROLLOPTION` の既定 `DYNAMIC` によります。HRDBRHESQL0Y は ODBC ドライバーに `DYNAMIC` がなければ `FORWARD` になるとし、HRDBRHESQL0V はドライバーに `LOCKCC` がなければ同時実行が `READONLY` になるとしています。記述を使うときドライバーはないため、そうしたドライバーを前提とするプログラムはそのとおりには動きません。
  - ページ：HRDBRHSQLO08、GUID-643BE97C と GUID-F83D3B45（Enterprise Developer 2.3）、GUID-A6D23CA1、GUID-773F494B、HRDBRHSQLO05。
- `AUTOCOMMIT`、`TRANSACTION=AUTO`、`ESQLVERSION=2.0` は各文の後でコミットします。`ESQLVERSION=2.0` は `CURSORCASE` も設定します。このコミットで開いているカーソルが閉じるかはどのページも述べていないため、そのカーソルの `FETCH` には `COMMIT` の後と同じく専用の応答が要ります。
  - `SET AUTOCOMMIT OFF` と `ON` はその接続について指令を上書きします。オートコミット モードでは `BEGIN TRANSACTION` がトランザクションを開始し、次の `COMMIT` か `ROLLBACK` で終わります。
  - モードは接続ごとです。`CONNECT` は指令のモードで接続を始め、`SET CONNECTION` と `AT` が接続を選び、`DISCONNECT` と `CONNECT RESET` が接続を終えます。ホスト変数で名前を付けた接続は追跡しないため、ある接続が独自のモードを持った後はホスト変数を使う `CONNECT`、`SET CONNECTION`、`DISCONNECT` を拒否し、ホスト変数で現在の接続を選んだ後は `SET AUTOCOMMIT` と `BEGIN TRANSACTION` を拒否します。
  - `2.0` の後に別の値の `ESQLVERSION` を書くと拒否します。ページは各値が何を設定するかを述べますが、後の値が `AUTOCOMMIT` と `CURSORCASE` を取り消すかは述べていないためです。
  - ほかの文はそれがないときと同じに実行します。
  - ページ：HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K。

## ここでは何も変えないオプション

- `DBMAN=ODBC`、`NOAUTOCOMMIT`、`STMTCACHE`、`PREFETCH`、`CONNECTIONPOOL`、`THREAD`（スレッドは 1 つ）、トレース（`CTRACE`、`HSFTRACE`、`ODBCTRACE`、`TRACELEVEL`）。
- コンパイルのためだけのもの：`CHECK`、`FIPSFLAG`、`DB`、`PASS`、それにプリコンパイラが SQLDA をホスト変数とみなさないようにするだけの `USER-SQLDA`（GUID-80529280）。
- `PICXBINDING`。`PIC X` のホスト変数が送るものの末尾の空白か、空白だけのものに空の文字列を送るかを変えるだけで、答えはこれらを区別しないからです（Oracle がそれを NULL として保存するのはデータベースの動作です）。ただし `ALLOWNULLCHAR` があるときは `PICXBINDING=DEFAULT` だけを受け付けます（GUID-B62C5427）。ODBC を通したデータベースでは送るものが変わります。[ODBC を通して動くもの](#odbc-を通して動くもの) を参照してください。
- `TARGETDB`。プログラムが得るものについては、OpenESQL 自身が付ける `FOR READ ONLY` を残すか除くかだけです（HRDBRHSQLO12）。ほかのどのオプションを受け付けるかも決めます。`BEHAVIOR` の前には `DB2` か `ORACLE` が要り、`ORACLE` は `UPD_CURSOR=DYNAMIC` と併用できません（下の拒否を参照）。`MSSQLSERVER`、`PGSQL`、`PGSQLAWS` は拒否します。
- ODBC に渡す数値の文字列の小数点である `DECDEL`（答えは数値を値で比べるため。HRDBRHSQLO0I）。
- プリコンパイラが COBES0125 と COBES0112 を報告するかを決めるだけの `ARRAYCHECK` と `NOARRAYCHECK`。表でないホスト変数にインジケーターの表を使うと、プリコンパイラはこれらを誤って出すことがあります（GUID-3970CF2B、GUID-5C18BD3D、HRDBRHSQLE0L）。そのとき集団項目は、BKDBDBEDB2S011 のとおり順にインジケーターを得ます。

## 拒否するオプション

- `DBMAN=JDBC`。JVM COBOL 用だからです。
- `NIST`。ページが ANSI 92 エントリ レベルの NIST 解釈に従うことしか述べていないからです（HRDBRHSQLO0R。Server Express 4.0 SP2 も同じで、検索でも Visual COBOL 2.3 から 5.0 のページにそれ以上の記述はありませんでした）。
- `TARGETDB=MSSQLSERVER`。そのとき既定の `BEHAVIOR=OPTIMIZED` で `AUTOFETCH` が有効になり、そのページは `OPEN` のエラーが次の `FETCH` まで延期されることを、一か所では UNIX だけとし、もう一か所ではそう限っていないからです（HRDBRHSQLO07）。
- 前に `DB2`、`ORACLE` または `MSSQLSERVER` の `TARGETDB` がない `BEHAVIOR`。エラーです（COBES0201、GUID-34A47026）。
- `TARGETDB=ORACLE` と `UPD_CURSOR=DYNAMIC` の組み合わせ（順序は問いません）。エラーです（COBES0208、GUID-BE5DA735）。
- Visual COBOL 12.0 が加えた `TARGETDB=PGSQL` と `TARGETDB=PGSQLAWS`（qqt1742952490982）。ここの規則はそれらのない 11.0 に従うためです。
- `ODBCV3`。SQLCODE と SQLSTATE が変わることがあるとページが述べながらどれが変わるかを述べておらず、OpenESQL 自身は `02000`、`21000`、`24000` を返し、`ANSI92ENTRY` のページでは `ODBCV3` がその `24000` の 1 つを `07005` に変えるからです（HRDBRHSQLO0U、HRDBRHSQLO05）。

ほかのオプションは後述の `ERRORMAP` の後にあります。

## 回答

その答えは上の表のとおりです。

| 文 | 必要なもの |
| --- | --- |
| `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND CONNECTION`、`SET AUTOCOMMIT`、`SET SCROLLOPTION` とほかの設定 | `sqlcode`、または `other-sql` の値 |
| `SET :H = CURRENT CONNECTION`、`GET HDBC INTO :H`、`CONNECT ... RETURNING :H`、`INTO :H DELETE ... OUTPUT ...` | 1 行の `rows` |
| `:R = CALL P(...)` | `CALL ... INTO` と同じ：1 行の `rows` と、パラメーターの `sets` |
| `EXECSP P :A OUTPUT` | `CALL` と同じ：`sqlcode` と `sets` |
| `CALL`、`EXECSP`、`QUERY ODBC`、`INSERT ... OUTPUT` のカーソルの `OPEN` | `rows`。`statement` にはその文を書きます |
| 準備済みの `{call P(?, ? out)}` の `EXECUTE` と、そのカーソルの `CLOSE` | `sqlcode` と、値を受け取る `USING` のホスト変数の `sets`。`OUT`、`OUTPUT`、`INOUT` のあるマーカーと、`{? = call F(?)}` の結果です（cdz1742952471651）。`other-sql` は何が返るかを示さないので、このとき `EXECUTE` には答えが要ります。送るだけの呼び出しには要りません |
| 一つの項目を二つのパラメーターに使う呼び出し、`CALL P(:N:IA, :N:IB OUT)` | `N` の `sets`。`OUT`、`OUTPUT`、`INOUT` のあるパラメーターを指し、その標識を設定します。二つとも返るときは、答えがどちらを指すか分からないので実行を止めます。パラメーターごとにホスト変数を使ってください。どれも返らないとき（すべての使用箇所で語なし、`IN`、`INPUT`）も、値を返すパラメーターがないので実行を止めます。そのパラメーターに `OUT`、`INOUT`、`OUTPUT` を書くか、`sets` を外してください。`N` の `with` は送る値です。二度送り、値が異なるとき（一方が標識により NULL のときなど）や、集団の二つの `FILLER` の値が異なるときも実行を止めます。使用ごとに、固有の名前を持つ項目を使ってください |
| 集団のある呼び出し、`CALL P(:G:IND, :N OUT)` | 各項目の `with` と `sets`。`"G.GA"` と書きます |
| 表のある `FOR :N CALL P(:A, :B)` | 表のある `INSERT` と同じく答えは 1 つ。`with` が要素（`"A(1)"`）を、`sets` が対象の行の要素を与えます |
| `:R = CALL P(:A OUT)` か `EXECSP` のカーソルの `CLOSE` | `sets` に、戻ってくるパラメーターと結果（`R`）。`CLOSE` が与えます（OPEN、HRDBRHESQL0L）。`OPEN` は `R` を読みません |
| SQL 指令の `INIT` | `DB` と `PASS` から作る `CONNECT USING 'DSN=...;UID=...;PWD=...'` の答え（ibk1742952485065） |
| `GET NEXT RESULT SET FOR C` | 要りません。最初より後の結果セットは `OPEN` の答えの `result-sets` に書きます |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

ストアド プロシージャは複数の結果セットを返せます（GUID-B5756FC8、BKDBDBESQLS017）：

- `rows` が最初のもの、`result-sets = [[["C"]], []]` がその後のもので、それぞれ行のリストです。
- ある結果セットの最後の行の後、`FETCH` は `GET NEXT RESULT SET` が次の結果セットを使えるようにする（0 を返す）まで 100 を返します。次がなければ 100 と `02000` を返します。
- その前の `AT` は拒否します。ページは、それがないときにカーソルのデータベースで実行することしか述べていないからです。

それぞれ `;` を後に付けた複数の問い合わせのカーソルは、問い合わせごとに結果セットを返します（GUID-F76DC9CA）。その `statement` は `"SELECT A FROM T; SELECT B FROM U;"` のように問い合わせ全体の文字列です。その `OPEN` の答えでは、最初の結果セットを `rows` に、ほかを `result-sets` に書きます。

## DESCRIBE CURSOR

`DESCRIBE CURSOR C1 INTO :SQLDA` は、開いているカーソルの結果セットの列を SQLDA に入れます（Enterprise Developer 12.0 の elf1742952514882）。記述の答えを使うときは、文の `DESCRIBE` と同じく、カーソルの問い合わせに対する `columns` を持つ答えに列を書きます：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
rows = [["ANN", 1.5], ["BOB", 2]]

[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
columns = [
  { name = "NAME", type = 452, length = 5, ccsid = 1208 },
  { name = "PRICE", type = 485, length = [7, 2] },
]
```

- `OPEN` は `rows` を持つ答えを、`DESCRIBE CURSOR` は `columns` を持つ答えを使います。答えは 1 つの文のためのものです。`repeat = true` があれば複数の文に使え、同じテキストの `DESCRIBE S1` と `DESCRIBE CURSOR C1` にも使えます。
- `AT DB1` で宣言したカーソルは、`OPEN` の答えと同じく、問い合わせの前に `AT DB1` を書きます。
- 準備済みの文のテキストは `OPEN` のときのものです。そのあとで同じ名前を `PREPARE` しても変わりません。
- `GET NEXT RESULT SET` のあとは、問い合わせの列を使いません。最初の結果セットの列だからです。文そのものに答えを書いてください：`statement = "DESCRIBE CURSOR C1 INTO :SQLDA"`。
- 確実に開いているとはいえないカーソルでは実行が止まります。`ANSI92ENTRY` があっても同じです。ページは "the name of an open cursor" とだけ述べ、ほかの場合の SQLCODE を書いていません。`COMMIT`、自動コミット モードのコミット、接続の終わりが閉じた、または閉じた可能性のあるカーソルも同じです。文そのものへの答えがあれば、それを使います。
- 最後の接続が終わったあとは -19701 になります。
- プログラムの実行前に拒否するもの：文の前の `AT`（構文にありません）と、`DECLARE` のないカーソル。

**影響を受けるプログラム**：`DESCRIBE CURSOR` を持つプログラム。この対応がなければプログラム全体が拒否されます。これらのプログラムは動き、`columns` を持つ答えが要ります。

テスト：`describe_cursor_of_open_esql_elf1742952514882`、`answers_for_describe_cursor_elf1742952514882_qez1742952484255`、`describe_cursor_which_is_not_open_elf1742952514882_pih1742952490398_iij1742952484981`、`describe_cursor_example_of_the_guide_elf1742952514882`。コンパイル：`sql-describe-cursor-mf.cbl`。データベースを使う場合は[下](#odbc-を通したデータベース)を参照。

<a id="sqlda-order-of-bytes"></a>

## SQLDA が指すデータのバイト順

リトルエンディアンの規則（Micro Focus、GnuCOBOL）では、SQLDA を使う `FETCH`、`OPEN`、`EXECUTE` は、SQLDATA の整数と SQLIND の標識変数を COMP-5 の項目として扱います。そこに COMP の項目を置くには、SQLTYPE にフラグが必要です。

| 項目 | OpenESQL の SQLTYPE（Visual COBOL 12.0 の cck1742952470485） | Db2 の SQLTYPE（Db2 7 Application Development Guide の `db2a0180.htm`、`db2a0179.htm`） |
| --- | --- | --- |
| SQLDATA の COMP-5 | 500、496、492。`DESCRIBE` が書く値 | 同じ |
| SQLDATA の COMP、COMP-4、BINARY、COMP-X | 同じ値 + 8192 | なし。COMP-5 と宣言する |
| SQLIND の COMP-5 | 奇数 | 奇数 |
| SQLIND の COMP | 奇数 + 4096 | なし。COMP-5 と宣言する |
| レベル 49 の長さの項目、SQLTYPE 448 または 456（標識変数付きなら 449 または 457） | Server Express 2.0 からフラグなしで COMP-5。長さを定めるリリースでは + 8192 で COMP | COMP-5（表 33） |

- ビッグエンディアンの規則（IBM メインフレーム）では、COMP と COMP-5 は同じです。OpenESQL はそこでもフラグを受け付けますが、結果は変わりません。
- 決めるのは方言ではなくプリコンパイラです。`sql = "openesql"` か `sql = "db2"` を指定します。
- OpenESQL の SQLTYPE 448、449、456、457 の長さの項目は、Server Express 2.0 から（12.0 まで。`MF` だけは 12.0）COMP-5 です。Server Express 2.0 より前（`--dialect MF:COBOL-3.2`、`MF:OC-4.1`、`MF:LEVEL-10`、`MF:NE-3.0`、`MF:NE-3.1` とそれより前のレベル）、Micro Focus のリリースを持たない規則（`--dialect GC`）、およびどのリリースでも 8192 を付けたときは点 `USQ143` です。
- SQLTYPE 454 と 455 は 452 と 453 と同じ固定長文字の項目です。Server Express 2.2 と Server Express 4.0 SP2 の表がこれを与え、Net Express 4.0 と 5.0、Server Express 4.0 SP1、SP2、5.0 も同じです。3.0 から 12.0 の定数は 454 を名付けます。Server Express 2.0 と 2.0.11 SP1、Net Express 5.1、Enterprise Developer 2.1〜2.3 と 3.0 以降は 452 と 453 です。
- 記述の答えを使う場合、Java の規則も同じです。

SQLDA が別の種類の項目を指していると、プログラムはバイトが逆になった数値を受け取り、警告が出ます。次のプログラムは 7 ではなく 1792 を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPNO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 EMP-NO PIC S9(4) COMP.
       01 SHOWN PIC ZZZZ9.
       01 SQLDA.
          05 SQLDAID PIC X(8).
          05 SQLDABC PIC S9(9) COMP-5.
          05 SQLN PIC S9(4) COMP-5 VALUE 1.
          05 SQLD PIC S9(4) COMP-5 VALUE 1.
          05 SQLVAR OCCURS 1.
             10 SQLTYPE PIC S9(4) COMP-5.
             10 SQLLEN PIC S9(4) COMP-5.
             10 SQLDATA POINTER.
             10 SQLIND POINTER.
             10 SQLNAME.
                49 SQLNAMEL PIC S9(4) COMP-5 VALUE 0.
                49 SQLNAMEC PIC X(30).
       PROCEDURE DIVISION.
           MOVE 500 TO SQLTYPE(1).
           MOVE 2 TO SQLLEN(1).
           SET SQLDATA(1) TO ADDRESS OF EMP-NO.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT NO FROM EMP END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 USING DESCRIPTOR :SQLDA END-EXEC.
           MOVE EMP-NO TO SHOWN.
           DISPLAY SHOWN.
           STOP RUN.
```

`answers.toml` の答え：

```toml
format = 1

[[sql]]
statement = "SELECT NO FROM EMP"
rows = [[7]]
```

```sh
cobaltite run --dialect MF --sql openesql --input answers.toml EMPNO.cbl
```

```text
SQLVAR(1) is at EMP-NO, which is COMP, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare EMP-NO COMP-5 (cck1742952470485 of Visual COBOL 12.0)
```

`MOVE 500 TO SQLTYPE(1)` の後に次の行を加えると正しくなります。`EMP-NO PIC S9(4) COMP-5` としても同じです。

```cobol
           ADD 8192 TO SQLTYPE(1).
```

**影響を受けるプログラム**（リトルエンディアンの規則の場合）：

| プログラム | 以前の Cobaltite | 現在 | 対処 |
| --- | --- | --- | --- |
| OpenESQL で、SQLDATA に COMP、COMP-4、BINARY、COMP-X の項目があり、SQLTYPE が 500、496、492 | 正しい数値 | バイトが逆になり、7 が 1792 になる。警告が出る | SQLTYPE に 8192 を足すか、項目を COMP-5 と宣言する |
| Db2 で、そのような項目があるか、SQLTYPE 448、456 の長さの項目が COMP | 正しい数値や文字列 | バイトが逆になり、警告が出る。その結果長すぎる長さは拒否する | 項目または長さの項目を COMP-5 と宣言する |
| OpenESQL か Db2 で、バイトを逆にすると符号が変わる値（200 など）の COMP の標識変数を送る | 値を送る | NULL を送り、警告が出る。-2767 では NULL ではなく値を送る | OpenESQL では SQLTYPE に 4096 を足す。Db2 と OpenESQL では、標識変数を COMP-5 と宣言するか、0 と -1 だけを入れる |
| 上のいずれかで、SQLDA のないプログラムがアドレスを取得したか、項目が `OCCURS DEPENDING ON` の後にある | 正しい数値や値 | バイトが逆になり、200 のような標識変数では NULL を送る。**警告は出ない** | 同じ。SQLDATA や SQLIND を設定する箇所をすべて確認する |
| OpenESQL か Db2 で、COMP-5 の項目があるか、200 のような COMP-5 の標識変数を送る | バイトが逆になるか、NULL | 正しい数値や値 | 不要 |
| OpenESQL が Server Express 2.0 以降（12.0 まで。`MF` だけは 12.0）で、SQLTYPE が 448、449、456、457（`DESCRIBE` が書いたものを含む） | 長さが COMP なら正しく、COMP-5 なら逆になるか拒否 | 長さが COMP-5 なら正しい。COMP ならバイトが逆になり警告が出て、長すぎる長さは拒否する | 長さの項目を COMP-5 と宣言する |
| OpenESQL が Server Express 2.0 より前（Micro Focus COBOL 3.2、Object COBOL 4.1 より前のレベル、Object COBOL 4.1、Net Express 3.0 と 3.1）か、`--dialect GC` のように Micro Focus のリリースを持たない規則で、SQLTYPE が 448、449、456、457（`DESCRIBE` が書いたものを含む） | 長さが COMP なら正しく、COMP-5 なら逆になるか拒否 | 拒否、`USQ143` | SQLTYPE を 452（標識変数付きなら 453）にして `PIC X` の項目を指す（そこでは Db2 7 Application Development Guide の表 33 による私たちの判断）。または `--unspecified USQ143=unguaranteed` を指定し、長さが COMP なら 8192 を足す |
| OpenESQL が Server Express 2.0 以降で、SQLTYPE 448、449、456、457 に 8192 を付けた | 拒否、`not supported: SQLTYPE` | 拒否、`USQ143` | 8192 を外して長さの項目を COMP-5 と宣言するか、SQLTYPE を 452（標識変数付きなら 453）にして `PIC X` の項目を指す。Server Express 2.2 と Net Express 4.0、5.0、Server Express 4.0 SP1、SP2、5.0 では 454（455） |
| プリコンパイラの指定なしで、SQLTYPE が 500、496、492、448、449、456、457 | COMP なら正しく、COMP-5 なら逆 | 拒否、`USQ142` | プリコンパイラを指定する：SQLTYPE 500、496、492 は `sql = "openesql"` か `"db2"`、長さの項目は `sql = "db2"`（`openesql` では Server Express 2.0 から COMP-5 で、それより前と 8192 を付けたときは `USQ143`）。または SQLTYPE 484 で COMP-3 の項目、そのリリースの SQLTYPE 表の固定長文字のコードで `PIC X` の項目を指す（452、標識変数付きなら 453。Server Express 2.2 と Net Express 4.0、5.0、Server Express 4.0 SP1、SP2、5.0 では 454、標識変数付きなら 455。Db2 と Micro Focus のリリースなしでは 452/453）。または COMP-5 の項目に `--unspecified USQ142=unguaranteed` を指定する |
| プリコンパイラの指定なしで、200 のような標識変数を送る | COMP なら値、COMP-5 なら NULL | 拒否、`USQ142` | プリコンパイラを指定するか、標識変数に `MOVE 0` する |
| HiRDB で、上の 2 つのどちらか | 上の 2 行と同じ | 拒否、`USQ142` | SQLDA の代わりに、`FETCH C1 INTO :X` のように `USING` や `INTO` にホスト変数を書く |
| 規則ファイルがバイト順を定めていない | ビッグエンディアン | 実行前に拒否 | 規則ファイルに `byte-order` を設定する |

- 警告は SQLVAR の項目ごとに 1 回、回数とともに出て、値にはよりません。別のプログラムが SQLDA を設定した場合や、ポインターをレコードの中で動かした場合も出ます。プログラムが同じ記憶域を逆のバイト順でも記述している場合（`REDEFINES`、同じファイルの別のレコード、`LINKAGE SECTION` の別のレコード）は、確かなことが言えないので出ません。引数の側など、別のプログラムだけがそう記述している場合は、両方を確かめてから警告に従ってください。
- `USQ142` と `USQ143` は、`FETCH` が行を取る前に拒否します。どちらの順でもバイトが同じ数値（0 や -1 など）と NULL では、`OPEN` と `EXECUTE` は動きます。準備した呼び出しで値が戻るパラメーター（`OUT`、`INOUT`）は、中身にかかわらず `FETCH` と同じく拒否します。
- HiRDB の SQLDA は独自のデータコードを使い（UAP 開発ガイド、8.2.11 と付録 B.1）、まだ実行しません。ここの SQLTYPE の値は Db2 のものです。そのメッセージは `USING` や `INTO` にホスト変数を書くことだけを述べます。
- `FETCH` が標識変数に入れるのは 0 と -1 だけで、どちらの順でも同じです。
- テスト：`order_of_bytes_behind_an_sqlda`、`example_of_the_guide`（`apps/cobaltite-cli/tests/openesql_sqlda.rs`）。

## 添字の付いたホスト変数

添字の付いた、または項目の一部であるホスト変数とその標識、たとえば `:QTY(2)`、`:QTY-ONE:QTY-IND(2)`、`:NAME(1:2)` は、プログラムを実行する前に拒否します。インタープリター、コンパイル、Java のどれでも同じです。"subscripting is not allowed in SQL statements"（Visual COBOL 12.0 の iwu1742952492283）で、コンパイラーにはそのためのエラー COBES0124 があります（10.0 の njz1743377762425）。Db2 でも同じです："Do not use ... reference modification, and subscripts within SQL statements"（Application Programming and SQL Guide 12、SC27-8845-02、p. 290）。NetCOBOL でも同じです："A host variable cannot be reference modified or subscripted in an SQL statement"（V11.1 Language Reference、B1WD-3304-05ENZ0、8.3.5）。

- メッセージは `not allowed: EXECUTE S1 USING :QTY(2), as the host variable :QTY(2) has a subscript or is a part of an item, and in OpenESQL "subscripting is not allowed in SQL statements" …; MOVE it to or from an item without OCCURS, and use that` です。
- 添字のない表は、そのすべての要素です。集団には、`:G:QTY-IND` のように標識の表を付けられます。`CALL :NAME (:N)` に添字はありません。
- `CALL` と `EXECSP` の集団は、その項目を順に表します。各項目には標識の表の対応する要素と、集団の `OUT` または `INOUT` が付きます（iwu1742952492283）。名前の付いたパラメーター（`K = :G`）と結果（`:G = CALL F(:N)`）では、複数の項目を持つ集団をプログラムの実行前に拒否します。項目を一つずつ書いてください。
- `CALL` と `EXECSP` のパラメーターは括弧に入れても入れなくてもかまいません（Net Express 5.1 の dbesql.htm）。例：`EXECSP P (:A, :B OUT)`、`CALL P :A, :B OUT`。動的 SQL の呼び出し `{CALL P (?)}` には括弧が必要です（cdz1742952471651）。Db2、HiRDB、Pro\*COBOL とプリコンパイラーなしでは、ホスト変数を伴う `CALL` を括弧なしで書くと括弧が必要です。ホスト変数のない `CALL`（`CALL P 5` や `CALL P CURSOR` など）は、書いたとおりにデータベースへ送られます（OES-101）。
- `CALL` と `EXECSP` のパラメーターの後には `IN`、`INPUT`、`INOUT`、`OUT`、`OUTPUT` を書けます。何も書かなければ送るだけです（iaq1742951816041。Net Express 5.1 の dbesql.htm は両方の文にこれらの語を挙げています。`EXECSP` のページ gmc1742952483983 には `OUT` と `OUTPUT` しかありません）。`CALL` と準備済みの呼び出しには、Oracle 用の `CURSOR` も書けます（cdz1742952471651）。ほかの語や二つ目の語は拒否します。静的な呼び出しではプログラムの実行前、準備済みの呼び出しでは `EXECUTE` か `OPEN`、ODBC では `PREPARE` のときです。

```cobol
MOVE QTY(I) TO QTY-ONE.
MOVE QTY-IND(I) TO IND-ONE.
EXEC SQL EXECUTE S1 USING :QTY-ONE:IND-ONE END-EXEC.
```

**影響を受けるプログラム**：このようなホスト変数を持つ OpenESQL、Db2、HiRDB、NetCOBOL のプログラムです。`VALUES`、`WHERE`、`SET`、`USING`、`CALL` では、要素の代わりに表全体を、書いた標識の代わりに最初の標識を使って動いていました。記述の答えで動き、`{call P(? out)}` に `other-sql` しかないプログラムは `EXECUTE` で停止し、`sets` のある答えが要ります。ホスト変数は古い値のままでした。静的な `CALL P(:N:IA, :N:IB OUT)` の答えが `N` を与えると、最初のパラメーターの標識 `IA` を設定していましたが、`IB` を設定します。`K = :G` や `:G = CALL F(...)` に複数の項目を持つ集団を書いたプログラムは動いていましたが、拒否します。答えの `with` にある項目を二度送り、その値が異なるときは、最初の使用と比べていましたが、停止します。使用ごとに、固有の名前を持つ項目を使ってください。答えの `sets` が指す項目を値の返るパラメーターが使っていないとき（すべての使用箇所で語なし、`IN`、`INPUT`）、以前は最初の使用を設定し、`not supported: an answer which sets <item>, as no parameter of the call gives a value back` で止まります。そのパラメーターに `OUT`、`INOUT`、`OUTPUT` を書くか、`sets` を外してください。`EXECSP P :N INOUT, :M` は解釈できませんでしたが、動きます。`CALL P(:N FOO)` は `FOO` がないものとして動いていましたが、拒否します。語を直すか、取り除いてください。ホスト変数の後の条件や時間帯、`CALL P(:N IS NULL)` や `CALL P(:N AT TIME ZONE 'UTC')` も拒否します。パラメーターはホスト変数かリテラルだからです。呼び出しの前に値を項目に入れてください。

テスト：`answers_for_one_item_twice_in_a_static_call_iaq1742951816041_gmc1742952483983`、`no_subscript_of_a_host_variable_iwu1742952492283_njz1743377762425`, `guide_of_an_element_of_a_table_in_open_esql_iwu1742952492283`, `a_subscript_in_sql_is_refused_iwu1742952492283`、`answers_for_calls_in_dynamic_sql_cdz1742952471651_hrdbrhesql0l`、`answers_for_a_group_in_a_static_call_iwu1742952492283_iaq1742951816041_gmc1742952483983`、`a_group_for_one_parameter_with_a_name_or_the_result_is_refused_iwu1742952492283_iaq1742951816041`、`with_for_one_item_of_two_uses_hrdbrhesql0l_iaq1742951816041`、`cursor_of_a_call_of_a_procedure_named_by_a_host_variable_iaq1742951816041`、`a_group_in_every_statement_through_odbc_iwu1742952492283_iaq1742951816041`、`with_for_two_filler_of_a_group_iwu1742952492283`、`answers_for_tables_in_a_group_and_a_table_of_groups_iwu1742952492283_iaq1742951816041`、`every_word_behind_a_parameter_dbesql_iaq1742951816041_cdz1742952471651`、`another_word_behind_a_parameter_is_refused_dbesql_cdz1742952471651`。

## 接続、カーソルと other-sql

記述ファイルの答えでは、接続が終わるとそのカーソルも閉じ、成功しえない文は `other-sql` から 0 を得ません（Visual COBOL と Enterprise Developer 12.0）。

| 文 | 閉じるカーソル |
| --- | --- |
| `DISCONNECT`（iij1742952484981）、`CONNECT RESET`（bcj1764777205979）、`RELEASE` 付きの `COMMIT` と `ROLLBACK`（vky1742952484548） | その接続のすべて。`WITH HOLD` のものも含みます |
| `RESET CONNECTION`（epa1742952516327） | すべて |
| `SYNCPOINT`（zzu1742952517334） | `WITH HOLD` のもの以外のすべて |
| `COMMIT` と `ROLLBACK`（`AT` の有無を問いません） | その接続のもの。上のオプションに従います。`AT` に現在の接続の名前を書くと、その接続です |

- ほかの接続が残っているとき、そのカーソルの `FETCH` は実行を止めます。ページが結果を示すのは `ANSI92ENTRY` があるとき（-19519、次の節）だけのためで、メッセージは "DISCONNECT closed the cursor C1, or may have ..." です。その `FETCH` の答えを書けば、それが返ります。
- そのカーソルの `CLOSE` も実行を止めます。カーソルは "must be declared and opened before it can be closed"（upl1742952514415）で、そうでないときの結果を示すページはありません。その `CLOSE` の答えを書けば、それが返ります。
- そのカーソルの `OPEN` は、`CHECKDUPCURSOR` があっても開きます（ssm1742952490517）。
- 最後の接続が終わった後、文は -19701、`DISCONNECT` と `CONNECT RESET` は -19702 を得ます。次の `CONNECT` までです。`SET CONNECTION` は接続を作りません。
  - その文の `sqlcode` のある答えが優先し、エラーの `other-sql` も優先します。`rows` だけの答えは優先しません。データベースが返すもので、それには接続が要るからです。
  - そのような答えがなければ、その後の `SQLSTATE` は拒否し、`SQLERRMC` は点 `USQ059` です。
- 終わった、またはどの `CONNECT` も作っていないために、どの接続でもない名前：`SET CONNECTION` と、その名前の `AT` が付いた文は点 `USQ072` で、既定では拒否し、`unguaranteed` では -19701 です。その名前の `DISCONNECT` と `CONNECT RESET` は -19702 を得ます。
- ほかの接続が残っていて現在の接続が終わった後、どれが現在の接続かを述べるページはありません（iij1742952484981）。`AT` のない文は点 `USQ130` で、常に拒否します。`SET CONNECTION` で選んでください。
- 接続が終わる前に準備した文は、準備し直す必要があります。その文の `EXECUTE` と、その文のカーソルの `OPEN` は点 `USQ131` で、常に拒否します。
- ホスト変数の値は、テキストに書いた名前と同じように接続を指します。`CONNECT` より前に成功した文があれば、別のところで接続したとみなします。
- 動的 SQL が持てないものは、`other-sql` でも ODBC 経由と同じく点 `USQ064` です：`PREPARE` のテキストの `SELECT INTO`、ホスト変数、注釈、`EXECUTE IMMEDIATE` のテキストの `SELECT INTO`、ホスト変数、パラメーター マーカー、そしてホスト変数の数がパラメーター マーカーの数と違う `EXECUTE`。既定では拒否し、`unguaranteed` では文は `other-sql` の値を得ます。

**影響を受けるプログラム**：記述ファイルの答えで実行する OpenESQL のプログラム。インタープリター、コンパイル、Java のどれでも同じです。

| プログラム | この規則がないとき | 結果 | すること |
| --- | --- | --- | --- |
| 表の文の後でカーソルを読み続ける | 次の行、SQLCODE 0 | 実行が止まるか、-19701 | プログラムを直すか、`FETCH` に答えを書く |
| その後で `CHECKDUPCURSOR` を使ってカーソルを開き直す | -19516 | 0 | 何もしない |
| 最後の `DISCONNECT` の後で文を実行する | `other-sql` か答えの `rows` の値 | -19701 か -19702 | プログラムを直すか、その文に `sqlcode` のある答えを書く |
| 2 つの接続のうち現在のものを `DISCONNECT` した後、`SET CONNECTION` なしで続ける | `other-sql` か `rows` の値 | `USQ130` で実行が止まる | `SET CONNECTION` か `AT` を加える |
| 終わった接続の名前を使う | `other-sql` の値 | `USQ072` で実行が止まるか、-19702 | 名前を直すか、接続し直す |
| 表の文の後でカーソルを閉じる | 0 | 実行が止まるか、-19701 | その前に閉じるか、`CLOSE` に答えを書く |
| `DISCONNECT` と `CONNECT` の後で、前に準備した文を実行する | `other-sql` の値 | `USQ131` で実行が止まる | 準備し直す |
| 動的 SQL が持てないものを準備または実行する | `other-sql` の値 | `USQ064` で実行が止まる | プログラムを直すか、その文に答えを書く |

この答えがあれば、`DISCONNECT` の後の `FETCH` は -501 を得ます：

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

テスト：`cursors_closed_with_their_connection_iij1742952484981_vky1742952484548_epa1742952516327_zzu1742952517334`、`cursor_of_a_connection_which_another_program_ends_iij1742952484981`、`checkdupcursor_after_a_statement_which_closed_the_cursor_ssm1742952490517`、`statements_after_the_last_connection_ended_iij1742952484981`、`dynamic_sql_with_other_sql_usq064`。コンパイル：`sql-connections-mf.cbl`。

## カーソルのエラー、NULL、EXECUTE IMMEDIATE

これらの文は、Visual COBOL と Enterprise Developer 12.0 のページが示す結果を返します。記述ファイルの答えでも ODBC 経由でも同じです。その文自身の答えがあれば、それが優先します。

| 文 | `ANSI92ENTRY` がないとき | `ANSI92ENTRY` があるとき |
| --- | --- | --- |
| 開いているカーソルの `OPEN` | 閉じてからもう一度開く。`CHECKDUPCURSOR` があれば -19516 と `24000`（ssm1742952490517） | -19516 と `07005`（pih1742952490398） |
| 開いていないカーソルの `FETCH` | 実行が止まり、答えを求める。何が返るかを示すページがないため | -19519 と `24000` |
| 標識変数のないホスト変数に NULL を取り出す `FETCH`（wyi1742952484157） | 0、`22002`、`SQLWARN2`。ほかの列と行は入る | -19425、`22002`、`SQLWARN2`。前の列は残り、後の列は入らない |
| 行を返す文の `EXECUTE IMMEDIATE`（ezh1742952515167） | +1。行は捨てられる | 同じ |

- 開いていないカーソルの `FETCH` について、`ANSI92ENTRY` のページは SQLSTATE だけを示します。-19519 は既定の SQLCODE マッピングのもので、Db2 の -501、"the cursor identified in a FETCH or CLOSE statement is not open" に当たります（rbd1742951809525、Db2 12 for z/OS、SC27-8845-02）。
- カーソルが開いていないのは、`OPEN` の前、`CLOSE` の後、そして確実に閉じた文の後です。自動コミット モードの後は確実ではないので、`FETCH` に答えが要ります。
- 2 回目の `OPEN` が失敗すると、カーソルは閉じたままです。`OPEN` が先に閉じるからです（ssm1742952490517）。その後の `FETCH`、`CLOSE`、`DESCRIBE CURSOR` は実行を止めて答えを求めます。ODBC 経由では、開いていないほかのカーソルと同じく拒否します。もう一度 `OPEN` すれば開きます。
- `FETCH` 自身の `sqlcode` のある答えは、その SQLCODE を保ちます。`ANSI92ENTRY` があるときの 0 も同じで、ほかの列も入ります。
- -19516 の後の `SQLERRMC` は "Cursor is duplicated"（hqm1742952528237）、-19425 の後は "NULL value returned but no indicator variable supplied" です（Server Express 2.0 と 4.0 SP2 の `dbdata.htm`。12.0 の表にはこの行がありません）。-19519 のテキストを示すページはなく、それを見るプログラムは拒否します。-19425 の後の `SQLERRD(3)` も同じです。
- そのような NULL の後にホスト変数が何を持つかを示すページはありません。実行は `FETCH` の後も続き、項目が別の値を得る前にどれかのプログラムがそれを使うと、そこで終わります：`D is used, but what is in it is not known, as it comes from a NULL without an indicator`。`run` とコンパイルしたプログラムでは、項目を移した先の項目や、項目を受け取ったプログラムでも同じです。Java は今のところもっと早く終わります：項目の `MOVE` か `STRING`、項目を使うプログラムに渡す `CALL`、NULL をパラメーターに取り出したプログラムからの戻り、項目の分かっている部分の使用のところです。`SELECT INTO` のそのような NULL は、ページが述べていないため拒否します。
- `EXECUTE IMMEDIATE` の +1 の後の `SQLSTATE` を示すページはありません。それを見るプログラムには、答えに `sqlstate` が要ります。
- 値の数がホスト変数の数と違う行と、ホスト変数より長いテキストは、答えの誤りです。実行は止まります。データベースなら `SQLWARN3` と `SQLWARN1` を設定します。プログラムが受け取るとおりの行を書き、`sqlwarn = [3]` を加えてください。

**影響を受けるプログラム**：OpenESQL のプログラム。インタープリター、コンパイル、Java のどれでも同じです。

| プログラム | この規則がないとき | 結果 | すること |
| --- | --- | --- | --- |
| `ANSI92ENTRY` で、開いているカーソルをもう一度開く | 実行が止まる："is open already" | -19516 と `07005` | 何もしない |
| `ANSI92ENTRY` で、開いていないカーソルから取り出す | 実行が止まる："is not open" か "is still open after" | -19519 と `24000` | 何もしない |
| コンパイルして、標識変数なしに NULL を取り出す | `FETCH` で実行が終わる："not supported in a compiled program" | 表の値。項目を使うところで実行が終わり、それまでに表示したものと書いたものは残る | 項目の前に `SQLSTATE` を見るか、標識変数を加える |
| -19425 の後に `SQLERRMC` か `MFSQLMESSAGETEXT` を読む、またはそのテキストを探す `ERRORMAP` がある | 見るところで実行が終わる。レコードは合わない | 上のテキスト。探すものがテキストにあればレコードが合う | エラーマップの、どの SQLCODE にも合うレコードを確かめる |
| `run` で、最初のプログラムが、そのような NULL を受け取った項目の `GOBACK RETURNING` か `GIVING` で終わる | 項目の前の値が終了状態になり、何も表示されない | そこで実行が終わり、メッセージは "is used, but what is in it is not known"、状態は 3 | `SQLSTATE` が `22002` のときに項目へ値を入れるか、標識変数を加える |
| `run` で、`RETURNING` のある `CALL` で RETURN-CODE を渡し、相手がそこに NULL を受け取った後、項目なしで終わるか戻る | 最初のプログラムと、システム領域を持つ方言（Micro Focus）で呼ばれたプログラムでは、終了状態が RETURN-CODE の前の値になり、何も表示されない。システム領域を持たない方言で呼ばれたプログラムは、すでに同じメッセージで終わっていた | そこで同じメッセージとともに実行が終わり、状態は 3 | `CALL` の後に RETURN-CODE へ値を入れる |
| 同じこと、コンパイルしたとき | `FETCH` で実行が終わる："not supported in a compiled program" | どの方言でも、RETURN-CODE を返すところで同じメッセージとともに実行が終わり、状態は 3 | `CALL` の後に RETURN-CODE へ値を入れる |
| 答えを使い、`EXECUTE IMMEDIATE` で問い合わせを実行する | 実行が止まる："has rows" | +1 | 何もしない |
| `CHECKDUPCURSOR` の -19516 の後で `SQLERRMC` を読む | 空白 | "Cursor is duplicated" | 何もしない |
| 答えを使い、2 回目の `OPEN` が失敗した後でカーソルを読む、または閉じる | 最初の `OPEN` の行と 0 | 実行が止まる："the failed OPEN closed the cursor" | `OPEN` の後で SQLCODE を調べるか、`FETCH` か `CLOSE` に答えを書く |
| ODBC 経由で、2 回目の `OPEN` が失敗した後でカーソルを閉じる | 0 | 実行が止まる："which is not open" | `OPEN` の後で SQLCODE を調べる |

コンパイルした実行では、その中の文か使用が、内容の分からない項目か SQLCA の欄を残しうるとき、その実行のすべてのプログラムが項目を使う前に内容が分かっているかを調べます。たとえば、標識変数のないホスト変数か記述子を持つ OpenESQL の `FETCH`、`UNSAFE_NULL=YES`、`SQLCODE` 以外の SQLCA の欄（`SQLSTATE` や `SQLWARN2` など）を見ることがあります。OpenESQL の `FETCH` のどのホスト変数にも標識変数があり、実行にそのようなほかの文も使用もなければ、この検査はありません。画面のないプログラムでの測定では、NULL が来ないあいだ時間の 0 ～ 3 % でした。条件は実行全体についてのものなので、どのホスト変数にも標識変数があるプログラムでも、実行の別の文かプログラムが条件を成り立たせれば検査が入ります。

この答えがあれば、標識変数のない `:N, :NAME, :PRICE` への `FETCH` は 0、`22002`、`SQLWARN2` を返し、`:N` と `:PRICE` は 1 と 1.5 を受け取ります。`ANSI92ENTRY` があれば -19425 を返し、`:PRICE` は元のままです：

```toml
[[sql]]
statement = "SELECT A, B, C FROM T"
rows = [[1, { null = true }, 1.5], [2, "B2", 2.5]]
```

<a id="null-without-an-indicator"></a>
このプログラムは価格を使う前に `SQLSTATE` を調べるので、どの方法でも最後まで動きます：

```cobol
      $SET SQL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 SQLSTATE PIC X(5).
       01 ITEM-NAME PIC X(10).
       01 ITEM-PRICE PIC S9(5)V99 COMP-3.
       01 SHOWN PIC ZZZZ9.99.
       PROCEDURE DIVISION.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT NAME, PRICE FROM ITEMS
           END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           PERFORM UNTIL SQLCODE NOT = 0
               IF SQLSTATE = "22002"
                   DISPLAY ITEM-NAME "NO PRICE"
               ELSE
                   MOVE ITEM-PRICE TO SHOWN
                   DISPLAY ITEM-NAME SHOWN
               END-IF
               EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           END-PERFORM
           STOP RUN.
```

```toml
format = 1

[[sql]]
statement = "SELECT NAME, PRICE FROM ITEMS"
rows = [["PENCIL", 1.5], ["PAPER", { null = true }], ["INK", 12]]
```

```
cobaltite run --dialect MF --input answers.toml PRICE.cbl
```

```
PENCIL        1.50
PAPER     NO PRICE
INK          12.00
```

これらの答えがあれば、2 回目の `OPEN` は -10000 を、その後の `FETCH` は -501 を返します：

```toml
[[sql]]
statement = "SELECT A FROM T"
rows = [["A1"]]

[[sql]]
statement = "SELECT A FROM T"
sqlcode = -10000

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

テスト：`checkdupcursor_of_open_esql`、`open_again_with_ansi92entry_before_its_answer_hrdbrhsqlo0a`、`fetch_of_a_cursor_not_open_with_ansi92entry_pih1742952490398_rbd1742951809525`、`null_without_an_indicator_in_fetch_of_open_esql_wyi1742952484157_iaf1742952518103`、`null_without_an_indicator_wyi1742952484157`、`example_of_the_guide`、`execute_immediate_which_returns_rows_ezh1742952515167`、`rows_which_do_not_fit_the_host_variables_of_open_esql_iaf1742952518103_ahi1742952516498`、`cursor_whose_second_open_failed_ssm1742952490517_upl1742952514415_elf1742952514882`。ODBC 経由：`cursor_whose_second_open_failed_through_odbc_ssm1742952490517_elf1742952514882`、`open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`、`null_without_an_indicator_in_fetch_through_odbc_wyi1742952484157`。コンパイル：`sql-ansi92-mf.cbl`、`sql-immediate-mf.cbl`、`a_fetch_of_open_esql_which_gets_null_without_an_indicator_wyi1742952484157`。

## 日付と時刻

データベースの日付、時刻、タイムスタンプは、ISO 8601 の形で `{ date = "2026-12-07" }`、`{ time = "13:05:09" }`、`{ timestamp = "2026-12-07 13:05:09.123456" }` と書き、行と `with` で使えます。OpenESQL だけのもので、得られるのは `PIC X` のホスト変数と、日付と時刻の [SQL の型](#文字列日付時刻の-sql-の型) のホスト変数だけです。既定では書いたとおりに得ます（GUID-E8BBD698、GUID-33CA5D04、GUID-E47A78EC、GUID-CEFF4D8D、GUID-B051F24F、GUID-297498B4）：

- `DATE`（`USA` は mm/dd/yyyy、`EUR` は dd.mm.yyyy）と `DATEDELIM` が日付を変えます。
- `TIME`（`ISO` と `EUR` は hh.mm.ss、`USA` は hh:mm AM または PM）と `TIMEDELIM` が時刻を変えます。`TIME=USA` は午前 1 時より前の時刻を拒否します。ページは 00:00 AM を特例としながら、そのような時刻を 12 とするか 00 とするかを述べていないからです。
- `TSTAMPSEP` がタイムスタンプの日付と時刻の間の文字を変えます。`TSTAMPSEP='-'` では yyyy-mm-dd-hh.mm.ss です。小数部の桁数はプラットフォームによるので、セルのとおりにします。

`DETECTDATE`（`CLIENT` または `PICX`）があると、送る `PIC X` のホスト変数にこれらの形の日付、時刻、タイムスタンプがあれば ISO 8601 の形で送り、`with` はその形に対するものです。`TIME=USA` では分を省略でき、AM と PM は大文字でも小文字でもよく、前に空白が要ります（HRDBRHSQLO0J）。

- `DETECTDATE=SQLTYPE` は `SQLTYPE` のホスト変数だけのもので、それらはもうこれに依存しません。
- `DETECTDATE=SERVER` は、データベースで日付、時刻、タイムスタンプの型を持つパラメーターだけにこれを行います（Visual COBOL 12.0 の xcz1742952523748）。
  - ODBC では `SQLDescribeParam` から型が分かります。文字の列には文字をそのまま送ります。2 つの形が異なるときだけドライバーに尋ね、ドライバーが型を返さなければ文を拒否します。テスト `detectdate_server_through_odbc_xcz1742952523748`。
  - 記述ファイルの答えからは型が分からないので、`CLIENT` なら別の形で送るホスト変数は拒否します。テスト `dates_and_times_of_open_esql`。

### 文字列、日付、時刻の SQL の型

文字列、日付、時刻のための OpenESQL のデータ型 `SQL TYPE IS` は、そのページが示す項目を作り、それぞれが 1 つのホスト変数です。`03 mf-col-date sql type date`（Server Express 5.1 の `dbdtyp.htm`）のように、`TYPE` と `IS` は省けます。

| 型 | 作られる項目（Visual COBOL 12.0） |
| --- | --- |
| `CHAR(n)`、`CHAR-VARYING(n)` | `PIC X(n)`（szi1742952543271、vae1742952543366） |
| `LONG-VARCHAR(n)` | `-LEN PIC S9(9) COMP-5` と `-VAL PIC X(n)` の集団項目（nlr1742952543465） |
| `DATE`、`TIME`、`TIMESTAMP`、`TIMESTAMP-OFFSET` | `PIC X(10)`、`X(8)`、`X(29)`、`X(36)`（igx1742952527848、wjt1742952527946、ymh1742952528027、jvj1742952544020） |
| `DATE-RECORD` | `-YEAR`、`-MONTH`、`-DAY` の集団項目。どれも `COMP-5`（ick1742952543825） |
| `TIME-RECORD` | `-HOUR`、`-MIN`、`-SEC` の集団項目（guj1742952543923） |
| `TIMESTAMP-RECORD` | 上の 2 つの項目と `-FRAC PIC 9(9) COMP-5`（rkz1742952528124） |
| `TIMESTAMP-OFFSET-RECORD` | `TIMESTAMP-RECORD` の項目と `-TZ-HOUR`、`-TZ-MIN`（iht1742952544101） |

- `CHAR-VARYING` は `PICXBINDING` に関係なく末尾の空白を除いて送り、空白だけなら空白 1 つを送ります。`LONG-VARCHAR` は長さの項目が示すだけの文字列を送り、受け取るときは届いた長さが入ります。
- `DATE`、`TIME`、`TIMESTAMP` は、その文字列が `DATE`、`TIME`、`TSTAMPSEP` の形式なら、`DETECTDATE` がなくても ISO 8601 の形で送ります（xcz1742952523748）。`with` ではその値を `{ date = ... }`、`{ time = ... }`、`{ timestamp = ... }` と書きます。ほかの文字列はそのまま送ります。
- レコードも日付、時刻、タイムスタンプとして送り、そうした値から各項目を得ます。小数秒は「左詰め」で送ります。678000000 は .678 です。
- 記述では、オフセット付きの値は文字列 `'1994-05-24 12:34:00.000 +02:00'` と書きます。
- 次の場合、プログラムは何かを送ったり格納したりする前に停止します。レコードの中身が日付や時刻でない（13 月など）、オフセットの時と分の符号が違う、レコードがほかの型の値を受け取る、`TIME-RECORD` が小数秒のある時刻を受け取る（そのための項目がないため）。ゼロだけの小数秒 `13:05:09.0000000` は受け取れます。
- レコードが 0 でない小数秒を受け取るのは点 `USQ135` で、既定では拒否します。`unguaranteed` ではその桁の数、.678 なら 678 が入ります。`TIMESTAMP-OFFSET-RECORD` が `-02:30` のように UTC より前で分のあるオフセットを受け取るのは点 `USQ136` で、既定では拒否します。`unguaranteed` では分に時と同じ符号が付き、-2 と -30 になります（[マニュアルが決めていない動作](../../unspecified-behaviour.md)）。
- OpenESQL（`sql = "openesql"` か指令 `SQL`）がなければホスト変数になりません。"OpenESQL only" だからです。`TIMESTAMP` だけは "OpenESQL and DB2 ECM" のもので（ymh1742952528027）、方言 MF のほかのプリコンパイラでは `PIC X(29)` のホスト変数です。テスト `timestamp_of_db2_ecm_ymh1742952528027_goy1742952541121`。
- テスト `characters_of_sql_types_of_open_esql_szi1742952543271_vae1742952543366_nlr1742952543465`、`dates_of_sql_types_of_open_esql_igx1742952527848_wjt1742952527946_ymh1742952528027_xcz1742952523748`、`records_of_dates_of_open_esql_ick1742952543825_guj1742952543923_rkz1742952528124_iht1742952544101`、`fractions_and_offsets_of_records_usq135_usq136_rkz1742952528124_iht1742952544101`、`sql_types_of_openesql_szi1742952543271_to_iht1742952544101_dbdtyp`、`sql_types_of_open_esql_without_it_szi1742952543271_ick1742952543825`。ODBC を通したものは `sql_types_through_odbc_vae1742952543366_nlr1742952543465_ick1742952543825_rkz1742952528124`。

### 日付と時刻の SET OPTION

`SET OPTION DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP`、`DETECTDATE` は、同じ名前の指令のオプションを、そのあとに実行する文に設定します。記述ファイルの答えでも、ODBC によるデータベースでも同じで、`=` はあってもなくてもかまいません（SET OPTION、Visual COBOL 12.0 の zao1742952516965）。答えを使うときは Java でも同じです。

- 記述ファイルの答えでは、この文もほかの文と同じように、たとえば `other-sql` から SQLCODE を得ます。エラーで終わった文は何も設定しません。
- 値は指令のものです。`DATE` と `TIME` は `ODBC`、`ISO`、`USA`、`EUR`、`JIS`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP` は引用符（`''''` か `"'"`）も含む 1 文字、`DETECTDATE` は `CLIENT` と `OFF`、ODBC では `SERVER` もあります。設定した区切り文字は、形式が変わっても残ります（DATEDELIM、erg1742952523196）。
- どのソース ファイルに効くかは点 `USQ098` です。別のソース ファイルの文が受け取るか送る日付、時刻、タイムスタンプがそれによって変わるときは、既定と `measured` では拒否します。`unguaranteed` では指令と同じく、自分のソース ファイルだけに効きます。
- `DEFAULT` は既定の形式です。指令が別の形式を示しているとき、それに戻るかどうかは点 `USQ099` で、既定と `measured` では拒否し、`unguaranteed` では指令の形式にします。
- `TIME EXTERNAL` は `TIME` のページにないので（lnr1742952483182）点 `USQ100` で、どのレベルでも拒否します。`DATE EXTERNAL`（Oracle の形式、gxg1742952483267）、記述ファイルの答えでの `DETECTDATE SERVER`、これらのオプションでのホスト変数（ページはほかのオプションにだけ認めています）も拒否します。
- `PREPARE` か `EXECUTE IMMEDIATE` のテキストの中の `SET OPTION` は、どのオプションでも、未対応として拒否します。答えを探す前、ドライバーに尋ねる前です。静的な文としてだけ実行します。
- テスト `set_option_of_dates_and_times_zao1742952516965`、`set_option_of_dates_refused_zao1742952516965_usq099_usq100`、`set_option_in_another_source_file_zao1742952516965_usq098`。

## エラー マップ

`ERRORMAP=NAME` があると、0 以外の SQLCODE か `00000` 以外の SQLSTATE で終わった文は、その SQLCODE、SQLSTATE、メッセージを `error-maps` のエラー マップ `NAME` から得ます。名前は書いたとおりに大文字と小文字を区別します（GUID-E6B632EE、GUID-7736738D）。`WHENEVER` は新しい SQLCODE を見ます。

- レコードは .emap ファイルのもので、それぞれ 1 つの文字列です：SQLCODE、SQLSTATE、メッセージが含むべき部分、新しい SQLCODE、新しい SQLSTATE、そしてあれば新しいメッセージ。
- 0 と `00000` はどの SQLCODE と SQLSTATE にも、空のメッセージ部分はどのメッセージにも当てはまります。含むべき部分は大文字と小文字を区別して探し、一重引用符か二重引用符で囲んだ値はコンマを含むことができ、空白も保ちます。
- 文に当てはまる最初のレコードを使います。新しいメッセージが `~` ならメッセージは空白になり `SQLERRML` は 0、なければ元のメッセージのままです。
- 拒否するもの：含むべき部分としての `~`（ページが `~` をメッセージの変わる先としてしか述べていないので）と `SET ERRORMAP`。

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

## ほかのオプション

ほかのオプション（HRDBRHSQLO03）。OpenESQL にないオプションは拒否します。

受け付けるものと、ここでの動作：

- `PICXBINARY` があると、`PIC X` のホスト変数はバイナリ列（`{ hex = "..." }`）のバイトをそのまま、その長さだけ得ます。ない場合（既定）は、そのとき何を得るかをページが述べていないので拒否します。ただし `SQL TYPE IS BINARY(n)` の項目はそれを得ます（GUID-4C913416）。
- `TESTSQLSTATE` があると、`WHENEVER` はその例のとおり SQLSTATE のクラスで判断します：01 は `SQLWARNING`、00、01、02 以外は `SQLERROR` です。そのときエラーの答えには `sqlstate` が要り、`CONTINUE` 以外の `WHENEVER NOT FOUND` は、例にそのコードがないので拒否します（GUID-299C4668）。
- `GEN-HV-FROM-GROUP` があると、`FETCH` か単一行 `SELECT` の `INTO` の後の、集団項目を含む集団項目は、その基本項目を順に並べたものです。ないとき、またほかの場所では、プリコンパイラが COBES0103 を出すので拒否します（GUID-244188B3）。
- `GEN-SQLCA` があると、プログラムは `EXEC SQL INCLUDE SQLCA` が与える SQLCA を、その文を書かずに持ちます（GUID-F3AFCCF2。テスト `gen_sqlca_of_open_esql_guid_f3afccf2`）。
  - レイアウトと値は SQLCA データ構造体のものです（HRDBRHESQL15）。名前は、それを含む集団項目で修飾できます。
  - プログラムが `SQLCA` を自分で宣言しているときは拒否します。定義が複数あるのはエラー COBES0003 で（HRDBRHSQLE01）、ページが同等とする STDSQL(YES) もそれを禁じています（Db2 12 SQL Reference SC27-8859-02、"SQL standard language"）。
  - プログラムが `SQLCODE` か `SQLSTATE` をレベル 01 か 77 で自分で宣言しているときは、これらの名前はプログラム自身の項目を指し、`EXEC SQL` 文ごとにその後で SQLCA の対応するフィールドの値を受け取ります。SQLCA は自分のフィールドを別の名前で持ち、プログラムが宣言していない方を定義します（BKDBDBESQLS015、GUID-F3AFCCF2 "equivalent to STDSQL(YES)"、Db2 12 SQL Reference SC27-8859-02、"SQL standard language"、p. 334-335。テスト `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`、[証拠](../../evidence/sql.md#openesql-gen-sqlca)）。
  - その `SQLCODE` が `PIC S9(9)` の `BINARY`、`COMP`、`COMP-4`、`COMP-5` のどれでもないとき、`SQLSTATE` が `PIC X(5)` でないとき、どちらかが `OCCURS` を持つとき、集団項目の中にあるとき、二度宣言されているとき、WORKING-STORAGE SECTION と LOCAL-STORAGE SECTION の外にあるときは拒否します。Micro Focus のページはそのピクチャを述べておらず、これは STDSQL(YES) での Db2 の規則です（Db2 12 Application Programming and SQL Guide SC27-8845-02、p. 323-324。テスト `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。
  - そのときプログラムが SQLCA 自身のフィールドを `SQLCODE OF SQLCA` のように参照すると拒否します。そこでは別の名前（Db2 では SQLCADE）で、どの Micro Focus のページもその名前を述べていません。
  - プログラムがその SQLCA のほかの名前（`SQLERRD`、`SQLWARN0`、`SQLEXT` など）を自分で宣言しているとき、または `EXEC SQL INCLUDE SQLCA` で取り込んでいるときも拒否します。そのとき名前は二度宣言され、どちらを指すかはどのページも述べていません。
  - 入れ子プログラムでは拒否します。OpenESQL は入れ子プログラムをサポートしません（COBES0004）。
  - Java はまだ対応しておらず、そのようなプログラムを拒否します。

次のものはここでは何も変えません：

- 文を SQL Server のストアド プロシージャにする `ACCESS` と `BIND`（GUID-1C2B755B、GUID-ABD2838D）。
- プリコンパイラが認識できない `SELECT` をサーバーに渡す `ALLOWSERVERSELECT`（答えは書いたとおりの文に対するものなので。GUID-800C6712）。
- 既定の `CONCAT=33` と `NOT=172`。
- `DESCRIBEDTCHAR`、`DESCRIBEDTREC`、`DESCRIBEVARCHAR49`、`DESCRIBEVARCHARPICX`（`columns` の `type` は `DESCRIBE` が入れる SQLTYPE そのものなので。GUID-158F8CE2、GUID-D9FDAD96、GUID-AE7E4012、GUID-56744C9F）。
- `ESQLVERSION=1.0`、`3.0`（既定）、`3.1`（`SET CONCURRENCY` と `SET SCROLLOPTION` の既定を変えるのは 2.0 だけで（HRDBRHESQL0V、HRDBRHESQL0Y）、3.1 は詳しいメッセージを出すだけなので。HRDBRHSQLO0K）。`ESQLVERSION=2.0` は上記。
- プリコンパイラが作るコードだけにかかわる `GEN-CC2`、`GEN-CLASS-VAR`、`IGNORE-NESTED`、`JIT`、`PRE`、`OPTPER`（GUID-0891C8D3、GUID-8D21CEC7、HRDBRHSQLO0O、HRDBRHSQLO16、HRDBRHSQLO0X、GUID-5F42D98C）。
- コンパイル時の `CHECK` のための `IGNORESCHEMAERRORS`（GUID-5F8603A6）。
- プログラムが異常終了したときにデータベースを保護する `INIT=PROT`（HRDBRHSQLO0P）。
- SQL Server が結果セットを送る方法と ODBC の配列バインドである `MARS`、`PARAMARRAY`、`RESULTARRAY`（HRDBRHSQLO17、HRDBRHSQLO0V、HRDBRHSQLO10）。
- 既定の `ODBCVER=20`（GUID-0D50DB78）。
- メモリとロックの `OPTIMIZECURSORS=YES`（GUID-9800783A）。
- 指すオプションそのものである `OPTION=`（GUID-B3314EA8）。
- データベースのメッセージ中のホスト変数名である `QUALFIX`（GUID-A06C691A）。
- 文は `RETURN-CODE` を変えないので `SAVE-RETURN-CODE`（GUID-9EF40673）。
- 既定の `TRANSACTION=LOCAL`（GUID-89019343）。
- ODBC のカーソル ライブラリの `USECURLIB`（HRDBRHSQLO15）。
- PostgreSQL と MySQL が位置指定の `UPDATE` と `DELETE` に必要とするものである `WHERECURRENT`（GUID-DC52546D）。

拒否するもの：

- ほかのコードの `CONCAT` と `NOT`（そのとき文字が文の中で何になるかをページが述べておらず、`CONCAT` のページは `|` に 33、つまり `!` を挙げているので。HRDBRHSQLO0C、HRDBRHSQLO0S）。
- SQL-INIT-FLAG の PICTURE も値もどのページも述べていない `GEN-INIT-FLAG`（HRDBRHSQLO0N）。
- `DB` のない `INIT` と、`PASS` が Vault のシークレット（`MFV_...`）の `INIT`。接続についての下の説明を見てください。
- `DBMAN=JDBC` だけの `JNDI` と `JNDIENC`（GUID-32A34C25）。
- `ODBCV3` と同じく `ODBCVER=30` と `38`。
- Visual COBOL 3.0 より前の動作にする `OPTIMIZECURSORS=NO`。
- ページが名前を挙げるだけの `OPTION=OPTIMIZESPCURSORS`。
- そのとき `RETURN-CODE` が何を得るかをページが述べていない `NOSAVE-RETURN-CODE`。
- 答えにない SQL Server の情報メッセージを書く `SPDISPLAY`（GUID-542FD1FD）。
- 分散トランザクション マネージャーを使う `TRANSACTION=GLOBAL` と `MIXED`（GUID-89019343）。
- Enterprise Server リージョンの XAR の接続である `XAID`（GUID-61CB4D2C）。

## OpenESQL が Db2 と異なる点

`OPEN` の行は各 `FETCH` 文が得る行です。開いている間の行の変更を見せる `KEYSET` や `DYNAMIC` のカーソルでも同じです。OpenESQL が Db2 と異なる点：

- 準備した文の `DECLARE C1 CURSOR FOR S` の後には `FOR READ ONLY` か `FOR UPDATE [OF 列]` を書けます（DECLARE CURSOR、Visual COBOL 12.0 の vrs1742952484075）。次の場合は、どちらが優先するかを述べるページがないので拒否します。`READ ONLY` か `FAST FORWARD` と宣言したカーソルの `FOR UPDATE`、ODBC を通すとき、準備したテキストにもう一方の句があるもの。テスト `prepared_cursor_for_read_only_and_update_dbdyna_vrs1742952484075`、`prepared_cursor_for_read_only_through_odbc_vrs1742952484075`。
- `INCLUDE sqlca` は、どのプラットフォームでも、大文字でも小文字でも OpenESQL の SQLCA を見つけます（Visual COBOL 9.0 の GUID-0BEAA445、Enterprise Developer 12.0 の rfw1742951802437）。コピーブックのフォルダーに自分の `sqlca.cpy` があれば、そちらが先です。テスト `sqlca_of_openesql_in_lower_case_guid_0beaa445_rfw1742951802437`。
- `EXEC SQL` と `END-EXEC` の間にある COBOL の `COPY` 文は実行します（Enterprise Developer 2.1 の HRLHLHCOMP02。OpenESQL のページには記述がありません、[証拠](../../../evidence/sql.md#copy-in-exec-sql)）。Db2 では[拒否します](procobol-options.md#procobol-exec-sql-in-replacing)（SC27-8845-02、p. 289）。テスト `source_cases`。
- `CALL ... INTO :result` は拒否します。OpenESQL では指令 `PROCOB` のもので、この指令は "Applies to .NET applications only" だからです（iwp1742952484631、iaq1742951816041）。`:result = CALL ...` はストアド プロシージャの戻り値を返します。テスト `call_into_of_open_esql_iaq1742951816041_iwp1742952484631`。
- `WHENEVER SQLWARNING` は SQLCODE +1 のときです。100 以外のほかの正の値はどの条件にも当たりません。
- 単一行の `SELECT ... INTO` の答えに複数の行があるときは最初の行を残し、答えに `sqlcode` がなければ SQLCODE +1、`SQLSTATE` `21000`、`SQLWARN4` を返します。`NOCHECKSINGLETON` では 0 と `00000` です（HRDBRHSQLO0B）。`CHECKSINGLETON`（-811）か `ANSI92ENTRY`（-1）で答えに `sqlcode` がなければ拒否します。そのときホスト変数が何を受け取るかをページが述べていないからです。
- `FETCH` は取得した行の数、「実際に取得した行の数」を `SQLERRD(3)` に入れます。`FOR :N` と表でも、行がその文自身の答えから来るときも同じです。Pro*COBOL のような累計ではありません（FETCH、HRDBRHESQL0I）。テスト `cursors_of_open_esql`。
  - 表より大きい `FOR` は表の大きさになります。「処理されるホスト配列要素の最大数」だからです（同じページ、INSERT HRDBRHESQL0K、SELECT INTO HRDBRHESQL0T）。
  - 点 `USQ089`（値なし。[マニュアルが決めていない動作](../../unspecified-behaviour.md)）：表への `FETCH` が行を取得したが、表の要素より少ないもの。ページは「取得できる行がこれ以上ない場合」を 100 としていますが、この場合の SQLCODE を示すページはありません。`OPEN` の行からはどのレベルでも、表が何かを受け取る前に拒否します。その文自身の答えには `sqlcode` が要ります。
- 単独で宣言した `MFSQLMESSAGETEXT`（`PIC X(n)`）は、SQLCODE が 0 でないとき答えの `message` 全体を受け取ります。`SQLERRMC` の 70 バイトを超える部分もです。SQLCODE が 0 ならそのままです（BKDBDBESQLS015）。
- `SQLERRD(1)` と `SQLERRD(2)` はサーバーのエラーの番号と重大度です。記述はそれを与えないため、それを見るプログラムは拒否されます。SQLCA を再定義する項目など、その記憶域の別の名前で見る場合も同じです。SQLCA 全体を転記するプログラムや渡すプログラムは拒否されませんが、警告が出ます。そのときの二つの値はプログラム自身が入れたもので、エラーの番号と重大度ではありません（[SQLCA 全体](sql.md#sqlca-全体)）。
- -19701 など OpenESQL 自身のエラーには SQLSTATE がありません（hqm1742952528237）。プログラムは、その後で SQLSTATE を参照するところで終わります。SQLCA のコピーの中で参照しても同じです（[SQLCA 全体](sql.md#sqlca-全体)）。`TESTSQLSTATE` では文のところで拒否します。
- `sqlwarn` は `SQLWARN2` から `SQLWARN4` を設定できます。5 は拒否します。OpenESQL の SQLCA では `SQLWARN5` は予約されています（iaf1742952518103）。

まだ拒否するものは [compatibility.md](../../dialects/compatibility/README.md#プリコンパイラ) にあります。

## ODBC を通したデータベース

OpenESQL はデータベースを固定しません。ネイティブのプログラムは、実行時に ODBC データ ソースが指すデータベースにつながります。そのため Cobaltite がそれを知るには `[database] kind` が要ります。一部は実装済みです。cargo の機能 `odbc` があり、`[database]` が ODBC の種類のとき、[ODBC を通して動くもの](#odbc-を通して動くもの) の文はデータベースへ渡り、ほかの文は拒否します。検索の記録は [evidence.md](../../evidence/sql.md#openesql-odbc) にあります。

OpenESQL がデータベースを決める方法：

- ネイティブ コードは ODBC を通ります。ネイティブ コードの既定値 `DBMAN=ODBC` は「任意の ODBC ドライバーとデータ プロバイダーを使用します」「1 つ以上の ODBC データソースに接続します」（Visual COBOL 12.0 の ivi1742952477591 と lnp1742952472170、11.0 の GUID-59EAB9A1）。OpenESQL は "supports access to relational databases using ODBC 3.0-compliant drivers" です（txg1742951277566）。
- データベースは `CONNECT` が指すデータ ソースのものです。DSN、ODBC の接続文字列、または何も指さないときは「デフォルトの ODBC データ ソース」です（12.0 の bcj1764777205979、11.0 の HRDBRHESQL07）。
- `INIT` があると、プログラムは開始時に `DB` が指すデータ ソースへ、`PASS` のログイン情報で接続します。最初の文の前にある、既定の接続の `CONNECT` です。テスト `init_with_answers_ibk1742952485065`、`init_db_and_pass_of_open_esql_ibk1742952485065_njx1742952484881_kwt1742952485167`。
  - `DB` は必須です：「At run time, DB is required when you set SQL(INIT)」（12.0 の njx1742952484881）。`PASS` は `userid.password` かパスワードです。Enterprise Server の Vault のシークレットである `MFV_...`（kwt1742952485167）は拒否します。
  - ほかのプログラムの中にあるプログラムは、開始時に接続しません。
  - `CONNECT` のパスワードは、文法のどの形式でも `***` と表示します。メッセージ、文の記録（`run --json`、`cobaltite sql`）、`cobaltite ir`、`cobaltite analyze` のグラフ（[パスワード](../../ai/graph-export/README.md#パスワード)）、Java への変換結果のコメントのすべてで同じで、SQL 指令についてのメッセージの `PASS` も同様です。`CONNECT` のうち文法が知らない部分も隠します。答えは元のテキストと照合します。変換したプログラムは、ソースと同じくパスワードを含みます。テスト `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`、 `passwords_of_connect_are_not_shown_bcj1764777205979`、`password_of_init_is_not_shown_kwt1742952485167`、`run_shows_no_password_of_connect_bcj1764777205979`、`comments_have_no_password_bcj1764777205979`。
  - `INIT` のあるプログラムが EXEC SQL の文の実行のあとに始まるとき、または `ENTRY` を持つときは、点 `USQ111` です。テスト `init_in_a_later_program_usq111_ibk1742952485065`。
  - `INIT=PROT` と `INIT=P` は「exit handling code only」を作るだけで、接続しません。`COMMIT` で終えていない変更は、これらがあってもなくても、実行が失敗したときにロールバックします。
  - Net Express 3.0 の OpenESQL、7.4 Database Connections：「the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option」（dbesql.htm）。
  - `DB` は「The name of the data source to connect to」（Net Express 3.0 から 4.0、Server Express 2.0 から 5.1 の rhsqlo0g）、ODBC ランタイムでは「ODBC DSN」（11.0 の HRDBRHSQLO0G、12.0 の njx1742952484881、12.0 の Linux/UNIX 版のマニュアルでも同じ）です。
  - `INIT` は名前を取りません。値は `INIT`、`INIT=PROT`、`INIT=P` で、「you can use it with the DB and PASS SQL compiler directive options」とあります（12.0 の ibk1742952485065、8.0 の HRDBRHSQLO0P）。
  - `INIT=S` と `INIT=X` は拒否します。ibk1742952485065 の Comments はこの 2 つを挙げますが（「instead of using INIT, INIT=S or INIT=X」）、これは Db2 プリプロセッサーの `INIT` の値です。`INIT[={[PROT|P] | S | X}]` で、`INIT=S` は `INIT` と同じく共有モードで接続し、`INIT=X` は「Generates a CONNECT statement in exclusive mode」（12.0 の pev1742952501134）。
  - OpenESQL の `INIT` の構文には、どのバージョンにもこの 2 つはありません：ibk1742952485065、3.0 から 11.0 の HRDBRHSQLO0P、Server Express 4.0 SP2 の dbesql.htm と 5.1 WP2 の rhsqlo0p の `[NO]INIT`。
  - 概要のページ Database Connections には「INIT - to identify the data source name」「DB - to identify the database」とあります（8.0 と 11.0 の GUID-CFEF4211、12.0 の nbj1742952474252）。そう書くのはこのページだけで、`INIT` には名前を指定できる値がないので、オプション自身のページに従います。
- データベースを選ぶ指令はありません。`TARGETDB` はあるデータベース向けに調整するだけです。「特定のデータ ソースのパフォーマンスを最適化する場合にこの指令を設定します」、既定値は `NOTARGETDB` です（HRDBRHSQLO12。12.0 の qqt1742952490982 は `PGSQL` と `PGSQLAWS` を加えます）。この 2 つは拒否します。ここの規則は 11.0 に従うためです。
- `TARGETDB` が変えるもの：`FOR READ ONLY` を残すのは `DB2` だけです。`AUTOFETCH` は `MSSQLSERVER` でだけ働きます（HRDBRHSQLO07）。`BEHAVIOR` の前には `DB2`、`ORACLE` または `MSSQLSERVER` の `TARGETDB` が要ります（COBES0201、GUID-34A47026）。`UPD_CURSOR=DYNAMIC` は `ORACLE` ではエラーです（COBES0208、GUID-BE5DA735）。どちらのエラーもここでは拒否し、後者は順序を問いません（テスト `behavior_of_open_esql`）。
- Enterprise Developer の `DIALECT`（HCOSS、HCOPG）は Db2 の SQL を T-SQL または PostgreSQL に書き換えます（Enterprise Developer 12.0 の tko1742951800123、ogr1742952786371）。既定値の `DIALECT=NONE` は "Equivalent to not specifying DIALECT" なので受け付けます。`MAINFRAME` と `MIXED` は拒否します。
- `DIALECT` は Enterprise Developer だけのオプションで、Visual COBOL にはありません。
  - Enterprise Developer 12.0 では「SQL Compiler Directive Options - HCOSS」（rtw1742951807493）と「- HCOPG」（aod1742952786018）の下にあり、両製品に共通の一覧（iog1742952486558）にはありません。
  - Visual COBOL 12.0 の目次には、Visual Studio 版にも Linux/UNIX の Eclipse 版にも、`DIALECT` もこの 2 つの一覧もありません。
  - 「Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)」（Enterprise Developer 12.0 の rme1742952214503）。
- 文のプレフィックス（`EXEC SQL [prefix] ...`）は Enterprise Developer の構文です。`[NOPLAN]` は Enterprise Developer が `DIALECT=NONE` で受け付けるとおりに受け付けます。`[MAINFRAME]` と `[NODIALECT]` は、`DIALECT` が `NONE` なので拒否します。
  - プレフィックスは `[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]` です（omn1742951800388、HCOSS）。HCOPG には `[MAINFRAME]` と `[NODIALECT]` だけです（pul1742952785439）。
  - どちらのページにも「Statement prefixes must be used in conjunction with the DIALECT compiler directive option」とあります。`DIALECT` は Enterprise Developer だけのオプションで（上記）、Visual COBOL には `NOPLAN` も `DIALECT` も載ったページがありません。
  - `NONE` は「Supports only the [NOPLAN] statement prefix」（tko1742951800123）。`NONE` では `[MAINFRAME]` と `[NODIALECT]` は「cause compilation errors」、「However, you can specify the [NOPLAN] prefix on statements of your choice」（yke1742951800539）。この 2 ページは「Equivalent to not specifying DIALECT」である `NONE` そのものについて書いているので、`[NOPLAN]` については依存関係の行より優先します。
  - Cobaltite は Visual COBOL と Enterprise Developer を区別しません。Visual COBOL がプレフィックスをどう扱うかを書いたページはありません。
  - `[NOPLAN]`：「The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time」（omn1742951800388）。その Example 1 は `BIND` のバインド スクリプトと `ACCESS` のストアド プロシージャも挙げます。
  - Cobaltite はこれらの出力を作らず、どの文も実行時にデータベースへ渡すので、`[NOPLAN]` の文もほかの文と同じように実行します。これは Cobaltite の決定です：「as dynamic SQL at run time」として扱われる文の結果が、プレフィックスのない同じ文とどう違うかを書いたページはありません。
  - `TARGETDB` が PostgreSQL（`POSTGRESQL`、`PGSQL`、`PGSQLAWS`、qqt1742952490982）のときは `[NOPLAN]` も拒否します。HCOPG の `DIALECT` のページは `NONE` にプレフィックスを挙げず、そのプレフィックスのページにも `[NOPLAN]` がありません（ogr1742952786371、pul1742952785439）。2 つの `DIALECT` のページはここで異なり、`NONE` にどちらが当てはまるかを書いたページはありません。
  - プレフィックスは文の前で解析し、データベースへ渡す文には含めません。拒否はプログラムの実行前で、どちらの部でも同じです。`INCLUDE` の前のプレフィックスも拒否します。前処理がメンバーをコピーするのは `EXEC SQL` の直後だけで、ページはプレフィックスを SQL 文についてだけ書いています。Visual COBOL 11.0 には `DIALECT` がないので（HRDBRHSQLO03）、厳格モードは各プレフィックスを報告します。テスト `statement_prefixes_of_open_esql_omn1742951800388`、`statement_prefixes_omn1742951800388`、`other_precompilers_in_open_esql`。

`kind` が決めるもの：

| `kind` | データ ソース | 決めるもの |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | 本物の SQL Server だけです。`CONNECT` の `AS db_name` は接続先のデータベースでもあります（bcj1764777205979） |
| `"sqlserver:V"`、たとえば `"sqlserver:2022"` | 同じ | Cobaltite の T-SQL インタプリタも使えます。そのバージョンの T-SQL リファレンスから作ります |
| `"postgresql"` | psqlODBC | PostgreSQL の `CHAR` は NUL を受け付けないので `ALLOWNULLCHAR` は拒否します（HRDBRHSQLO04）。位置指定の `UPDATE` と `DELETE` には擬似列 `oid` が要ります（GUID-DC52546D） |
| `"mysql"` | MySQL Connector/ODBC | 位置指定の `UPDATE` と `DELETE` には `_rowid` が要ります（GUID-DC52546D） |
| `"db2"` | IBM Db2 ODBC ドライバー | Db2 の SQL |

- OpenESQL は知っている文だけを受け付け、その中の SQL はサーバーのものです。`TARGETDB=DB2` でなければ自分で加えた `FOR READ ONLY` を取り除きます（HRDBRHSQLO12）。認識できない `SELECT` は既定の `NOALLOWSERVERSELECT` ではエラーで、`ALLOWSERVERSELECT` ではそのままサーバーに渡ります（GUID-800C6712）。
  - `NOALLOWSERVERSELECT` では、Cobaltite の文法が知らない `SELECT` は拒否します。OpenESQL がどの `SELECT` を認識するかを挙げるページがないからです。
- ストアド プロシージャはデータベースごとに違います："stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。
- `kind` は SQLSTATE と SQLCODE を変えません（下記）。どのドライバーでも OpenESQL の規則です。
- ODBC を通した Oracle は範囲外で、欠けているのではありません。ページはそれを認めていますが、Oracle には Pro\*COBOL（`sql = "oracle"`）があります。

`CONNECT` の書き方（bcj1764777205979、HRDBRHESQL07）：

| 書き方 | ドライバーが受け取るもの |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | DSN `ds`、ユーザー `u`、パスワード `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | 同じ |
| 3 `CONNECT WITH PROMPT` | 拒否 |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | 切断 |
| 5 `CONNECT DSN conn`、6 `CONNECT USING conn [AS name]` | テキスト `conn` を ODBC の接続文字列として |

- `WITH NO PROMPT` は受け付け、その句のない同じ書き方と同じように接続します。どちらもプロンプトを出しません。これは Cobaltite の決定です：どのバージョンのページにも `WITH NO PROMPT` の説明はなく、`WITH PROMPT` のない書き方がプロンプトを出すかどうかを書いたページもありません。この句は構文図にあるだけです（Server Express 2.0 から 5.1、Visual COBOL と Enterprise Developer 3.0 から 12.0）。
  - プロンプトを出すと書かれているのは `WITH PROMPT` だけです：「To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT」（12.0 の bcj1764777205979、Server Express 5.1 WP2 の rhesql07）。
  - わざわざ `NO` と書く構文は、既定が違う可能性を示します。ODBC 自体に、足りない情報があるときだけプロンプトを出すモードがあるからです。句のない書き方がドライバーに何を求めるかを書いた OpenESQL のページはありません。
  - Net Express 3.0 と 3.1 のサンプル connect.app（dbesql.htm）は、「Four tests which perform connects and disconnects using a variety of syntax options」の後の 5 番目のテストでだけダイアログを出します。どのテストがどの構文を使うかは書かれていません。
- 書き方 1、2、6 にも書ける `WITH PROMPT` は、どの書き方でも拒否します。マニュアルはその効果をプラットフォームに委ねています：Windows では ODBC ランタイムのダイアログ、UNIX では Server Express 2.0 から 4.0 が「no effect」とし、Server Express 5.1 と Visual COBOL 12.0 の Linux/UNIX 版のマニュアルは UNIX について何も書きません。Cobaltite はどれか 1 つのプラットフォームの規則を選びません。
  - Windows では ODBC ランタイムがプロンプト、つまりダイアログを出します（上の文）。
  - 「The WITH PROMPT option has no effect in a UNIX environment」（Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 の dbembe.htm）。Server Express 5.1 と Visual COBOL 12.0 の Linux/UNIX 版のマニュアルは同じ構文で、この注記はありません。
  - Oracle OCI では「WITH PROMPT parameter on CONNECT statement (not available on UNIX)」がサポートされないものに入っています（Net Express 5.0、5.0 WS3、5.1 WP1、6.0 と Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0、5.1 WP2 の dbesql.htm）。Net Express 4.0 にもこの項目はありますが、「(not available on UNIX)」はありません。
  - 「The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)」（bcj1764777205979）。
- `CONNECT RESET` は、ページが `name` に挙げる `CURRENT`、`DEFAULT`、`ALL` を受け付けます。ページには「指定した接続をリセット (切断) します」とありますが、ほかの名前は拒否します。
- `RETURNING :out` はドライバーが返す接続文字列を受け取ります。
- OS 認証（ユーザーが `/` 1 つでパスワードが空白か省略、またはユーザーがまったくない）は「Oracle、DB2、または SQL Server を使用している場合」にだけ書かれています。`kind = "postgresql"` か `"mysql"` では拒否します。
- このとき `[database]` の `connect` は既定のデータ ソースです。データ ソースのない `CONNECT` に使います。`INIT` のデータ ソースは `DB` です。
- `INIT` の接続に失敗すると SQLCODE -1、"Autoconnect failure" になり（hqm1742952528237、HRDBRHESQL17）、プログラムは「check SQLCODE immediately on startup」が必要です。次の文は -19701 です。これらのページは -1 の SQLSTATE を示さないので、プログラムは SQLSTATE を参照するところで終わります。テスト `init_through_odbc_hqm1742952528237`。
- OpenESQL 自身のエラー（12.0 のメッセージの hqm1742952528237）：-19701 と -19702 は存在しない接続、-19703 は接続を確立できなかったこと、-19707 は名前の重複です。

SQLCODE と SQLSTATE はドライバーの診断情報から来ます：

- SQLSTATE はドライバーが返す値です。クラス `01` は警告で SQLCODE は 1、`IM` 以外のほかのクラスはエラーで SQLCODE は -10000 です（12.0 のメッセージの fne1742952527671、11.0 の HRDBRHESQL16、Server Express 5.1 WP2 の rhesql16）。
- SQLCODE のページには「データベース提供の SQLCODE 値」とありますが、ODBC のエラーに対して挙げる値は -10000 と `SQLError` の最初のメッセージだけです（hqm1742952528237。8.0 以降の HRDBRHESQL17）。そのためドライバーのエラーは -10000 です。
- 取得する行がもうないときは 100 と `02000` で、上のクラスの規則の例外です。`FETCH`（HRDBRHESQL0I。12.0 の wyi1742952484157）と `GET NEXT RESULT SET`（GUID-B5756FC8）です。
- `ANSI92ENTRY`、`CHECKDUPCURSOR`、`CHECKSINGLETON` は SQLCODE、SQLSTATE、SQLWARN の設定に「影響することがあります」（hqm1742952528237）。その影響は [文の結果を変えるオプション](#文の結果を変えるオプション) と [OpenESQL が Db2 と異なる点](#openesql-が-db2-と異なる点) のとおりで、そこで拒否するものはデータベースがあっても拒否します。
- メッセージは回答のときと同じく `SQLERRMC`（70 バイト）と `MFSQLMESSAGETEXT` に入ります（BKDBDBESQLS015）。そのあと `ERRORMAP` が適用されます（rzl1742952189757）。
- 拒否するもの：クラス `IM`（どのページもその SQLCODE を挙げていないため）。`SQLERRD(1)` か `SQLERRD(2)`、"SQL server error number" と "SQL server severity"（12.0 の iaf1742952518103、Server Express 5.1 WP2 の rhesql15）を読むプログラム（ODBC の診断情報の何が入るかをどのページも述べていないため）。

ホスト変数：

- 出力は HRDBRHESQL13（12.0 の uie1742952528511）の表のとおり、ODBC の型から COBOL の項目へ：
  - `SQL_CHAR(n)` と `SQL_VARCHAR(n)` は `PIC X(n)`、`SQL_NCHAR(n)` と `SQL_NVARCHAR(n)` は `PIC X(n)` か `PIC N(n)`。
  - `SQL_LONGVARCHAR` は `PIC X(max)` か `SQL TYPE LONG-VARCHAR(max)`、`SQL_NTEXT` は `PIC X(max)` か `PIC N(max)`。
  - `SQL_DECIMAL(p,s)` と `SQL_NUMERIC(p,s)` は `PIC S9(p-s)V9(s) COMP-3`。符号なしパック 10 進は拒否します：「OpenESQL では、符号なしパック 10 進ホスト変数の使用はサポートされません」。
  - `SQL_SMALLINT`、`SQL_BIT`、`SQL_TINYINT` は `PIC S9(4) COMP-5`、`SQL_INTEGER` は `PIC S9(9) COMP-5`、`SQL_BIGINT` は `PIC S9(18) COMP-3`。Micro Focus の規則では COMP-5 はバイトに収まる数値を受け取り、`PIC S9(4)` なら -32768 から 32767 です（HRLHLHCLANU943）。
  - 8 バイトを超える 2 進項目（19 桁以上、`X(9)` から `X(16)`）は、ホスト変数としては拒否します。最大の整数 `BIGINT` は 8 バイトで、`PIC S9(18) COMP-5`、`PIC X(8) COMP-5`、`PIC X(8) COMP-X` です（BKDBDBDTYPS008。テスト `binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008`）。
  - `SQL_REAL` は `COMP-1`、`SQL_FLOAT` と `SQL_DOUBLE` は `COMP-2`。
  - `SQL_BINARY(n)`、`SQL_VARBINARY(n)`、`SQL_LONGVARBINARY` は `SQL TYPE BINARY(n)`、`VARBINARY(n)`、`LONG-VARBINARY(max)`。
  - `SQL_DATE` と `SQL_TYPE_DATE` は `PIC X(10)` か `SQL TYPE DATE`、yyyy-mm-dd。
  - `SQL_TIME`、`SQL_TYPE_TIME`、`SQL_SS_TIME2` は `PIC X(8)`、`SQL TYPE TIME` か `SQL TYPE TIME-RECORD`、hh:mm:ss。
  - `SQL_TIMESTAMP` と `SQL_TYPE_TIMESTAMP` は `PIC X(29)`、`SQL TYPE TIMESTAMP` か `SQL TYPE TIMESTAMP-RECORD`。
  - `SQL_SS_TIMESTAMPOFFSET` は `PIC X(34)`、オフセット +/-hh:mm 付き。
  - `PIC X` の形には [日付と時刻](#日付と時刻) のオプションが当たります。
- 入力、COBOL の項目から SQL の型へは、"COBOL to SQL Data Type Mapping"（12.0 の djy1742952468182）とそれが挙げる SQL Data Types のページ（vup1742952488715）に従います。

プロシージャを何が実行するか（Pro\*COBOL の `plsql` と同じ）：

- `"database"`：データベースが、`CALL` か `EXECSP` を通して。
- `"interpreter"`：Cobaltite の T-SQL インタプリタ。`"sqlserver:2022"` のようなバージョン付きの kind だけです。
- `"mock"`：ファイルの回答。
- このキーは `tsql` です：`tsql = "database" | "interpreter" | "mock"`。

どのデータベースで確かめるか：

- PostgreSQL と psqlODBC、unixODBC：オープンなのでビルド マシンで動かせます。最初です。PostgreSQL と MySQL に要る `WHERECURRENT` は Linux でも成り立ちます。
  - そのページは Visual COBOL 12.0 の Linux/UNIX 版のマニュアルにあり（`visualcoboleclux_ug_120` の hff1742952527287）、プラットフォームの注記はありません。
  - 「本トピックは Windows 環境にのみ該当します」という注記は、Visual COBOL と Enterprise Developer 4.0 の日本語のページ（GUID-DC52546D）では表示されます。5.0 から 11.0 では HTML のコメントの中にあって表示されず、9.0 の日本語のページと 5.0 から 12.0 の英語のページにはありません。新しいマニュアルに従います。
- SQL Server、MySQL、Db2 はデータベースと照合しません。これらの kind は ◐「データベースと未照合」のままです。
- Java への翻訳は Pro\*COBOL と同じく各データベースの JDBC ドライバーを使い、クロスチェックのテストで Rust 側と同じに保ちます。OpenESQL 自身の JVM の経路 `DBMAN=JDBC` は拒否のままです。

### ODBC を通して動くもの

cargo の機能 `odbc` があり、`[database]` が ODBC の種類のとき、次の OpenESQL の文は unixODBC か Windows のドライバー マネージャーを通してデータベースへ渡ります。OpenESQL のほかの規則は、回答と同じように、ドライバーが返したものに働きます。ビルド マシンで PostgreSQL 16 と psqlODBC で確かめました（`tools/odbc-test.sh`）。ほかの種類は読みますが、確かめていません。

- `[database]` の `kind = "postgresql"`、`"sqlserver"`、`"sqlserver:V"`、`"mysql"`、`"db2"`。既定のデータ ソース `connect` はあってもなくてもかまいません。すべての文に答えるので、`sql` と `other-sql` は一緒に書けません。`plsql` と `session` は Pro\*COBOL のものです。テスト `a_description_with_a_database_through_odbc_bcj1764777205979`。
- `CONNECT` の形式 1、2、5、6。`AS` か `AT` の名前、`WITH NO PROMPT`、`RETURNING` を含みます。`CONNECT RESET`、`RESET CURRENT`、`RESET DEFAULT`、`RESET ALL`（bcj1764777205979）。テスト `forms_of_connect_bcj1764777205979`、`connect_through_odbc_bcj1764777205979`。
  - 名前のない接続は `DEFAULT` です："If db_name is omitted, DEFAULT is assumed"。同じ名前の 2 つ目は -19707、"Duplicate connection name"、ない接続の `RESET` は -19702、どの `CONNECT` よりも前、または "after all connections have been disconnected" のときの文は -19701 です（hqm1742952528237）。
  - 接続が要る文はすべて -19701 になります。まだ ODBC 経由でできない文も同じです。準備されていない文の `EXECUTE`、`DESCRIBE`、`OPEN` も、その `PREPARE` が -19701 なので同じです。プログラムは続くので、`SQLCODE` を調べるか `WHENEVER SQLERROR` が必要です。接続のない `DISCONNECT` は、`RESET` と同じく -19702 です。テスト `statements_without_a_connection_through_odbc_hqm1742952528237`。
  - -19701 が誤りか推測になる文は接続を必要としません。できるものは、接続の有無にかかわらず SQLCODE が 0 です。テスト `statements_which_need_no_connection_through_odbc_zao1742952516965`、`options_and_information_through_odbc_zao1742952516965_dvh1742952516867`。
    - `SET OPTION LOGINTIME` と `QUERYTIME`：秒数で、0 は無制限です。リテラルかホスト変数で、`=` はあってもなくてもかまいません（SET OPTION、zao1742952516965）。ほかのオプションは次の各項にあります。`LOGINTIME` はそのあとの各 `CONNECT` の `SQL_ATTR_LOGIN_TIMEOUT`、`QUERYTIME` はそのあとの各文の `SQL_ATTR_QUERY_TIMEOUT` です。それより長くかかる文はドライバーのエラー、-10000 になります。`SET OPTION LOGINTIME` がなければ、`CONNECT` はページが既定とする 10 秒待ちます。それを受け付けないドライバーでは、ドライバーの時間のまま続けます。プログラムが設定した時間をそのとおりに受け付けないドライバー（"not supported by all ODBC drivers"）では、それを必要とする文でエラーになり、実行が終わります（psqlODBC はどちらも受け付けます。テスト `set_option_not_taken_by_the_driver_zao1742952516965`）。
    - `SET OPTION APPLICATION` と `HOST`：アプリケーションとワークステーションの名前で、「CONNECT TO 文の実行時に OpenESQL がデータ ソースに渡す」ものです。リテラルか文字のホスト変数で書きます。そのあとの各 `CONNECT` が、ドライバーのキーワードで渡します。
      - SQL Server は `APP` と `WSID`、Db2 は `ClientApplName` と `ClientWrkStnName`、PostgreSQL は `APPLICATION` を `pqopt` の `application_name` で渡します。
      - PostgreSQL には `HOST` のキーワードがなく、MySQL にはどちらもありません。`CONNECT` で、そのことを述べるエラーになって実行が終わります（"not supported by all ODBC drivers"）。
      - 接続文字列にすでにそのキーワードがあるのは点 `USQ102` で、どのレベルでも拒否します。
      - テスト `application_of_connect_through_odbc_zao1742952516965`（PostgreSQL）、`application_and_host_of_set_option_zao1742952516965`（各サーバーのキーワード）。
    - `SET OPTION DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP`、`DETECTDATE`：データベースがないときと同じです。[日付と時刻の SET OPTION](#日付と時刻の-set-option) を参照してください。テスト `dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265`。
    - `SET :h = CURRENT CONNECTION` は現在の接続の名前を `CONNECT` に書いたとおりに返し、名前がなければ `DEFAULT` です。`SET :h = CURRENT DATABASE` は `DB2`、`SQLSERVER`、`POSTGRESQL`、`kind = "mysql"` なら `OTHER` を返します。接続がなければどちらも `NONE` です（SET host_variable、dvh1742952516867）。ホスト変数は標識変数のない `PIC X(n)` です。`SET :h = OPTION ...` は、ホスト変数が何を受け取るかをページが述べていないため点 `USQ091` で、どのレベルでも拒否します。テスト `set_host_variable_to_option_through_odbc_dvh1742952516867`。
    - `SET TRACELEVEL` の 0〜6、`OFF`、`DEFAULT`（dkf1742952517148）：指令 `TRACELEVEL` と同じく、トレースは書きません。トレースを求める 1〜6 は、実行ごとに 1 回警告します（`run --json` では `run.sql.not-done`）。コンパイルしたプログラムも、記述ファイルの答えを使うときも同じです。テスト `sql-tracelevel-mf` と `sql-tracelevel-answers-mf`（apps/cobaltite-cli/tests/compile）、`traces_of_openesql_are_a_warning_of_run_dkf1742952517148`、`set_tracelevel_with_answers_dkf1742952517148`。
    - `GET HENV`（tmr1742952515452、ハンドルはプログラム自身が ODBC を呼び出すためのもの）と `BIND CONNECTION`（Enterprise Developer 12.0 の oyt1742952487615、JDBC の接続を共有する）は拒否します。
  - `GET DIAGNOSTICS` は、`GET DIAGNOSTICS` 自身を除く最後の文について答え、"has no effect on the SQLCA or SQLSTATE, SQLCODE" です（ykl1742952515265）。ページは Windows だけのものとしますが、どのプラットフォームでも実行します。テスト `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`get_diagnostics_through_odbc_ykl1742952515265`。
    - `ROW_COUNT` は `INSERT`、`UPDATE`、`DELETE` が変えた行、または `FETCH` が返した行の数です。
    - `NUMBER` と、`CONDITION n` での `RETURNED_SQLCODE`、`DB2_RETURNED_SQLCODE`、`RETURNED_SQLSTATE`、`MESSAGE_TEXT` は、エラーか警告のあとではドライバーのレコードのものです。正常に終わった文のあとではレコードは 1 つで、0 と `00000` です。その `MESSAGE_TEXT` は点 `USQ094` で、既定では拒否し、`unguaranteed` では警告を出して空白にします。
    - `ERRORMAP` は SQLCA と同じようにドライバーの各レコードを変え、`~` は `MESSAGE_TEXT` を空白にします（SQL Error Mapping、rzl1742952189757）。
    - `ROW_NUMBER`、`DB2_ROW_NUMBER`、`COLUMN_NUMBER` はレコードの行と列で、ドライバーのものです（`SQL_DIAG_ROW_NUMBER`、`SQL_DIAG_COLUMN_NUMBER`）。組ごとに実行するホスト テーブルでは、行は要素の番号です。行や列のないレコードは点 `USQ101` で、既定と `measured` では拒否し、`unguaranteed` では ODBC の数（なければ -1、わからなければ -2）を警告とともに返します。
    - ページが定めていないところは、前の文が満たした条件についてのそのあとの `WHENEVER` も含めて点 `USQ092` で（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）、どのレベルでも拒否します。
  - ほかの接続が開いたまま現在の接続を `RESET` または `DISCONNECT` したとき、どの接続が現在の接続になるのか、なるものがあるのかを述べるページはありません。そのときの文と、現在の接続の `RESET` と `DISCONNECT` は点 `USQ130` で、`SET CONNECTION` が接続を選ぶまで拒否します（下記）。`FETCH`、`CLOSE`、`GET NEXT RESULT SET`、`DESCRIBE CURSOR` はカーソルの接続へ行くので、残っている接続のカーソルに対しては動きます。
  - `RESET` と `DISCONNECT` は、`WITH HOLD` のものも含めて、その接続のカーソルをすべて閉じます。そのカーソルの `FETCH` と `CLOSE` は、`COMMIT` の後と同じく拒否します。`ANSI92ENTRY` があれば `FETCH` は -19519 と `24000` を得ます（pih1742952490398）。テスト `cursors_after_disconnect_through_odbc_iij1742952484981_bcj1764777205979_pih1742952490398`。
  - これらのページは -19701、-19702、-19707 の SQLSTATE を示さないので、プログラムはその後で SQLSTATE を参照するところで終わります。`TESTSQLSTATE` では文そのものを拒否します。
  - ページは -19701 と -19702 にそれぞれ 2 つのテキストを示し、どちらがいつ来るかは書いていません。その後で `SQLERRM` を参照するプログラムは点 `USQ059` で、デフォルトでは参照するところで終わります。`unguaranteed` では、接続のない文は "NULL connection name"、接続のない `RESET` と `DISCONNECT` は "Attempt to close non-existent connection" を得ます。テスト `texts_of_minus_19701_and_19702_through_odbc_usq059`。
    - どの版も 2 つのテキストを "or" で並べています：Visual COBOL 12.0（hqm1742952528237）、3.0、5.0〜10.0、Enterprise Developer 7.0〜10.0、Server Express 2.0〜5.1（[証拠](../../evidence/sql.md)）。
  - COMMIT も ROLLBACK も終えていない変更のある接続の `RESET` と `DISCONNECT` は点 `USQ058` です：`CONNECT`（bcj1764777205979）も `DISCONNECT`（iij1742952484981）も、変更がコミットされるかロールバックされるかを書いていません。デフォルトではどの接続を終える前にも拒否し、`unguaranteed` では変更をロールバックして警告を出します。その前に `COMMIT` か `ROLLBACK` を書くか、`SQL(AUTOCOMMIT)` を指定してください。何を変更とみなすかは下の `COMMIT` にあります。テスト `connect_reset_with_changes_through_odbc_usq058`、`disconnect_with_changes_through_odbc_usq058_iij1742952484981_sbt1742952477048`、`disconnect_without_changes_through_odbc_iij1742952484981_fim1742952483467`、`disconnect_after_what_may_be_a_change_through_odbc_usq058_iij1742952484981`。
  - 形式 1 か 2 のデータ ソースは DSN で、`=` を含むときは接続文字列です。`名前.パスワード` か `名前/パスワード` と書いたユーザーから、接続文字列のキーワード `UID`（名前）と `PWD`（パスワード）を作ります。
  - 名前としての `CURRENT`、`DEFAULT`、`ALL` は拒否します。ページは "are invalid" と言いますが、プログラムが何を得るかは言いません。
  - ドライバーが拒んだ `CONNECT` は拒否します。ページにはドライバーのエラーの -10000（fne1742952527671）と -19703 "Could not make connection"（hqm1742952528237）があり、どちらになるかは書かれていません。
  - SQL Server では `AS` の名前はデータベースでもあります（bcj1764777205979）。SQL Server で確かめるまで拒否します。
  - `WITH PROMPT` はどの形式でも、プログラムを動かす前に拒否します。
- `DISCONNECT`：名前（語、リテラル、ホスト変数）の接続、`CURRENT`（オペランドがないときも同じ）、`DEFAULT`、または `ALL` を終えます（Enterprise Developer 12.0 の iij1742952484981）。`CONNECT RESET` と同じように接続を終え、上の点も同じです。テスト `disconnect_through_odbc_iij1742952484981_hqm1742952528237`、`disconnect_all_after_init_through_odbc_iij1742952484981_ibk1742952485065`、`operands_of_disconnect_through_odbc_iij1742952484981`。
  - 名前で終えるときは、現在の接続は要りません。どの接続でもない名前は -19702 で、ほかの接続はそのままです。
  - ページにない `DISCONNECT ALL SQL` と、NULL のホスト変数は拒否します。
- 名前、`DEFAULT` またはホスト変数の `SET CONNECTION` は、その接続を現在の接続にし、あとの文はそこへ行きます（SET CONNECTION、Visual COBOL 12.0 の yfj1742952516683、11.0 の HRDBRHESQL0W）。ほかの接続が開いたまま現在の接続を `RESET` または `DISCONNECT` したあとも、接続を選び直せます。テスト `set_connection_through_odbc_yfj1742952516683`。
  - どの接続でもない名前は点 `USQ072` です：-19701 と -19702 はどちらもプログラムが "refers to a connection which does not exist" ときのもので、どちらの 2 つのテキストにも "Connection name not found" があり、どちらが来るかを述べるページはありません（hqm1742952528237）。既定では何かを実行する前に拒否します。`unguaranteed` では -19701、"Connection name not found" に警告を付け、現在の接続はそのままです。
- `COMMIT [WORK]` と `ROLLBACK [WORK]`。
  - 現在の接続に対する文で、上のオプションに従ってその接続のカーソルを閉じます。ほかの接続のカーソルは開いたままです。その `FETCH` は、`SET CONNECTION` の後でも次の行を返し、`ANSI92ENTRY` があっても -19519 にはなりません。そこで読み取りを終える必要があるプログラムは、`CLOSE` でカーソルを閉じます。テスト `commit_at_another_connection_through_odbc_vky1742952484548_yfj1742952516683`。
  - 既定が `NOAUTOCOMMIT` なので（上記）、自動コミットは切ってあります。`AUTOCOMMIT`、`TRANSACTION=AUTO`、`ESQLVERSION=2.0` では自動コミットを入れて（`SQL_AUTOCOMMIT_ON`）接続し、ドライバーが文ごとにコミットします（HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K）。テスト `autocommit_through_odbc_hrdbrhsqlo06`。
  - 実行の終わりに COMMIT も ROLLBACK も終えていない変更はロールバックします。正常終了で何が起きるかはどのページにもないので、これは点 `USQ055` です（[マニュアルが決めていない動作](../../unspecified-behaviour.md)）。デフォルトではそのあと実行がそのエラーで終わり、`unguaranteed` ではその警告が出ます。テスト `a_run_which_ends_in_a_transaction_through_odbc_usq055`。
  - トランザクションが何を変えたかは PostgreSQL の答えによります：トランザクションは最初に行を書くかロックするときに ID を得ます（`txid_current_if_assigned`）。そのため、行のない `UPDATE` や `DELETE`、読むだけの問い合わせは何も変えません。書く関数を呼ぶ問い合わせも、ロックするだけの `SELECT ... FOR UPDATE` も ID を得て、PostgreSQL にはどちらかを問い合わせられません：そのときメッセージは文が「行を書いたかロックした」と言います。テスト `what_a_run_changed_through_odbc_usq055`。
  - ほかの種類には問い合わせません。そこでは最後の COMMIT か ROLLBACK のあとのどの文も行を変えたかもしれません：問い合わせは書く関数を呼べ、行のない `UPDATE` や `DELETE` はトリガーを起こせます。そのような実行も点 `USQ055` で、メッセージは文が行を変えたかもしれないと言います。テスト `what_a_run_may_have_changed_through_odbc_usq055`。
  - `kind = "mysql"` では定義文が自分でコミットします：MySQL は定義文の前に開いているものをコミットし、ほとんどの定義文はあとでもう一度コミットします。`TEMPORARY` 付きの `CREATE TABLE` と `DROP TABLE` はコミットしません（"Statements That Cause an Implicit Commit"、MySQL 8.4 Reference Manual 15.3.3）。テスト `definitions_commit_with_mysql_through_odbc_usq055`。
    - 定義文のあとには何も開いていないので、そこで終わる実行は点 `USQ055` ではありません。
    - COMMIT か ROLLBACK が終えていない文のあとの定義文は、書かれたものも動的なものも、ドライバーが実行する前に拒否されます：失敗する定義文が先にそれらをコミットしたかは、まだ追いません。
    - `CREATE TEMPORARY TABLE` は拒否されず、開いていたものは開いたままです。
    - MySQL は "in the current session" で開いているものをコミットし、接続ごとにセッションです。確認するのは現在の接続で、それを選ぶ `SET CONNECTION` はサーバーに何も送りません。カーソルの `OPEN`（スクロールするものも）は問い合わせを実行し、それは行を変えたかもしれません。位置付け `UPDATE`、`DELETE` が変えるのは、カーソルがあり文を実行する接続で、現在の接続ではありません。テスト `mysql_definitions_on_the_paths_of_cursors_and_connections_usq055`。
  - 失敗した実行もロールバックします：実行のセッションが終わるとき、ドライバーが開いているトランザクションをロールバックします。テスト `a_failed_run_rolls_back_through_odbc_ibk1742952485065`。
- `INSERT`、`UPDATE`、`DELETE`、`CREATE`、`DROP`、`ALTER`、`GRANT`、`REVOKE`、`TRUNCATE` は書かれたとおりに、ホスト変数ごとに `?` にして渡します。`SQLERRD(3)` には `INSERT`、`UPDATE`、`DELETE` が変えた行数が入ります。1 行も変えないもの（ODBC の SQL_NO_DATA）は 100 と `02000` です："No rows were processed"（hqm1742952528237）。テスト `sqlcode_of_the_driver_through_odbc_fne1742952527671`。
  - `UPDATE` と `DELETE` の `FROM`、`IS [NOT] DISTINCT FROM`、SQL Server の表ヒント `WITH (...)` は、その中や前後にホスト変数があってもよく、文は書かれたとおりに渡します。記述ファイルの応答を使い、実行と Java でテストしています。UPDATE（HRDBRHESQL11）はドライバーに渡され、構文はドライバーの文書にあります。テスト `host_variables_in_from_of_update_hrdbrhesql11`。
- `INSERT`、探索 `UPDATE` と `DELETE`、`SELECT INTO`、`FETCH NEXT` のホスト テーブル（Visual COBOL 11.0 の INSERT HRDBRHESQL0K、UPDATE HRDBRHESQL11、DELETE HRDBRHESQL0B、SELECT INTO HRDBRHESQL0T、FETCH HRDBRHESQL0I）。テスト `host_tables_through_odbc_hrdbrhesql0k`、`fetch_into_host_tables_through_odbc_hrdbrhesql0i`。テーブルを持つ `EXECUTE` は下にあります。
  - `INSERT` と探索 `UPDATE`、`DELETE` は「配列要素セットごとに 1 回ずつ実行」されます。`SQLERRD(3)` には変えた行の合計が入ります。すべてのセットが SQL_NO_DATA なら 100 です。
  - 文の前の `FOR :n` は「処理されるホスト配列要素の最大数」です（同じ各ページ）。文はその数の要素を処理し、ドライバーにはそれを除いた文を送ります。ホスト テーブルより大きい `FOR` は、`FOR` のあるどの文でも、テーブルのすべての要素を処理します。要素の数は、各テーブルの次元と `FOR` のうち最小のものです（ホスト配列、11.0 の BKDBDBHOSTU002）。0 以下なら行を処理しませんが、そのときの SQLCODE を示すページはありません。これは点 `USQ103` で、既定と `measured` では拒否し、`unguaranteed` では 100 と `02000` で `SQLERRD(3)` は 0 です。どちらもデータベースがないときと同じです。テスト `for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002`、`for_larger_than_the_tables_bkdbdbhostu002_hrdbrhesql0t`、`for_of_zero_or_less_bkdbdbhostu002_usq103`。
  - `SELECT INTO` は、処理する要素の数（テーブルの大きさと `FOR` の小さい方）と同じ数の行を見つけたとき、それらの要素を埋めます。行がなければ 100 と `02000` で `SQLERRD(3)` は 0、見つけた行数がそのまま `SQLERRD(3)` になります。`SELECT` と `WITH ... SELECT` はこの規則に従い、実行、コンパイルしたプログラム、Java、ODBC 経由のデータベースで同じです。
  - 要素より多くの行があるとき：テーブルは最初の n 行を得て、`SQLERRD(3)` は n になり、文はその指令に従って終わります（SELECT INTO、Visual COBOL 11.0 と 12.0 の ahi1742952516498、Host Arrays、12.0 の lld1742952467952、Server Express 4.0 SP2 の dbhost.htm、The SQLCA Data Structure、12.0 の iaf1742952518103、ホスト配列、11.0 の BKDBDBHOSTU002）。

    | 指令 | SQLCODE | SQLSTATE | SQLWARN4 |
    | --- | --- | --- | --- |
    | なし、`ANSI92ENTRY` なし | +1 | 21000 | W |
    | `CHECKSINGLETON` | -811 | 21000 | W |
    | `NOCHECKSINGLETON` | 0 | 00000 | 空白 |
    | `ANSI92ENTRY`、`CHECKSINGLETON` も `NOCHECKSINGLETON` もなし | -1 | 21000 | W |

    `CHECKSINGLETON` は `ANSI92ENTRY` より優先し、`ANSI92ENTRY` と `NOCHECKSINGLETON` は 0 と `00000` のままです（CHECKSINGLETON、HRDBRHSQLO0B、ANSI92ENTRY、HRDBRHSQLO05、11.0）。記述の答えが `sqlcode` を示すときは、その終わり方と最初の n 行を保ち、その後の行は見ません。ページにある `DIALECT=MAINFRAME` は Enterprise Developer のオプションで、`SQL(DIALECT=...)` を下げるときに拒否され（HRDBRHSQLO03）、ここには至りません。
  - 要素より少ないが 0 でない行があるとき：SQLCODE を示すページはありません。これは点 `USQ086`（[マニュアルが決めていない動作](../../unspecified-behaviour.md)）で、`unguaranteed` では 0 と `00000`、`SQLERRD(3)` は与えられた行数で、警告はありません。`sqlcode` を示す記述の答えはその終わり方を保ち、既定でも実行されます。0 行は 100 と `02000` です。
  - `USQ085`（より多くの行を見つける `SELECT INTO`）はページで決まり、廃止されました：プロジェクト ファイルか `--unspecified` がまだそれを、または古い名前 `unspecified.sql.openesql-select-into-tables-more-rows` を設定していると、実行の前に止まり `USQ085 is no longer a point, so remove this setting: ...`（書かれた名前で）を出します。テスト `select_into_host_tables_open_esql_ahi1742952516498`、`select_into_host_tables_directives_hrdbrhsqlo0b_hrdbrhsqlo05`、`select_into_host_tables_fewer_rows_usq086`、`select_into_host_tables_of_pro_cobol_unchanged_7_6`、`select_into_host_tables_in_check_lint_and_graph_ahi1742952516498`、`host_tables_through_odbc_hrdbrhesql0k`、`examples_of_host_tables_of_the_guide_ahi1742952516498`、`retired_usq085_setting_is_refused`、`sql-host-tables-mf`、`sql-host-tables-fewer-usq086-mf`。
cobol
            * 拒否：QTY は数値、QTY-TEXT は PIC X(10)
                 EXEC SQL SELECT QTY INTO :QTY-TEXT FROM STOCK END-EXEC
            * 可
                 EXEC SQL SELECT CAST(QTY AS VARCHAR(10)) INTO :QTY-TEXT
                     FROM STOCK END-EXEC
            * 可：QTY-NUM は PIC S9(9) COMP
                 EXEC SQL SELECT QTY INTO :QTY-NUM FROM STOCK END-EXEC
      ```

      ルーチンの出力パラメーターには数値のホスト変数を使ってください。
  - `PIC X` のホスト変数より長いテキストは切り詰めます。SQLCODE はクラス 01 のどの `SQLSTATE` とも同じく +1（Visual COBOL 12.0 の fne1742952527671）、`SQLWARN1` は「文字型のホスト変数に出力されたデータが切り捨てられた」ことを示し、`SQLSTATE` は `01004` です（Visual COBOL 12.0 の iaf1742952518103、11.0 の HRDBRHESQL15、HRDBRHESQL16）。テスト `texts_cut_through_odbc_iaf1742952518103`。
  - そこでの点。値がないので、どのレベルでも拒否します（[マニュアルが決めていない動作](../../unspecified-behaviour.md)）：
    - `USQ081`：標識変数のあるそのようなテキスト（標識変数が何を得るかをページが述べていないため）。
    - `USQ082`：ASCII でないテキスト（収まらない文字をどう切るかをページが述べていないため）。
    - `USQ083`：プログラムは `SQLERRMC` を参照するところで終わります（`01004` のメッセージはドライバーのもので、ここではドライバーに尋ねないため）。
    - `USQ084`：ほかの警告と重なる切り詰め（2 行の `SELECT INTO` の `21000` など）。
  - バイナリ列は `SQL_C_BINARY` で受け取り、`SQL TYPE BINARY(n)` に、`PICXBINARY` があれば `PIC X(n)` に、そのまま入れます。ホスト変数が小さければ切り詰めて `SQLWARN1`、+1、`01004` とし、大きければ残りを `X"00"` で埋めます（GUID-54084BF1）。`PICXBINARY` がないときの `PIC X` のホスト変数は点 `USQ033` です（GUID-4C913416）。標識変数のある切り詰めは点 `USQ081` です。どちらでもないホスト変数へのバイナリ列は拒否します。テスト `binary_columns_through_odbc_guid_54084bf1`。
  - `COMP-1` か `COMP-2` のホスト変数に入る浮動小数点の列は `SQL_C_DOUBLE` で受け取り、そのまま入れます。`COMP-1` には最も近い値です。`COMP-1` の最大値を超えるものは点 `USQ088` で、どのレベルでも拒否します。ホスト変数は「代入される値と互換性がなければならない」（HRDBRHESQL0T）とあり、そうでないとき何が起きるかを述べるページはありません。
  - ほかのホスト変数には、浮動小数点の列もほかの数値と同じくドライバーのテキストで入ります。`REAL` 0.1 を `PIC V9(9)` に入れると .1 です。テスト `floating_point_through_odbc_uie1742952528511`。
- ホスト変数を使う動的 SQL：`PREPARE` はテキストの SQLPrepare、`EXECUTE` は `USING` のホスト変数をパラメーター マーカーの位置に置き、`EXECUTE IMMEDIATE` はパラメーターのないテキストを実行し、準備済みの問い合わせのカーソルは `USING` のホスト変数で開きます（Visual COBOL 12.0 の PREPARE jmt1742952515913、EXECUTE xhp1742952515067、EXECUTE IMMEDIATE ezh1742952515167、OPEN xth1742952515813）。テスト `dynamic_sql_through_odbc_jmt1742952515913`。
  - テキストはそのままドライバーに渡るので、エラーが `PREPARE` で来るか `EXECUTE` で来るかはドライバーが決めます。`SQLERRD(3)` とトランザクションの終わりはプログラムに書いた文と同じです。そこと同じく、問い合わせと書いたとおりに送る文、それにストアド プロシージャの呼び出しだけを実行し、ほかはドライバーの前で拒否します。
  - `EXECUTE IMMEDIATE` の結果セットは破棄します："If any rows are returned, SQLCODE is set to +1"（ezh1742952515167）。行のない結果セットは行を返さないので 0 です。+1 の SQLSTATE をページは示さず、行が来るかは文が動いたあとでしかわからないので、プログラムは +1 の後で SQLSTATE を参照するところで終わります。`TESTSQLSTATE` では文そのものが SQLSTATE に従うので、結果セットを返す文をドライバーが実行する前に拒否します（そのために `EXECUTE IMMEDIATE` はまずテキストを準備します）。
  - 空のテキストは -19957 "Statement text not found or empty"（hqm1742952528237）です。
  - その接続を `CONNECT RESET` または `DISCONNECT` したあと、文の `EXECUTE` は点 `USQ131` で、常に拒否します。準備し直してください。テスト `prepared_before_disconnect_through_odbc_usq131_iij1742952484981`。
  - 結果セットを返す文の `EXECUTE` は点 `USQ063` です：ページはできないと言うだけです。既定ではドライバーが実行する前に拒否し、`unguaranteed` では `EXECUTE IMMEDIATE` と同じく結果セットを破棄します。テスト `execute_of_a_query_through_odbc_usq063`。
  - 動的な文が持てないとページが言うものは点 `USQ064` です：`PREPARE` のテキストの `SELECT INTO`、ホスト変数、注釈、`EXECUTE IMMEDIATE` のテキストの `SELECT INTO`、ホスト変数、パラメーター マーカー、そしてホスト変数の数がパラメーター マーカーの数と違う `USING`。既定ではドライバーに尋ねる前に拒否し、`unguaranteed` ではそのままドライバーに渡します。テスト `dynamic_sql_through_odbc_usq064`。
  - 準備済みの文は `PREPARE` のときの接続に属します。別の接続が現在の接続のときの `EXECUTE` やそのカーソルの `OPEN` は点 `USQ065` で、どちらの接続で動くかをどのページも書いていないので、どのレベルでも拒否します。テスト `prepared_at_another_connection_through_odbc_usq065`。
  - ストアド プロシージャの呼び出しは中かっこで囲みます："The whole call statement must be enclosed in braces"（CALL Statements、Visual COBOL 12.0 の cdz1742952471651）。パラメーター マーカーのあとの `IN`、`INPUT`、`OUT`、`OUTPUT`、`INOUT` は、静的な `CALL` のホスト変数のあとのものと同じです。テスト `calls_in_dynamic_sql_through_odbc_cdz1742952471651`。

      ```cobol
      MOVE '{call GETPRICE(?, ? out)}' TO STMT.
      EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
      EXEC SQL EXECUTE S1 USING :ITEM-NO, :PRICE-OF END-EXEC.
      IF SQLCODE = 0 DISPLAY 'PRICE ' PRICE-OF.
      ```

    - `{? = call F(?)}` の最初のマーカーは関数の結果を受け取ります。返るだけのパラメーターは読まず、NULL には標識が要ります。`USING :N:IA, :N:IB` のように、一つの項目を二つのマーカーに使い、それぞれに標識を付けられます。静的な `CALL` でも同じです。テスト `one_item_for_two_parameters_through_odbc_cdz1742952471651_iaq1742951816041`。
    - サーバーへのテキストはパラメーターとその値から作るので、`PREPARE` は何も送りません。ストアド プロシージャがない、またはパラメーターが違うときは、`EXECUTE` か `OPEN` のエラーです。`PREPARE` のあとだけでなく、そこで SQLCODE を調べてください。
    - `USING` にテーブルがあれば、その行ごとに、または `FOR` が示す回数だけ実行します。テスト `calls_in_dynamic_sql_with_tables_through_odbc_cdz1742952471651`。
    - 準備済みの呼び出しのカーソルは、ベンダーの例のように `SCROLL ... FOR READ ONLY` と宣言できますが（esh1742952471732）、結果セットは "forward only read only" なので（yiw1742952217328）、できるのは `FETCH NEXT` だけです。`CLOSE` は、返る値を `OPEN ... USING` のときのホスト変数に入れます。テスト `cursors_of_calls_in_dynamic_sql_through_odbc_esh1742952471732_hrdbrhesql0l`。
    - `EXECUTE IMMEDIATE` はマーカーのない呼び出しを実行し、上記のとおり結果セットを捨てます。OUT と INOUT のパラメーターと関数の結果も捨てます。PostgreSQL はそれらを 1 行で返しますが、結果セットではないので、SQLCODE は +1 ではなく 0 です。呼び出しに二つの関数が合い、一方だけが集合を返すときは拒否します。呼び出しを準備し、カーソルを宣言してください。テスト `execute_immediate_discards_parameters_through_odbc_ezh1742952515167`。結果セットを返す呼び出しの `EXECUTE` は、静的な `CALL` と同じく点 `USQ112` です。カーソルを宣言してください。テスト `result_sets_of_calls_in_dynamic_sql_through_odbc_ezh1742952515167_usq112`。
    - `USQ064` のどのレベルでも拒否するもの：中かっこのない `CALL`、テキストの中のホスト変数、`EXECUTE IMMEDIATE` のパラメーター マーカー、マーカーと数の違うホスト変数。まだないもの：テキストの中のコメント、呼び出しの `DESCRIBE` と `PREPARE INTO`。テスト `refused_calls_in_dynamic_sql_through_odbc_cdz1742952471651`。
  - `DESCRIBE` と `PREPARE INTO` は、準備済みの文の SQLDescribeCol の結果を SQLDA に入れます：SQLD は列の数（問い合わせでない文では 0）、各列の SQLTYPE、SQLLEN、SQLNAME（名前のない列は列番号）（DESCRIBE HRDBRHESQL0C、SQLDA HRDBRHESQL18、BKDBDBDATAS019、BKDBDBDATAS022、Visual COBOL 11.0）。テスト `describe_through_odbc_hrdbrhesql0c`、`sqlvars_of_odbc_types_hrdbrhesql18`。
    - `TINYINT`、`SMALLINT`、`INTEGER` は 502、500、496 で SQLLEN は 1、2、4（COMP-5）。`NUMERIC` と `DECIMAL` は 484 で、SQLLEN の最初のバイトが精度、次のバイトが位取り（COMP-3）。`CHAR` は 452、`VARCHAR` は 452（`DESCRIBEVARCHARPICX`、既定）か 448（`DESCRIBEVARCHAR49`）で、SQLLEN は列の長さ。NULL を許す列は奇数の SQLTYPE です。
    - 日付・時刻・タイムスタンプは `DESCRIBEDTREC`（`BEHAVIOR=ANSI` か `UNOPTIMIZED` でも設定）で 386、390、394、`DESCRIBEDTCHAR`（`BEHAVIOR=OPTIMIZED` か `MAINFRAME` でも設定）で 384、388、392 です。どれもないときはページの記述が食い違います：点 `USQ075`、既定で拒否、`unguaranteed` ではレコード形式。明示した `DESCRIBEDTCHAR` か `DESCRIBEDTREC` は `BEHAVIOR` の前でも後でも優先します：`DESCRIBEDTREC` は `BEHAVIOR=OPTIMIZED` を上書きし（GUID-D9FDAD96）、`DESCRIBEDTCHAR` を設定するのは `OPTIMIZED` だけです（GUID-158F8CE2）。
    - マニュアルが決めていない部分は点 `USQ074` で、既定では SQLDA に書く前に拒否します：`BIGINT` の SQLLEN（ページは "1, 2, 4, or 18"）、日付時刻の SQLLEN、浮動小数点の列と長い列、ドライバーが Unicode で返す列、NULL を許すか分からない列。`unguaranteed` では同じ名前の SQLTYPE（ESQL-BIGINT 492 など）を使います。テスト `describe_through_odbc_usq074_usq075`。
    - バイナリ列とほかの ODBC の型（`BIT`、`GUID`、間隔）は拒否します。
  - `DESCRIBE CURSOR` は、開いているカーソルの SQLDescribeCol の結果を同じ規則で SQLDA に入れます（Enterprise Developer 12.0 の elf1742952514882）。別の接続が現在の接続でも、カーソルの接続に送ります。カーソルは動かさないので、次の `FETCH` は本来の行を返します。`GET NEXT RESULT SET` のあとはその結果セットを記述します。テスト `describe_cursor_through_odbc_elf1742952514882_hrdbrhesql18`。
    - 開いていないカーソルは、`ANSI92ENTRY` があっても拒否します。ページが SQLCODE を書いていないからです。AUTOCOMMIT ではすべての `DESCRIBE CURSOR` を `FETCH` と同じく拒否します。`OPEN` のあとのコミットがカーソルを閉じた可能性があるからです。既定の `SQL(NOAUTOCOMMIT)` を使ってください。テスト `describe_cursor_which_is_not_open_through_odbc_elf1742952514882_bcj1764777205979_hrdbrhsqlo06`。
    - 精度を宣言していない PostgreSQL の `NUMERIC`（`X NUMERIC`、`X + 0`、`SUM(D)` など）は点 `USQ074` に含まれます。SQLLEN は結果の精度と位取りですが（BKDBDBDATAS022）、ドライバーが返すのは既定値の 28 と 6 か、それまでに読んだ行の値です。既定では拒否し、`unguaranteed` ではその時点でドライバーが返す値になります。問い合わせの `CAST` で解決できます：`SELECT CAST(X AS NUMERIC(9,3)) ...`。文の `DESCRIBE` は、点なしでドライバーの既定値を返します。テスト `describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022`。
    - 宣言した精度は 255 まで記述します。接続文字列に `Parse=1` があるときと、同時実行制御を指定したカーソルでは、ドライバーは宣言した精度 28 と既定値を区別しません。そのときは両方がこの点になり、28 未満の精度への `CAST` で解決できます。
    - 拒否するもの：結果セットが残っていないカーソル。まだないもの：PostgreSQL が `OUT` パラメーターを行として返すストアド プロシージャのカーソル。
  - `DESCRIBE SELECT LIST FOR` は `DESCRIBE` で、その既定の形です。`DESCRIBE BIND VARIABLES FOR` は代わりに入力パラメーターを、SQLDescribeParam が返すとおりに入れます。SQLD はその数（パラメーターのない文では 0）、各パラメーターの SQLTYPE と SQLLEN は列と同じです（DESCRIBE HRDBRHESQL0C、BKDBDBDATAS019）。テスト `describe_bind_variables_through_odbc_hrdbrhesql0c`、`describe_select_list_and_bind_variables_hrdbrhesql0c`。
    - パラメーターの SQLNAME はどのページにもありません（HRDBRHESQL18 は列についてだけ述べます）。`USQ074` のほかの部分とともに未定として残し、既定では SQLDA に触れる前に拒否し、`unguaranteed` ではパラメーターの位置とします（派生列と同じ）。
    - ODBC 経由のデータベースがなければ、`DESCRIBE BIND VARIABLES FOR` は実行時に拒否します。入力の記述の応答が記述するのは列で、パラメーターではありません。
    - `DESCRIBE` も `USING DESCRIPTOR` も `DECIMAL` の精度と位取りを SQLLEN の 2 バイトとして書き読みするので、COMP-5 の SQLLEN も BINARY と同じように使えます（テスト `describe_with_a_comp5_sqlda_hrdbrhesql18`）。
  - `FETCH`、`EXECUTE`、`OPEN` の `USING DESCRIPTOR`（と `FETCH INTO DESCRIPTOR`）は、プログラムが設定した SQLTYPE と SQLLEN に従い、SQLDATA のホスト変数と SQLIND の標識変数を使います。データベースがないときと同じで（BKDBDBDATAS020、BKDBDBDATAS021）、[バイト順](#sqlda-order-of-bytes)も同じです。492 は、COMP-5 の項目なら BIGINT、8192 を足した COMP の項目なら numeric として送ります。テスト `describe_through_odbc_hrdbrhesql0c`。
- ドライバーに尋ねる前に拒否するもの：符号なしパック 10 進数のホスト変数（uie1742952528511）、`kind = "postgresql"` での `ALLOWNULLCHAR`（HRDBRHSQLO04）、`AT`、`kind = "oracle"` が要る Pro\*COBOL の文と、OpenESQL でも Pro\*COBOL でもない文、`kind = "oracle"` での OpenESQL。テスト `open_esql_through_odbc_without_a_driver_bcj1764777205979`。
- `INIT=S` と `INIT=X` はどの実行でも拒否します（テスト `other_options_of_open_esql`）。
- まだなく、拒否するもの：`INSERT`、探索 `UPDATE` と `DELETE`、`SELECT INTO`、`FETCH NEXT`、`CALL`、準備済みの `INSERT`、`UPDATE`、`DELETE`、呼び出しの `EXECUTE` 以外の文のホスト テーブル、`NEXT`、`PRIOR`、`FIRST`、`LAST` 以外の `FETCH`、`AT`、SQL でない OpenESQL の文（`BEGIN TRAN`、`QUERY ODBC` など）、ホスト変数の表の残り、Java への翻訳（`[database]` の ODBC の kind を、まだないとして拒否します。テスト `java_refuses_openesql_through_odbc_bcj1764777205979`）。`CONNECT` のあとのこれらの文は、ドライバーが実行する前に拒否します（テスト `not_done_through_odbc_yet_hrdbrhsqlo0b`）。
  - 点 `USQ087`：複数のセットのうち 1 つでのドライバーのエラー（それより前のセットは実行済み）。OpenESQL はホスト テーブルを配列としてバインドするので（`PARAMARRAY`、既定、HRDBRHSQLO0V）、残りのセットを実行するかはドライバーが決め、そのときの SQLCODE と `SQLERRD(3)` を示すページはありません。どのレベルでも拒否します。
  - `DELETE` の `SQLERRD(3)` は「影響を受けた行数」です（Visual COBOL 12.0 の iaf1742952518103）。DELETE 自身のページは述べていないためです。
  - `FETCH NEXT`（表を取る唯一の `FETCH`）は次の行を 1 行ずつ、処理する要素の数だけ取得します。`SQLERRD(3)` はこの文が「実際に取得した行の数」で、それより前の `FETCH` 文の行は含みません。行がなければ 100 と `02000` で、表は元のままです。ドライバーが行の終わりとともに返す警告は読みません。それを示すはずの場合は点 `USQ089` と `USQ092` が拒否するので、プログラムからは見えません。
  - 点 `USQ089`：行を取得したが要素より少ないもの。行の終わりによるものも、何行か取得した後のドライバーのエラーによるものも含みます。どのレベルでも、表が何かを受け取る前に拒否します。
  - `USING` にテーブルを持つ、準備済みの `INSERT`、`UPDATE`、`DELETE` の `EXECUTE` は、テーブルの要素の組ごとに 1 回実行します。組の数はテーブルの要素数か、`FOR` が示す数、「処理されるホスト配列要素の最大数」です（EXECUTE、Visual COBOL 12.0 の xhp1742952515067、11.0 の HRDBRHESQL0G）。ホスト配列は一つの文で「CALL、EXECUTE、INSERT、または UPDATE の複数操作」を実行します（ホスト配列、11.0 の BKDBDBHOSTU002）。`SQLERRD(3)`、100、点 `USQ087` はプログラムに書いた文と同じです。組が一つで失敗したときはドライバーのエラーです。テスト `execute_with_host_tables_through_odbc_xhp1742952515067`。
  - ドライバーに尋ねる前に拒否するもの：結果セットを返す準備済みの文、または `INSERT`、`UPDATE`、`DELETE` 以外の準備済みの文の `EXECUTE` の `USING` にあるテーブル、ほかの文のホスト テーブル。`CALL` のものは下にあります。
- `CALL`（Visual COBOL 12.0 の iaq1742951816041）と `EXECSP`（gmc1742952483983）は、ODBC のエスケープ シーケンス `{? = call name(...)}` としてドライバーに渡します。PostgreSQL には SQL として渡します。テスト `calls_through_odbc_iaq1742951816041`、`calls_of_stored_procedures_iaq1742951816041_gmc1742952483983`。
  - PostgreSQL では、プロシージャは `CALL name(...)` で、戻ってくるだけのパラメーターは NULL です。関数は `SELECT * FROM name(...)` です。psqlODBC はエスケープ シーケンスを関数の呼び出しとしてだけ扱い、プロシージャは 42809 で失敗します。名前がプロシージャのものかどうかとそのパラメーターは、呼び出しのたびに `pg_proc` で調べます。
  - パラメーターの数と名前で呼び出しに合うルーチンが 1 つだけのとき、数値はそのパラメーターの型にキャストします。PostgreSQL は `numeric` に対して `INTEGER` のルーチンを見つけないためです（42883）。小数のある値は PostgreSQL が丸め、`INTEGER` では 2.5 が 3 になります。どのパラメーターが戻ってくるかは呼び出しとルーチンで同じでなければならず、違えば呼び出しの前に拒否します（下記）。テスト `numbers_for_routines_of_postgresql_through_odbc_iaq1742951816041`、`calls_and_routines_of_postgresql_iaq1742951816041`。
  - 合うルーチン（プロシージャも関数も同じ扱い）が複数あるときは、PostgreSQL が型によって選ぶものを呼び出します（そのドキュメントの 10.3「Function Type Resolution」）。戻ってくるパラメーターは呼び出しの前にそのルーチンと比べるので、`CALL P(:X, :Y OUT)` が `INOUT` の最初のパラメーターの値を `Y` に入れることはありません。テスト `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`、`routines_which_postgresql_chooses_iaq1742951816041_uie1742952528511`。
- 同じ名前のルーチンがほかにもあれば（パラメーターの数が違うものも含む）、値を呼び出すルーチンの型にキャストします。そのため、ほかのルーチンは動きません。パラメーターがそのままでは受け取らない値はキャストしません。`P(INTEGER)` への `CALL P(4.5)` は PostgreSQL のエラー 42883 のままです。テスト `routines_not_known_before_the_call_through_odbc_iaq1742951816041`。
- 数値の型は、ページがそのホスト変数に挙げている型です。`COMP`、`COMP-5`、`BINARY` の `PIC S9(4)` は `SMALLINT`（jaa1742952539433）、同じく `PIC S9(9)` は `INTEGER`（kpz1742952539497）、`PIC S9(18) COMP-5` は `BIGINT` です（ocn1742952539566。最初の 2 つと `COMP-3` は uie1742952528511 にもあります）。`COMP-X` と `PIC X(n) COMP-5` は、2、4、8 バイトのものがこれらと同じです。`PIC S9(7) COMP-5` はページにありません。`INTEGER` とするのは「a 4-byte integer」からのここでの結論で、2、4、8 バイトのほかの PICTURE（`IBMCOMP` があるときの `PIC S9(6) COMP-5` など）も同じです。そのため、`P(INTEGER)` と `P(NUMERIC)` があれば、`PIC S9(9) COMP-5` は前者を、`PIC S9(9) COMP-3` は後者を見つけます。テスト `integers_for_routines_of_postgresql_through_odbc_uie1742952528511_jaa1742952539433_kpz1742952539497_ocn1742952539566`。
- ほかの数値は、ドライバーが送るとおり `numeric` です。これらのページにない `PIC S9(18) COMP`、ページが `BIGINT` と `DECIMAL` の両方に挙げている `PIC S9(18) COMP-3`、1、3、5、6、7 バイトの数値（`IBMCOMP` がないときの `PIC S9(6) COMP-5` など）も同じです。整数型ではルーチンが決まらないときも `numeric` とするので、`P(NUMERIC)` と `P(INTEGER)` があれば、`PIC S9(4) COMP-5` は前者を見つけます。それを受け取るルーチンがないときだけ、小数のない数値を桁数に合う整数型とします。`P(INTEGER)` と `P(TEXT)` があれば、`PIC S9(9) COMP-3` は前者を見つけます。`PIC S9(4)` は `P(INTEGER)` と `P(BIGINT)` のどちらも見つけません。`SMALLINT` にはどちらも同じ程度に合うためです。
- 呼び出しの前に選択が分からないとき（パラメーターが式、`anyelement` のような疑似型、2 つのスキーマにある同じ型のルーチン、テキストのパラメーターへのバイト）は PostgreSQL が選び、行の列名からルーチンを判断します。列名はパラメーターの名前で、結果の列は関数の名前です。psqlODBC は、文を準備した後（SQLPrepare、SQLDescribeCol）、ルーチンが動く前に列名を返します。テスト `routines_not_known_before_the_call_through_odbc_iaq1742951816041`。型で決まらないときは、`VARIADIC` のない唯一のルーチンを呼び出します。ただし、パラメーターが式のときを除きます。どのルーチンも呼び出しと一致しなければ、呼び出しの前に拒否します。複数のルーチンの 1 つが、送る値を受け取っても `OUT` に当たるものを持たないときも同じです（名前のルーチンが 1 つだけなら、その結果や `TABLE` の列が `OUT` に入ります）。列名が一致しないルーチンを示すとき、またはどれかを示さないときも、呼び出しの前に拒否します。
- PostgreSQL がルーチンを見つけなければ、そのエラーが文のエラーになります。式の中の数値も同じで、`F(INTEGER)` への `F(:H)` は 42883 です。
  - `VARIADIC` は 1 つ以上の値を、位置だけで受け取ります。既定値があれば省略できます。`pg_temp.名前` はセッションのルーチンです。`void` を返す関数は結果セットを返さないので、カーソルは要りません。テスト `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`。
  - `OUT` と `INOUT` は、`CALL` のページの例のように、互いの代わりに書けます。`OUT` ではプロシージャは NULL を受け取ります。データベースで `OUT` のパラメーターには、呼び出しが `INOUT` でも NULL を送ります。PostgreSQL はその値をプロシージャに渡さないため（「CALL」）、`PIC X` の空白が `DATE` である必要はありません。戻ってくるパラメーターに `IN` やリテラルを書くか方向を書かないと拒否し、戻ってこないパラメーターに `OUT` や `INOUT` を書いても拒否します。カーソルは `INOUT` パラメーターを送るだけにでき、その行が結果セットになります。`EXECSP` の `OUT` と `OUTPUT`（gmc1742952483983）は `CALL` のものと同じで、`INOUT` パラメーターにも使えます。ページは両方の文に同じ方向の語を挙げています（Net Express 5.1 の `dbesql.htm`、Enterprise Developer 2.2 Update 2 の BKDBDBESQL）。テスト `directions_of_parameters_of_postgresql_through_odbc_iaq1742951816041_gmc1742952483983`。
  - 戻ってくる値は PostgreSQL が返す行から、プロシージャがパラメーターを宣言した順か、パラメーターの名前で取ります。行の列が受け取るホスト変数と 1 対 1 でなければ拒否します。行を見なければ分からないときは、呼び出しの後です。結果と戻ってくるパラメーターが両方あるときは、PostgreSQL の関数が両方を持つことはないため、呼び出しの前に拒否します。テスト `calls_of_postgresql_through_odbc_iaq1742951816041`、`calls_for_postgresql_iaq1742951816041`。
  - パラメーターは、送るもの（`IN`、`INPUT`、または語なし）、戻るもの（`OUT`、`OUTPUT`）、その両方（`INOUT`）です。戻るだけのものと結果は、呼び出しの前に読みません。NULL は標識変数で受け取り、なければ拒否します。
  - リテラルは書いたとおりに送ります。名前で渡すパラメーターは PostgreSQL では `name => ?` で、確かめていないほかのサーバーでは拒否します。`WITH RECOMPILE` は無視します。
  - 拒否するもの：省いたパラメーター、リテラルのあとの方向、パラメーターとしての `DECLARE CURSOR`、名前がホスト変数にあるプロシージャ、および ODBC でパラメーターの後ろにテキストがあるもの（`CALL P (1) FOO`、`CALL P WITH FOO`、`EXECSP P (:N) FOO`）：`CALL with something after its parameters` または `EXECSP with something after its parameters`。
  - **影響を受けるプログラム**：ODBC で `CALL P WITH FOO` や `EXECSP P (:N) FOO` を使う OpenESQL のプログラムです。古い版では動き、ドライバーが `{call P WITH FOO()}` や `{call P((?) FOO)}` を受け取ってその SQLCODE エラーを出しました。今はドライバーの前に `not supported with a database through ODBC yet: CALL with something after its parameters (iaq1742951816041 of Visual COBOL 12.0)` または `not supported with a database through ODBC yet: EXECSP with something after its parameters (gmc1742952483983 of Visual COBOL 12.0)` で止まります。語を直すか省いてください。ODBC ではなく入力の記述の答えで実行するときは、文はこれまでどおりテキストとして送られます（OES-102）。
  - ホスト テーブルがあると、要素の組ごとに 1 回、`FOR` が示す数だけ呼び出します（yiw1742952217328）。複数の組の 1 つでのエラーは点 `USQ087` です。テスト `calls_with_host_tables_through_odbc_yiw1742952217328`。
- ストアド プロシージャの結果セットには、その呼び出しのカーソルが要ります。「forward only read only」です（yiw1742952217328）。テスト `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`。
  - `GET NEXT RESULT SET` は次の結果セットを使えるようにします。複数の問い合わせのカーソルでも同じです。次がなければ 100 と `02000` です（qez1742952484255）。その間にある文の行数は結果セットではないので、読み飛ばします。開いていないカーソルに対しては拒否します。
  - 結果と戻ってくるパラメーターは、`OPEN` ではなく `CLOSE` が与えます（OPEN、11.0 の HRDBRHESQL0L）。
- PostgreSQL では呼び出しが返す行がそれで、`FETCH` でも読めます。関数がちょうど 1 行を返さないときは点 `USQ114` で、`CLOSE` で拒否します。行の列がホスト変数と合わないときは、それを理由に拒否します。テスト `close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`。
- `AUTOCOMMIT` があると、この `CLOSE` はどのカーソルの `CLOSE` とも同じく拒否します。`OPEN` の後のコミットがカーソルを閉じたかもしれないためです。テスト `changes_of_procedures_through_odbc_hrdbrhsqlo06`。
  - カーソルのない `CALL` への結果セットは点 `USQ112` です。PostgreSQL では、結果のホスト変数なしで関数（`void` を返すものを除く）を呼び出したときと、ホスト変数があっても関数がちょうど 1 行を返さないときも同じです。
  - プロシージャが動いたあとの拒否は、その変更がどうなるかを述べます。`AUTOCOMMIT` があれば、「each SQL statement is treated as a separate transaction」（HRDBRHSQLO06）なので残り、なければロールバックします。呼び出しのために `AUTOCOMMIT` を切ることはないので、自分でコミットする PostgreSQL のプロシージャも動きます。テスト `changes_of_procedures_through_odbc_hrdbrhsqlo06`。
  - 戻ってくる日付、時刻、タイムスタンプは、列のものと同じく `DATE`、`TIME`、`TSTAMPSEP` に従って `PIC X` のホスト変数に入ります（GUID-E8BBD698）。ほかのホスト変数や、長さの足りないホスト変数では、呼び出しの後に拒否します。テスト `dates_from_routines_through_odbc_guid_e8bbd698_iaq1742951816041`。
  - 戻ってくるバイナリ値はバイナリ列として扱います。レベル 49 の 2 項目からなる集団項目と `VARBINARY` はそのバイトを受け取り、`PICXBINARY` のない `PIC X` は点 `USQ033` です。PostgreSQL では、型はそれが返す行から分かります。ほかのサーバーでは `SQLDescribeParam` から分かります。型が分からないときは、ドライバーがバイトを 16 進数字で返すかもしれないので、値が戻る `PIC X` またはレベル 49 のパラメーターを、プロシージャの実行前に拒否します。`kind = "mysql"` は、ドライバーを確かめていないので、いつも拒否します。テスト `binary_parameters_through_odbc_tvg1742952540748_guid_4c913416`。
  - `FORWARD` 以外のスクロール オプション、読み取り専用以外の同時実行制御、または感度を持つ、呼び出しのカーソルは拒否します。
  - `OPEN` の `USING` にあるホスト テーブルは点 `USQ090` で、プログラムを中間表現にするとき、どのレベルでも拒否します。データベースがあってもなくても同じです。ホスト配列のページは `OPEN` を挙げておらず、`OPEN` には `FOR` がありません（12.0 の xth1742952515813）。テスト `host_tables_in_open_of_open_esql_usq090`。
- `SELECT INTO`：1 行。行がなければ 100、2 行以上なら最初の行を残し、上記の `CHECKSINGLETON` の規則に従います（HRDBRHSQLO0B）。ホスト変数に入るのは最初の行だけで、2 行目はまだ行があることを示すだけです。`CHECKSINGLETON` か `ANSI92ENTRY` では単一行の `SELECT INTO` の 2 行以上を拒否します。そのときホスト変数が何を受け取るかをページが述べていないためです。テスト `select_into_and_cursors_through_odbc_hrdbrhsqlo0b`、`not_done_through_odbc_yet_hrdbrhsqlo0b`。
- 問い合わせの `DECLARE CURSOR`、`OPEN`、`FETCH`（1 行）、`CLOSE`。最後の行の後の `FETCH` は 100 です（HRDBRHESQL0I）。
  - 開いているカーソルの `OPEN` がエラーになる場合（`ANSI92ENTRY` か `CHECKDUPCURSOR` があるとき、上記参照）は、データベースが問い合わせを実行する前にそのエラーを返します。テスト `open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`。
  - `OPEN` は問い合わせを実行する前に、カーソルの型、同時実行制御、感知性をドライバーに求め、COBOL カーソルの名前をそのカーソル名にします。テスト `scrollable_cursors_through_odbc_wyi1742952484157`、`cursors_through_odbc_by_behavior_hrdbrhsqlo08`。
- 型は `DECLARE CURSOR` のスクロール オプション（`KEYSET`、`DYNAMIC`、`STATIC`、`FORWARD`）で、ODBC の同じ名前のカーソル型です（DECLARE CURSOR、Visual COBOL 12.0 の vrs1742952484075）。
- それがなければ `BEHAVIOR` が決めます。更新可能なカーソルは `UPD_CURSOR`（既定は `KEYSET`、SQL Server では `DYNAMIC`）、読み取り専用のカーソルは `RO_CURSOR`（既定は `FORWARD`）です（HRDBRHSQLO08、BKDBDBESQL08F004、BKDBDBESQL08F006："standard ODBC types"）。`kind = "sqlserver"` で `RO_CURSOR` のない読み取り専用カーソルは拒否します。既定値は "FORWARD or IC_FH" で（HRDBRHSQLO08）、MARS のある接続では `IC_FH` が `FORWARD` になりますが（BKDBDBESQL08F004）、接続が MARS を持つかは入力の記述にないためです。
- 準備した文のカーソル（`DECLARE C CURSOR FOR S1`）は、`OPEN` のときに `PREPARE` のテキストから更新可能かを決めます。規則は静的な `DECLARE CURSOR` の問い合わせと同じで、その中の `FOR UPDATE` は `UPD_CURSOR`、`UPD_CONCURRENCY` とともに静的なカーソルと同じように振る舞います。テスト `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`。
- 同時実行制御は `DECLARE CURSOR` のもの、なければ更新可能なカーソルでは `UPD_CONCURRENCY`（既定は `LOCK`、BKDBDBESQL08F005）です。`LOCK` は `SQL_CONCUR_LOCK`、`OPTCC` は `SQL_CONCUR_ROWVER`、`OPTCCVAL` は `SQL_CONCUR_VALUES` です。`OPTIMISTIC` は "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver" で、そのカーソル型でドライバーが持つものです。読み取り専用のカーソルは `SQL_CONCUR_READ_ONLY` のままです。
- `SENSITIVE` と `INSENSITIVE` は `SQL_ATTR_CURSOR_SENSITIVITY` です。
- スクロールするカーソルの `FETCH NEXT`、`PRIOR`、`FIRST`、`LAST` は `SQLFetchScroll` でその位置へ行きます。そこに行がなければ "SQLCODE is set to 100 and SQLSTATE is set to 02000" です（FETCH、12.0 の wyi1742952484157、11.0 の HRDBRHESQL0I）。
- これらのどれかを受け付けない、または別の値にする（`01S02`）ドライバーは、問い合わせを実行する前に拒否します。そのとき OpenESQL が何をするかをページが述べないためです。psqlODBC は `STATIC`、`KEYSET` と同時実行制御 `OPTCC` を受け付けます。`DYNAMIC` には別の型を、`LOCK` と `OPTCCVAL` には別の同時実行制御を返し、感知性は受け付けません（`HYC00`）。そのため PostgreSQL では、既定の `LOCK` の `FOR UPDATE` カーソルを拒否します。各属性は設定した後に読み戻し、ドライバーが設定どおりに保たないものも拒否します（単体テスト `attributes_read_back_through_odbc_vrs1742952484075`）。問い合わせ実行時のドライバーの警告は `OPEN` の警告です。psqlODBC は `KEYSET` または `FORWARD` と `OPTCC` に `01S02`（"cursor updatability changed"）を返すので、`OPEN` は SQLCODE 1 です。テスト `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`。
- ドライバーが選択肢を複数持つときの `SCROLL` と `OPTIMISTIC`（psqlODBC には `KEYSET` と `STATIC` があります）は点 `USQ079` です。OpenESQL がどれを選ぶかをどのページも述べないためです。既定では問い合わせの実行前にカーソルを拒否します。`unguaranteed` では、この点の警告を付けて、`KEYSET`、`STATIC`、`DYNAMIC` のうちドライバーが持つ最初のもの、`OPTCC` を `OPTCCVAL` より先に取ります。テスト `scrollable_cursors_through_odbc_wyi1742952484157`、`scroll_and_optimistic_options_through_odbc_vrs1742952484075`。
- 同じく問い合わせの実行前に拒否するもの：ドライバーが選択肢を一つも持たないときの `SCROLL` と `OPTIMISTIC`。`BEHAVIOR=UNOPTIMIZED` がスクロールさせるカーソル。型がドライバーの `DYNAMIC` の有無で決まるためです（HRDBRHESQL0Y）。スクロール オプションのない `DECLARE CURSOR` の `READ ONLY` 以外の同時実行制御。そのとき `UPD_CURSOR` が型を決めるかをどのページも述べないためです。SQL Server のものである `FASTFORWARD`、`RO_CURSOR=FF`、`IC_FH`。この 4 つ以外の `FETCH`（FETCH のページにありません）。
- 開いたカーソルは開いた接続に残ります。`FETCH` は "automatically switches to the connection associated with the DECLARE CURSOR statement if different than the current connection, but only for the duration of the statement" で（wyi1742952484157）、`CLOSE` はその接続の ODBC の文を閉じます。
  - 位置付け `UPDATE`、`DELETE`（あるカーソルの `WHERE CURRENT OF`）は書いたとおりにドライバーへ渡し、その文の間だけカーソルの接続で実行します（Visual COBOL 12.0 の UPDATE (Positioned) bmh1742952517431、DELETE (Positioned) fut1742952514698）。テスト `positioned_update_through_odbc_bmh1742952517431`。リテラルの中の `CURRENT OF` は文を位置付けにしません。
- OpenESQL は "sets ODBC cursor names to be the same as COBOL cursor names to facilitate positioned update and delete" です（同じページ）。`CURSORCASE` では書いた名前、既定の `NOCURSORCASE` では大文字で書いた名前です。
- ドライバーが受け付けるかはドライバーの問題で（"Not all drivers provide support for positioned update"）、そのエラーが文のエラーです。psqlODBC は接続文字列に `UseDeclareFetch` があるときだけ実行します。そのとき PostgreSQL は引用符のない名前を小文字にするので、`WHERE CURRENT OF C1` は `34000` で、`CURSORCASE` の `c1` は動きます。
- ドライバーが実行する前に拒否するもの：開いていないカーソル（ページがその SQLCODE を示さないため）。`NOCURSORCASE` で小文字で書いたカーソル（その ODBC カーソル名が書いた名前か大文字かをどのページも述べないため）。
- 動的 SQL の位置付け文は、実行するときに、書いたとおりに現在の接続へ渡します。`PREPARE` は `OPEN` の前でもよく、`FETCH` のたびの `EXECUTE` がその行を変更します。ドライバーは名前でカーソルを見つけます。動的 SQL で接続がカーソルの接続に切り替わると述べるページはないので、先に `SET CONNECTION` で設定してください。その接続で開いていないカーソルはドライバーのエラーで、SQLCODE は -10000、PostgreSQL では `34000`、`COMMIT` のあとは `24000` です。ほかのサーバーのドライバーは `COMMIT` のあとでも文を受け付けることがあります。静的な文と同じく、psqlODBC がカーソルを見つけるのは、接続文字列に `UseDeclareFetch` があり、`CURSORCASE` を使い、名前が小文字のときだけです。どれかが欠けるとやはり `34000` です。`USING` のホスト テーブルは拒否します："You cannot use host arrays with positioned update"。テスト `positioned_in_dynamic_sql_through_odbc_bmh1742952517431_fut1742952514698`。
- SQLCODE と SQLSTATE は上記のとおりドライバーの診断から得ます。`01` は 1、ほかのクラスは -10000、`IM` は拒否します（テスト `sqlcode_of_sqlstate_fne1742952527671`）。メッセージは `SQLERRMC` と `MFSQLMESSAGETEXT` に入ります。
  - エラーは -10000 で、"The first error message returned by the ODBC call SQLError" が付きます（hqm1742952528237）。最初のエラーのレコードがメッセージと SQLSTATE を与え、その前の警告は飛ばします。エラーのないレコードは拒否します。テスト `first_error_message_of_sqlerror_hqm1742952528237`。
  - 診断レコードのないエラーは -10000、"Unable to retrieve ODBC error" で、SQLSTATE はありません。
  - `SELECT INTO` の警告は 1 とその SQLSTATE で、行はホスト変数に入ります。psqlODBC は関数が上げた警告を `01000` として返します。テスト `warnings_of_select_into_through_odbc_fne1742952527671`。
- ホスト変数はテキストとしてドライバーへ渡し、NULL は標識変数によります。`COMP-1` は `SQL_REAL`、`COMP-2` は `SQL_DOUBLE`、`SQL TYPE BINARY(n)` は全バイトの `SQL_BINARY` として、そのまま渡します（Visual COBOL 12.0 の uie1742952528511、11.0 の GUID-54084BF1：「OpenESQL はデータ変換を行いません」）。テスト `floating_point_through_odbc_uie1742952528511`、`binary_columns_through_odbc_guid_54084bf1`。
  - メインフレームの 16 進形式の `COMP-1` と `COMP-2`（IBM の規則で、Micro Focus の規則がないとき）は、その値に最も近い double として `SQL_DOUBLE` で渡します。`COMP-1` の 0.1 は 0.10000002384185791015625 です。テスト `hexadecimal_floating_point_through_odbc_uie1742952528511`。
  - `SQL TYPE VARBINARY(n)`（`S9(4) COMP-5` のレベル 49 の長さとレベル 49 の値、GUID-B5BE97B5）は `SQL_VARBINARY`、`SQL TYPE LONG-VARBINARY(n)`（`S9(9) COMP-5` の長さ、GUID-03F56450）は `SQL_LONGVARBINARY` として、長さが数えるバイトを渡します。受け取るときは列のバイトを変換せずに入れ、長さを設定し、値の残りを x"00" で埋めます。それより長い列は値の長さに切り詰め、`SQLWARN1` と SQLSTATE 01004 を設定します。入力の記述にある長い回答はエラーです（12.0 の tvg1742952540748：「OpenESQL does not perform data conversion」、大きいフィールドは「padded with null (x"00") bytes」）。テスト `varbinary_host_variables_of_open_esql_tvg1742952540748`（データベースなし）と `varbinary_through_odbc_tvg1742952540748`。
  - `BINARY`、`VARBINARY`、`LONG-VARBINARY` のバイトは、ソースが Shift_JIS でもそのまま送ります。標識が NULL なら長さは読みません。テスト `binary_host_variables_by_their_bytes_tkm1742952540666_tvg1742952540748`。
  - レベル 49 の 2 項目からなる集団項目は tvg1742952540748 の 3 つ目の形で、`VARBINARY` と同じようにバイナリ列を受け取ります。文字の列には `VARCHAR` として、バイナリ列には `SQL_VARBINARY` として送ります。ページは動的 SQL と `ALLOWNULLCHAR` をバイナリ列にデータを入れる方法として挙げているので、`EXECUTE` と `OPEN` の `USING` と、`ALLOWNULLCHAR` があるときにそうします。ほかの静的な文では、バイナリ列と、テキストでないバイトは点 `USQ110` です。
- 型は `SQLDescribeParam` から分かります。PostgreSQL では、バイトが ASCII でないか逆斜線を含むときだけ尋ねます。ほかのバイトはどちらでも同じだからです。
- 型が分からないとき、`ALLOWNULLCHAR` のない静的な文はテキストを `VARCHAR` として送ります（xmk1742952487196）。`kind = "mysql"` は、ドライバーを確かめていないので、いつもそうです。
- 動的 SQL と `ALLOWNULLCHAR` のあるときは、ASCII でないバイトと逆斜線を含むバイトは点 `USQ113` です。既定では拒否し、`unguaranteed` では `VARCHAR` として送ります。ほかのテキストは `VARCHAR` として送ります。PostgreSQL 以外のサーバーのバイナリ列がそれをどう扱うかは確かめていません。テスト `level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`。
- ソースのエンコーディングが UTF-8 でないとき（Shift_JIS など）、ASCII でないバイトはバイナリ列にはそのまま送ります。文字の列に送るときは、クライアントのコードページが分からないため拒否します。テスト `level_49_group_through_odbc_tvg1742952540748`。
- 尋ねたときに PostgreSQL が文そのものについて返すエラー（存在しない表の 42P01 など）は、その文のエラーです。プログラムは SQLCODE -10000 とその SQLSTATE を受け取り、`WHENEVER SQLERROR` が働きます。42P18 は PostgreSQL が型を決められないとき（`:VX IS NULL`）のもので、型が分からないことだけを示します。ほかのサーバーでは、接続の切断（クラス 08）、存在しない表（42S02）、存在しない列（42S22）だけを文のエラーとします。これには単体テスト `errors_of_a_statement_which_is_described_hqm1742952528237` だけがあります。テスト `errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237`。
- テスト `level_49_text_into_binary_columns_through_odbc_tvg1742952540748`、 `level_49_group_gets_a_binary_column_tvg1742952540748`、`level_49_group_through_odbc_tvg1742952540748`。
  - `VARBINARY` と `LONG-VARBINARY` の宣言は、OpenESQL を使うときと、方言 MF でプリコンパイラの指定がないときに OpenESQL の項目を作ります。ほかでは Db2 の項目を作ります（SC27-8845-02、Table 61）。`SQL TYPE IS ROWID` は「Valid for DB2 ECM but only for DB2 for z/OS servers」（rno1742952542912、eqd1742952542107）なので拒否します。テスト `sql_types_by_precompiler_guid_03f56450_guid_b5be97b5_rno1742952542912`、`rowid_of_db2_ecm_rno1742952542912_eqd1742952542107`。
  - `PIC X` のホスト変数は `PICXBINDING` のとおりに送ります（Visual COBOL 12.0 の ski1742952487030、11.0 の GUID-B62C5427）。`DEFAULT` は末尾の空白を除き、空白だけのものには空白 1 つを、固定長データ（`SQL_CHAR`）として送ります。`PAD` と `FIXED` は空白を残し、固定長データとして送ります。`TRIM` と `VARIABLE` は `DEFAULT` と同じで、可変長データ（`SQL_VARCHAR`）として送ります。`TRIMALL` は空白だけのものに空の文字列を送ります。テスト `picxbinding_through_odbc_ski1742952487030`。`DETECTDATE` が変換した日付、時刻、タイムスタンプは、`PAD` と `FIXED` ではホスト変数の長さまで空白で埋め、ほかの値では末尾に空白を付けません。テスト `detectdate_server_through_odbc_xcz1742952523748`。
  - SQL Server では、`DEFAULT` は SBCS ロケールで固定長データ、DBCS ロケールで可変長データを送ります。記述はロケールを示さないので、`DEFAULT` で `kind = "sqlserver"` のときの `PIC X` ホスト変数は拒否します。
  - 開いていないカーソル、または `COMMIT` や `ROLLBACK` が閉じたカーソルの `CLOSE` は拒否します。ページにその SQLCODE がないためです。`ANSI92ENTRY` がないときの `FETCH` も同じです。
  - `SQLGetData` のバッファーより長い値は分けて読みます。ドライバーが長さを `SQL_NO_TOTAL` とするときも同じで、ほかの負の長さは拒否します（テスト `lengths_of_sqlgetdata_with_sql_no_total`）。バイナリ列と、`COMP-1`、`COMP-2` に入る浮動小数点の列（下記）を除き、列はテキスト（`SQL_C_CHAR`）で戻り、数値はその数字、日付・時刻・タイムスタンプは日時として、[日付と時刻](#日付と時刻) が `PIC X` に入れます。タイムスタンプはドライバーが与える 1〜9 桁の秒の小数部を持ちます。これらは答えの同じ値と同じようにホスト変数に入り、標識変数と NULL も同じです（テスト `nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13`）。`PIC X` のホスト変数より長い日付、時刻、タイムスタンプは拒否します。ホスト変数に収まらない数値と、`FETCH` 以外での標識変数のないホスト変数への NULL も拒否します（[カーソルのエラー、NULL、EXECUTE IMMEDIATE](#カーソルのエラーnullexecute-immediate)）。`PIC X` のような数値でないホスト変数への数値は、列のものもルーチンのものも拒否します。ページにあるのは数値に対する数値のホスト変数だけで（uie1742952528511）、数値を文字としてどう書くかを述べたページはないためです（[調査記録](../../evidence/sql.md#openesql-numbers-into-characters)）。SQL で CAST を使えば文字になります。`NaN` はまだ拒否し、答えにない形の日付や時刻も同じです（テスト `cells_of_the_driver_hrdbrhesql13`）。psqlODBC は `infinity` を 9999-12-31 23:59:59 として返します。テスト `not_done_through_odbc_yet_hrdbrhsqlo0b`。
- 数値を `PIC X` に入れようとすると、`not supported: the number 5 which the database gives for QTY-TEXT, which is no numeric host variable, …` とその文を示してプログラムが止まります。数値のホスト変数で受け取るか、データベースにその形式で文字にさせてください。

  ```

## SELECT INTO ホスト テーブル

記述ファイルの答えを使う `SELECT INTO` ホスト テーブルの例です。

<!-- select-into-host-tables: cobol -->
```cobol
>>SOURCE FORMAT FREE
$SET SQL(GEN-SQLCA)
IDENTIFICATION DIVISION.
PROGRAM-ID. SELECTIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
77 SQLSTATE PIC X(5).
01 SQLCODE PIC S9(9) COMP-5.
01 NUMS.
   05 NUM PIC S9(4) COMP OCCURS 3.
PROCEDURE DIVISION.
    MOVE 0 TO NUM(1) NUM(2) NUM(3)
    EXEC SQL SELECT K INTO :NUM FROM T END-EXEC
    DISPLAY SQLCODE ' ' SQLSTATE ' ' '[' SQLWARN4 ']' ' ' SQLERRD(3)
            ' ' NUM(1) NUM(2) NUM(3)
    STOP RUN.
```
`T` に 4 行あるときは `+0000000001 21000 [W] +0000000003 +0001+0002+0003` と表示します。
<!-- select-into-host-tables: more -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2], [3], [4]]
```
2 行のときは既定では拒否され（`USQ086`）、`--unspecified USQ086=unguaranteed` で `+0000000000 00000 [ ] +0000000002 +0001+0002+0000` と表示します。
<!-- select-into-host-tables: fewer -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2]]
```
