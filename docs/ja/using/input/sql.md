# SQL

[English](../../../using/input/sql.md) · [简体中文](../../../zh/using/input/sql.md) · 日本語

この文書は英語版 [`docs/using/input/sql.md`](../../../using/input/sql.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

`[database]` がなければデータベースはなく、ここには文が何をするかを知るものもありません。`EXEC SQL` は、その文のテキストに対してファイルに書かれたものを受け取ります。`[database]` があれば、Pro\*COBOL の文は Oracle Database が実行します。[Pro\*COBOL のデータベース](databases.md#procobol-のデータベース) を参照してください。記述がなければ、`EXEC SQL` を持つプログラムは実行されません。

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` は、大文字と小文字、空白、行末を区別せずに、語ごとに比較されます。`...` は任意の語を表します。`OPEN C1` や `EXECUTE S1 ...` のようにプログラム中の文そのものでも、それが実行する文（カーソルの問い合わせ、または `PREPARE` や `EXECUTE IMMEDIATE` に与えたテキスト）でもかまいません。各エントリはファイル中の順に 1 回の実行に対応し、`repeat = true` の場合はそれ以降のすべての実行に対応します。

| 文 | 必要なもの |
| --- | --- |
| `SELECT ... INTO`、`VALUES ... INTO`、`SET :A = ...` | 1 行の `rows`、または「見つからない」場合は行なしの `rows` |
| `OPEN` | `rows`。`FETCH` 文が順に 1 行ずつ受け取ります |
| `FETCH`、`CLOSE` | カーソルが開いていれば何も要りません。ただし専用のエントリを持つこともできます |
| `DESCRIBE`、`PREPARE ... INTO` | `columns`。後述を参照してください |
| ホスト変数付きの `CALL` | `sqlcode` と、それが変更するホスト変数を書いた `sets`：`sets = { WS-RATE = 1.08 }` |
| `USING` にホスト変数、記述子または SQLDA がある、Pro*COBOL の PREPARE した `CALL` | `CALL` と同じ：`statement = "CALL P(:A)"`、つまり `PREPARE` のテキスト。記述子か SQLDA では `sets` を書かない。`USING` にホスト表があり専用の回答がないときは `other-sql` の結果になり、表は元のまま：[PREPARE した CALL](databases.md#procobol-prepared-call) |
| Pro*COBOL の `EXECUTE BEGIN ... END;`（PL/SQL ブロック） | `CALL` と同じ：`statement = "EXECUTE BEGIN ..."`。さらに `opens` で、開くカーソル変数の行を示します。後述を参照 |
| Pro*COBOL の `CALL ... INTO` | `CALL` と同じで、さらに戻り値を 1 行の `rows` で与えます。行なしでもかまいません |
| Pro*COBOL の `RETURNING ... INTO` 付きの `INSERT`、`UPDATE`、`DELETE` | `SELECT ... INTO` と同じ：1 行の `rows`、または「見つからない」場合は行なしの `rows` |
| その他 | `sqlcode`。エントリがなければ `other-sql` の指定に従います |

Pro\*COBOL では、答えがエラーの `PREPARE` の後、その文の `EXECUTE`、`DESCRIBE`、`OPEN` は -1003、"no statement parsed" になります。[データベースを使うとき](databases.md#prepare)と同じで、エントリは要りません。ほかのプリコンパイラでは拒否します。

`rows` がある場合、`sqlcode` を書かなければ 0 です。1 行は各ホスト変数に対する値を持ち、構造の場合はその中の各データ項目に対する値を持ちます。表は各出現に 1 行ずつ受け取ります。`{ null = true }` には標識変数が必要で、ホスト変数は元の値のままです。ホスト変数に[添字は付きません](openesql.md#添字の付いたホスト変数)。Pro*COBOL のホスト表では、`rows` と負の `sqlcode` の両方があれば行の途中のエラーです。その前の行が入り、`SQLERRD(3)` がそれを数えます（10.2, 7-6, 8-8）。次のものも書けます：

- `sqlstate`：なければ、0 に対しては `00000`、「見つからない」に対しては `02000` です。それ以外の `SQLCODE` では、これがなく、かついずれかのプログラムが `SQLSTATE` を使う場合はエラーになります。その記憶域のどの名前も数えます。下にある条件名（レベル 88）や項目、それを含む集団、それを再定義する項目です。`INITIALIZE SQLCA` のように値を与えるだけのプログラムや、SQLCA 全体を転記するか渡すだけのプログラムには要りません。[SQLCA 全体](#sqlca-全体)を見てください。
- `row-count`：`SQLERRD(3)` 用です。`INSERT`、`UPDATE`、`DELETE`、`MERGE` の後について、同じ規則に従い、その記憶域のどの名前も数えます。
- `rowid`：Pro*COBOL で、その文が最後に挿入、更新、選択した行の ROWID です。`CALL "SQLROWIDGET"` がこれを返します（G 10.2, 4-27）。
- `parse-offset`：Pro*COBOL で、失敗した文の解析エラーのオフセットで、`SQLERRD(5)` に入ります。最初の文字が 0 です（G 19, 8.3.3.4, p. 8-7）。エラーの後にこれがなく、どれかのプログラムが `SQLERRD(5)` を参照するとエラーです。失敗しなかった文では 0 しか書けません。
- `message`：`SQLERRM` 用です。なければ空です。

エントリは、文が使うホスト変数の特定の値に対するものにでき、`OPEN` ではカーソルの問い合わせのホスト変数の値に対するものにもできます。同じテキストを持つほかのエントリは、ほかの値に対するものです：

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

`with` の中の名前は文中と同じように書きます。表の要素は `"NAMES(2)"`、構造の中のものは `"REC.ID"` です。文がそれを使わない場合はエラーになります。

`OPEN ... USING` では、`with` に書く名前はカーソルの問い合わせのホスト変数の名前です。`USING` の表は、その各要素について `NAME(1)` から `NAME(n)` までの値を与えます。`n` は `FOR :n OPEN` の数で、なければ最も小さい表のすべての要素です。答えは `FOR :n` を書いても書かなくてもかまいません。スカラーは要素 1 つの表で、最も小さい表が数を決めます（G 7-10、7-7）。`USING` にスカラーもあれば `NAME(1)` だけが与えられます。Pro*COBOL では問い合わせの `OPEN` に `FOR` はありません（[集団項目と FOR](#procobol-groups-and-for)）。`VALUES` に表とスカラーがある INSERT も同じで、Pro*COBOL は表の最初の要素だけについて実行し、警告を出します（G 7-10）。Cobaltite もそうします。

## 複数の行と、次でない行

`PRIOR`、`FIRST`、`LAST`、`CURRENT`、`BEFORE`、`AFTER`、`ABSOLUTE`、`RELATIVE` 付きの `FETCH` には、`SCROLL` 付きのカーソルが必要です。Pro\*COBOL のスクロール可能カーソルは、応答でもデータベースでも OCI に従います（下の「Pro\*COBOL のデータベース」）。それ以外では、両端を越える `FETCH` の後の位置は、Db2 の SQL Reference に従います。SQL Reference は、最後の行の後の `NEXT` と最初の行の前の `PRIOR` について 2 通りのことを述べているので、その違いが問題になる `FETCH` には、その場合専用のエントリが必要です。

`INTO` も `USING` もない Pro\*COBOL の `FETCH` は、カーソルに行があってもなくても、プログラムの実行前に拒否します："the INTO clause and list of output host variables are part of the FETCH statement"（Pro\*COBOL Programmer's Guide 19c、5-11、E-37）。メッセージには "as it has no INTO or USING, which tell where the row goes" とあります。`FETCH C--R INTO :N` のように、同じ行でその前に `--` があると、それらはコメントになります。カーソルの名前を変えてください（`two_hyphens_inside_the_name_of_a_cursor_2_2_6`）。

| | Db2：`FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle と HiRDB：表を使う `FETCH C INTO ...` |
| --- | --- | --- |
| 行数 | `FOR` の指定どおり。なければ直前の行セットと同じ数 | 最も短い表の出現数、または `FOR :N FETCH` の指定どおり |
| 残りがそれより少ない場合 | 残りの行を表に入れ、「見つからない」になります | 同じです |
| `SQLERRD(3)` | この `FETCH` の行数 | これまでのカーソルの全行数 |

決めるのは文の形式であり、`--sql` ではありません。行セットにはカーソルに `WITH ROWSET POSITIONING` が必要です。`PRIOR ROWSET` は、その前の行が足りない場合 `SQLCODE` 20237 を返します。

最後の行の後と `FETCH LAST` の後、Db2 は `INSENSITIVE` または `SENSITIVE STATIC` のカーソルが持つ行数を `SQLERRD(1)` と `SQLERRD(2)` で知らせます。ここでその数を設定するのは `SQLERRD(2)` だけです。そのときに `SQLERRD(1)` を参照するプログラムは停止させます。SQL Reference はそこにも行数が入ると述べていますが、ほかの文書は両者で一つのダブルワードだとしているからです。Db2 がそこで行数を知らせるかどうかが明らかでないときに、どちらかを参照する場合も停止させます：

- 最後の行で終わる、それ以外の `FETCH` の後。
- `INSENSITIVE` でも `SENSITIVE STATIC` でもないカーソル。これは Db2 次第です。
- 専用のエントリを持つ `FETCH` の後。

表を使う `SELECT ... INTO` は、行数が出現数より少ない場合、`sqlcode` が必要です。文書がそれを述べていないからです。表を使う `INSERT`、`UPDATE`、`DELETE`、`EXECUTE` は 1 回の実行であり、行数は、最も短い表の出現数、`FOR :N INSERT`、`FOR :N ROWS`（Db2）、`BY :N ROWS`（HiRDB の `EXECUTE`）の指定に従います。`INSERT ... VALUES` では、専用のエントリが `row-count` を持たなければ、その行数が `row-count` になります。`statement` では、文の前の `FOR :N` を省略できます。

## SQLCA 全体

SQLCA 全体を転記するプログラム（`MOVE SQLCA TO SAVED`）や、ほかのプログラムに渡すプログラム（`CALL "ERR" USING SQLCA`）は、フィールドの値が不明になる文の後でも続行します。止まるのは、そのフィールドを参照するところです。

- `run`、コンパイルしたプログラム、Java のどれでも、そのフィールドのバイトに印が付きます。コピーの中でも、SQLCA を受け取ったプログラムの中でも同じです。それを参照するとプログラムは終わります："S-ROWS is used, but what is in it is not known, as it comes from ..."。そのような項目の `SET P TO ADDRESS OF` は参照になりません。古い版はそこで終わりました。
- SQLCA や ORACA の数値フィールドそのものの転記（`MOVE SQLERRD(5) TO WHERE-AT`）は参照ではありません。プログラムは、転記先の項目を参照するところで終わります。`STRING`、`UNSTRING`、`INSPECT` と、`TRIM`、`UPPER-CASE`、`LOWER-CASE`、`REVERSE` も、不明な文字をそのまま移します。参照になるのは、その文字を比較するか、数値にしなければならないときだけです。Java では、プログラムはこれらの文と関数のところで終わります。
- 動的な文のテキストにそのような文字があると、コンパイルしたプログラムはその文で終わります。`run` と Java は続行し、その文が何をしたかは不明になります。
- COMPUTE などの算術文が格納した結果は分かっている値です。ON SIZE ERROR になると項目は元のままなので、不明だった項目は不明のままです。
- 記憶域のどの名前でフィールドを使っても参照です。`DISPLAY SQLCA` や `IF SQLCA = ...` のように SQLCA をほかの形で使うことも参照です。`INITIALIZE SQLCA` と `LENGTH OF SQLCA` は参照ではありません。
- 画面の DISPLAY と ACCEPT、EXEC CICS、EXEC DLI、INVOKE、JSON、XML、メッセージの文は、読む項目に印のあるバイトがあるときだけプログラムを終わらせます。たとえば `EXEC CICS RETURN ... COMMAREA(SQLCA)` です。ほかの項目なら続行します。Java も INVOKE、JSON、XML では同じです。それ以外の文は翻訳しません。
- LINK と XCTL は、COMMAREA の印を、起動するプログラムに渡します。INVOKE では、メソッドが書き込むだけの引数も含めて、どの引数も分かっていなければなりません。先に値を入れてください。
- CICS のタスクが RETURN か GOBACK で終わるとき、START が残っていれば、CWA と、HOLD 付きの LOAD で読み込んだものに印のあるバイトがあってはなりません。次のタスクが、参照しない場合でも、そのコピーを受け取るからです。実行は "the CWA is used, but what is in it is not known, as it comes from ..." または "what LOAD loaded of TABLE1 is used, ..." で終わります。タスクが終わる前に、`MOVE 0 TO CWA-ROWS` のように、そこのフィールドに値を入れてください。
- 呼び出し元から SQLCA を受け取り（`PROCEDURE DIVISION USING SQLCA`）、SQL を実行するプログラムも、そのフィールドに印を付けます。呼び出し元は、独自の名前であっても、それを参照するところで止まります。

次のフィールドは値が不明になることがあります。

| SQL | フィールド | いつ |
| --- | --- | --- |
| すべて | `SQLSTATE` | エラーの後で、記述の応答に `sqlstate` がないとき |
| すべて | `SQLERRD(3)` | `INSERT`、`UPDATE`、`DELETE`、`MERGE` の後で、応答に `row-count` がないとき |
| Pro*COBOL | `SQLERRD(3)` | 標識変数のない NULL、つまり ORA-01405 の後（`USQ032`）と、ホスト表の SQL-02112 の後（`USQ035`） |
| Pro*COBOL | `SQLERRD(3)` | そのほかの失敗した文の後（`USQ118`）と、`CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT`、`EXPLAIN PLAN` の後（`USQ119`）：[エラーの後の SQLERRD(3)](#エラーの後の-sqlerrd3) |
| Pro*COBOL | `SQLERRMC`、`SQLERRML` | マニュアルがテキストを示さないリリースの ORA-01405 の後（`USQ017`） |
| Pro*COBOL | `SQLERRD(5)` | `USQ076` の各場合 |
| Pro*COBOL | `SQLSTATE`、`SQLWARN` | [ブロックがより長いテキストを返した](#ブロックが返すテキスト)後 |
| Pro*COBOL | `SQLWARN`、`SQLSTATE` | `USQ115` の場合。WHERE のない UPDATE と DELETE など（[警告](sqlca.md#警告と切り詰めたテキスト)） |
| ODBC 経由の OpenESQL | `SQLSTATE` | -19701 など、OpenESQL 自身のエラーの後（hqm1742952528237）と、動的な文が行を破棄した +1 の後（ezh1742952515167） |
| ODBC 経由の OpenESQL | `SQLERRMC`、`SQLERRML` | -19701 と -19702 の後（`USQ059`）と、値を切り詰めた後（`USQ083`） |
| OpenESQL | `SQLERRD(3)` | -19425 の後。`ANSI92ENTRY` のある `FETCH` が標識変数なしに NULL を受け取ったとき（[カーソルのエラー](openesql.md#カーソルのエラーnullexecute-immediate)） |
| OpenESQL | `SQLERRMC`、`SQLERRML` | -19519 の後。`ANSI92ENTRY` があり、開いていないカーソルを `FETCH` したとき |

**コンパイルしたプログラム。** `run` と同じところで終わります。`SQLERRD(3)` 以外のフィールドについて、この規則のない版では動作が違いました：

| コンパイルしたプログラム | その版 | 現在 |
| --- | --- | --- |
| フィールドを書いているが、参照するところまで進まない | SQL 文で停止 | 続行する |
| フィールドを参照する | SQL 文で停止 | 参照するところで終わる。それまでの表示は残る |
| SQLCA のコピーの中、または SQLCA を受け取ったプログラムの中でフィールドを参照する | 文の前の内容のまま続行 | 参照するところで終わる |

ODBC 経由の OpenESQL では、最初の 2 行は `run` にも当てはまります。対象は `SQLSTATE` と `SQLERRMC` です。どちらかを参照するプログラムは、文が実行された後で終わるようになりました。影響があるのは、データを変更して行を返す動的な文です。たとえば `INSERT ... RETURNING` の `EXECUTE IMMEDIATE` は SQLCODE +1 で終わり、+1 には SQLSTATE がありません。AUTOCOMMIT では、参照するところでプログラムが終わるとき、変更はコミット済みです。AUTOCOMMIT がなければ、実行が失敗するので変更はロールバックされます。

- 動的な文の後は、まず SQLCODE を見て、+1 のときは SQLSTATE を参照しないでください。次のように書けば続行します。

```cobol
           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC
           IF SQLCODE = 1
               DISPLAY "ROWS DISCARDED"
           ELSE
               DISPLAY "SQLSTATE " SQLSTATE
           END-IF
```

- 変更の前に止めなければならないときは、指令 `SQL(TESTSQLSTATE)` を指定してください。ドライバーが実行する前に、その文を拒否します。このとき `WHENEVER` は SQLSTATE に従います（[指令](openesql.md)）。

テスト：`dynamic_sql_through_odbc_jmt1742952515913`。

表の最後の場合は、値が分かっているときだけ参照するか、下のように値が分かるものを与えてください。Pro\*COBOL の SQLCA のコピーを使う例です。

```cobol
       01 SAVED-SQLCA.
           05 FILLER PIC X(112).
           05 SAVED-OFFSET PIC S9(9) COMP-5.
           05 FILLER PIC X(20).
```

```cobol
           EXEC SQL COMMIT END-EXEC
           IF SQLCODE NOT = 0
               DISPLAY "FAILED AT " SQLERRD(5)
           END-IF
           MOVE SQLCA TO SAVED-SQLCA
           DISPLAY "COMMITTED"
           DISPLAY "OFFSET " SAVED-OFFSET
```

エラーのない COMMIT の後は `IF` の中に入らないので、プログラムは続行して `COMMITTED` を表示し、最後の DISPLAY で終わります。

```text
SAVED-OFFSET is used, but what is in it is not known, as it comes from not supported: the program looks at SQLERRD(5) after COMMIT
```

この規則のない版は、プログラムが `SQLERRD(5)` を書いているので COMMIT で停止しました。`IF` がなければ、COMMIT の前に入っていたオフセットを表示しました。最後の DISPLAY がなければ、プログラムは最後まで動きます。残したいときは、`--unspecified USQ076=unguaranteed` でこの点を受け入れてください。0 を表示します。

**影響を受けるプログラム。** `check`、`run`、`compile`、`java` は、このようなプログラムごとに一度、最初の転記または CALL の位置で警告します："the SQLCA goes as a whole to a copy or to another program. ..."。ID は `check.sql.sqlca-not-filled` です（[json.md](../json.md#id)）。対象は、`SQLCODE` を含む集団のうち、名前が `SQLCA` のものか、SQLCA のほかのフィールドも含むものです。`SQLCODE` だけを含むプログラム独自のレコードは対象外です。警告は対処を示し、上のフィールドと、決して設定しないフィールドを挙げます。後者は、コピーの中でもプログラム自身が入れた内容です。

| SQL | 設定しないフィールド | 出典 |
| --- | --- | --- |
| Pro*COBOL | `SQLERRD(1)`、`(2)`、`(4)`、`(6)`。将来の使用のために確保 | Programmer's Guide 19 と 23、8.3.4.5、p. 8-9 |
| OpenESQL | `SQLERRD(1)`、`(2)`、`(4)`、`(5)`、`(6)`。最初の二つはサーバーのエラーの番号と重大度 | Visual COBOL 11.0 の HRDBRHESQL15、12.0 の iaf1742952518103 |
| Db2 | `SQLERRD(1)`、`(4)`、`(5)`、`(6)` と、静的カーソルの行数を知らせる `FETCH` の後を除く `(2)` | Db2 12 for z/OS SQL Reference、SC27-8859-02、Table 236、p. 2423 |

HiRDB の警告はまだありません。Cobaltite が設定しないフィールドを、そのマニュアルとまだ照合していないためです。

**対処。** コピーで見るのが `SQLCODE` と常に分かる内容だけなら、何も要りません。そうでなければ、記述の応答に `sqlstate`、`row-count`、`parse-offset` を書き、NULL を受け取りうるホスト変数のそれぞれに標識変数を付けてください。

テスト：`the_sqlca_as_a_whole_goes_on_until_a_look_8_9`、`the_sqlca_of_the_program_which_calls_8_9`、`the_sqlca_as_a_whole_after_an_own_error_of_open_esql_hqm1742952528237`、`the_sqlca_of_gen_sqlca_as_a_whole_guid_f3afccf2`、`the_sqlca_as_a_whole_warns_of_fields_not_filled_8_3_4_5`、`fields_of_the_sqlca_by_other_names_of_their_storage`、`json_and_xml_after_sqlerrd5_not_known_8_3_3_4_usq076`、`invoke_after_sqlerrd5_not_known_8_3_3_4_usq076`、`characters_of_sqlerrd5_not_known_move_on_8_3_3_4_usq076`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`screens_after_sqlerrd5_not_known_8_3_3_4_usq076`、`exec_cics_after_sqlerrd5_not_known_8_3_3_4_usq076`、`exec_dli_after_sqlerrd5_not_known_8_3_3_4_usq076`、`copy_of_an_object_after_sqlerrd5_not_known_8_3_3_4_usq076`（`crates/cobaltite-interp/tests/sql.rs`）、`the_sqlca_as_a_whole_goes_on_in_a_compiled_program_8_9_hqm1742952528237`、`parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`、`fields_by_other_names_of_their_storage_stop_a_compiled_program_8_20`、`characters_not_known_move_on_in_a_compiled_program_8_9_usq118`、`arithmetic_with_a_number_not_known_in_a_compiled_program_8_3_3_4_usq076`、`a_message_not_known_in_a_compiled_program_8_9_usq017`（`apps/cobaltite-cli/tests/compile.rs`）、`a_copy_of_the_sqlca_is_a_warning_of_each_command_8_3_4_5`（`apps/cobaltite-cli/tests/json.rs`）、`the_example_of_the_sqlca_as_a_whole_8_3_3_4_usq076`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）、`characters_not_known_end_a_java_program_at_the_statement_8_3_3_4_usq076`（`crates/cobaltite-java/tests/sql.rs`）。

## エラーの後の SQLERRD(3)

Pro*COBOL のプログラムが、失敗した文の後で `SQLERRD(3)` を参照すると、そこで終わります。ガイドはそのときのフィールドを "undefined" としています（Programmer's Guide 10.2、8-9；23、8-9）。メッセージにはコード `USQ118` が付きます：

```
the program looks at SQLERRD(3) after DELETE FROM ORDERS WHERE ID = :ORDER-ID, which failed with SQLCODE -942, after which the guide calls it undefined
```

- ホスト表を使う `INSERT`、`UPDATE`、`DELETE`、`FETCH`、`SELECT INTO` のエラーは別です。エラーの行より前の行数が入り、`FETCH` ではそれまでの FETCH の行数も加わります（7-6）。その行はホスト表にも入ります。応答では行数を `row-count` で与えます。なければ、エラーのある応答の `rows` の行数を取ります。どちらもなければ値は不明です。行とエラーの両方を持てるのは、ホスト表への `SELECT INTO` と `FETCH` の応答だけです。ほかの文がそのような応答を受け取ると、プログラムはその文で止まります。ホスト表を使わない `FETCH` や、記述子への `FETCH` も同じです。ホスト表を使う PL/SQL ブロックはこの種の文ではありません。PREPARE したブロックも、閉じたカーソルの `FETCH`（`USQ077` を受け入れた場合）も同じで、`USQ118` で終わります。
- `CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT`、`EXPLAIN PLAN` が正常に終わった後は、どの行を数えるかをガイドが述べていません。同じように終わり、コードは `USQ119` です。
- `CREATE TABLE ... AS SELECT` の後は処理した行数が入ります（Pro*COBOL 10.1 と 11.1 の README、bug 414298。8.1.5 で修正され、それより前の版はこのフィールドを更新しません）。README が述べているのは `EXECUTE IMMEDIATE` で、直接書いた文も同じだというのは私たちの結論です。応答の `row-count` で与えます。8.1.5 より前の版を含め、どの版でも同じです。データベースのライブラリはこの行数を知らせないので、データベースにつないだときは値が不明で、値を受け入れるオプションもありません。データベースにつないだときは `PREPARE` がこの文を実行するので（9-4）、これは `PREPARE` の後のことです。その `EXECUTE` は何も実行せず、値は 0 です。
- `run`、Java、コンパイルしたプログラムは、どれもフィールドを参照するところで終わります。SQLCA のコピーの中や、CALL で SQLCA を受け取ったプログラムの中で参照する場合も同じです。次に正常に終わった文が、また値を入れます。
- SQLCA の転記や受け渡しは参照ではありません。`SQLCODE` を調べる前の `MOVE SQLERRD(3) TO WS-ROWS` のように、`SQLERRD(3)` をプログラムの項目に転記することも参照ではなく、プログラムはその項目を参照するところで終わります。このフィールドを使う `COMPUTE` や条件は参照です。SQLCA のコピーからこの数を `MOVE` することも参照です。

**影響を受けるプログラム。** エラー処理のコードがこのフィールドや SQLCA 全体を表示したり調べたりするプログラムです。次の例がそうです。ガイドにも、`DELETE` のエラーの後で `SQLERRD(3) = 0` を調べる段落がありますが（10.2、8-13；23、8-15）、そこに何が入っているかは述べていません。この例は二つ目の `DISPLAY` で終わり、`ROLLBACK` は実行されません：

```cobol
           EXEC SQL WHENEVER SQLERROR DO PERFORM SQL-ERROR END-EXEC
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           STOP RUN.
       SQL-ERROR.
           MOVE SQLERRD(3) TO DELETED
           DISPLAY "SQLCODE " SQLCODE
           DISPLAY "DELETED " DELETED
           EXEC SQL ROLLBACK END-EXEC.
```

| いつ | この検査のない版での値 | 現在 |
| --- | --- | --- |
| 失敗した `INSERT`、`UPDATE`、`DELETE`、`MERGE` の後 | 0 | 参照するところで終わる |
| そのほかの失敗した文と、`CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT`、`EXPLAIN PLAN` の後 | 前の文が残した値 | 参照するところで終わる |
| `CREATE TABLE ... AS SELECT` の後 | 前の文が残した値 | 応答の `row-count`。なければ参照するところで終わる |
| ホスト表を使う `FETCH` や `SELECT INTO` が、データベースのエラーで途中の行で止まった後 | 前の文が残した値。ホスト表は元のまま | エラーより前の行数。その行はホスト表にも入る |
| 正常に終わった `CREATE`、`ALTER`、`DROP`、`GRANT`、`LOCK TABLE`、`SET TRANSACTION` などの後 | 前の文が残した値 | 0。行を処理しないため |

そのため次のプログラムは、`UPDATE` の行数ではなく 0 を表示します。次の文を実行する前に、このフィールドをプログラムの項目に転記してください：

```cobol
           EXEC SQL UPDATE ORDERS SET STATE = 'X' END-EXEC
           EXEC SQL LOCK TABLE ORDERS IN SHARE MODE END-EXEC
           MOVE SQLERRD(3) TO UPDATED
           DISPLAY "UPDATED " UPDATED
```

**対処。** `SQLERRD(3)` は正常に終わった文の後だけで参照してください：

```cobol
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           IF SQLCODE = 0
               MOVE SQLERRD(3) TO DELETED
               DISPLAY "DELETED " DELETED
           ELSE
               DISPLAY "FAILED"
           END-IF
```

プログラムを変えない場合は、そのような文の後の値として 0 を受け入れます。`compile` も同じオプションを取ります：

```
cobaltite run --dialect ibm --sql oracle --preprocess --input input.toml --unspecified USQ118=unguaranteed PROG.cbl
```

このとき `run` はコードの付いた警告を出します。プログラムのどこかでこのフィールドを参照していれば、そのような文ごとに、今回の実行が参照するところまで進まなくても出します。ほかの文については `USQ119=unguaranteed` が同じ働きをします。

テスト：`the_example_of_sqlerrd3_after_an_error_8_9`、`the_example_of_sqlerrd3_after_a_definition_statement_8_9`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）、`rows_processed_after_a_failure_are_undefined_8_9_usq118`、`rows_of_an_answer_before_its_error_7_6_8_9`、`rows_processed_by_call_and_create_as_select_8_9_usq119`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119`（`apps/cobaltite-cli/tests/compile.rs`）、`rows_of_host_tables_before_an_error_7_6`、`rows_processed_which_the_database_does_not_tell_8_9_usq118`（`apps/cobaltite-cli/tests/oracle.rs`）。

## 名前としての Pro*COBOL のキーワード

変数は Pro*COBOL のキーワードのどれかを名前として持てます（G 付録 B、B-1 から B-3。256 語で、10.1、10.2、11.2 で同じ）。そのため拒否しません。

- 付録 B はそのような名前を「プログラム中の変数として使えない」と述べていますが、2-5 は「有効な COBOL 識別子はどれもホスト変数の識別子として使える」と述べています。
- マニュアル自身のプログラムや例がこれらの名前で変数を宣言して SQL の中で使っています：サンプル・プログラム ORACON（10.1、10.2、11.2、26 の第 12 章）の `CONTEXT`（`EXEC SQL CONTEXT ALLOCATE :CONTEXT`）、サンプル・プログラム 10（11-33）の `PRECISION` と `SCALE`、`FILENAME` と `DIRECTORY`（13-6、13-19）、`DATA`（10-15）、`HOUR` と `MINUTE`（4-17）。
- 「データベース・オブジェクト（列など）の名前として使うとエラーになることがあります」（B-1）はデータベースの話で、ここにはデータベースはありません。

すべてのバージョンで同じです：

- この規則は 8.1.5 から 9.2 の Programmer's Guide の付録 C（8.1.5 と 8.1.6 は「should not be used」、9.0 からは「cannot」）と 10.1 から 26 の付録 B にあり、どの一覧にも HOUR、PRECISION、SCALE、CONTEXT があります。
- 8.0.5 から 26 のガイドは例にホスト変数 HOUR、PRECISION、SCALE を持ち、8.1.6 からは `:CONTEXT` もあります。
- 8.0.5 のガイドは Oracle8 の予約語（付録 C）だけを「database objects」について挙げ、Precompilers 1.8 Programmer's Guide（付録 B）は Oracle の予約語（「cannot be redefined」）とキーワード（「can be redefined」）を挙げます。どちらにもこの規則はありません。

プログラムの名前も拒否しません：「Reserved Namespaces」の表 B-1（B-3）は、Oracle のライブラリの名前で始まる（O、S、L、NS など）サブプログラム名を「because of potential name conflicts」として「avoid」するよう求めています。リンク時のことで、具体的な記号は挙げていません。

### SQL の中の PL/SQL の予約語

SQL の中で Pro\*COBOL が名前として受け付けないのは PL/SQL の予約語です：「generates an error when PL/SQL reserved words are used in SQL statements」。ただし二重引用符で囲めば使えます（SQLCHECK：10.2 の Programmer's Guide 14-28、8.1.5 から 26 で同じ。8.0.5 の 7-35 と Precompilers 1.8 Programmer's Guide 第 6 章では SQLCHECK=SYNTAX か SEMANTICS のとき、既定は SYNTAX）。

- 1.8 と 8.0.5 の SQLCHECK=NONE を `precompiler-options` に書くか、`--precompiler-option` で与えるか、EXEC ORACLE OPTION に書く（そこから有効）と、それらを報告しません。
- 8.1.5 からは SQLCHECK に NONE はなく（10.2 の 14-28）、拒否します。
- プログラムの中の SQLCHECK はプログラムの外のものより高くできません（8.0.5 の 7-35）。

`--sql oracle` のとき厳格モードは同じリリースの PL/SQL の一覧でそれを報告します：

- PL/SQL User's Guide and Reference 2.3（1.8 用）、8.0、8.1.5、8.1.6（8.1.6 と 8.1.7 用）、9.0.1、9.2（9.2 と 10.1 用）の付録 E か F、10.2 の表 D-1。
- PL/SQL Language Reference 11.1 と 11.2 から 26 の表 D-1（85 語で、どれも同じ）。

9.0.1 の一覧は HTML でも PDF でも Wayback Machine の写しでも TYPE の後、"UI" のところで切れています。そこまでは 9.2 の一覧と一語ずつ同じで、9.2 の TYPE より後の 21 語は 8.1.6 と 9.2 の両方の一覧にあるので、9.0 でもそれらを使います。2.3 の一覧は画像です。

報告する場所：

- 報告するのは名前がデータベース・オブジェクトを指す場所だけです：表、そのスキーマと別名、列の別名、DECLARE TABLE と INSERT と SET の一覧の列、式の中の列。
- 予約語である擬似列と引数のない関数、つまり CURRVAL、LEVEL、NEXTVAL、ROWID（表の後のものも）、ROWLABEL、ROWNUM、SYSDATE、UID、USER（Precompilers 1.8 Programmer's Guide の表 3-2 と 3-3）は報告せず、ホスト変数と PL/SQL の中も報告しません。
- 後のリリースのもの、たとえば ORA_ROWSCN や SYSTIMESTAMP は予約語ではなく、列の名前にできます。

### Pro*COBOL の SQLCHECK

厳格モードはオプションのページのとおりに SQLCHECK に従います。既定の SYNTAX では PL/SQL ブロックを報告し、SEMANTICS（または FULL）ではデータ操作文の名前を DECLARE TABLE と照合します。プログラムの実行は SQLCHECK に左右されません。

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed"（Programmer's Guide 19c、14.7.54、GUID-314BF652。10.2、14-28。8.0.5、7-35、NONE も同じ。Precompilers 1.8 Programmer's Guide 第 6 章）。"You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block"（6.1.4、GUID-10E4FE55）。CALL はブロックではないので報告しません。
- SEMANTICS では、SELECT、INSERT、UPDATE、DELETE、DECLARE CURSOR の問合せ（14.7.54 が挙げる文）の表は、USERID がなければ DECLARE TABLE が必要です："every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement"（D.3.1.2、GUID-5667B44F）。
- USERID があると Pro*COBOL はほかの表をデータ・ディクショナリから読みますが、厳格モードは読みません。ただし "A DECLARE TABLE definition overrides a data dictionary definition" なので、宣言した表の列は検査します（D.3、GUID-A93A8256）。
- 列がその表の DECLARE TABLE にないと報告します。表名か別名で修飾した列、または文のすべての表が列とともに宣言されているときの修飾なしの列です。列の前の名前は、その列を囲む問合せのうち、FROM にその名前を持つ最も内側のものの表を指します。副問合せは同じ別名をもう一度使えるからです。INSERT の問合せからは、その INSERT が変更する表は見えません。三つの部分からなる名前は `schema.table.column` か、オブジェクト型の `alias.column.attribute` で（SQL Language Reference 19 の第 5 章）、どちらかは文の表で決まります。
- プログラム中（EXEC ORACLE OPTION）で下げた SQLCHECK は、その位置から有効です。
- テスト `sqlcheck_semantics_of_pro_cobol`。

検査しないものとその理由：

- AT 付きの文。"Pro*COBOL checks only the syntax of remote data manipulation statements" だからです。データベース・リンク（`@`）の表。
- PL/SQL ブロックの中の名前。ブロック自身の名前かもしれません。MERGE とほかの文は 14.7.54 にありません。
- データ・ディクショナリの表、共通表式、導出表、JSON_TABLE と並ぶときの修飾なしの列。厳格モードはその列を知りません。
- `PIVOT`、`UNPIVOT`、`MATCH_RECOGNIZE`、`HIERARCHIES`、列名の並びのいずれかが付いた表の列。別名で修飾した列も含みます。別名は結果を指し、結果には独自の列があります。
- SQL Language Reference 19 第 3 章の擬似列と引数のない関数（CURRENT_DATE、SYSTIMESTAMP など）、NULL、選択リストの別名。
- 14.7.54 と 6.1.4 は PL/SQL ブロックに USERID も求めますが、D.3.1.2 は接続せずに検査できるとし、"as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block" と書きます。厳格モードはそのような呼出しとブロック自身のサブプログラムを区別できないので、USERID は求めません。

プログラム中の MAXLITERAL は最初の EXEC SQL 文より前で 1 回だけ有効です："Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement"（14.7.31、GUID-EF5CB1FC）。厳格モードはそのような文を報告します。実行には影響しません。

## Pro*COBOL を使わないときの 8 バイトを超える 2 進ホスト変数

Pro*COBOL のオプションも OpenESQL の指令 `SQL` もないとき、8 バイトを超える 2 進ホスト変数は実行前に拒否します。その SQL が前提としうるプリコンパイラのどれも受け付けないからです。対象は Micro Focus のプログラムです。その 2 進項目は 19 桁以上、または `X(9)` 以上で 8 バイトを超えます。

- 旧と新：

  | プログラム | 旧 | 新 |
  | --- | --- | --- |
  | `PIC S9(19) COMP-5` や `PIC X(9) COMP-X` などのホスト変数を使う `EXEC SQL`。プリコンパイラのオプションなし | 実行し、数値は項目の全バイトに入る | 実行前に拒否 |
  | 同じもので `PIC S9(18) COMP-5` または `COMP-3` | 実行 | 実行 |

- メッセージは `… is a binary item of 9 bytes, as none of the precompilers it can be for takes an integer of more than 8 bytes: Db2 …, OpenESQL … and Pro*COBOL …` です。HiRDB では、8 バイトを超える整数を示すマニュアルが手元にないと伝えます。
- 対処：プログラムが前提とするプリコンパイラのオプションを指定します（[Pro*COBOL](README.md)、[OpenESQL](openesql.md)。上限は同じです）。または、パック 10 進項目をホスト変数にして `MOVE` で移します。

```cobol
01 HOST-BIG PIC S9(19) COMP-3.
01 BIG PIC S9(19) COMP-5.
PROCEDURE DIVISION.
    EXEC SQL SELECT TOTAL INTO :HOST-BIG FROM T END-EXEC.
    MOVE HOST-BIG TO BIG.
    IF BIG = 1234567890123456789 DISPLAY 'SAME'.
```

- 根拠：
  - Db2 の 2 進整数は `S9(4)`、`S9(9)`、`S9(18)` だけです（Db2 12 Application Programming and SQL Guide、SC27-8845-02、328 ページ）。`COMP-3` は 31 桁までの DECIMAL です（354 と 355 ページ）。
  - OpenESQL の最大の整数 BIGINT は 8 バイトで（BKDBDBDTYPS008）、Pro*COBOL も同じです（10.2、4-5）。
  - HiRDB のマニュアルは[読めませんでした](../../../evidence/sql.md#hirdb-binary-host-variables)。
- テスト：`binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328`。例は `guide_of_binary_items_of_more_than_8_bytes_without_pro_cobol_sc27_8845_p354`。

## Pro*COBOL の 2 進ホスト変数の数値

COMP-5 のホスト変数には、PICTURE に関係なく、そのバイトに収まる数値が入ります。`PIC S9(4) COMP-5` は -32768 から 32767、`S9(9)` は 4 バイト、`S9(18)` は 8 バイトに収まる数値で、Micro Focus の規則でも IBM の規則でも同じです。

| ホスト変数 | 上限 |
| --- | --- |
| COMP-5、および `MAKESYN "COMP-5" = "COMP"` のもとの COMP | バイト |
| Micro Focus の NOTRUNC のもとの COMP | バイト |
| 数値が PICTURE で切られる COMP | PICTURE。バイトにだけ収まる数値は点 `USQ097` で、既定では拒否し、`unguaranteed` では数値の全部を受け取ります（[規定されていない動作](../../unspecified-behaviour.md)） |
| 符号のない項目 | 2 バイトは 0 から 65535、4 バイトは 0 から 4294967295、8 バイトは 0 から 9223372036854775807 |

- 根拠：
  - INTEGER は "is a signed, 2-byte, 4-byte, or 8-byte binary number"（10.2、4-5）であり、"you can convert a CHAR value of 1234 to a 2-byte integer. But, you cannot convert a CHAR value of 65543 (number too large)"（4-31）とあります。
  - Micro Focus の COMP-5 は、記憶域に収まる最大の数値まで保持します。9 の個数が決めるのは桁あふれ条件だけです（HRLHLHCLANU943、gor1gbCfj_mv7KpGDb7mTQ）。NOTRUNC では COMP も同じです（HRCDRHCDIR73）。
- SELECT INTO、FETCH、表、集団項目、標識、記述子、ブロック、CALL に当てはまります。
- 8 バイトを超える 2 進項目（Micro Focus の 19 桁以上、`X(9)`、`COMP-5 (16)` など）は、ホスト変数としては拒否します。INTEGER は 2、4、8 バイトです（10.2、4-5。テスト `binary_items_of_more_than_8_bytes_refused_4_5`）。`EXEC SQL VAR` で `INTEGER` か `UNSIGNED` にしたものも拒否します。`RAW` ならバイトをそのまま渡します（テスト `binary_items_of_more_than_8_bytes_in_groups_and_with_var_4_5`）。
- バイトに収まらない数値は ORA-01455、SQLSTATE 22003 です（4-31、8-24 の Table 8-4）。[数値](sqlca.md#数値)を参照してください。
- 符号のない 2 バイトと 4 バイトの項目は、どのコンパイラーの規則でも、符号なし整数の数値を受け取ります。"unsigned comp will be treated as a 2 or 4 byte unsigned integer"（Pro*COBOL 8.0.5 の readme、w28.htm。10.1 と 11.1 の readme も同じ）とあります。ガイドは、19c と 26 のものも、ここでは符号付きの項目だけを許しています（Table 4-6、注 4）。新しい項目は `S` を付けて宣言してください。40000 は負の数値ではなく 40000 として送ります。0 より小さい数値は拒否します。readme が挙げていない 8 バイトでは、符号付き INTEGER の最大値（4-5）より大きい数値を、受け取るときも送るときも拒否します。`EXEC SQL VAR ... IS UNSIGNED` は別です。
- 算術、DISPLAY、SQL は、項目が持つ数値をそのまま使います。run と Java は同じで、`USQ097` が `unguaranteed` のときも同じです。COBOL の文が COMP に格納するときは、これまでどおり PICTURE で切ります。
- これらの上限は Oracle が与える数値についてです。CALL、EXEC CICS、OpenESQL が与える数値は項目そのものに従います。Micro Focus の COMP-5 はバイトに収まる数値を受け取り、`PIC 9(4) COMP-5` は 65535 も受け取ります（HRLHLHCLANU943。OpenESQL の `SQL_SMALLINT` は `PIC S9(4) COMP-5`、uie1742952528511。CICS TS 5.3 Application Programming Guide、26 ページ）。
- Java は NOTRUNC の 2 進項目を持つプログラムを変換しません。
- テスト：`numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943`（run と Java）、`numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73`（run）、`numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2`（run と Java）、コンパイルした `sql-oracle-comp-whole-mf`、`sql-oracle-comp-refused-mf`、`sql-oracle-unsigned-ibm`、`sql-oracle-unsigned-mf`、`sql-oracle-unsigned-8-bytes-mf`。符号のない項目は `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` と `unsigned_numbers_of_8_bytes_sent_4_5_readme_8_0_5_w28`（run と Java）。算術は `arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943`（run と Java）、SQL のないものは `arithmetic_with_all_the_bytes_of_comp_5_hrlhlhclanu943`。Oracle データベース用は `tests/oracle/comp5mf.cbl` です。Pro*COBOL 以外：`numbers_of_calls_in_comp_5_of_micro_focus_hrlhlhclanu943`、`halfwords_beyond_the_picture_in_comp_5_sc34_7401_p26_hrlhlhclanu943`、`numbers_in_comp_5_of_open_esql_by_their_bytes_uie1742952528511_hrlhlhclanu943`。

## Pro*COBOL の EXEC SQL VAR と ARRAYLEN

`EXEC SQL VAR` はホスト変数に Pro*COBOL の外部データ型を指定し（G 4-34 から 4-36、E-66）、送るときと受け取るときの変換を変えます。`PIC N` または `PIC G` のホスト変数には VAR を付けられません。

- `CHARF` は末尾の空白を残し、`VARCHAR2` はそれを取り除き、`STRING` と `CHARZ` は LOW-VALUE で終わり、`RAW` はバイトをそのまま送ります。NULL と短いテキストで何が入るかは[テキストと NULL](sqlca.md#ホスト変数のテキストと-null) を見てください。
- `VARCHAR`、`VARRAW`、`LONG VARCHAR`、`LONG VARRAW` はデータの前に長さフィールドを持ちます（グループの最初の項目がそれを持てます）。マシンのバイト順です（後述）。
- `DECIMAL` と `DISPLAY` の位取りは値を丸めます。
- ANSI 動的 SQL は `TYPE` と `LENGTH` が未設定のとき VAR の型コードと長さを使います。
- `NUMBER` と `VARNUM` は Oracle の数値の内部形式（指数バイトと最大 20 個の 100 進の桁、G 8.0.5 4-13、10.2 の 4-38 Table 4-13）を持ち、記述の数値をそこに入れます。設定するのは数値のバイトだけで、VARNUM ではその前に長さバイトを置き、残りはそのままです。入力では NUMBER はホスト変数の全バイトを、VARNUM は長さバイトが示す数のバイトを取ります。
- `DATE` は 4-4 の Table 4-3 の 7 バイトを持ち、記述のテキスト `YYYY-MM-DD` または `YYYY-MM-DD HH:MI:SS` をそこに入れ（負の年は紀元前）、入力では `YYYY-MM-DD HH:MI:SS` になります。
- `{ hex = ... }` はそのバイトをどれにもそのまま入れます。
- `ROWID` は記述とホスト変数のバイトをそのままにします：マニュアルはその内容について「何も仮定できない」（10.2、4-7）とし、サイズはシステムによるとしています（8.0.5、4-14）。
- 文字集合間の変換がないため `CONVBUFSZ` は何もしません。

`VARCHAR`、`VARRAW`、`LONG VARCHAR`、`LONG VARRAW` の長さフィールドは、規則が示すマシンのバイト順（`run.byte-order`）で読み書きします。その規則がなければプログラムを拒否します。

- "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)"（Programmer's Guide 19c、F.1.2、GUID-5EBBE48C。23 と 26 も同じ。Getting Started for Windows 10.2、2-2）。
- この文は Windows（Net Express）の付録にあります。Linux を含むすべてのリトルエンディアンのマシンで成り立つというのは推測です：ガイドはほかのプラットフォームのバイト順を述べていません。Linux と Windows がリトルエンディアン、Solaris がビッグエンディアンと書くのは PIC N のところだけで（23、4.14「Platform Endianness Support」）、INTEGER 型では「the order of the bytes in a word」がプラットフォームに依存します（19c、4.1.2.8、GUID-282854D2）。
- `PIC X(n)` のホスト変数は先頭の 2 または 4 バイトにそれを持ちます。グループは、最初の項目がそのバイト数でマシンのバイト順の 2 進項目なら、そこに持ちます：IBM の規則では COMP、Micro Focus の規則では COMP-5、または `MAKESYN "COMP-5" = "COMP"` のもとでの COMP です（付録 F はこれでプログラムをビルドします、GUID-68A666E6）。ほかのグループ（項目が一つ、三つ以上、最初の項目が 2 進項目でない、またはバイト数が違う）は点 `USQ054` です：SQLLIB がそれをどう扱うかをガイドは述べていません。既定では拒否し、`unguaranteed` ではグループのバイトをそのまま使います（`raw-bytes`）。長さフィールドもテキストも同じです。
- リトルエンディアンの規則で、長さフィールドが COMP、BINARY、COMP-4 の項目（そこではビッグエンディアン）であるか、その中にある場合は点 `USQ053` で、どのレベルでもプログラムの実行前に拒否します。オプション COMP5 を指定しないときにプリコンパイラがその項目を COMP-5 にするかどうかを述べたマニュアルはありません。[COMP5=YES](procobol-options.md#procobol-comp5) を指定すると COMP-5 になり、動きます（Getting Started for Windows 10.2、2-2）。
- テスト：`var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c` と `var_length_field_big_endian_usq053_guid_5ebbe48c`（Micro Focus の規則で `$SET MAKESYN "COMP-5" = "COMP"` のもとの COMP の長さ項目を含み、これは動きます）と `var_group_of_another_shape_usq054`（IBM と Micro Focus の規則、既定レベル、`measured`、`unguaranteed`）（sql/cases.rs。Java のランタイムも実行します）、データベースありでは `apps/cobaltite-cli/tests/oracle/varmf.cbl`。
- ANSI 動的 SQL で TYPE が 9、15、94、95 の DATA も、長さフィールドは同じ順です（「Pro*COBOL の記述子」を参照。テスト `ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c` と、データベースを使う `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl`）。

データベースを使うとき、`RAW`、`VARRAW`、`LONG RAW`、`LONG VARRAW` はそのバイトを RAW として送り、RAW または LONG RAW の列を変換なしにバイトとして受け取ります。それ以外のホスト変数は、そのような列を 16 進文字で受け取ります。

- Programmer's Guide 10.2 の 4-31 ページの表 4-9 では、RAW と VARRAW は内部型 RAW と I/O です。その注 3 は文字型に 16 進形式を定めています。"RAW data is like CHAR data, except that Oracle assumes nothing about the meaning of RAW data and does no character set conversions"（23、4.1.2.15。VARRAW は 4.1.2.22）。
- そのため、SELECT INTO、カーソルの FETCH、カーソル変数の最初の FETCH が RAW または LONG RAW の列をそのようなホスト変数に入れるとき、Cobaltite はその列を元の型のまま定義します。RETURNING ... INTO はそのようなホスト変数を RAW としてバインドし、バイトを受け取ります。インタプリタ、コンパイルしたプログラム、Java で同じです。
- `PIC N` と同じく、カーソルの列は OPEN で一度だけ定義します。何も取り出す前に拒否するもの：同じカーソルの別の FETCH、または同じカーソル変数の最初の FETCH と違う種類のホスト変数に列を入れる FETCH（どちらの向きも）、そして別の FETCH がそのようなホスト変数に入れるカーソルから ANSI 記述子または SQLDA への FETCH。
- 静的または動的な PL/SQL ブロックと CALL（INTO も）では、そのようなホスト変数は RAW として送られ、ブロックが与える値のバイトを受け取ります。
  - ホスト変数がそのまま持てない値は、ブロックの後、どのホスト変数も値を受け取る前に拒否します。ホスト変数より多いバイト（ブロックが切り詰めるとマニュアルが述べているのはテキストだけのため。26、6.1.3.2、6.5.2）、固定長の `RAW` より少ないバイト（`USQ070`）、ブロックの前の `VARRAW` の長さフィールドより多いバイト（`USQ096`）です。`VARRAW` のデータより少ないバイトは後述の `USQ078` です。
  - ブロックが読むだけのホスト変数は何も受け取らないので、`VARRAW` の長さより後のデータは元のままです。
    - これはブロックのテキストから分かります。SQL の関数と `UTL_RAW` の関数の引数でも同じです。
    - ほかのプロシージャやファンクションの引数では、長さフィールドがデータより小さいとき、Cobaltite はブロックの実行前にデータベースに尋ねます。`DBMS_SQL.PARSE` が、ホスト変数の位置を式に置き換えたブロックを、実行せずにコンパイルします。式を受け取るのは `IN` パラメータだけです（PL/SQL Packages and Types Reference 19、GUID-9723D6EA）。ホスト表やカーソル変数のあるブロックは、実行されない分岐に入れて問い合わせます。
    - この方法で分からないもの：`OUT` と `IN OUT` のパラメータ。このときそのような `VARRAW` は、ブロックがデータと同じ数のバイトを与えない限り、ブロックの後で `USQ078` になります。PL/SQL のインタプリタは、パラメータの向きを自分で判断します。ホスト表のあるブロックでこのようなパラメータに渡す長さ 0 の `VARRAW` は、ドライバが `NULL` を返すため、Java が `USQ078` ではなく別のメッセージで拒否します。
    - Java でも `CALL` の `IN` 引数は値を保ちます。ドライバは `NULL` を返すため、Java は `CALL` の前にデータベースに問い合わせます。データベースが示さないときは、`CALL` を実行前に拒否します：[PREPARE した CALL](databases.md#procobol-prepared-call)。
  - ブロックの中では、ホスト変数より長い値も ORA-06502 にならず、そのまま読み返せます。そのあとブロックが短い値を与えれば、ホスト変数にはその短い値が入ります。Cobaltite は項目の大きさではなく、RAW を 32767 バイト、テキストを 8191 文字以上でバインドします（[証拠](../../evidence/sql.md#procobol-raw-bind-of-a-block-t0526)）。
  - ブロックの中の 32767 バイトを超える `LONG RAW` は LONG RAW として送られ、PL/SQL はそれを RAW として受け取りません（ORA-06502、Oracle Database Free 23.26.4 で実測）。Java はブロックを送る前に拒否します。
  - ブロックの中の `RAW`、`VARRAW`、`LONG VARRAW` のホスト表は、表 6-1（10.2、6-11）のとおり RAW の PL/SQL 表です。`ARRAYLEN` も使えます。各要素はそのバイトを受け取り、拒否するものと元のまま残すものは上と同じです。
    - 読むだけかどうかは表全体で判断します。ブロックがある要素を読み、一つの要素に値を与えると、すべての要素が戻ります。データより少ないバイトを持つ別の `VARRAW` の要素は `USQ078`、長さが 0 の要素は NULL で、標識変数がなければ ORA-01405 です。どちらもブロックの実行後に起こります。
    - データベースの場合、要素に値を与えるだけで、どの要素も読まないブロックでは、表は OUT になります。テキストと数値のホスト表も同じです。値を得た最後の要素より前にあって、自分は値を得なかった要素は NULL で戻り、それより後の要素はそのままです（[実測](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。
    - Java だけは、要素が呼び出しの `OUT` または `IN OUT` の引数としてだけ現れる `RAW` の表（JA16SJIS のデータベースではテキストの表も）を、最大の添字より前の要素が元のまま戻り、それを確かに受け取った呼び出しもないとき、ブロックの実行後に拒否します。`FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP` のように、索引がある数字から別の数字まで確かに進むループは、その要素を示します。それ以外の添字では、どの要素でも拒否します（[Java](../../translation/java.md)）。
    - ブロックの実行前に拒否するもの：表 6-1 に行のない `LONG RAW` のホスト表と、PL/SQL の RAW の上限である 32767 バイトを超える要素。
    - Java だけは、要素ではなく、プロシージャの引数などとしてブロックが全体を使うホスト表を拒否します。JDBC ドライバがバインドする PL/SQL 表の値は "can be only numeric or string" だからです（[証拠](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。
    - テスト：`tests/oracle/rawtable.cbl` と `tests/oracle.rs` の `a_host_table_of_raw_in_a_block_t0656` と `a_host_table_which_a_block_only_gives_values_t0656`。`LONG RAW` は `tests/oracle-refused` の `raw-table-block`。
  - テスト：`tests/oracle/rawblock.cbl`（run、コンパイル、Java、PL/SQL のインタプリタ、答え）、`tests/oracle.rs` の `a_raw_in_a_block_or_call_t0526`、`sql/oracle.rs` の `a_raw_bind_of_a_block_t0526`、`tests/oracle-refused` の `raw-block`、`raw-block-longer`、`raw-block-shorter`、`raw-block-rest`。
- ANSI 記述子の項目で DATA が TYPE VARRAW（15）、RAW（23）、LONG RAW（24）、LONG VARRAW（95）のものも、RAW の列をバイトとして受け取ります（Oracle のコード、TYPE_CODE=ORACLE、10.2、10-9 ページの表 10-3）。TYPE は FETCH のときにしか分からず、そのとき OPEN は列をテキストとして定義済みなので、その 16 進文字をバイトに戻します。両者は正確に対応します（注 3）。同じカーソルの後の FETCH が文字の項目や PIC X のホスト変数に入れるときは 16 進文字を受け取ります（`tests/oracle/ansiraw.cbl`、run、コンパイル、Java、答え）。
- DATA のない ANSI 記述子の項目（GET DESCRIPTOR で読むもの）は、TYPE が上の四つのどれか（TYPE_CODE=ANSI ではその負の値）のとき、RAW の列をバイトとして保ちます。TYPE は「ホスト変数の外部型」だからです（10.2、10-12）。
  - LENGTH はバイトで数えます。それより長い RAW は切り詰め、INDICATOR はその長さになり、SQLWARN1 を立てます。
  - GET DESCRIPTOR DATA はそのバイトを `EXEC SQL VAR ... IS RAW` などのホスト変数に渡します。そのような項目から別の種類のホスト変数へ、または別の TYPE の項目からそのようなホスト変数へは拒否します：点 `USQ071`（[規定のない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
  - テスト：`tests/oracle/ansiraw-get.cbl` と TYPE_CODE=ANSI の `ansiraw-get-ansi.cbl`（run、コンパイル、Java、答え）、`tests/oracle-sjis/raw-descriptor-long.cbl`（JA16SJIS のデータベースで LONG と並べて）、`ansi_raw_items_without_data_10_12_4_31`（インタープリターと Java）。
- SELDVTYP が VARRAW（15）、RAW（23）、LONG RAW（24）、LONG VARRAW（95）の Method 4 の SQLDA のバッファは、RAW の列のバイトを EXEC SQL VAR の形式で受け取ります。「These codes determine how Oracle data is converted when stored in the data buffers」（10.2、11-7。11-12 ページの表 11-2）だからです。後で SELDVTYP 1 で FETCH すると 16 進文字を受け取ります（`tests/oracle/sqldaraw.cbl`、run、コンパイル、Java、答え）。
- `VARRAW` や `LONG VARRAW` の集団項目（長さ項目とデータ、10.2、4-6、4-8。23、4.1.2.22）は、バイトを受け取り、その数を長さ項目に受け取ります。データベースでも答えの `{ hex = ... }` でも同じで、`PIC X(n)` のホスト変数と同じです（`crates/cobaltite-interp/tests/sql/cases.rs` の `varraw_groups_get_bytes_table_4_9_4_1_2_22`、run と Java、`varmf.cbl`）。
- テスト：`apps/cobaltite-cli/tests/oracle/varmf.cbl`（SELECT INTO、カーソル、カーソル変数、RETURNING ... INTO、LONG RAW から LONG VARRAW、VARRAW の DUMP）、`tests/oracle-refused` の `raw-fetch-mixed`、`raw-variable-mixed`、`raw-variable-later`、`raw-descriptor-mixed`（run、コンパイル、Java）、`sql/oracle.rs` の `raw_columns_into_raw_host_variables_are_bytes_table_4_9`。
- ホスト変数より長い RAW（`VARRAW` や `LONG VARRAW` のデータ部、固定長の `RAW` や `LONG RAW`）は、入るバイトまで切り詰め、エラーにしません。SQLWARN0 と SQLWARN1 は 'W'、SQLSTATE は 01004 になり、標識変数には列の値の長さが入ります（10.2、4-18、4-19。DBMS=V7 または V8 では 7-4）。テキストと同じです。
  - テキストと同じく拒否するもの：MODE=ORACLE で標識変数がないとき（4-20 と 5-5 が食い違う）と、リリース 8.0 の DBMS=V7 または V8 で標識変数の表がないホスト表（8.0.5、10-6）。
  - そのようなバイトを返すブロックも拒否します。マニュアルは、ブロックが[テキスト](#ブロックが返すテキスト)を切り詰めると述べていますが、RAW については述べていません（26、6.1.3.2、6.5.2）。
  - テスト：`crates/cobaltite-interp/tests/sql/cases.rs` の `raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4`（run と Java）、`tests/oracle` の `rawcut.cbl`（データベースと答え：run、コンパイル、Java）。
- 固定長の `RAW` や `LONG RAW` のホスト変数より少ないバイトの RAW またはテキスト（VARCHAR2 の列が返すものなど）は点 `USQ070` で、どのレベルでも拒否します。ホスト変数の残りが何になるかをどのページも述べていないためです（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)。テスト `raw_shorter_than_a_fixed_raw_usq070` と `tests/oracle-refused` の `raw-shorter` と `raw-shorter-text`）。
- データに入る量より少ないバイトを受け取った `VARRAW` や `LONG VARRAW`（`PIC X(n)` またはグループ）は、そのバイトと、長さフィールドにその数を受け取ります（4-8）。しかしデータの残りが何になるかはどのページにも書かれておらず、点 `USQ078` です（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。`run` はそのバイトを不明とし、それを使うプログラムはそこで終わります。受け取ったバイトと、入力ホスト変数としての使用は既知です。コンパイルしたプログラムと Java は、フィールドの一部にそのような印を持たないので、その文を拒否します（テスト `varraw_rest_is_not_known_usq078_4_8`、`tests/oracle-refused` の `varraw-rest`）。
- ホスト変数のために切り詰めた値の長さが標識変数（2 バイトの整数）に入らないとき、標識変数は -2 になります（10.2、4-19、5-3）。テキストも RAW も同じです。2 バイトの整数には入るが標識変数の PICTURE には入らない長さは、ホスト変数に何かが入る前に拒否します。COMP では点 `USQ097` で、`unguaranteed` では受け付けます（テスト `indicator_minus_2_where_the_length_is_too_large_4_19_5_3`、run と Java。Oracle Database Free では `tests/oracle/indminus2.cbl`（LONG RAW）と `indminus2-long.cbl`（LONG）。後者は CHARF で、JDBC ドライバが 32766 文字を超える固定長の CHAR をバインドしないため、Java ではデータベースを使うと拒否します。[java.md](../../translation/java.md) を参照）。
- 長さフィールドが 0 の `VARRAW` のグループは、ブロックでバイトなしでバインドします。Java も `run` と同じです（6-8。テスト `an_empty_varraw_group_bound_in_a_block_4_8_6_8`）。

`EXEC SQL ARRAYLEN` はホスト表の長さを保持するホスト変数を指定します（G 6-12、6-13）：文はその数の要素を使い、表が短ければそれより少なく使います。

- `EXECUTE ... USING` のホスト表の一つが `ARRAYLEN ... EXECUTE` を持つとき、そこのホスト変数はすべてそのような表かスカラーでなければならず、そうでなければプログラムはエラーです。Pro*COBOL がプリコンパイル時にエラーにするからです（6-13）。
- PL/SQL ブロック（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）の中のホスト表は全体が、または ARRAYLEN が示す数の要素が渡され、ブロックは 1 回実行されます（6-11、6-12）。`with` は要素を `NAMES(1)` のように与えます。
- ブロックやそれが呼ぶプロシージャは、このような表を OUT または IN OUT として返すこともできます。Sample Program 9 がそうです（6-10、6-18 から 6-21）。`sets` はその要素を `"NAMES(2)" = "X"` のように与え、与えない要素は値を保ちます。ただしブロックが値を与えるだけの表は別です。`sets` は表そのものも、渡した範囲を超える要素も与えられません。
- ブロックが表の要素に `:=`、`INTO`、`OUT` で値を与えるだけで、どの要素も読まないとき、`sets` が与える最後の要素より前で `sets` が与えない要素は NULL で戻ります。Oracle がそのとき表を OUT とするからです。
  - 標識変数があれば -1、なければ ORA-01405 です。PL/SQL のインタープリターも同じです。
  - 要素が呼び出しの引数なら、テキストからはパラメータのモードが分かりません。そのため OUT パラメータが残す NULL は `sets` が `"NAMES(1)" = { null = true }` のように与えます。
  - テスト：`host_tables_which_a_block_only_gives_values_6_10`（run と Java）、`host_tables_which_a_block_only_gives_values_by_the_interpreter_6_10`、データベースでは `a_host_table_which_a_block_only_gives_values_t0656`。

NULL を返す PL/SQL ブロックや `CALL` は、`sets` に `{ null = true }` を書きます。たとえば `sets = { COMM = { null = true } }` です。`[database]` でも同じです。

- 標識変数があれば、ホスト変数はそのままで、標識変数は -1 になります。値を返したときは 0 になります（G 6-2、6-9）。
- 標識変数がなければ ORA-01405、SQLSTATE 22002 で、UNSAFE_NULL には関係しません。このオプションは「has no effect on host variables in an embedded PL/SQL block」だからです（14-30）。そのホスト変数はそのままです。そのときブロックのほかのホスト変数が何を得るかはマニュアルにないので、どれも設定しません。値を与える前にそのどれかを使うと、プログラムはそこで終わります。

Pro*COBOL は `VARCHAR=YES` のときだけ、レベル 49 の二つの項目からなるグループを VARCHAR として扱います。既定の `VARCHAR=NO` では二つのホスト変数のグループです。そのテキストには 12.1 から `JUSTIFIED` を付けられます（[それより前の版](sqlca.md#justified-host-variables)）。`PIC N` または `PIC G` の VARCHAR は拒否されます（G 4-21、14-31）。

`EXPLAIN PLAN`、`AUDIT`、`NOAUDIT`、`ANALYZE`、`COMMENT ON` は解析されます。AUDIT、NOAUDIT、ANALYZE、COMMENT はデータ定義文で、ほかのデータ定義文と同じく前後でトランザクションをコミットします（SQL Language Reference 23、第 10 章）。

`CALL "SQLGLM"` と `CALL "SQLGLS"` はインタープリタとコンパイル済みプログラムの両方にあります：

- `CALL "SQLGLM"` は最後の `message` を持つ回答のメッセージ全文を返します（`SQLERRMC` は先頭 70 バイト、`SQLERRML` はその長さ）。MAX-SIZE で切り詰め、最大 512 バイトで、MSG-TEXT に空白詰めし、長さを MSG-LENGTH に入れます。8.0.5 から 26 の Programmer's Guide は SQLERRMC 以外のメッセージの形式を述べていません。メッセージは記述の `message` です。
- `CALL "SQLGLS"` は最近解析した SQL 文のテキスト（PREPARE の後の準備済みの文、または EXECUTE IMMEDIATE と EXECUTE の動的文）を SQLSTM に空白詰めし、長さを STMLEN（文がないか引数が無効なら 0）、SQL 機能コードを SQLFC（Table 8-8。CONNECT、COMMIT、FETCH、ROLLBACK、RELEASE は 0）に入れます。
  - SQLSTM には Pro\*COBOL がそのテキストに持つバイトが入り、インタープリタ、コンパイル済みプログラム、Java で同じです。ソースまたは動的 SQL のホスト変数のバイトで、NLS_LANG の文字セットのもの（12.2, 4-33；GUID-50BE1BB8）を文字の前で切ります。STMLEN はバイト数です。
  - エンコーディングで二つのコードを持つ文字はソースのコードを保ちます（GUID-372A5104）：Shift_JIS の ≒ が X'8790' なら X'8790' のまま返り、JA16SJIS のコード X'81E0' にはなりません。
  - そのバイトが分からないとき（テキスト中に一つの文字の二つのコードがある場合、またはファイルから読んでいないテキスト）は拒否しますが、そのような文字が返すバイト（STMLEN）の中にある場合だけです。その前のバイトは返します。準備済みの文は EXECUTE と OPEN までコードを保ちます。
  - 次も拒否します：記述に NLS_LANG がなく、テキストに ASCII 以外の文字がある場合と、NLS_LANG の文字セットにない文字（NLS_LANG を設定しないときは US7ASCII）。静的なテキストでこれに当たるのは、名前が ASCII でないホスト変数がある場合だけです：名前は Pro\*COBOL が持つテキストにはありますが、データベースへ送るテキストにはありません。テスト：`statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（Java でも実行）。
  - テスト：`sqlgls_gives_the_codes_of_the_source_8_16`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、tests/compile/sql-oracle-sqlgls-sjis.cbl（cobaltite-cli、コンパイルしても `run` と同じ）。

`CALL "SQLROWIDGET" USING context rowid` は、その実行時コンテキストで最後に挿入、更新、選択された行の ROWID を汎用 ROWID `rowid` に入れます（G 10.2, 4-27）。インタープリタ、コンパイル済みプログラム、Java のいずれでも動きます：

- ROWID はその文の回答の `rowid` から、`[database]` があればデータベースから得ます。Oracle Database Free 23 は `INSERT`、`UPDATE`、`DELETE` の後には（最後の行の）ROWID を返しますが、問い合わせ（`FOR UPDATE` でも）と PL/SQL のブロックの後には返さないので、`[database]` があるときそれらの後の呼び出しは拒否します。テスト：crates/cobaltite-interp/tests/sql/cases.rs の `sqlrowidget_of_pro_cobol`、apps/cobaltite-cli/tests/compile/sql-oracle-rowid、tests/oracle/rowidget。
- 引数は両方とも割り当て済みでなければなりません：コンテキストは `CONTEXT ALLOCATE` で、ROWID は `ALLOCATE` で割り当てます。そうでなければ拒否します。マニュアルは割り当てが必要だと述べますが、そうでない場合どうなるかは述べていません（4-27）。
- 拒否：行が見つからなかった文やエラーで終わった文の後の呼び出し、回答に `rowid` がない文やデータベースが ROWID を返さなかった文の後の呼び出し、そのコンテキストにまだそのような文がないときの呼び出し。マニュアルはこのとき SQLROWIDGET が何を返すかを述べていません。

<a id="sqlrowidget"></a>

`SQLROWIDGET` の既定の実行時コンテキストは null アドレスか `BY VALUE` の 0 で、インタープリタとコンパイル済みプログラムで動きます。Java は拒否します。ガイドは `NULL` を渡し、"If your compiler does not allow using the figurative constant NULL in a CALL statement" のときは `S9(9) COMP VALUE 0` の項目を `BY VALUE` で渡します（G 10.2、4-27、26ai、4.8.1）。

- `CALL "SQLROWIDGET" USING NULL rowid`（ガイドの書き方）：`NULL` を引数として認める方言だけで使えます。GnuCOBOL がそれで、null アドレスを渡します（[compatibility.md](../../dialects/compatibility/README.md#call-の引数としての-null)）。Micro Focus、IBM、NetCOBOL、日立、RM/COBOL、ISO 1985、cobc の `-std=cobol85` は、それぞれのページを挙げて拒否します。
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid`（`01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`）：`BY VALUE` のあるすべての方言で使えます。`BY VALUE` でほかの値を渡すと拒否します。ガイドはそうして 0 だけを渡しているからです。
- `CALL "SQLROWIDGET" USING OMITTED rowid`：`OMITTED` は `NULL` が表す null アドレスを渡します。"equivalent to passing a null address"（Micro Focus、HRLHLHPDF804）。呼ばれるプログラムではパラメータのアドレスが NULL です（IBM、"Testing for OMITTED arguments"、Enterprise COBOL 6.4 Programming Guide、p. 567。RM/COBOL Language Reference Manual 第 2 版、p. 281。cobc 3.2 で測定）。
- 0 を持つ `SQL-CONTEXT` の項目（`CONTEXT FREE` の後、E-15）を `BY REFERENCE` で渡すと、割り当てられていないコンテキストのままで、既定のコンテキストにはなりません：ルーチンが受け取るのはそのアドレスで、null アドレスではないからです。
- `VALUE` のない `SQL-ROWID` などのハンドルの項目は、ポインタが null で始まるところでは null で始まります。GnuCOBOL がそうで、`VALUE` のない項目に初期値を与えます。
- Java は、コンテキストを `BY VALUE` で渡す呼び出しと、`OMITTED` や `NULL` のある `CALL` の翻訳を拒否します。`CobolSql.sqllib` は引数の渡し方をまだ知らされないからです。
- テスト：crates/cobaltite-interp/tests/sql/cases.rs の `sqlrowidget_in_the_default_context_of_pro_cobol`（GnuCOBOL で `NULL`、IBM と Micro Focus で `OMITTED` と `BY VALUE` の 0）、apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc（GnuCOBOL、`NULL`）と sql-oracle-rowid-default（Micro Focus、`BY VALUE` の 0 と `OMITTED`）、どちらも `.shows` 付き、Oracle Database Free での tests/oracle/rowidget-default（IBM、`BY VALUE` の 0）。

`message` がないとき、「no data found」で終わる文（SQLCODE +1403、MODE=ANSI では +100）は SQLERRMC に `ORA-01403: no data found` を、SQLERRML にその長さを得ます。回答でも `[database]` でも同じです：

- SQLERRMC は「the message text for the error code stored in SQLCODE」を持つからです（Programmer's Guide 12.2、8-9、8-13。8.0.5 と 26 も同じ）。
- テキストは Oracle Database Error Messages 8.0.5（15-111）、11.2（3-39）、12.2（68-47）、21（72-59）のもので、どれも同じです。

`BEGIN` または `DECLARE` で始まる動的 SQL のテキストは PL/SQL ブロックです。`PREPARE` と `EXECUTE ... USING` ではホスト変数はすべて USING に置き、回答は出力のホスト変数を `sets` で返し、名前は USING のホスト変数名かブロックのプレースホルダ名にできます。ブロック内の表はその中の文から見つけます（G 9-22）。

`CALL` で始まるテキストも同じように値を返します：[PREPARE した CALL](databases.md#procobol-prepared-call)。テキストに SQL だけが持つ関数（`DECODE` など）がある `CALL` は、データベースがパラメータを示す必要があるところでは実行前に拒否します（`plsql = "interpreter"` では、`CALL` は実行され、ORA-06550 PLS-00204、SQLCODE -6550 になります）：関数を PL/SQL で書き、`DECODE` は `CASE` にします。

<a id="procobol-groups-and-for"></a>

## Pro*COBOL の集団項目、標識変数、FOR

集団項目は、`SELECT` と `FETCH` の `INTO` と `INSERT` の `VALUES` でホスト変数になり、その各項目を表します（G 4-17）。`FOR :n` は、ホスト表の要素をいくつ処理するかを制限します（G 7-12、7-13）。

```cobol
01 EMP.
   05 EMP-ID     PIC S9(4) COMP.
   05 EMP-NAME   PIC X(10).
01 EMP-IND.
   05 EMP-ID-I   PIC S9(4) COMP.
   05 EMP-NAME-I PIC S9(4) COMP.
01 NAME-TAB.
   05 NAME-T     PIC X(10) OCCURS 3.
01 ONE-NAME      PIC X(10).
PROCEDURE DIVISION.
    MOVE 1 TO EMP-ID. MOVE "SMITH" TO EMP-NAME NAME-T(2).
    MOVE 0 TO EMP-ID-I EMP-NAME-I.
    EXEC SQL INSERT INTO STAFF VALUES (:EMP:EMP-IND) END-EXEC.
    EXEC SQL DELETE FROM STAFF WHERE ID = :EMP.EMP-ID END-EXEC.
    MOVE NAME-T(2) TO ONE-NAME.
    EXEC SQL UPDATE STAFF SET NAME = :ONE-NAME END-EXEC.
```

動く書き方：

- 集団項目の標識変数は、集団項目（項目は少なくてもよく、前の項目に対応します）か、基本項目の標識変数表です（G 4-20）。表を含む集団項目の標識変数は、標識変数表の集団項目です（G 7-4）。集団項目の表の標識変数は、集団項目の表か、一つの基本項目の標識変数表です（G 7-15、7-16）。後者は、どの列のものかが問題になる行で [`USQ139`](../../unspecified-behaviour.md) の点になります。基本項目のホスト表に対する短い基本項目の標識変数表は拒否されます。
- `:V :I` は `:V:I` と同じで、間に空白や改行があってもかまいません（G 2-5、4-19）。
- `FOR` が最も小さい表より大きいときは、その表の要素の数だけ処理します（G E-24、E-35、E-42、E-65。`EXECUTE` は E-30 からの推定）。単独の項目だけなら、数が 0 より大きければ文を 1 回実行します（G E-30、E-34、E-41）。
- `FOR` が 0 なら何も実行しません（G 8.0.5、10-12）。そのときの SQLCA の内容は `USQ138` の点で、プログラムはそれを見るところで終わります。`FOR` が 0 の `OPEN` はその文で拒否し、リリース 8.1 からは 0 未満の数も同じです（7-13）。数が 0 より大きいときだけ文を実行してください。
- リテラルの `FOR 25 INSERT` はリリース 8.1 から動き、[`lint.sql.for-literal`](../lint.md) を出します。7-13 は不正とし、各文の構文にはあります（E-23、E-30、E-34、E-40）。リリース 8.0 では拒否します（8.0.5、10-12）。

次の書き方は、以前は記述ファイルの答えで動き、一部はデータベースでも動きましたが、今はプログラムの実行前に拒否します。メッセージにページがあります。

| 書き方 | メッセージの中の文 | 書き換え |
| --- | --- | --- |
| `WHERE`、`SET`、式、`USING`、`CALL`、`CONNECT`、`PREPARE FROM`、ブロックの中の呼び出しの集団項目 | `a group is a host variable only in INTO of SELECT and FETCH and in VALUES of INSERT` | その項目 `:G.K, :G.V`。集団項目の表なら項目ごとの表。レベル 49 の 2 項目ならオプション `VARCHAR=YES` |
| `RETURNING` の `INTO`、`MERGE` の `VALUES`、ブロックの文の集団項目 | `USQ137` | その項目、または `--unspecified USQ137=unguaranteed` |
| 単独の項目を集団項目の標識変数にした `:G:I` | `the indicator of a group is a group or a table of indicators` | 標識変数の集団項目 |
| `PIC S9(4) COMP`、`COMP-5`、`BINARY` でない標識変数 | `one is a signed integer of 2 bytes` | `PIC S9(4) COMP` |
| ブロックの外の `:T(1)`、`:T(J)`、`:V(1:2)` | `has a subscript or is a part of an item` | `OCCURS` のない項目に `MOVE` |
| 集団項目の表の項目だけを書いた `:TG.K` | `is an item of the table` | 表全体 `:TG`、または項目ごとの表 |
| 同じ項目で、その表の中に表か集団項目があるもの | `which has a table or a group in it` | 要素を、他の表の中にない表へ `MOVE` し、それを使う |
| `PIC A` の項目 | `a PIC A item cannot be a host variable` | `PIC X` |
| 編集項目 | `an edited item cannot be a host variable` | 編集でない項目との間で `MOVE` |
| 小数のある 2 進項目 `PIC S9(4)V99 COMP` | `is an integer, without a scale` | `COMP-3` |
| `SELECT`、`CALL`、`EXECUTE IMMEDIATE`、静的なブロックの前の `FOR` | `FOR cannot be used in a SELECT statement`、`FOR stands before`、`has no FOR` | カーソルと `FOR :n FETCH`。`PREPARE` と `FOR :n EXECUTE` |
| 問い合わせの `FOR :n OPEN`。準備した問い合わせは `OPEN` で拒否 | `not for a query` | `FOR` のない `OPEN` |
| リリース 8.0：集団項目の表。`VALUES` で表と並ぶ単独の項目 | `the release 8.0` | 項目ごとの表 |

データベースで結果が変わる書き方が一つあります。同じホスト変数が一つの文に 2 回あり、片方だけに標識変数がある場合です。例：`UPDATE T SET A = :V:I, B = :V` で `I` が -1 のとき。

- 以前：`A` も `B` も NULL になり、メッセージはありませんでした。
- 現在：`A` は NULL、`B` は `V` の値です。使う場所ごとに自分の標識変数があるためです（G 4-19）。
- 対応：両方を NULL にするなら、両方に標識変数を書きます（`A = :V:I, B = :V:I`）。このような文がすでに格納した行を確かめてください。

テスト：`groups_in_values_4_17_4_20`、`groups_and_indicators_which_are_refused_4_20_7_4_7_16`、`groups_elsewhere_4_17_pcb_00204`、`for_of_pro_cobol_7_12_7_13_e_30_e_42`、`for_of_pro_cobol_refused_7_12_7_13`、`no_host_variables_of_pro_cobol_4_13_4_16_7_3`、`indicators_after_a_blank_4_19`、`the_guide_of_groups_and_for`。データベースでは tests/oracle/hostgroups と hostfor。

## ブロックが返すテキスト

PL/SQL のブロックや CALL が VARCHAR、または `PICX=VARCHAR2` の `PIC X` にその長さを超えるテキストを返すと、テキストは切り詰められ、エラーにはなりません。標識変数にはテキスト全体の長さが入ります（Pro*COBOL Programmer's Guide 26、6.1.3.2 と 6.5.2。8.0.5 から 23 も同じ）。データベース、インタープリター、記述ファイルの答えのどれでも、run、コンパイル、Java のどれでも同じです。既定の `PICX=CHARF` の `PIC X` は、代わりに点 `USQ051` です（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。

`PICX=VARCHAR2` のとき：

```cobol
01 NAME PIC X(5).
01 I PIC S9(4) COMP-5.
    EXEC SQL EXECUTE
      BEGIN :NAME:I := 'abcdef'; END;
    END-EXEC.
```

`NAME` は `abcde`、`I` は 6、SQLCODE は 0 です。

**対応が必要なプログラム。** 列の切り詰めは SQLWARN と SQLSTATE 01004 が知らせますが、この切り詰めを知らせるかどうかを述べたマニュアルはありません。このようなブロックの後でこれらを見るプログラムは停止し、メッセージにホスト変数の名前が出ます。

- メッセージ："a block or CALL which gave :NAME a longer text than it holds: … tells that it is cut with no exception and that the indicator gets its length, but not whether SQLWARN and SQLSTATE 01004 tell it"。
- `run`、コンパイルしたプログラム、Java は、どれも、これらを見た場所で停止します。実行されない文にだけこれらを書いているプログラムは続行します。
- 記憶域をどの名前で見ても対象です。SQLWARN0 から SQLWARN7、SQLSTATE や SQLWARN の下の項目と条件名（レベル 88）、これらを REDEFINES で再定義する項目です。[SQLCA 全体](#sqlca-全体)を転記するか渡すだけのプログラムは、コンパイルしたものも続行します。
- この停止にはコードがないため、`--unspecified` では変わりません。
- 対象は、SQLWARN か SQLSTATE を読むプログラム、動作を指定した WHENEVER SQLWARNING のあるプログラム、警告のときに ORACA に文のテキストを保存させるプログラム（ORASTXTF が 2）です。
- 対処：代わりに標識変数を読むか（切り詰めの後は 0 より大きい）、ホスト変数を十分長くしてください。次の SQL 文が SQLWARN と SQLSTATE を設定し直します。

**PL/SQL が空白で埋めた CHAR。** ホスト変数に標識変数があるとき、8191 文字以上で、入る部分の後が空白だけのテキストは拒否します。長さが Cobaltite のバインドの長さになってしまうためです。標識変数を外すか、必要な長さの CHAR 変数をホスト変数に代入してください。

テスト：`crates/cobaltite-interp/tests/sql/cases.rs` の `blocks_which_give_back_a_text_too_long`（run と Java）、`apps/cobaltite-cli/tests/compile.rs` の `a_text_cut_by_a_block_stops_a_compiled_program_which_looks_at_sqlwarn_6_1_3_2`、`apps/cobaltite-cli/tests/oracle` の `textblock.cbl`（データベース、インタープリター、答え）、`tests/oracle-refused` の `text-block-warned`。

## Pro*COBOL の疑似型

`SQL-CURSOR`、`SQL-CONTEXT`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB`、`SQL-BFILE` は、PICTURE を持たないホスト変数のための Pro*COBOL の疑似型です（G Table 4-6、4-12、4-25、6-23、12-6、13-5）。プリコンパイラがこれを何に置き換えるかは、ほとんど述べられていません：`SQL-CURSOR` 変数は「Pro*COBOL が生成するコードでは COBOL の集団項目として実装され」（6-22）、その項目は示されていません。ほかのものは、`ALLOCATE` が割り当てるメモリを指すハンドルです（E-7、E-37）。8.0.5 から 26 までの Programmer's Guide、12.1 から 23 までの Release Notes、Precompilers 1.8 Programmer's Guide、Pro*COBOL 1.8 Supplement を調べましたが、これ以上を述べる版はありません。ここではこれらを不透明なハンドルとして扱います。`SQL-CONTEXT` は 4 バイトで、マニュアルの例がサブプログラムに渡し、そこで `SQL-CONTEXT` として宣言し直す `S9(9) COMP` の項目と同じ長さであり（12-5、12-6）、9 桁の符号付き 2 進数として扱います。それ以外は方言のアドレスと同じ長さで、ポインタ項目として扱うので、COBOL の文はそれらで計算せず、入力の記述も値を入れません。

## Pro*COBOL のハンドルと実行時コンテキスト

`ALLOCATE :v` と `FREE :v` は `SQL-CURSOR`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB`、`SQL-BFILE` のホスト変数を、`CONTEXT ALLOCATE :c` と `CONTEXT FREE :c` は `SQL-CONTEXT` のホスト変数を取ります（E-7、E-14、E-15、E-37、13-6）。それ以外の変数は拒否します。どれもデータベースには問い合わせません。ただしデータベースがあるときは `ALLOCATE` の内部 LOB をデータベース上で空にします（下記）：`ALLOCATE` は 0 でない新しいハンドルを変数に入れ、`FREE` はそれを返します。`CONTEXT FREE` は変数に NULL ポインタ（0）を入れます（E-15）が、`FREE` は入れません。マニュアルがそう述べていないからです。割り当てられていない、またはすでに解放されたハンドルの `FREE` は実行を止めます。マニュアルは割り当て済みでなければならないとしか述べていないからです（E-15、E-37）。ロケータの表の `ALLOCATE` と `FREE` は、`FOR :n` が示す数の要素に、`FOR` がなければすべての要素に働きます（13-6）。

`CONTEXT USE :c` と `CONTEXT USE DEFAULT` は、`WHENEVER` と同じく、ソースでその後にある実行文に効きます（12-6、E-15）。実行時コンテキストはそれぞれ自分の接続を持つので（12-7 の例 1）、ここでもそれぞれが自分の準備された文、開いたカーソル、記述子を持ちます：あるコンテキストで開いたカーソルは、別のコンテキストでは開いていません。割り当てられていないコンテキストの `CONTEXT USE :c` の後の文は実行を止めます（12-6、E-15）。

それ以外の SQL 文にある `SQL-CONTEXT` のホスト変数は拒否します：実行時コンテキストには外部データ型がなく（4-12 の Table 4-6）、マニュアルはそれを `CONTEXT ALLOCATE`、`USE`、`FREE` と `CALL "SQLROWIDGET"` でしか使いません（12-6、4-27、E-14、E-15）。テスト：crates/cobaltite-interp/tests/sql/cases.rs の `handles_of_pro_cobol`。

`ENABLE THREADS` にはプリコンパイラ・オプション THREADS=YES が必要で、ないときは拒否します（E-27）。これはほかのすべての実行文より前に一度だけ実行しなければなりません（12-6、E-27）。二度目、またはほかの文の後のものは実行を止めます。マニュアルがどのエラーかを述べていないからです。THREADS=YES のとき、`ENABLE THREADS`、`CONTEXT ALLOCATE`、`CONTEXT FREE` 以外の実行文は、`DEFAULT` でないコンテキストの `CONTEXT USE` の後になければならず、そうでなければプリコンパイラと同じく拒否します（12-5、14-29）。スレッドそのものはここでは開始しません：開始するのは COBOL で、SQL ではありません。

## Pro*COBOL のカーソル変数

`SQL-CURSOR` のカーソル変数は PL/SQL ブロックが開きます。`OPEN :cv FOR ...` で直接開くことも、ブロックが呼ぶストアド・プロシージャで開くこともあります（6-23、6-24）。ブロックの答えは、問合せの行を `opens` にホスト変数の名前で示します。そのホスト変数は割り当て済みでなければなりません：

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

開いているものを開くと、PL/SQL の `OPEN ... FOR` と同じく開き直します。`FETCH :cv INTO ...` はカーソルの `FETCH` と同じく次の行を、または表に次の複数の行を取ります：行が足りなければ NOT FOUND で、SQLERRD(3) は取ったすべての行を数えます（6-24、8-6）。`FETCH` そのものの答えが優先されます。ほかの形も記述子もありません（6-24）。`CLOSE :cv` で閉じ（6-25）、`FREE :cv` でも閉じます。割り当てられていない、または開いていないカーソル変数の `FETCH` は実行を止めます。マニュアルはできないとしか述べていないからです（6-25）。`COMMIT` や `ROLLBACK` の後の `FETCH` には答えが必要です。カーソル変数がまだ開いているかは問合せによりますが、Pro*COBOL には問合せが見えないからです。動的 SQL の `USING` にあるカーソル変数は拒否し、動的 SQL のブロックの答えにある `opens` も拒否します：「Cursor variables are not supported in dynamic SQL」（6-27）。

## Pro*COBOL の LOB

`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` のロケータは `ALLOCATE` で空の LOB を得ます（13-5）。`SQL-BFILE` のロケータは、`LOB FILE SET` かほかの文がファイルを与えるまでファイルを持ちません（13-6）。NULL は初期化されていないロケータで、標識変数は要りません（13-8）。

- そのようなホスト変数に LOB を取り出す文は、その答えから値を取ります：CLOB と NCLOB はテキスト、BLOB はテキストか `{ hex = "..." }`、BFILE は `"directory/filename"` で、最初の `/` で分けます。
- 逆に、`VALUES` や `WITH` にあるロケータは、CLOB のテキスト、BLOB のバイトの 16 進（1 バイトにつき大文字 2 桁）、または `directory/filename` をデータベースに渡し、初期化されていなければ NULL を渡します。
- `SQL-ROWID` のホスト変数も、同じように答えが与えたテキストを保持します。
- PL/SQL ブロック（動的 SQL のものも）は、その答えの `sets` でロケータを OUT または IN OUT パラメータとして設定します。マニュアルは、LOB Buffering Subsystem で書かれて FLUSH されていないロケータは IN パラメータにしかできないとしており、ロケータが OUT パラメータになりうることを前提にしています（13-7）。そのようなロケータ、およびバッファリングが有効なロケータへの `SELECT` は実行を止めます。

BFILE のファイルは入力の記述にあり、`LOB FILE SET` や `BFILENAME` が与える `DIRECTORY` の別名と `FILENAME` で探します。大文字と小文字も含めて同じでなければなりません：

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # またはテキスト
```

LOB の文（13-8 から 13-19、E-42 から E-50）は、データベースに問い合わせずに実行します。量とオフセットは、BLOB と BFILE ではバイト、CLOB と NCLOB では文字で数えます。オフセットは 1 から始まり、既定値も 1 です（13-7、13-8）：

- `READ` はオフセットからバッファに読みます。バッファの長さは `WITH LENGTH`、なければホスト変数の長さ、`VARCHAR` のテキスト部分、または `EXEC SQL VAR` の長さフィールドの後の部分です。文字は UTF-8 で入れ、入るだけ入れます。量が 0 か、バッファより大きいときはポーリングで読みます：`READ` ごとに次の断片を返し、終わりに達した断片は NOT FOUND（1403、または MODE が決める値）を返し、量はその最後の断片の長さです（13-15、13-20）。一度に読むときは、オフセットが終わりより後のときだけ NOT FOUND です。固定長のバッファでは CLOB を空白で埋め、BLOB ではバッファの残りをそのままにします。BFILE はそのロケータで開いてある必要があります（13-16）。
- `WRITE` はバッファをオフセットに、`APPEND` があれば終わりに書きます。そこが終わりより後なら、その前をゼロ・バイトか空白で埋めます。`ONE`（既定）は量だけ書き、バッファにはそれだけなければなりません。`FIRST`、`NEXT`、`LAST` は各断片を前の断片の後に書き、`LAST` は合計を量に入れます。合計が `FIRST` の量より少ないとエラーです（13-17）。オフセットのある `NEXT` と `LAST` は拒否します。マニュアルではそこにオフセットがないからです。
- `COPY` と `LOAD FROM FILE` は、ソースの終わりでエラーなしに止まり、すき間をゼロ・バイトか空白で埋めます（13-10、13-14）。`LOAD` はファイルのバイトを AL16UTF16（ビッグ・エンディアンのバイト対、下記）として変換せずに CLOB か NCLOB に入れ、余った 1 バイトは捨てます。`READ` と同じく、そのロケータで開いた BFILE を必要とします。マニュアルは `LOAD` についてはそう述べていません。
- `ERASE` は終わりまでをゼロ・バイトか空白で上書きし、その数を返します（13-12）。`TRIM` で今の長さより長くするのはエラーです（13-17）。`APPEND` は同じ型の LOB を加えます（13-8）。
- `ASSIGN` は両方のロケータを同じ LOB またはファイルに向けます（13-9）。BFILE が開いているのは、それを開いたロケータに対してだけです（13-14）。
- `CREATE TEMPORARY` は空の一時 LOB を作り、`FREE TEMPORARY` はそれを解放して、ロケータを初期化されていない状態にします（13-10、13-13）。
- `OPEN` は LOB を READ ONLY（既定）か READ WRITE で開き、`CLOSE` は閉じます。内部 LOB では LOB そのもの、BFILE ではロケータについてのことです（13-14）。同時に開けるのは LOB 32 個と BFILE 10 個までで、後者は `SESSION_MAX_OPEN_FILES` の既定値です。`FILE CLOSE ALL` はすべての BFILE を閉じます（13-12）。
- 二つのエラーは DBMS_LOB から来ます。これらの文はそのルーチンの「functional equivalent」です（13-4、Table 13-1）。データベースのときと同じです。
  - 量 0 の `LOAD FROM FILE` と `COPY` は ORA-21560 を返し、何も変えません。LOADFROMFILE と COPY が受け付ける量は 1 以上です（PL/SQL Packages and Types Reference 19、DBMS_LOB、GUID-25F5EE35、GUID-092C14BA、GUID-4D20E628）。Oracle Database Free 23.26.4 で測定すると、これは BFILE が開いていない、またはそのファイルがない、行がロックされていない、LOB が READ ONLY で開いている、というエラーより先です。そのため応答もこれらの場合にこれを返します。量がそれより大きければ応答は拒否します。`ALLOCATE` が返した空の LOB は `USQ004` のままです。
  - BFILE を一度も開いていないセッションでは `FILE CLOSE ALL` は ORA-22289 を返します。FILECLOSEALL は「No file has been opened in the session」のとき UNOPENED_FILE を上げます（GUID-027FBE8C、GUID-35960696）。Oracle Database Free 23.26.4 で測定：一度開けば、閉じた後や OPEN が失敗した後もエラーにならず、CONNECT が別のセッションを始めるまで続きます。接続を置き換えることがある REQUEST BEGIN（26、5.10）の後は、そのセッションで BFILE を開いていれば文を拒否します。セッションが続いているかどうかはデータベースにしかわからないからです。RELEASE 付きの COMMIT や ROLLBACK はログオフするので（10.2、3-11）、その後 CONNECT までは、セッションの要るすべての文と同じく点 `USQ067` に当たります（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。
  - メッセージは Oracle Database Free 23.26.4 が NLS_LANG を AMERICAN にして返したものです："ORA-21560: argument at position 3 is null, invalid, or out of range" と "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file or LOB"。NLS_LANG が他の言語のときはメッセージがわからないので、文を拒否します。
  - テスト：`lob_errors_of_dbms_lob` と `lob_amount_zero`（インタープリタと Java）と `lob_points_measured_usq006_usq007_usq008`（tests/oracle.rs：データベース、応答、Java が同じ）。
- Database Error Messages が原因とともに示すエラーで、応答もデータベースと同じです：
  - 取得した文が行をロックしていない表の LOB を `OPEN ... READ WRITE` すると、トランザクションが始まっていなければ ORA-22292 になります（Database Error Messages 19、84-11；10.2、14-43）。
  - Oracle Database Free 23.26.4 で測定すると、そのトランザクションは行を変更またはロックしたものです。行の UPDATE や SELECT ... FOR UPDATE の後（別の行でも）は OPEN READ WRITE が成功し、トランザクションがないとき、SAVEPOINT、どの行も更新しない UPDATE、失敗した INSERT、LOCK TABLE、SET TRANSACTION READ ONLY、データ定義文の後は ORA-22292 になりました。開いている LOB の ORA-22293（`USQ007`）より先です。一時 LOB はトランザクションなしでも READ WRITE で開きます。
  - そのため応答は、トランザクションの終わり以降に行をロックしうる文がなければ ORA-22292 を返し、そのような文の後はどのレベルでも拒否します。行がロックされたかはデータベースしか知らないからです。REQUEST BEGIN は接続を置き換えない限りトランザクションを続けるので（26、5.10）、これもそのような文です。REQUEST END はロールバックします。
  - メッセージは "ORA-22292: cannot open a LOB in read/write mode without a transaction" です。NLS_LANG が他の言語のときは文を拒否します。
  - テスト：`lob_open_read_write_without_transaction`（インタープリタと Java）と `lob_open_read_write_without_transaction_84_11`（tests/oracle.rs）。
  - 元の末尾より後のオフセットからの `COPY` と `LOAD FROM FILE` は ORA-22994 になり（Database Error Messages 19、84-38）、何も変えません。マニュアルは、コピーの途中で元の末尾に達してもエラーではないとだけ言っており（13-10、13-14）、これは変わりません：残りはコピーします。
  - Oracle Database Free 23.26.4 で測定すると、`COPY` は空の元のオフセット 1 を受け付け、何もコピーせず、書き込み先の末尾より後に埋め字も書きません。`LOAD FROM FILE` は空のファイルのオフセット 1 でも ORA-22994 です。`COPY` では、READ ONLY で開いた書き込み先や行をロックしていない書き込み先（`USQ060`、`USQ061`）の後です。`LOAD FROM FILE` ではそれらより先で、READ ONLY で開いた一時 LOB の書き込み先（`USQ062`）と開いていない BFILE（`USQ008`）の後です。
  - メッセージは "ORA-22994: source offset is beyond the end of the source LOB" です。NLS_LANG が他の言語のときは文を拒否します。データベースを使うときは、`COPY` はそのまま送り、残りのない `LOAD FROM FILE` は求められた量で送るので、データベースがこれらのエラーを返します。
  - テスト：`lob_after_the_end_of_the_source`（インタープリタと Java）と `lob_copy_and_load_after_the_end_84_38`（tests/oracle.rs）。
- `DESCRIBE` は属性をそれぞれのホスト変数に入れ、SQLERRD(3) がその数を示します（13-18、13-19）。`DIRECTORY` と `FILENAME` は入るように切り詰め、そのとき標識変数は元の長さを得ます。`CHUNKSIZE` は、データベースが決めるので拒否します。
- `ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER` は、バッファリングが有効かどうかを記録します。書き込みはすぐに行いますが、LOB Buffering Subsystem と同じく、そのようなロケータでの `ASSIGN`、`READ`、`WRITE` 以外の文、終わりより後への書き込み、`FLUSH` の前の `DISABLE BUFFERING` と `COMMIT` は拒否します（13-7、13-11）。

マニュアルがエラーとし、どのエラーかを述べていないものは、実行を止めます：

- 初期化されていない LOB や BFILE、割り当てられていないロケータ。
- `APPEND`、`ASSIGN`、`COPY` で型が違うこと。
- 内部 LOB だけのところでの BFILE やその逆。
- READ ONLY で開いた LOB や BFILE への書き込み。
- 開いていないものを閉じること。
- LOB が開いているときの `COMMIT`（13-9）。
- 一つの文で異なるデータベースのロケータを混ぜること（13-7）。
- 別の接続や別の実行時コンテキストの文が得たロケータを使うこと。`INSERT`、`UPDATE`、問合せのホスト変数としても同じです（13-3、13-7）。データベースを使うときも拒否します。
- 4 GB を超える量やオフセット（13-7）。

マニュアルが述べていないことも実行を止めます：

- `ALLOCATE` が与えた、どの表にもない空の LOB の変更。
- 行がロックされていない表の LOB の変更（ロックは `FOR UPDATE`、またはそれを返した `RETURNING` のある `INSERT` や `UPDATE` が行います。13-5）。
- `COMMIT`、`ROLLBACK`、データ定義文でトランザクションが終わった後の表の LOB のロケータ（13-3）。
- 開いているものを開くこと。

`ROLLBACK` は開いている LOB を捨てます（13-9）。

これらの規則は、1 つの接続のトランザクションについてのものです。`CONTEXT USE` の各実行時コンテキストは自分の接続を持ち（12-6、12-7）、`AT` の名前もそれぞれ 1 つの接続です。別のコンテキストや接続の `COMMIT`、`ROLLBACK`、データ定義文は、LOB にも、開いているかどうかにも、ロケータにも影響しません。

**影響を受けるプログラム：** 複数のコンテキストまたは接続で LOB を使い、応答で実行するプログラムです。

- 以前の版では、別のところの LOB が開いているか `FLUSH` されていないと `COMMIT` で止まり、別のコンテキストの `COMMIT` の後はロケータも拒否されました。今は実行できます。
- 以前の版では、`ROLLBACK` が別のところで開いている LOB も閉じたため、そこでの後の `COMMIT` は実行できました。今は LOB が開いたままなので止まります。`COMMIT` の前に閉じてください（13-9）。
- 以前の版では、別の接続のロケータを文が読めました。今は "has a locator which was got at the connection DB1, and the statement is at the default connection" というメッセージで止まります。ロケータを得た文と同じ `AT` を付けるか、`CONTEXT USE` でそのコンテキストにしてください。データベースを使うときも同じです。
- 以前の版では、データベースを使うとき、一つの文の二つのロケータが別の接続やコンテキストのものかどうかを調べませんでした。今は応答のときと同じく "as its locators are of different databases" というメッセージで止まります。二つのロケータを同じ接続で得てください。

ロケータに新しい LOB を与える文（`SELECT INTO`、`CREATE TEMPORARY`、`FILE SET`）は、どの接続でも実行できます。`ASSIGN` の二つのロケータは同じ接続のものでなければなりません（13-7）。ターゲットが別の接続の LOB を持っていたときは、先に `FREE` と `ALLOCATE` をしてください。PL/SQL のブロックと `CALL` はロケータを設定することがあるので、その中のロケータは調べません。

テスト：`a_transaction_of_another_session_leaves_the_lobs_13_3_13_7_13_9_12_6`、`a_locator_of_another_session_is_refused_13_3_13_7`、およびデータベースを使う `PST330`、`PST331`、`PST345`。

## Pro*COBOL の COMMIT

`COMMIT` では `COMMENT 'text'` と `FORCE 'text' [, integer]` は択一で、`RELEASE` は `COMMIT [WORK]` または `COMMENT` の後に書き、`FORCE` の後には書きません（G E-11）：
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`。
`COMMENT` 付きの `COMMIT` は通常の `COMMIT` と同じく現在のトランザクションを終えます。`COMMIT FORCE` は in-doubt トランザクションだけをコミットし、現在のトランザクションには影響しないので、FOR UPDATE のカーソルは閉じません（G 3-17、E-11）。

## DESCRIBE

列の名前とともに埋めるのは、Db2 の `SQLDA` だけです：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` と `length` は `SQLTYPE` と `SQLLEN` で、10 進数では精度と位取りです。問い合わせでない文は `columns = []` です。`columns` を持つエントリは `DESCRIBE` 専用なので、`OPEN` には `rows` を持つ別のエントリが必要です。`SQLN` が列の数より小さい場合、それを知らせるのは `SQLD` だけです。データベースがそうするなら `sqlcode = 236` を加えてください。文字または図形文字の列（`SQLTYPE` 448 から 473）には `ccsid` が必要で、`SQLDATA` の最後の 2 バイトに入ります。`FOR BIT DATA` では 65535 です。ラージオブジェクトは拒否します（エラーにします）。記述子を使う `OPEN`、`FETCH`、`EXECUTE` には、ポインタである `SQLDATA` と `SQLIND` が必要です。8 バイトで `X'0000'` から始まり、5〜6 バイト目にフラグ `X'0001'` を持つ `SQLNAME` はホスト変数配列を表し、7〜8 バイト目がその要素数です。行セットの `FETCH` にはこれが必要で、1 行の `FETCH` は最初の要素に入れ、`EXECUTE ... FOR n ROWS` は各配列から `n` 個を取ります。その最後の `SQLVAR` は行数のためのもので、フラグ `X'0002'` を持ちます。リトルエンディアンの規則で、そこにある整数、長さ、標識変数のバイト順は [openesql.md](openesql.md#sqlda-order-of-bytes) にあります。Db2 にも当てはまります。

## Pro*COBOL の記述子

`--precompiler-option DYNAMIC=ANSI`（または `MODE=ANSI`）を指定すると、Pro*COBOL は ANSI 動的 SQL の記述子を自分で保持します（Pro\*COBOL Programmer's Guide 10.2、第 10 章）。このオプションがなければ拒否されます。

- 受け付けるもの：`ALLOCATE`、`DEALLOCATE`、`SET`、`GET DESCRIPTOR`、`DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`、および `EXECUTE` と `OPEN` の `USING [SQL] DESCRIPTOR`、および `FETCH`、`EXECUTE`、`OPEN` の `INTO [SQL] DESCRIPTOR`。
- `EXECUTE` と `OPEN` の `INTO DESCRIPTOR` は `RETURNING` のホスト変数のためのものです（10-17、10-18）。[RETURNING を記述子に受け取る](#returning-を記述子に受け取る) を参照してください。
- 記述子はプログラムの実行中ずっと存在し、`GLOBAL` のものはすべてのファイルから、`LOCAL` のもの（既定）は割り当てたファイルからのみ見えます。

`DESCRIBE OUTPUT` には `columns` を持つ回答が必要で、各列にデータベースが示す内容を書きます：

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` はデータベースが返す型コードです：`TYPE_CODE=ORACLE` では Oracle の型、`TYPE_CODE=ANSI` では Table 10-1 の ANSI コードまたは Oracle コードの負の値です。`oracle-length` は `LENGTH` で、NCHAR では文字数、それ以外はバイト数です。ほかは任意です：

- `precision`、`scale`；
- `nullable`（列が NULL を持てるなら 1）；
- `octet-length`、`internal-length`、`character-set`；
- `national-character`（NCHAR または NVARCHAR2 なら 2、文字列の列なら 1、それ以外は 0）。

列には Db2 の `type` と `length` か、これらかのどちらかを書き、両方は書きません。`DESCRIBE INPUT` は `COUNT` とバインド変数の名前（文のテキストに書かれているとおり）を返します。

項目の DATA は、その TYPE により Table 11-2（11-12）のコードのとおりに変換されます：`TYPE_CODE=ORACLE` ではそのコード、`TYPE_CODE=ANSI` では Table 10-1（10-3）のコードまたは Oracle コードの負の値です。値セマンティクスでは、TYPE を DATA より前に設定しなければなりません。`PIC X(n)` のホスト変数では、`EXEC SQL VAR` で与えたのと同じです（4-6 から 4-8）：

- VARCHAR（9）と VARRAW（15）はデータの前に 2 バイトの長さフィールドを持ちます；
- LONG VARCHAR（94）と LONG VARRAW（95）は 4 バイトのものを持ちます；
- その長さフィールドは、SQLLIB が読み書きするとおりマシンのバイト順です（19c、F.1.2、GUID-5EBBE48C）。`EXEC SQL VAR` と同じです（「Pro*COBOL の EXEC SQL VAR と ARRAYLEN」を参照）。IBM の規則では上位バイトが先、Micro Focus の規則では下位バイトが先で、DATA と REF DATA、送るときと取り出すとき、GET DESCRIPTOR のいずれも同じです。テスト：`ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`（sql/cases.rs、Java ランタイムでも実行）と、データベースを使う `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl`；
- RAW（23）と LONG RAW（24）はバイトそのままです；
- NUMBER（2）は Oracle の内部形式のバイトです（4-7）。`EXEC SQL VAR ... IS NUMBER` と同じで、Table 11-2 はこれに `PIC X(n)` を与えています。

VARCHAR2（1）は、どの MODE でも `PIC X(n)` に使えます。Table 11-2 は各コードにどの COBOL のデータ型が対応するか（「PIC X(n) when MODE=ANSI」はそれだけで VARCHAR2 になるもの）を示すもので、設定できるコードを限るものではありません：「you must set the type to be the external type of your host variable」（10-12）。Sample Program 12 は DYNAMIC=ANSI だけで `PIC X(80)` に 1 を設定し（10-22 から 10-25）、Method 4 のサンプルも 1 に変換します（11-16）。8.1.5 から 26 のガイドは同じ表とサンプルを持ち、8.0.5 には ANSI 動的 SQL がありません。

出力の項目は、`FETCH` の前に TYPE と LENGTH だけがあればよく、設定しても `DESCRIBE OUTPUT` から得てもかまいません。DATA がなければ `FETCH` は各値を TYPE と LENGTH に従って項目に保ち、`GET DESCRIPTOR ... DATA` はそれを、ほかのホスト変数と同じように自分のホスト変数にコピーします。`PIC X` には数値が文字になり、入りきらなければ切られて `SQLWARN1` が立ちます。ガイドは出力を「before doing a FETCH」設定し、「After the FETCH of the output descriptor, use GET DESCRIPTOR to access the returned data」と述べ（10-4）、ANSI の値セマンティクスは「makes a copy」、そうしないのは `REF DATA` だけです（10-5）。Sample Program 12 はこうしており（10-24、10-25）、8.1.5 から 26 のどのガイドも同じです。

NULL がエラーになるのは、標識変数のないホスト変数に入るときだけです（10-12、10-13）。

- `FETCH` は NULL を項目に保ち、0 を返します。その後、INDICATOR のない `GET DESCRIPTOR ... DATA` は ORA-01405、SQLSTATE 22002 になり、INDICATOR があれば 0 と -1 になります。
- `REF DATA` では `FETCH` がホスト変数に直接入れるので、`REF INDICATOR` がなければ `FETCH` が ORA-01405 になります（10-6、5-4）。
- テスト：`a_null_of_a_descriptor_is_of_get_10_13`。

`REF DATA`、`REF INDICATOR`、`REF RETURNED_LENGTH` はホスト変数のアドレスを保ちます：「Reference semantics uses the addresses of your host variables」（10-6）。

- 保つのは `SET` の時点のアドレスです。パラメーターでは、その `CALL` の引数です。その `CALL` が終わった後も、後の `CALL` の引数が違っても変わりません。`SET` の後の `SET ADDRESS OF` でも動きません。
- 入力の項目は、文を実行する時点のホスト変数の値を送ります。`REF` のない `DATA` と `INDICATOR` は `SET` の時点の値を送ります。
- 記憶域がもうない場合、プログラムは `FETCH`、`EXECUTE`、`OPEN` で止まります：`CANCEL` の後、および LOCAL-STORAGE と `BY CONTENT` の引数では呼び出しが終わった後です。そのようなアドレスで何が起こるかを書いたページはありません。
- Micro Focus のパラメーター付き節のパラメーター（`PERFORM S(REFERENCE X)`）に `REF` を使うと、Java への変換は拒否します。Java では、パラメーターが引数と記憶域を共有するのはその `PERFORM` の間だけです。`run` は引数のアドレスを保ちます。テスト：`ref_of_a_section_parameter_10_6`（run）、`ref_of_a_section_parameter_is_refused_in_java_10_6`。
- テスト（run、コンパイルしたプログラム、Java）：`ref_of_a_descriptor_keeps_an_address_10_6`。

記述子の数値（COUNT、`VALUE` の番号、TYPE、LENGTH など）は `PIC S9(9)` か `PIC S9(4)`、標識と RETURNED_LENGTH は `PIC S9(4)` の項目で、どれも COMP か COMP-5 です：

- ガイドは COMP と書いています（10-4、10-5）。COMP-5 は Table 4-6（4-12）で "byte-swapped integer" として COMP と並び、COMP-5=yes（Getting Started for Windows 10.2、2-2）や MAKESYN "COMP-5" = "COMP"（19c、F.1.2、GUID-5EBBE48C）は COMP を COMP-5 にします；
- 符号のない項目は拒否します。"Only signed numbers (PIC S...) are allowed"（4-13、注 4）とあるためです。ほかの用途や大きさも拒否します。このような項目を受け付ける readme は、データを持つホスト変数についてで、記述子の数値についてではありません。後者の宣言は、ガイドではどれも符号付きです（10-4、10-5）；
- テスト `ansi_numbers_in_comp5_10_4_4_12_f_1_2`（run と Java。IBM と Micro Focus の規則、MAKESYN を使う場合）。Oracle データベース用は `tests/oracle/ansivarmf.cbl` です。

項目の標識は標識変数の規則に従います（10-12。ホスト変数は `PIC S9(4) COMP`、10-4）。`REF INDICATOR` でも `GET DESCRIPTOR ... = INDICATOR` でも同じです：

- 切り詰めた値では、その値の長さになります。2 バイトの整数に入らない長さなら -2 です（4-19、5-3）；
- DATA のない項目の LENGTH、切り詰め、標識、RETURNED_LENGTH は同じ単位で数えます：「In characters for NCHAR, and otherwise in bytes」（10-12）。NATIONAL_CHARACTER が 2 の項目は UTF-16 の文字数、文字の項目は NLS_LANG の文字セットのバイト数、RAW 型の項目はそのままのバイト数です；
- 文字の項目に対する記述ファイルのテキストに ASCII 以外の文字があり、記述ファイルが NLS_LANG を示さない場合は、バイトがわからないため `FETCH` で拒否します。プログラムがその項目を取り出さない場合や、標識だけを取り出す場合も同じです；
- NATIONAL_CHARACTER が 2 で DATA のない項目の RETURNED_OCTET_LENGTH は拒否します（点 `USQ093`）。どの文字セットのバイト数かをガイドが述べていないためです；
- 2 バイトの整数には入るが `REF INDICATOR` の PICTURE には入らない長さは、ホスト変数に何かが入る前に拒否します；
- `REF DATA` と `REF INDICATOR` の組は標識変数を持つホスト変数なので、MODE=ORACLE でも切り詰めはエラーになりません；
- テスト `indicator_minus_2_in_ansi_descriptors_10_12_10_13_4_19_5_3` と `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`（run と Java）。Oracle データベース用は `tests/oracle/indminus2-ansi.cbl` と `tests/oracle/ansinchar.cbl`、JA16SJIS 用は `tests/oracle-sjis/indminus2-ansi-82a0.cbl` と `ansinchar-82a0.cbl` です。

次のものは、マニュアルが述べていないので拒否されます：

- VARNUM（6）、DATE（12）。その Oracle の内部形式を持つ COBOL のデータ型はありません（Table 4-3、4-4）。また ANSI の型 NUMERIC、SMALLINT、REAL、DOUBLE PRECISION、DATE、CHARACTER VARYING。マニュアルがどの COBOL のデータ型に対応するかを述べていないからです；
- `TYPE_CODE=ANSI` で値のない LENGTH（既定の長さはマニュアルにありません）。VARCHAR2（1）と LONG（8）以外の RETURNED_LENGTH。「固定長文字型では未定義」だからです（10-12、10-19）。`PIC S9(9) COMP` の RETURNED_LENGTH。10-4 は認めず、10-6 の例は使っています；
- 実行時のエラーが何か：COUNT より大きく WITH MAX 以下の n の SET VALUE n、COUNT がバインド変数の数と違う記述子での OPEN や EXECUTE、バインド変数のある文で USING のない OPEN（10-18）。Table 8-4 には「07008 invalid descriptor count」と「07009 invalid descriptor index」がありますが、どの文がそれを返すかはありません。
  - 8.1.5 から 26 までの Programmer's Guide（第 10 章、付録 E、Table 8-4）、Release Notes 12.1 から 23、Getting Started 8.1.6 から 10.2、Pro\*COBOL Supplement、Pro\*C/C++ Programmer's Guide 1.8、SQL Language Reference 19、23、26 を調べました；

`FETCH ... USING DESCRIPTOR` は `INTO DESCRIPTOR` として扱います：10-7 の例は USING、10-19 の構文は INTO と書いています。

### 記述子のエラー

次の文は SQLCODE と SQLERRMC のエラーで終わり、何もしません。`WHENEVER SQLERROR` にも届きます（Database Error Messages 19、154-7）。Table 8-4 にこれらの SQLSTATE はありません。

| SQLCODE | いつ | 例 |
| --- | --- | --- |
| -2145 | 記述子が割り当てられていない、または解放済み：SET、GET、DESCRIBE、USING、INTO、DEALLOCATE。同じ名前の `LOCAL` と `GLOBAL` は別の記述子です | `PST108`、`PST251`、`PST252` |
| -2146 | 割り当て済みの記述子の ALLOCATE | `PST102`、`PST253` |
| -2147 | n が 1 より小さいか WITH MAX より大きい SET VALUE n、n が 1 より小さい GET VALUE n | `PST110`、`PST111`、`PST254` |
| -2148 | 1 より小さいか WITH MAX より大きい SET COUNT | `PST112`、`PST113`、`PST255` |
| -2150 | LENGTH = 0 の SET | `PST258` |

n が COUNT より大きく WITH MAX 以下の GET VALUE n は「データが見つからない」、つまり 1403 か 100 です（10-11）。WITH MAX より大きいときは決まっていません。SQL-02147 は GET のものでもありますが、その番号は COUNT よりも大きく、どちらになるかを述べるページがないからです。プログラムはそこで止まります（`USQ124`、`PST254`）。`--unspecified USQ124=unguaranteed` では「データが見つからない」になり、警告を出します（`PST263`）。例は `apps/cobaltite-cli/tests/oracle-statements/` のプログラムです。テスト：`errors_of_descriptors_sql_02145_to_02150`。

WITH MAX より項目数の多い DESCRIBE INPUT または OUTPUT（その記述子には Pro\*COBOL の `--precompiler-option DYNAMIC=ANSI` が必要です）は点 `USQ161` です：Sample Program 12（10-22 から 10-23）はどちらの後でも 0 より小さい `COUNT` を読みますが、SQL-02149（Database Error Messages 19、154-7）は出力項目（または列）しか述べていません。既定ではプログラムは `DESCRIBE` で止まり、記述子は元の `COUNT` と項目を保ちます。`--unspecified USQ161=unguaranteed` では SQLCODE 0、SQLSTATE 00000、`COUNT` が項目数の負の数、項目なしで終わり、警告を出します。その後 `COUNT` が 0 より小さい `FETCH ... INTO DESCRIPTOR` は何も書き込まず、FETCH そのものとして終わります。

### RETURNING を記述子に受け取る

`EXECUTE` と `OPEN` の `INTO` 記述子の項目は、INSERT、UPDATE、DELETE の `RETURNING` のホスト変数に順に対応します（10-17、10-18）。どの項目にも `REF DATA` でホスト変数を与えます（10-14）。

```cobol
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 REF DATA = :RET
             END-EXEC.
           EXEC SQL EXECUTE S USING DESCRIPTOR 'in' INTO DESCRIPTOR
             'out' END-EXEC.
```

- 行がなければ NOT FOUND で、ホスト変数は元の値のままです。NULL は `REF INDICATOR` で -1 になります（`PST243`、`PST244`）。
- 文を実行する所で、実行する前に拒否するもの：COUNT がこれらのホスト変数の数と違う（`USQ041`）、`REF DATA` のない項目、RETURNING のない文の `INTO`、`INTO` のない RETURNING（`PST246` から `PST249`）。
- まだできないもの：10-14 の例のような `FOR n`、`REF DATA` の LOB などのハンドル。2 行以上は、静的な RETURNING と同じく拒否します（`PST250`）。
- テスト：`PST105`、`PST241` から `PST245`（データベースでの run、コンパイル、Java）、`returning_into_descriptor_10_17_10_18`。

### Method 4 の SQLDA

Oracle 動的 SQL Method 4 の SQLDA は、プログラム自身が宣言する集団項目で、名前にはコロンも引用符も付けません（Pro\*COBOL Programmer's Guide 10.2、第 11 章）：

- `DESCRIBE [SELECT LIST FOR] statement INTO group` と `DESCRIBE BIND VARIABLES FOR statement INTO group`；
- `OPEN`、`EXECUTE`、`FETCH` の `USING DESCRIPTOR group`。

これらの文がデータを得る方法：

- `DESCRIBE BIND VARIABLES FOR` は準備済み文のテキストからプレースホルダの名前を得るので、回答は要りません。
- `DESCRIBE SELECT LIST FOR` は `DESCRIBE OUTPUT` と同じく `columns` を持つ回答が必要で、SQLDA では `nullable` が必須、NUMBER の列では `precision` と `scale` も必要です。
- `OPEN` と `EXECUTE ... USING DESCRIPTOR` は SQLDA が指すバッファからバインド変数の値を読み、文のテキストにある名前で回答を照合します。
- `FETCH ... USING DESCRIPTOR` は SQLDA の型と長さに従って行をそれらのバッファへ入れます。

外部データ型ごとのバッファ：

- NUMBER (2)、FLOAT (4)、VARNUM (6)、VARCHAR (9)、ROWID (11)、DATE (12)、VARRAW (15)、RAW (23)、LONG RAW (24)、LONG VARCHAR (94)、LONG VARRAW (95) のバッファは、EXEC SQL VAR が与えるのと同じ形式で（11-12 の Table 11-2 はそのために第 4 章を参照しています）、VARCHAR などの長さフィールドはバッファの中にあります。この長さフィールドは EXEC SQL VAR と同じくマシンのバイト順です（後述）。そのため、型を変換しない NUMBER の列は Oracle の内部形式で取り出されます（11-14）。
- DECIMAL (7) には変換書式文字列が必要です：SELDFMT または BNDDFMT のアドレスに `PP.+SS` または `PP.-SS` を置き、その長さを SELDFMTL または BNDDFMTL に入れると、精度と位取りが決まります（11-7、11-8）。マニュアルは書式文字列をパック 10 進数だけに使えるとしているので、読むのは DECIMAL のときだけで、負の位取りは拒否されます。
- 拒否するもの：STRING (5) と CHARZ (97) は Table 11-2 が EXEC SQL VAR 専用としているため、UNSIGNED (68) は同表がサポートしないとしているため、DISPLAY (91) は SQLDA に位取りがないため拒否されます。

ここでの Method 4 のその他の扱い：

- SQLDA はフィールドの名前で見つけます（11-4 から 11-10）：SQLDNUM、SQLDFND、および OCCURS の表（SELDVAR または BNDDVAR）で、SELD*/BNDD* の V、FMT、VLN、FMTL、VTYP、I、H-VNAME、H-MAX-VNAMEL、H-CUR-VNAMEL、任意で I-VNAME、I-MAX-VNAMEL、I-CUR-VNAMEL を持ちます。SELDFCLP/BNDDFCLP と SELDFCRCP/BNDDFCRCP（予約、ゼロ、11-10）は見ません。`DESCRIBE statement INTO group` は `DESCRIBE SELECT LIST FOR` と同じです（11-17）。
- `CALL "SQLADR"` は BUFFER のアドレスを ADDRESS に入れ（11-10）、`CALL "SQLPRC"` と `CALL "SQLPR2"` は長さから精度と位取りを取り出し（11-14、11-15）、`CALL "SQLNUL"` はデータ型コードの最上位ビットを消して NULL 状態を返します（11-15）。SQLDA と同じく、インタープリタでもコンパイル済みプログラムでも動きます。
- DESCRIBE BIND VARIABLES FOR は SQLDFND（SQLDNUM より多ければ負、11-5）、プレースホルダの名前とその長さ（標識変数の名前も同様、`:NAME:IND` と書く）を設定し、データ型コードをゼロにします（11-11）。名前が示されない `?` プレースホルダには `?` を入れます。MAX-VNAMEL より長い名前はバッファの長さに切り詰められます：バッファには名前の先頭 MAX-VNAMEL バイトが入ります（Pro\*C/C++ Programmer's Guide 19、15.3.8、15.3.11。Pro\*COBOL Programmer's Guide 10.2、11-9、11-10 と同じ SQLDA です。標識変数の名前と BNDDI-MAX-VNAMEL も同じです）。長さの表には、保存された内容の NLS_LANG の文字セットでの完全な文字数が入ります（15.3.9、15.3.12；11-10、11-11）：バッファに収まる名前 `あ`（JA16SJIS の X'82A0'）を MAX-VNAMEL 10 に入れると 1 で、切り詰められた名前は保存されたバイトの完全な文字数です（`あい` の X'82A0' を 2 に入れると 1、`あいう` の X'82A082A282' を 5 に入れると 2）。切り詰められた名前の長さが切り詰めたものか全体かは点 `USQ160` です：既定では、その後でその CUR-VNAMEL の表を読むプログラムは DESCRIBE で止まり、`--unspecified USQ160=unguaranteed` では保存された切り詰められた部分の完全な文字数で実行し、警告を出します。RETURNING ... INTO を持つ文は拒否されます：Method 4 は DML RETURNING をサポートしません（11-1）。
- DESCRIBE SELECT LIST FOR は SQLDFND、名前、Table 11-1 の内部データ型コード（列が NULL を許すなら最上位ビットを立てる、11-8、11-15）、SELDVLN を設定します。SELDVLN は `oracle-length`、NUMBER では次の上位バイトが精度、下位バイトが位取りです（11-7、11-14）。負の位取りの書き方はマニュアルにありません。ここでは下位バイトを 2 の補数の符号付きバイトとします。Programmer's Guide 10.1 から 26、Pro*COBOL Supplement 1.8、Pro*C/C++ Programmer's Guide 1.8 にもありません。
- SQLPRC が「特定の SQL データ型」でゼロを返す（11-15）のは、ここでは位取りが -127 の型、つまり 11-15 の Table 11-4 の FLOAT、FLOAT(n)、REAL、DOUBLE PRECISION です。SQLPR2 はそのまま返します。
- FETCH は文字を左詰め、数値を右詰めにし（11-28）、標識変数を NULL なら -1、それ以外は 0、テキストが切り詰められたらその長さにします（11-8 は "a positive integer" とだけ述べています。その意味は下記）。記述の行の NUMBER は、行が列の位取りを示さないため、記述での書き方のまま文字バッファに入ります：NUMBER(7,2) の列の 482.50 はそこでは 482.5 です。
- テキストを切り詰めた FETCH は、ホスト変数への FETCH と同じく SQLWARN0、SQLWARN1 と SQLSTATE 01004 を設定し、WHENEVER SQLWARNING も働きます。
  - "This flag is set if a truncated column value was assigned to an output host variable"（10.2、8-9。8-23 の Table 8-4）。
  - SELDI にアドレスがないときは、標識変数のないホスト変数の規則に従います。MODE=ORACLE では、4-20 がエラーとし 5-5 がエラーでないとするため拒否します。DBMS=V7 か V8 では警告付きで切り詰めますが（7-4）、リリース 8.0 の `FOR :n` では拒否します（8.0.5、10-6）。
  - NUMBER は文字のバッファに合わせて切り詰めません。"If the host variable is too short for the number, scientific notation is used"（12.2、4-8）とあるので、123456789 は 6 バイトでは 1.2E08 です。ガイドに書き方がない場合、FETCH を拒否します。
  - テスト：`oracle_method_4_cut_text_warns_8_8_8_9_4_20`（run と Java）。データベースを使うものは `tests/oracle/method4ind.cbl`、JA16SJIS では `tests/oracle-sjis/method4ind-82a0.cbl` です。
- SELDI/BNDDI のアドレスの標識変数は 2 バイトの整数です。`PIC S9(4) COMP`、バイトスワップのプラットフォームでは COMP-5 で、FETCH、OPEN、EXECUTE とも同じです。
  - これは "data buffers that store indicator-variable values" であり（10.2、11-8。26、GUID-50504330）、"an indicator variable must be declared as a 2-byte integer" です（5-3）。Figure 11-1（11-4）、11-29 のホスト表、Sample Program 10（11-32、11-33。26、GUID-C057FFDB）もそう宣言しています。
  - 切り詰めたテキストの正の整数はその長さで、32767 を超えると -2 です。どちらも推定です。5-3 が標識変数についてそう述べ、第 11 章が挙げるのは -1、0、正の整数だけです。
  - 長さはバイト数で、これも推定です。5-3 は "in characters, instead of bytes, for multibyte Globalization Support host variables" と述べますが、それは PIC N と PIC G で（4-23）、動的 SQL はそれらを受け付けません（"No Dynamic SQL"、4-29）。したがって 5-3 との食い違いはありません。2 バイト文字のテキストを持つ `PIC X` のバッファは、静的な FETCH の `PIC X` のホスト変数と同じくバイト数を受け取ります。
  - EXECUTE と FETCH の `FOR :n` では、項目 j の次の行の要素は前の要素の SELDVLN(j)/BNDDVLN(j) バイト後（11-29）、その標識変数は前の 2 バイト後です。Pro\*C はそこに `short` の配列を渡します（Pro\*C/C++ Programmer's Guide 19c、15.6.19、GUID-94EB52EA）。
  - リトルエンディアンの規則（Micro Focus）で、標識変数が COMP、BINARY、COMP-4 の項目か、それで始まる集団項目なら、長さフィールドと同じく点 `USQ053` で、どのレベルでもプログラムの実行前に `CALL "SQLADR"` で拒否します。SQLLIB はマシンのバイト順で書くため、長さ 9 は 2304 に見えます。"For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（11-3）。COMP-5 なら動き、[COMP5=YES](procobol-options.md#procobol-comp5) を指定したときの COMP と、`MAKESYN "COMP-5" = "COMP"`（19c、F.1.1、GUID-68A666E6）のもとの COMP も動きます：テスト `oracle_method_4_indicators_big_endian_usq053_11_3`。
  - 大きさや形式が違う、または符号のない数値項目の標識変数、たとえば 11-18 の例の `SEL-DI PIC S9(9) COMP` は点 `USQ095` で、プログラムの実行前に `CALL "SQLADR"` で拒否します（[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。`PIC X` の領域やほかの方法で設定したアドレスのように CALL から分からないものは拒否せず、そこでは 2 バイトを使います。
  - アドレスが `PIC S9(18)` で SELDFILL1 と SELDFILL2 を持つ 64 ビットの SQLDA（26、Figure 11-1）も、32 ビットのものと同じように動きます。
  - テスト：`oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8` と `oracle_method_4_indicators_of_other_sizes_usq095_11_18`（`crates/cobaltite-interp/tests/sql/cases.rs`、run と Java）。データベースを使うものは `tests/oracle/method4ind.cbl` と `method4for.cbl`（run、コンパイル、Java）です。
- INTEGER (3) のバッファと標識変数は、規則が示すマシンのバイト順（`run.byte-order`）で読み書きします。この規則がないとプログラムは拒否されます。
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（10.2、11-3。26、GUID-55C667BD）。Table 11-2（11-12）もそうしたプラットフォームでは INTEGER に COMP5 を挙げています。
  - そのため IBM の規則（ビッグエンディアン）では Figure 11-1 のとおり COMP で動き、Micro Focus の規則（リトルエンディアン）ではバッファは COMP-5 です。そこで 1 を持つ COMP のバッファは 16777216 と読まれ、SQLLIB も同じように読むはずです。
  - 型はバッファの USAGE から取りません。SQLADR はアドレスしか渡さないためです。
  - COMP-5 の SQLDA のフィールドは COMP と同じくバイトに収まる値を何でも持てるため、NULL を許す列に DESCRIBE が SELDVTYP に立てる上位ビット（11-8）も収まります。
  - `crates/cobaltite-interp/tests/sql/cases.rs` の `oracle_method_4_integer_byte_order` で固定しており、Java ランタイムも同じテストを実行します。データベースでは `apps/cobaltite-cli/tests/oracle/method4mf.cbl`（COMP-5 と Micro Focus の規則にした `method4.cbl`）で固定しています。
- そうしたバッファにある VARCHAR (9)、VARRAW (15)、LONG VARCHAR (94)、LONG VARRAW (95) の長さフィールドも、同じくマシンのバイト順で読み書きします。
  - Table 11-2（11-12）の注 2："Include the n-byte length field"。Pro*COBOL はこれを `PIC S9(4) COMP` と宣言します（10.2、4-21）。
  - `COMP-5=yes` ではプリコンパイラが生成する項目は COMP-5 になり、`COMP-5=no` では "precompiled files generally do not run on Intel platforms" です（Getting Started for Windows 10.2、2-2）。したがって SQLLIB は長さフィールドをマシンのバイト順で読みます。
  - そのため Micro Focus の規則では長さフィールドは COMP-5 でなければなりません。`CALL "SQLADR"` のバッファが 2 または 4 バイトの COMP、BINARY、COMP-4 の項目で始まる集団項目なら、値にかかわらずプログラムの実行前に拒否します。バイトを入れ替えて読むと 256 は 1 になり、`COMP-5=no` でどうなるかはマニュアルにありません。EXEC SQL VAR と同じく点 `USQ053` で、どのレベルでも拒否します（テスト `oracle_method_4_length_fields`：既定レベル、`unguaranteed`、`measured`）。
  - オプション COMP5 を指定しないと `PIC X(n) VARYING` の -LEN は COMP になり、これらの規則では `CALL "SQLADR"` に渡した VARYING 項目も同じく拒否します。[COMP5=YES](procobol-options.md#procobol-comp5) を指定すると -LEN と COMP の長さフィールドは COMP-5 になり、こうしたバッファも動きます（テスト `comp5_converts_comp_items_a96113_04_2_2`）。
  - EXEC SQL VAR の長さフィールドも同じ順です。リトルエンディアンの規則での COMP の長さフィールドは点 `USQ053` です（「Pro*COBOL の EXEC SQL VAR と ARRAYLEN」を参照）。
- FLOAT (4) のバッファはプログラムの COMP-1 または COMP-2 です（Table 11-2、11-12）。IBM の規則では 16 進浮動小数点、Micro Focus の規則では 2 進浮動小数点です（`run.floating-point`）。
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system"（10.2、11-14）。
- どちらも `crates/cobaltite-interp/tests/sql/cases.rs` の `oracle_method_4_length_fields` と `oracle_method_4_float` で固定し、Method 4 以外の COMP-1 と COMP-2 のホスト変数は `comp_1_and_comp_2_host_variables` で固定しています。Java ランタイムはこの 3 つを実行し、バイト単位で同じ結果になります。
- 未解決：SQLDA 自体のフィールド（SQLDNUM、SELDV、SELDVLN など）は USAGE どおりに読むため、11-3 の同じ注記がそこにも COMP5 を求めているにもかかわらず、リトルエンディアンの規則でも COMP の SQLDA が動きます。そうしたプラットフォームの実際の SQLLIB はおそらく読み違えますが、その動作を述べたページはなく、ここでは SQLLIB より寛容です。
- プレースホルダの数が SQLDNUM と違うときの OPEN や EXECUTE は、どうなるかマニュアルにないため拒否されます。
- Method 4 のフィールドの短い一覧にあった SELLN、SELTYP、SELPREC、SELSCL、SELNUL、SELNAM は、Programmer's Guide 8.0.5 から 26 のどの Method 4 の SQLDA にもありません。SELTYP、SELPREC、SELLEN、SELNAME は ANSI 動的 SQL の項目で（10-6）、SELSCL と SELNUL はまったく出てきません。

<a id="procobol-descriptor-points"></a>

### 名前の切り詰めと WITH MAX を超える DESCRIBE

Oracle の動的 SQL Method 4 の名前がバッファより長いときは MAX-VNAMEL バイトに切り詰められ、長さの表には NLS_LANG の文字セットでの名前の完全な文字数が入ります：JA16SJIS の `あ` を MAX-VNAMEL 10 に入れると 1 です（Pro\*C/C++ Programmer's Guide 19、15.3.8、15.3.9；Pro\*COBOL Programmer's Guide 10.2、11-9、11-10）。切り詰められた名前の CUR-VNAMEL が切り詰めた名前の長さか全体の名前の長さかは点 `USQ160` です：その後でその表を読むプログラムは DESCRIBE で止まり、`--unspecified USQ160=unguaranteed` では保存された切り詰められた部分の完全な文字数を警告付きで得ます。DESCRIBE INPUT または OUTPUT の項目が WITH MAX より多いの（その記述子には Pro\*COBOL の `--precompiler-option DYNAMIC=ANSI` が必要です）は点 `USQ161` です：既定では DESCRIBE でプログラムが止まり、`--unspecified USQ161=unguaranteed` では COUNT が項目数の負の数、SQLCODE 0、SQLSTATE 00000、項目なしになり、その記述子への FETCH は何も書き込みません。

CUR-VNAMEL の読みとして数えるものは、COBOL の文、ブロックの終わり、およびそのバイトがフィールドを覆う EXEC SQL 文のホスト変数です：PL/SQL ブロック（`<< label >>` のラベルの有無を問わない）の式や呼び出しの引数、CLOSE や FETCH のカーソル変数、PREPARE や EXECUTE IMMEDIATE のテキストのホスト変数、コンテキスト、文や宣言したカーソルの AT のホスト変数、記述子名のホスト変数、また OPEN のとき FOR のホスト変数を除いた USING のホスト変数が空ならそのカーソルが宣言したホスト変数です。ホスト変数に値を与えるだけのブロック（`:WS-N := 1`）、GET DESCRIPTOR の対象、ALLOCATE、LOB READ の INTO のホスト変数は数えません。ラベル付きの PL/SQL ブロックは他のブロックと同じくブロックで、データベースでもラベルのないブロックと同じくブロックとして送られます。またラベル付きブロックの SQLERRD(3) の行数は EXECUTE IMMEDIATE や PREPARE と EXECUTE の後で 1 です。

```cobol
01 DISP PIC -(8)9.
01 BNDDSC.
    05 SQLDNUM PIC S9(9) COMP.
    05 SQLDFND PIC S9(9) COMP.
    05 BNDDVAR OCCURS 1 TIMES.
       10 BNDDV PIC S9(9) COMP.
       10 BNDDFMT PIC S9(9) COMP.
       10 BNDDVLN PIC S9(9) COMP.
       10 BNDDFMTL PIC S9(4) COMP.
       10 BNDDVTYP PIC S9(4) COMP.
       10 BNDDI PIC S9(9) COMP.
       10 BNDDH-VNAME PIC S9(9) COMP.
       10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDI-VNAME PIC S9(9) COMP.
       10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDFCLP PIC S9(9) COMP.
       10 BNDDFCRCP PIC S9(9) COMP.
01 XBNDDV. 05 BND-DV PIC X(10).
01 XBNDDHVNAME. 05 BND-DH-VNAME PIC X(10).
01 XBNDDIVNAME. 05 BND-DI-VNAME PIC X(10).
01 WS-ALIAS REDEFINES BNDDSC.
    05 FILLER PIC X(34).
    05 WS-N PIC S9(9) COMP.
01 DYN-STATEMENT PIC X(80) VALUE
    "SELECT ENAME FROM EMP WHERE COMM < :DEPARTMENT".
01 CNT PIC S9(9) COMP VALUE 77.
PROCEDURE DIVISION.
    MOVE 1 TO SQLDNUM IN BNDDSC.
    MOVE SPACES TO BND-DV BND-DH-VNAME BND-DI-VNAME.
    MOVE 5 TO BNDDH-MAX-VNAMEL(1).
    MOVE 5 TO BNDDI-MAX-VNAMEL(1).
    CALL "SQLADR" USING BND-DH-VNAME BNDDH-VNAME(1).
    EXEC SQL PREPARE SQLSTMT FROM :DYN-STATEMENT END-EXEC.
    EXEC SQL DESCRIBE BIND VARIABLES FOR SQLSTMT INTO BNDDSC END-EXEC.
    MOVE SQLDFND IN BNDDSC TO DISP.
    DISPLAY "DFND " DISP.
    DISPLAY "NAME [" BND-DH-VNAME "]".
    MOVE BNDDH-CUR-VNAMEL(1) TO DISP.
    DISPLAY "CUR " DISP.
    EXEC SQL EXECUTE <<LBL>> BEGIN :WS-N := 1; END; END-EXEC.
    EXEC SQL ALLOCATE DESCRIPTOR 'out' WITH MAX 2 END-EXEC.
    EXEC SQL PREPARE S FROM 'SELECT A, B, C FROM T' END-EXEC.
    EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'out' END-EXEC.
    EXEC SQL GET DESCRIPTOR 'out' :CNT = COUNT END-EXEC.
    MOVE CNT TO DISP.
    DISPLAY "COUNT " DISP.
    STOP RUN.
```

このプログラムの入力の記述の答え：

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = 'EXECUTE <<LBL>> BEGIN :WS-N := 1; END'
sqlcode = 0
sets = { WS-N = 1 }

[[sql]]
statement = 'DESCRIBE OUTPUT S ...'
columns = [{ name = 'A', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'B', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'C', oracle-type = 1, oracle-length = 10, nullable = 1 }]
```

`--unspecified USQ160=unguaranteed USQ161=unguaranteed` で実行すると、プログラムは `DFND` 1、`NAME [DEPAR     ]`、`CUR` 5、`COUNT` -3 を表示します。既定では、読み取る切り詰められた名前の DESCRIBE、または WITH MAX を超える DESCRIBE OUTPUT で止まります。[未指定の動作](../../unspecified-behaviour.md#exec-sql-の点)を参照してください。

## Pro*COBOL の WHENEVER

`WHENEVER` の範囲は位置で決まります：同じ条件の別の `WHENEVER` に置き換えられるまで、ソースファイルの最後まで、それが書かれたプログラムの後のプログラム単位にある SQL 文にも及びます（G 8-15、E-69）。その動作は文の所に置かれるので、ラベルが指す段落は文のあるプログラムのものです。その名前の段落がそこになければ、未定義です。未定義の名前は、範囲内の文がそれを使うとき、実行の前に拒否されます：`DO PERFORM` は範囲内の各文の後に PERFORM を置き（Pro*COBOL Programmer's Guide 12.2、8-14）、「the usual rules for PERFORMing a paragraph」が適用され（8-15）、プログラム単位にないものを指す動作は「at compile or run time」のエラーです（8-17）。ガイドにも Error Messages にもこれに対するプリコンパイラのメッセージはないので、報告するのはコンパイラです。範囲内に文がなければ PERFORM はなく、何も拒否されません。

`DO PERFORM` や `GOTO` がプログラムにない段落を指すときは、引き続き実行の前に拒否し、メッセージで理由とすべきこと（その節か段落を定義する）を示します。拒否を動作が起きる時点まで遅らせるオプションはありません。そのようなプログラムを受け付けるコンパイラはないからです。

- Pro\*COBOL はそこに普通の PERFORM を生成し、「the usual rules for PERFORMing a paragraph or section」が適用されます（Programmer's Guide 26、GUID-CA276F71；19c 8.3.9.1、8-15）。`GOTO` は「branches to the specified paragraph or section」です（GUID-3BA38460；19c 8.3.8.9、8-14）。
- COBOL コンパイラは宣言されていない手続き名を COBCH0348 として拒否します（Visual COBOL 12.0 Messages、ovb1742952362934；SE 4.0 SP2 emsynt 0348）。重大エラーは「the compiler will not generate code unless corrected」のエラーで（SE 4.0 SP2 emsynt）、指令で重大エラーに上げたものでない限り、CHANGE-MESSAGE でも重大エラーは下げられません（Object COBOL Developer Suite 4.2 と SE 4.0 SP2、cyadir.htm、CHANGE-MESSAGE）。
- テスト用の代替プログラムのために拒否を遅らせる案は検討のうえ却下しました（ユーザーの決定）：コンパイラが受け付ける動作ではなく、マニュアルの根拠もありません。
- `cobaltite check` は実行の前にこれを報告します：ID `check.names.no-procedure` のエラーで、文は同じ、位置は WHENEVER のラベルです（プログラムに理解できなかったテキストがあるときは、注記つきの警告）。インタプリタ、Java、ネイティブコードはこの拒否を共有します：三つとも使う lowering で出るからです。テスト：`whenever_of_pro_cobol`、`check_a_whenever_of_pro_cobol_without_its_paragraph`。調査記録：[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)。

## Pro*COBOL の表としての副問合せ

INSERT、UPDATE、DELETE の表は副問合せでもよく（G E-23、E-40、E-64）、その行はビューと同じく基表の行です。

SQL Language Reference 23（CREATE VIEW の「Notes on Updatable Views」と DELETE）によれば、問合せが次のものを持つビューの行は、INSTEAD OF トリガーを通してしか変更できず、副問合せにはそのトリガーがありません：

- 集合演算子、DISTINCT、集計関数や分析関数；
- GROUP BY、ORDER BY、CONNECT BY、START WITH 句；
- 列の並びの中の副問合せ。

またこれらの文の副問合せは ORDER BY をまったく持てません（DELETE）。データベースはそのような文を拒否するので、その答えはエラー（負の SQLCODE）でなければならず、ほかの SQLCODE の答えは記述のエラーです。

- HAVING は、その行がグループなので GROUP BY と同じに扱います。
- 集計関数はそのマニュアルの一覧（「Aggregate Functions」）のもので、分析関数は `OVER` で分かります。
- `FROM` の中の問合せも調べます。

結合、ほかの関数（データベースにはユーザーの集計関数があり得ます）、式の行がどうなるかはデータベースによるので、これらは答えが何が起こるかを示します。それはどの表がキー保存か（CREATE VIEW、DELETE の ORA-01752）、どの関数が集計関数か、式を参照する UPDATE が何をするか（マニュアルは「update base table rows」できないとしか言いません）によります。Oracle Database Administrator's Guide 19c の 24.1.5（「DML Statements and Join Views」）は同じ規則を UPDATE では ORA-01779、INSERT では ORA-01776 として述べ、SQL Language Reference 26（「Using Subqueries」）は副問合せが `INSERT`、`UPDATE`、`DELETE` で表の代わりになれると言います。したがって、二つ以上の表の副問合せは拒否せず、その答えかデータベースが決めます。

`FOR UPDATE` 句や `FOR READ ONLY` 句を持つ副問合せ、または MODEL 句や `WITH READ ONLY` のように中に解析されないものがある副問合せは、その行を変更できるかをマニュアルが述べていません。データベースがなければ、その文は実行時に拒否します。

- `FOR UPDATE` について SQL Language Reference 23（SELECT）は「in general not supported on views」で、オプティマイザがビューをマージする場合は成功し得るとしか言いません。
- 決めるのは [`[database]`](databases.md#procobol-のデータベース) のデータベースだけで、答えはその代わりになりません。
- Oracle Database Free 23 は、そこでの `FOR UPDATE` と `FOR READ ONLY` に ORA-00907、`WITH READ ONLY` に ORA-42399、MODEL に ORA-01732 を返しました（apps/cobaltite-cli/tests/oracle/subquery.cbl）。

## Pro*COBOL の文と指令がここで行うこと

これらの文と指令は Pro\*COBOL 10.2 Programmer's Guide（「G」）のとおりに実行します。どれも 10.2 と 10.1 の Guide に照らし、それらが詳しいところでは Pro\*COBOL 1.8 Supplement と Precompilers 1.8 Programmer's Guide にも照らしました。どれにもテストがあります。

| 文または指令 | ここで行うこと | ページ | テスト |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | プリコンパイラの動きだけを指定するものは無視し、プログラムの動作を変えるものは、どの部にあってもプログラムを拒否します（[オプション](procobol-options.md#procobol-のオプション)） | G 14-5〜14-7 | `oracle_options`、`options_of_pro_cobol_in_strict_mode` |
| 1 行に単独で書いた `EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | 指令です。Pro\*COBOL が自分で定義することのある CMS、MVS、UNIX、VMS は、`--define` で定義しない限りプログラムを拒否します。ほかの記号は定義されていないものとし、注記を出します。この 4 つのほかに Pro\*COBOL がどの記号を定義するかはわかりません | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | VARCHAR です。動的な文のテキストとしても同じです | | `varying_of_pro_cobol` |
| 標識変数のない NULL | SQLCODE -1405、SQLSTATE 22002 となり、それ以上の行は入れません。SQLERRD(3) は不明です（`USQ032`）。それを参照するプログラムは止まりますが、[SQLCA 全体](#sqlca-全体)を転記するか渡すだけのプログラムは止まりません。SQLERRMC は[オプション](procobol-options.md#procobol-のオプション)のとおりです | G 14-30、7-4、7-7、8-9 | `null_without_indicator`、`defaults_of_pro_cobol` |
| `ROLLBACK TO sp`（SAVEPOINT の有無を問わず）、`ROLLBACK FORCE` | どのカーソルも終了しません | G E-56、E-57 | `defaults_of_pro_cobol`、`rollback_force_of_pro_cobol` |
| `COMMIT`、`ROLLBACK` | CLOSE_ON_COMMIT=NO では、FOR UPDATE のカーソルと、ソースのどこかで CURRENT OF に使われるカーソルだけを終了します。YES では WITH HOLD のないすべてのカーソルを終了します。その後の FOR UPDATE のカーソルの FETCH には回答が必要です。Fetch out of Sequence エラーはデータベースが返すからです（G 3-16）。ほかのカーソルの FETCH は `USQ077` で、終了したカーソルの CLOSE はどれも決まっています（下記）。11.2 以降は、CWH_SQL99=NO でない限り ROLLBACK が WITH HOLD のカーソルも終了します。CLOSE_ON_COMMIT を指定しない MODE=ANSI14 または ISO14 では、ほかのカーソルが終了するかどうかでページどうしが食い違います。そのようなカーソルの次の OPEN、FETCH または CLOSE は `USQ080` で、既定では拒否します | G 3-11、3-12、5-11、14-11；11.2、What's New xxvii；26、E.14；26、3.6、3.7 と Table 14-1、14.8.6 の食い違い | `defaults_of_pro_cobol`、`cursors_after_commit`、`cwh_sql99_rollback_closes_held_cursor`、`cursor_after_commit_with_mode_ansi14_usq080` |
| `COMMIT ... RELEASE`、`ROLLBACK ... RELEASE`、その後 `CONNECT` | その実行時コンテキストでそのデータベース（AT）に開いたカーソルと、そこで準備した文を解放します。再び OPEN または PREPARE するまで、そのカーソルの FETCH と CLOSE、その文の EXECUTE と DESCRIBE、その文のカーソルの OPEN は、送る前に、どのレベルでも拒否します。回答でもデータベースでも同じです。結果を述べるページがないからです。CONNECT までは `USQ067` です | G 3-11、3-12、9-10 | `cursors_and_statements_after_release_3_11_9_10` |
| 閉じたカーソルの `CLOSE` | CLOSE、COMMIT または ROLLBACK で閉じたカーソル：MODE=ORACLE または ANSI13 では 0、MODE=ANSI または ANSI14 では SQL-02114（SQLCODE -2114、SQLSTATE 24000）で、回答にもデータベースにも渡しません。COMMIT または ROLLBACK の後ではデータベースの文も閉じ、カーソルはその後 CLOSE で閉じたものとして扱います。一度も開いていない、または OPEN が失敗したカーソルの CLOSE は `USQ077` です（下記）。MODE=ANSI または ANSI14 ではどのレベルでも拒否します | G 14-22、Table 8-4（8-24）；Error Messages 19、154-2（SQL-02114）；Precompilers 1.8、Table 6-4 | `statements_on_a_closed_cursor_usq077_5_11_e_10`、`statements_on_a_closed_cursor_usq077`、`open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| 開いていないカーソルの `FETCH` | 一度も開いていない、最後の OPEN が失敗した（前に開いていた場合も同じ）、CLOSE で閉じた、または上のとおり COMMIT か ROLLBACK で終了したカーソル：回答にもデータベースにも渡す前に拒否します。`USQ077` です。閉じたカーソルからは FETCH できませんが、その FETCH の結果を述べるページがないからです。`USQ077=unguaranteed` では従来どおり続けます：データベースでは Cobaltite が返す ORA-01001 "invalid cursor" で終わり、回答ではその回答を使います。この点に当たらないもの：COMMIT で終了した FOR UPDATE のカーソル（G 3-16）と、REQUEST BEGIN または END で終了したかもしれないカーソル | G 5-11、E-10、3-16；Error Messages 19、72-13 | `statements_on_a_closed_cursor_usq077_5_11_e_10`、`statements_on_a_closed_cursor_usq077` |
| ALTER、ANALYZE、ASSOCIATE と DISASSOCIATE STATISTICS、AUDIT、COMMENT、CREATE、DROP、FLASHBACK、GRANT、NOAUDIT、PURGE、RENAME、REVOKE、TRUNCATE。EXECUTE IMMEDIATE でも同じ | 失敗したときも含め、COMMIT と同じようにカーソルを終了します | G 3-11、E-57、Table 2-1、SQL Language Reference 19 と 23 の第 10 章 | `the_statements_which_commit_by_themselves_2_1_3_11`、`defaults_of_pro_cobol` |
| ALTER SESSION、ALTER SYSTEM、SET ROLE、EXPLAIN PLAN。ON COMMIT PRESERVE DEFINITION のない CREATE PRIVATE TEMPORARY TABLE。プライベート一時表の DROP TABLE と TRUNCATE TABLE | コミットしません。カーソルと LOB ロケータはそのままです。DROP と TRUNCATE では、名前が `ORA$PTT_`（PRIVATE_TEMP_TABLE_PREFIX の既定値）で始まる表をプライベート一時表とします。ほかの接頭辞では、この 2 つの文はコミットする文として扱います。そのあとの FOR UPDATE のカーソルの FETCH は拒否し、LOB が開いている間は文そのものも拒否します | G Table 2-1、"To control sessions"、SQL Language Reference 19 の第 10 章、CREATE TABLE、DROP TABLE、TRUNCATE TABLE | `the_statements_which_commit_by_themselves_2_1_3_11` |
| 開いているカーソルの `OPEN` | MODE=ORACLE では開き直します。開いている接続とは別の接続では、`CLOSE` するまで、MODE=ORACLE で SQL-02122、ほかのモードで拒否です（[PREPARE](databases.md#prepare)）。MODE=ANSI、ANSI14 または ANSI13 では SQL-02117（SQLCODE -2117、SQLSTATE 24000）で、回答にもデータベースにも行かず、カーソルは元の位置のまま開いています。これらのモードでは、REQUEST BEGIN または END が閉じたかもしれないカーソルの `OPEN` を、まだ開いているかを述べるページがないので、どのレベルでも拒否します。ただし、その後の COMMIT または ROLLBACK がオプションのとおりにカーソルを閉じた場合は除きます | G 14-22、5-11、8-24 の Table 8-4；Error Messages 19、154-3（SQL-02117）；Precompilers 1.8、Table 6-4 | `open_of_an_open_cursor_sql_02117_table_6_4`、`defaults_of_pro_cobol`、`precompiler_options`、`open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| 行の終わり | `--sql oracle` では SQLCODE +1403、または END_OF_FETCH のとおり。記述に `not-found` があればそれに従います | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | SELECT INTO の後は 1 か 0、FETCH の後は累計です。[エラーの後](#エラーの後の-sqlerrd3)は不明です（`USQ118`） | G 8-6、8-9 | `defaults_of_pro_cobol`、`rows_processed_after_a_failure_are_undefined_8_9_usq118` |
| `SQLERRD(1)`、`(2)`、`(4)`、`(6)` | 将来の使用のために確保：そのどれか、または数字でない添字の SQLERRD を参照するプログラムは実行前に拒否します（`USQ057`）。`USQ057=unguaranteed` では各文がそこに 0 を残します。値を入れることと SQLCA 全体の転記は拒否しません | 19 と 23、8.3.4.5、p. 8-9 | `sqlerrd_reserved_for_future_use_usq057` |
| `SQLERRD(5)` | 解析エラーのオフセット。Oracle が解析してエラーなしで終わった文の後は 0。エラーの後は応答の `parse-offset`、またはテキストがプログラムにあるとおりに送られたときにデータベースが返すオフセット。ガイドが決めていないとき（CONNECT、FETCH、COMMIT、CLOSE など Oracle が解析するとガイドが書いていない文。バインド変数のあるテキストでのオフセット。オフセットのないエラー）は、その文の後の値は不明で、プログラムはそれを参照するところで終わります。[SQLCA 全体](#sqlca-全体)のコピーの中で参照する場合も同じです（`USQ076`）。`USQ076=unguaranteed` ではデータベースのオフセットか 0 を取ります | 19、8.3.3.4、p. 8-7、8-8；10.2、8-20 | `sqlerrd5_parse_error_offset_8_3_3_4_usq076`、`parse_error_offset_in_sqlerrd5_8_3_3_4`（Oracle） |
| `MINUS`、`START WITH`、`CONNECT BY`、1 つ以上の表の `LOCK TABLE` | 解析して実行します | G E-60、3-17 | `start_with`、`sql_of_oracle`、`oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | テキストは引用符なしでも、コロンのないホスト変数でもかまいません | G E-32、10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`、`DO CALL ... USING`、`STOP`、`NOTFOUND` | Guide のとおりです（[WHENEVER](#procobol-の-whenever)） | G E-68、8-11〜8-13 | `whenever_of_pro_cobol` |
| INSERT、UPDATE、DELETE の `RETURNING ... INTO` | `SELECT ... INTO` と同じように 1 行を返し、行がなければ NOT FOUND です | G 5-7、E-23、E-40、E-64、8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | `OPEN` が実行する準備済みの文で、`USING` の表の要素をいくつ処理するかを指定します。問い合わせでは拒否します（[集団項目と FOR](#procobol-groups-and-for)） | G 7-12、E-51、E-52、9-21 | `for_of_pro_cobol_7_12_7_13_e_30_e_42`、`open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | 関数が返す値を標識変数とともに受け取ります | G E-9、6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`、`COMMIT ... FORCE` | COMMENT は `COMMIT` と同じように現在のトランザクションを終了し、FORCE は未確定のトランザクションだけをコミットして現在のものを残します（[COMMIT](#procobol-の-commit)） | G E-11、3-17 | `commit_of_pro_cobol` |
| INSERT、UPDATE、DELETE の表の `PARTITION (p)` | 表のそのパーティションの行を変更します | G E-23、E-40、E-64 | `partition_of_pro_cobol` |
| INSERT の表に付ける名前、`INSERT INTO t e (e.a) VALUES ...` | そのままデータベースに送ります。`PARTITION`、副問合せ、問合せ、`RETURNING` と一緒のときも、PL/SQL ブロックの中でも同じです。`INSERT ALL` と `INSERT FIRST` の中と `AS` の後では使えません。ホスト変数があればプログラムの実行前に拒否し、なければデータベースがエラーを返します。Pro\*COBOL でなければ、この名前自体も同じ扱いです。ホスト変数があればプログラムの実行前に拒否し、なければテキストをそのままデータベースに送ります | `insert_into_clause::=` の `t_alias` と「Restriction on Table Aliases」（INSERT、SQL Language Reference 26 の第 18 章） | `a_name_for_the_table_of_insert`、`no_name_for_the_tables_of_a_multitable_insert`、`a_name_for_the_table_of_insert_t0622`（Oracle、Java） |
| `INSERT INTO t SET a = :x, ...`（行ごとに括弧で囲むこともできます）、`VALUES` の 2 行以上、問合せの前の `BY NAME` と `BY POSITION` | そのままデータベースに送ります。データベースは 23ai 以降が必要です。ホスト表では要素ごとに実行し、`SQLERRD(3)` は各行を数えます。表とスカラーを混ぜると、`VALUES` と同じく最初の要素だけを使います（G 7-10）。Pro\*COBOL でない場合はまだ対応していません。ホスト変数のある文はプログラムの実行前に拒否します | INSERT、SQL Language Reference 23ai の第 18 章、70、78、79 ページ | `set_by_name_and_rows_of_insert`、`set_by_name_and_rows_of_insert_23`（run、Java）、`set_by_name_and_rows_of_insert_t0627`（Oracle、Java） |
| INSERT、UPDATE、DELETE の表としての副問合せ | ビューと同じようにその基表の行を変更します（[副問合せ](#procobol-の表としての副問合せ)） | G E-23、E-40、E-64 | `subquery_as_the_table` |
| 表やプロシージャの後のデータベースリンク | 名前と区別します（[動的 SQL を見つける](README.md#動的-sql-を見つける)） | | `database_links` |

### 文の中のパスワード

Oracle、SQL Server、Db2 の文の中のパスワードは `***` と表示します。メッセージ（`cobaltite format` のものも含みます）、文の記録（`run --json`、`cobaltite sql`）、`cobaltite ir` と `cobaltite unknown`、`cobaltite analyze` のグラフ、Java への変換結果のコメントのすべてで同じです。データベースには文をそのまま送り、記述ファイルの答えは元のテキストと照合します。変換したプログラムは、ソースと同じくパスワードを含みます。次の文に対して、`cobaltite ir` はその下の行を出力します。

```cobol
           EXEC SQL CREATE LOGIN L WITH PASSWORD = 'Secret9' END-EXEC.
```

```text
sql CREATE LOGIN L WITH PASSWORD = '***'
```

データベースの `kind` の設定は関係ありません。どの文も、3 つのデータベースすべてのパスワードについて調べます。

- Oracle：対象は SQL Language Reference 26 でパスワードを持つ文です（第 10 章～第 19 章）。`USER`、`ROLE`、`DATABASE LINK`、`PLUGGABLE DATABASE` の `CREATE` と `ALTER`、`CREATE DATABASE`、`SET ROLE`、`GRANT`、`ALTER SYSTEM`、列の暗号化の `IDENTIFIED BY`、`ALTER USER` の `REPLACE`、`ADMINISTER KEY MANAGEMENT` のパスワードとシークレット、プラガブル・データベースのトランスポート・シークレットです。
- SQL Server（Transact-SQL リファレンスによる）：
  - `PASSWORD =`、`OLD_PASSWORD =`、`NEW_PASSWORD =`、`MEDIAPASSWORD =`、`SECRET =`、`KEY_SOURCE =`、`IDENTITY_VALUE =` の後の値。ハッシュも含みます。`LOGIN`、`USER`、`APPLICATION ROLE`、`CREDENTIAL`、証明書、キーの `CREATE` と `ALTER`、キーの `OPEN`、`BACKUP`、`RESTORE`、`ADD SIGNATURE`、`COPY INTO`、`RESTORE` です。
  - `PWDENCRYPT`、`PWDCOMPARE`、`ENCRYPTBYPASSPHRASE`、`DECRYPTBYPASSPHRASE`、`CERTPRIVATEKEY`、証明書または非対称キーで署名や復号をする関数、`OPENROWSET`、`OPENDATASOURCE` の引数。
  - システム ストアド プロシージャ（`sp_addlogin`、`sp_password`、`sp_setapprole`、`sp_addlinkedsrvlogin` など）のパスワードの引数。位置でも名前でも同じです。また、名前に `passw`、`pwd`、`passphrase`、`secret` を含むすべてのパラメータ。利用者自身のプロシージャのものも含みます。
- Db2（11.5 と Db2 12 for z/OS の SQL Reference による）：`SET ENCRYPTION PASSWORD`、`ENCRYPT`、`ENCRYPT_TDES`、`DECRYPT_...` の引数、ユーザー マッピングの `REMOTE_PASSWORD`、`CREATE SERVER` の `PASSWORD` と `CONNECTSTRING`、外部表の秘密キー、`ADMIN_JOB_SUBMIT` など Db2 のプロシージャのパスワード。`SET ENCRYPTION PASSWORD` のヒント（`WITH HINT`）は表示します。
- 文が `EXECUTE IMMEDIATE`、`PREPARE`、ブロック、`EXEC ('...')` のリテラルの中にあるときも、ホスト変数の中にあるときも同じです。
- **どの値がパスワードか分からないときは、テキスト全体のすべてのリテラルと、そのホスト変数のすべての値を隠します**。どの文、プロシージャ、関数の中にあっても同じです。
  - リテラルまたはホスト変数の値に、パスワードを持つ句があるとき：`EXEC MINE 'ALTER LOGIN L WITH PASSWORD = @P', 'Secret9'`。`PWD=` を含む接続文字列も同じです。
  - 上の関数やプロシージャのどれかがあるとき、またはパスワードを持たないと Cobaltite が確認できない `sp_...` か `xp_...` のプロシージャがあるとき。利用者自身のそのような名前のプロシージャも含みます。
  - Transact-SQL の変数がそのような名前を持つとき（`DECLARE @PWD NVARCHAR(50) = 'Secret9'`）。
  - リテラルがそのような関数やプロシージャの名前だけのとき：`EXEC P 'sp_addlogin', 'L', 'Secret9'`。
  - 実行するテキストやプロシージャが分からないとき：`EXEC (@S)`、`EXEC @P 'a'`、`EXECUTE IMMEDIATE S USING 'a'`。
  プロシージャの引数は、引用符がないときも角括弧の中にあるときも隠します：`EXEC sp_addlogin L, Secret9`。
- URL の中のパスワードは、どのリテラルと値の中でも隠します：`http://U:Secret9@H/P` は `http://U:***@H/P` と表示します。URL を複数のリテラルや値からつなぐときは、そのすべてを隠します。
- `EXECUTE` や `OPEN` が `USING`、記述子、SQLDA で動的な文に渡す値は、その文がパスワードに関わるとき、またはテキストの一部しか分からないときに、すべて隠します。
- テキスト全体が 1 つの単純な `SELECT`、`INSERT`、`UPDATE`、`DELETE`、または `DECLARE CURSOR` か `OPEN ... FOR` の問合せで、上のどれも含まないときは、`PASSWORD` や `SECRET` のような名前の列の値を表示します：`SELECT A FROM T WHERE PASSWORD = 'x'`。
- そのため、パスワードでない値を隠すことがあります。ブロック、トリガー、ビュー、`CHECK`、`CREATE INDEX ... WHERE`、`MERGE`、`WITH` の後の問合せの中や、ほかの文の名前の列（`BACKUP`、`CALL`）と一緒にあるときのそのような列の値、`ENCRYPT` のパスワードと並ぶデータ、`'PASSWORD = 1'` や `'identified by name'` のようなリテラルと並ぶものです。語だけのもの（`'PASSWORD CHANGED'`）は何も隠しません。
- 次のものは、同じテキストの中にパスワードを示すものがないため、そのまま表示します。
  - PL/SQL の変数と、Db2 の SQL PL の変数：`PW VARCHAR2(30) := 'Secret9'`。
  - 文のテキストとは別のブロックにある `DBMS_SQL.BIND_VARIABLE(C, ':P', 'Secret9')`。
  - リテラルの中またはホスト変数の値の中の注釈：`EXECUTE IMMEDIATE 'ALTER USER A /* IDENTIFIED BY p */ PROFILE P'`。文自身の注釈は、Java のクラスを除いて、これらの出力に現れません。
  - 値に句があるホスト変数と並ぶリテラルで、テキストを値なしで表示するとき（`cobaltite ir`、グラフ、`FETCH` の記録など）：`EXEC MINE :A, 'Secret9'`。
- パスワードを含むプログラムの `MOVE` や `VALUE` は、そのまま表示します。`cobaltite parse` と `query`、カバレッジの HTML レポートは、ソースを書かれたとおりに出力します。Java への変換はプログラムの注釈を残します。注釈の中では、完全な `EXEC SQL ... END-EXEC` のパスワードを隠し、それ以外では、引用符の中のもの（`CONNECT` のものも含みます）と URL の中のものだけを隠します。文の中にある注釈行（`*`、`D`、`*>`、`--`）は、その文がパスワードに関わるときは行全体を `***` と表示します。
- まだ隠さないもの：PostgreSQL、MySQL、Db2 for i のリファレンスにだけある形式。これらのリファレンスは、まだこのために調べていません。
- `CONNECT`：[OpenESQL](openesql.md) を参照してください。
- 影響を受ける場合：これらの出力からパスワードを探すプログラムには `***` が見えます。入力の記述ファイルにはプログラムにあるとおりのパスワードが必要なので、`cobaltite sql` の出力やメッセージから写した答えは、`***` をパスワードに置き換えるまで一致しません。

テスト：`passwords_of_statements_of_oracle_are_not_shown`（run、Java）、`passwords_of_statements_of_oracle_are_not_in_the_graph`、`commands_show_no_password`、`comments_have_no_password_of_statements_of_oracle`、`each_statement_of_oracle_hides_its_password`、`passwords_of_statements_of_sql_server_and_db2_are_not_shown`（run、Java）、`passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`、`commands_show_no_password_of_sql_server_and_db2`、`comments_have_no_password_of_statements_of_sql_server_and_db2`、`each_statement_of_sql_server_and_db2_hides_its_password`、`passwords_of_sql_server_and_db2_and_what_is_none`、`values_given_to_a_statement_with_a_password_are_not_shown`、`a_password_which_copy_or_replace_brings_is_not_shown`、`comment_lines_within_a_statement_show_no_password`、`passwords_are_hidden_as_in_rust`（Java）。

## 拒否する Pro*COBOL の文

次のものは、マニュアルが何をするかを述べていないので、理由を示して拒否します。「G」は Pro\*COBOL 10.2 Programmer's Guide です。

- 名前を引用符で囲まない `WHENEVER ... DO CALL`。マニュアルは名前が「may have to be in double quotes」（G 8-13）と言うだけで、その例は引用符付きです。8.1.5 から 26 の Programmer's Guide も同じ文と例で（8.0.5 には DO CALL がありません）、11.1 と 26 の日本語版も同じ（「二重引用符で囲むことが必要な場合があります」）です。12.1 から 23 の Release Notes、Getting Started ガイド、Pro\*COBOL 1.8 Supplement には記載がなく、Precompilers 1.8 Programmer's Guide の DO CALL は FORTRAN のものです。docs.oracle.com でも調べました：26ai、21c、19c、12c、11.2、9.2 の Pro\*COBOL Programmer's Guide は同じ文です（Error Handling and Diagnostics。26ai の Embedded SQL Statements and Precompiler Directives：「The subprogram to be executed. It may have to be inside quotes」）。21c の Pro\*FORTRAN Supplement には `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>` があり、名前は FORTRAN の副プログラムです。Pro\*C/C++ には DO CALL がありません。COBOL で引用符のない名前が何かを述べたものはありません。
- `RETURNING ... INTO` のホスト変数の表。マニュアルはその使い方を述べておらず（G 5-7、E-23、E-40、E-64）、8.1.5 から 26 の版（8.0.5 には RETURNING がありません）も、FOR 句とホスト表の章（G 7-12、26 の日本語版も）も、EXECUTE の `INTO DESCRIPTOR` が RETURNING を実装する ANSI 動的 SQL の表（26 の「Using Tables for Bulk Operations」）も同じです。19、23、26 の SQL Language Reference は、複数行では値が「bind arrays」に入るとしか言いません。docs.oracle.com でも調べました：26ai の Pro\*COBOL Programmer's Guide は DML Returning Clause（Embedded SQL）で同じ言葉で、Host Tables の章はホスト表を「input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements」とだけ挙げ、「in the VALUES, SET, INTO, or WHERE clause」でスカラーと混ぜないと言い、RETURNING には触れません。26ai の Pro\*C/C++ Programmer's Guide は Host Arrays について同じことを言い、DML Returning Clause については「Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL」と言います。26ai の SQL Language Reference は INSERT、UPDATE、DELETE についても「in bind arrays」のままです。DML RETURNING の配列インタフェースは OCI のもので（Oracle Call Interface Programmer's Guide、「Array Interface for DML RETURNING Statements in OCI」）、Pro\*COBOL のものではありません。`RETURNING ... INTO` でホスト表をどう使うかを述べたものはありません。
- `q'...'` や `nq'...'`（独自の引用符を持つ Oracle のリテラル）を含む文。`--strict` の有無にかかわらず拒否します。Pro\*COBOL のどのガイドも、プリコンパイラがこれをどう読むかを述べていません。COBOL の字句はこのリテラルをその中の引用符ごとに切るので、その後ろ `END-EXEC` までの内容は当てになりません。PL/SQL には 10.1 からあります（PL/SQL User's Guide and Reference 10.1 の 2-6）。探して見つからなかった範囲：
  - Pro\*COBOL 1.8 と 8.0.5 から 26 までの Programmer's Guide（PDF と HTML、英語と日本語）、その Release Notes と Getting Started。
  - Pro\*C/C++ Programmer's Guide 19。
  - 探した語は `q'[`、`q'{`、`q'(`、`q'<`、`q'!`、`nq'`、"quoting mechanism"、"alternative quoting"。

  見るのは、アポストロフィの文字列の直前の Q か NQ だけです。ほかの方言やほかのプリコンパイラの字句は変わりません（インタプリタのテスト `q_quotes_of_pro_cobol`）。動的 SQL のテキストはプリコンパイラが読まないので、その中のこのリテラルは Oracle の規則どおり、独自の区切り文字とアポストロフィまで読みます（SQL Language Reference 19、"Text Literals"。テスト `q_quotes_of_dynamic_sql_text_literals`、run と Java）。`plsql = "interpreter"` では、このようなブロックは拒否します。

## Pro*COBOL の REQUEST BEGIN、REQUEST END と BOOLEAN

23.6 の `REQUEST BEGIN` と `REQUEST END` は、`AT` があってもなくても、ほかの文と同じく入力の記述が答えます（26 のガイド 5.10）。`REQUEST END` はコミットされていないトランザクションをロールバックし、`REQUEST BEGIN` は計画メンテナンスの通知を受けたか接続が応答しないとき、接続を新しいものに置き換えます。それが起きたかはデータベースだけが知っています。そのため `REQUEST END` の後は `ROLLBACK` が閉じうるカーソルが、`REQUEST BEGIN` の後はすべてのカーソルが閉じているかもしれず、その `FETCH` には専用の答えが要ります。表の LOB のロケーターも、それを指すとはもう言えません。LOB が開いているときは止まります。`ROLLBACK` はそれを破棄するからです（13-9）。ORACA はそれらのテキストを保存しません。

23 の BOOLEAN 列は、答えでは `true` か `false` と書きます。`PIC 9` は 1 か 0 を、`PIC X` は「a true or false value」を得ます（23 のガイド 5.4。表 4-3 は `PIC 9(1)` と `PIC X(5)` を挙げる）。これは BOOLEAN から CHAR(n) への CAST と同じく、`TRUE` か `FALSE` の後に空白を補ったものです。`PIC X` が短すぎると止まります。そのとき CAST はエラーだからです（SQL Language Reference 23、Boolean Data Type）。`VAR` のほかの外部データ型には拒否します。記述子も同じで、ガイドは C の記述子の BOOLEAN しか述べていません（9.18）。`EXEC SQL VAR ... IS BOOLEAN` のホスト変数は、"TRUE"、"true"、0 以外の整数を TRUE、"FALSE"、"false"、0 を FALSE として渡し、ほかの値では止まります（4.1.2.24）。表 4-2 は BOOLEAN に長さもコードも与えていないので、`BOOLEAN(n)` と方法 4 の BOOLEAN は拒否します。答えの `with` の `true` と `false` は、データベースが受け取るとおりにテキストと照合します。SQL Language Reference 23 の表 2-6 のリテラル（`true`、`yes`、`on`、`1`、`t`、`y` とその反対）を大文字小文字を問わず、そして数値です。

## Pro*COBOL の SQL における SQL99

Pro\*COBOL のあるバージョンの SQL は、同じリリースの SQL Reference の SQL です。SQL Language Reference 11.1 の付録「Oracle and Standard SQL」（表 B-1 から B-6：Core SQL:2003 と SQL/Foundation:2003 のオプション機能）のうち、構文が `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` かカーソルの問合せにある 41 の機能を、SQL Reference 8.0 から 26（`reference/oracle`）で調べました。`--strict` と `--sql oracle:V` では、ある形を最初に持つリリースより前の V でその形を報告します。11.1 からは、それが SQL99 で加わったものなら、COMMON_PARSER=YES がないときにも報告します（11.1 のガイドの「SQL99 Syntax Support」、2-8 と 14-13）。SQL99 で加わったものとは、SQL Reference 9.0.1 の表 B-1 か B-2（Core SQL:1999、B-3 から B-7）にあり、SQL Reference 8.0 と 8.1.5 が SQL92 について述べるもの（Entry SQL と、8.1.5 の表 B-1、B-2）になく、関数の呼出しではない独自の構文を持つものです。テストはパーサーの `forms_of_sql99_of_pro_cobol` で、各形のページは `crates/cobaltite-grammars/src/pro_cobol/forms.rs` にあります。

| 機能 | 形 | 最初のリリース | SQL99 で追加 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | いいえ：SQL92 Transitional 7 |
| E071-03、F302 | `EXCEPT`、`INTERSECT ALL`、`MINUS ALL` | 20 | いいえ |
| F051 | `DATE` と `TIMESTAMP` のリテラル、`CURRENT_DATE`、`CURRENT_TIMESTAMP`、`LOCALTIMESTAMP` | 9.0 | はい |
| F052 | 期間のリテラル | 8.1.6 | いいえ：Core SQL:1999 ではない |
| F201 | 組込み型への `CAST`（8.0 はコレクション型へのみ、3-84） | 8.1.5 | はい |
| F221 | `INSERT` と `UPDATE` の値としての `DEFAULT` | 9.0 | はい |
| F261 | 検索 `CASE` 8.1.6、単純 `CASE` 9.0、`NULLIF` と `COALESCE` 9.0 | 8.1.6、9.0 | はい。`NULLIF` と `COALESCE` は関数の呼出しなのでいいえ |
| F312 | `MERGE`。`WHEN MATCHED` と `WHEN NOT MATCHED` の一方だけ、または `DELETE` 付きは 10.1 | 9.0、10.1 | いいえ |
| F411 | `AT TIME ZONE`、`AT LOCAL` | 9.0 | いいえ |
| F421 | `N'text'` | 8.0.5 | いいえ：SQL92 Intermediate 42 |
| F471 | `VALUES` の中のスカラー副問合せ 8.1.7、式として 9.0 | 8.1.7、9.0 | はい |
| F571 | `IS TRUE`、`IS FALSE` | 23 | いいえ |
| S111 | `ONLY` | 9.0 | いいえ |
| S151 | `IS OF` | 9.0 | いいえ |
| S161 | `TREAT` | 9.0 | いいえ |
| T121、T122 | `WITH` | 9.0 | いいえ |
| T431、T432 | `ROLLUP` と `CUBE` 8.1.5、`GROUPING SETS` 9.0 | 8.1.5、9.0 | はい |
| T611 | `OVER` | 8.1.6 | はい |
| T612 | `WITHIN GROUP` 9.0、`WIDTH_BUCKET` 9.0（9.0.1 の表 B-2 の T612.b） | 9.0 | `WITHIN GROUP` ははい。`WIDTH_BUCKET` は関数なのでいいえ |

どのリリースにもないので、すべてのバージョンで報告するもの：E021-06、`SUBSTRING (... FROM ...)`（`SUBSTR` のみ）と E021-11、`POSITION (... IN ...)`（`INSTR` のみ）：11.1 の表 B-2、B-5、9.0.1 から 26 も同じ。E051-08、`FROM` の中と `UPDATE`、`DELETE`、`MERGE` の表の後の、表の別名の前の `AS`（表 B-6 の F312 と F591 の例外でもある）：8.0 から 26 の `table_reference` には `t_alias` の前の `AS` がない。

同じくどのリリースにもなく、すべてのバージョンで報告するもの：T151 と T152、`IS [NOT] DISTINCT FROM`。すべての文が対象です。

- 表 6-1 の条件にありません（SQL Language Reference 26ai、第 6 章 3 ページ）。8.0 以降のどの SQL Reference にもありません（[検索の記録](../../evidence/sql.md#procobol-is-distinct-from-t0646)）。
- その `FROM` を、`UPDATE` や `DELETE` の直接結合や、問合せの `FROM` とは見なしません。
- OpenESQL はこの述語をそのままデータベースに渡すので、報告しません。
- テスト：`is_distinct_from_in_strict_mode`、`forms_of_sql99_of_pro_cobol`。

E121-17、`DECLARE CURSOR` の `WITH HOLD` はプリコンパイラのもので、`FOR` の前にあり、COMMON_PARSER が扱うカーソルの本体ではありません。文と同じく 8.0.5 より前で報告します（「Starting with Pro\*COBOL 8.0」、8.0.5 のガイド 8-5。Precompilers 1.8 には `HOLD` がない。テスト `versions_of_pro_cobol`）。

結合、つまり F041、F401、F402（`USING`）と F403（10.1 のパーティション化された外部結合、結合の中の `PARTITION BY`：その SQL Reference の「What's New」xxxvi ページと 19-4）は SQL99 の結合として報告します（compatibility.md の注 ¹⁵）：10.1 より後の 11.1 より前で、11.1 からは COMMON_PARSER=YES がなければ報告します。

Oracle8 SQL Reference 8.0 がすでに持っているか、独自の構文を持たないので報告しないもの：

- T641、`UPDATE` の `SET (column, ...) = (subquery)`（構文図、4-543）。
- F591、`FROM` の中の副問合せ（4-532）。
- F281、パターンが値である `LIKE` と `ESCAPE`（3-8）。
- T631、要素が一つの `IN` のリスト：`expr_list`（3-91）。
- T441 と T621：`ABS`、`CEIL`、`EXP`、`FLOOR`、`LN`、`MOD`、`POWER`、`SQRT`（3-18 から 3-24）。SQL:2003 の T621 の `WIDTH_BUCKET` は 9.0.1 では T612.b で、上の表にある。
- F831、`ORDER BY` 付きの `FOR UPDATE`：「FOR UPDATE Clause」（4-503）は一緒に「cannot be used with」ものを挙げ、そこに `ORDER BY` はない。記述がないだけなので報告しない。
- F441、F442、F801、式の集合関数、`DISTINCT` 付きと外部参照付きのもの。F481、`IS NULL`（8.1.5 の表 B-1 の SQL92 Intermediate 48）。F561、完全な値式。F555、秒の小数部は 9.0 の日時の型とリテラルにだけあり、F051 と `DECLARE TABLE` で報告する。どれも独自の構文を持たない。
- E021-04 と E021-05、`CHARACTER_LENGTH` と `OCTET_LENGTH`。Oracle では `LENGTH` と `LENGTHB` がそれにあたる（9.0.1 と 11.1 の表 B-2）。関数の呼出しで、利用者の関数であることもある。

## FROM の表の中のホスト変数

`FROM` の表の中にホスト変数を書けます。`run` でも Java でも、文はプログラムに書かれたとおりにデータベースへ送られます。構文は SELECT の `table_reference::=` と `join_clause::=` です（SQL Language Reference 26、19 章 47 から 53 ページ）。

- 結合：すべての形の `JOIN`、`NATURAL JOIN`（表に別名があるときも）、`CROSS APPLY`、`OUTER APPLY`、`JOIN TO ONE (...)`、外部結合の `PARTITION BY`。
- 表：問合せ、`LATERAL (問合せ)`、`TABLE (...)`（`(+)` があってもなくても）、`THE (問合せ)`、表関数、`(VALUES ...)`、`XMLTABLE`、`JSON_TABLE`、`ONLY (...)`、`CONTAINERS (...)`、`SHARDS (...)`、`HIERARCHIES (...)`。
- 表の後：`PARTITION` と `SUBPARTITION`（`FOR` も）、`SAMPLE`、`AS OF`、`VERSIONS`、`PIVOT`、`UNPIVOT`。
- `NATURAL`、`OUTER`、`LATERAL`、`APPLY` は Oracle の予約語ではありません。後に結合や問合せが続かなければ、名前のままです。
- 表または問合せの後の `MATCH_RECOGNIZE (...)`。`row_pattern_clause::=` のすべての句（60 から 64 ページ）を受け付けます。ホスト変数は `DEFINE` に書けます。その条件は SQL の条件です（112 ページ）。構文図に数字しかない `PATTERN` には書けません。`MEASURES` のホスト変数はそのまま送り、データベースが決めます。メジャーに書けるものの一覧にはリテラル、列、関数があり、ホスト変数はありません（107 ページ、12.1 の 19-45）。Oracle Database Free は受け付けます。Java では、`?` か `{` のあるパターンをドライバのエスケープ `{\ ... \}` に入れて送ります（JDBC Developer's Guide 26、A.4.4。書かれているのは `?` だけです）。そのため、解析エラーの位置は分かりません。
- 動的 SQL では、その `PATTERN` の中の `?` は量指定子で（62 ページ）、プレースホルダではありません。リテラル、引用符付きの名前、コメントの中の `?` もプレースホルダではありません。
- 括弧の中に問合せを書けるところと `INSERT INTO` の後では、問合せを `WITH` で始められます（`with_clause`、64 ページ）。その中の問合せは `VALUES`（23）でもよく、`SEARCH` と `CYCLE` も書けます。マニュアルでは、別の `WITH` の中の `WITH` で `VALUES` と再帰はサポートされず、再帰的な `WITH` の中の `WITH` もサポートされません（64 ページ）。そのような文もそのまま送り、データベースが決めます。`WITH` の名前は、その問合せの中だけで有効です。表と列の一覧でも同じです。
- 文法にまだないため未対応：`GRAPH_TABLE`（独自のパターン言語）、`ANALYTIC VIEW (...)`、問合せの中の外部表（`EXTERNAL`。構文図に式がない）、`WITH` の中の `FUNCTION` と `PROCEDURE`。このようなテキストの中にホスト変数があると、プログラムは拒否されます（"not understood"）。なければ、テキストはそのままデータベースへ送られます。
- テスト：`tables_of_from_with_host_variables`、`tables_of_from_with_host_variables_with_the_database`、`names_of_tables_in_from`、`common_sql_of_oracle_is_understood`、`columns_of_queries_as_sources`、`the_pattern_of_match_recognize_in_java`、`question_marks_of_dynamic_sql_which_are_no_placeholders`。

## ホスト変数のある条件

条件のオペランドは式で、どの式にも `:A || 'X' IS NOT NULL` のようにホスト変数を書けます。`run` も Java も、文をプログラムのとおりにデータベースへ送ります。構文は SQL Language Reference 26 の第 6 章のものです。

- 一つの式の検査：`IS [NOT] NULL`（21 ページ）、`NAN` と `INFINITE`（8 ページ）、`JSON`（24 ページ）、`OF [TYPE] (...)`（41 ページ）、`A SET` と `EMPTY`（12、13 ページ）、`TRUE` と `FALSE`（括弧の中の条件にも使えます。第 5 章の 43 ページ）。`MODEL` の中では `IS PRESENT` と `IS ANY`（10、11 ページ）も使えます。
- ほかの式とともに使うもの：比較（並びの比較と `ANY`、`SOME`、`ALL` も。5 から 7 ページ）、`BETWEEN`（37 ページ）、`LIKE`、`LIKEC`、`LIKE2`、`LIKE4` と `ESCAPE`（15 ページ）、`IN` と並び、並びの並び、問合せ、`VALUES`（39 ページ。Oracle Database Free 23.26.4 が `VALUES` を受け付けるのは左が並びのときだけで、それ以外は ORA-63813）、`MEMBER` と `SUBMULTISET`（13、15 ページ）。
- どの式の中でも：照合の名前を付けた `COLLATE`（`:A COLLATE BINARY_CI LIKE ENAME` など。"COLLATE Operator"、第 4 章の 4、5 ページ）と、表のスキーマを付けた名前 `SCOTT.EMP.ENAME`（第 5 章の 3 ページ）。SQL Server ではデータベースの名前も付けられます。
- `LIKE` の前にある文法にないテキスト（`AT TIME ZONE 'UTC'` など）は、その中にホスト変数がなければ受け付けます。
- 構文図にない書き方は、その中にホスト変数があれば拒否します（"not understood"）。なければテキストをそのままデータベースへ送ります。
- テスト：`conditions_of_expressions_are_understood`、`collations_and_names_with_a_schema_are_understood`、`like_after_text_which_is_not_read`、`conditions_of_expressions_with_host_variables`、`conditions_of_expressions_with_host_variables_with_the_database`。

## Pro*COBOL における Oracle 独自の SQL

同じ文の中の Oracle 独自の SQL の形も同じように報告します。その形を最初に持つリリースより前で、その SQL Reference の「What's New」（11.2 まで）か「Changes in This Release」（12.1 から）と文の構文図によります（テスト `oracle_sql_of_pro_cobol` と `versions_of_pro_cobol`。ページは `crates/cobaltite-grammars/src/pro_cobol/forms.rs` と `pro_cobol.rs` にあります）。SQL Reference 8.0 から 26（`reference/oracle`）を語ごとに比べました：

| 形 | 最初のリリース |
| --- | --- |
| `SAMPLE` | 8.1.5（`sample_clause`、7-542。8.0 の `SAMPLE` は `ANALYZE` のもの） |
| INSERT の表の名前（`t_alias`） | 8.1.5（7-512、7-517。8.0 の INSERT、4-452 にはありません。テスト `a_name_for_the_table_of_insert_by_version`） |
| `ORDER SIBLINGS BY`、`INSERT ALL` と `INSERT FIRST` | 9.0（17-10、16-56） |
| `AS OF SCN`、`AS OF TIMESTAMP` | 9.2（18-4、18-6） |
| `VERSIONS BETWEEN`、`MODEL`、`CONNECT BY NOCYCLE`、`CONNECT_BY_ROOT` | 10.1（19-6、19-10、9-3、4-6） |
| `LOG ERRORS` | 10.2（17-44） |
| `PIVOT`、`UNPIVOT`、`SKIP LOCKED` | 11.1（19-7、19-13） |
| 再帰的な `WITH`：問合せの名前の後の列のリスト | 11.2（19-5） |
| `WITH FUNCTION` と `PROCEDURE`、`LATERAL`、`CROSS APPLY`、`OUTER APPLY`、問合せの中の `OFFSET` と `FETCH FIRST` か `NEXT`、`MATCH_RECOGNIZE`、`IS JSON`、`JSON_TABLE` | 12.1（19-17、19-22、19-32、19-41、19-44、6-21、7-154） |
| `WINDOW` | 20（xxxii ページ） |
| `GRAPH_TABLE`、`FROM` のない `SELECT`、`UPDATE` と `DELETE` の `FROM` か `USING`、`RETURNING` の中の `OLD` と `NEW`、`GROUP BY ALL` | 23 |
| INSERT の `SET`、`BY NAME`、`BY POSITION`、および `VALUES` の 2 行以上 | 23（第 18 章の 70 ページ。21 の INSERT、18-62 にはありません。テスト `set_by_name_and_rows_of_insert_by_version`） |
| `PARTITION FOR`、`SUBPARTITION FOR` | 11.1（17-26） |
| `AS OF` と `VERSIONS` の中の `PERIOD FOR` | 12.1（19-7） |
| `FROM` の中の `TABLE` のない表関数 | 18（PL/SQL Language Reference 18 の 12-56） |
| `LIKEC`、`LIKE2`、`LIKE4` | 9.0（`like_condition::=`、5-12） |
| `MEMBER OF`、`SUBMULTISET OF`、`IS A SET`、`IS EMPTY`、`IS NAN`、`IS INFINITE` | 10.1（p. xxxix、6-26、6-29、6-17、6-19、6-9） |
| 演算子 `COLLATE` | 12.2（4-3） |
| `VALUES` を持つ `IN` | 23（`in_condition::=`、6 章 39 ページ） |
| `FROM` の表としての `VALUES` | 23（19 章 48 ページ） |
| `QUALIFY` | 26 |
| `JOIN TO ONE` | 26（第 19 章 47 ページ） |
| `ORDER BY` の `NULLS FIRST`、`NULLS LAST` | 8.1.6（`order_by_clause`、Oracle8i SQL Reference 8.1.6 の 7-580） |
| `FOR UPDATE` の `WAIT n` | 9.0（`for_update_clause`、Oracle9i SQL Reference 9.0.1 の 17-11） |
| `CREATE MATERIALIZED VIEW` | 8.1.5（`CREATE MATERIALIZED VIEW / SNAPSHOT`、Oracle8i SQL Reference 8.1.5 の 7-300） |
| `GLOBAL TEMPORARY TABLE` とその `ON COMMIT` | 8.1.5（`CREATE TABLE`、Oracle8i SQL Reference 8.1.5 の 7-359） |
| 仮想列 `GENERATED ALWAYS AS (...)` | 11.1（`virtual_column_definition::=`、SQL Language Reference 11.1 の 12-9） |
| `GENERATED ... AS IDENTITY` | 12.1（`identity_clause::=`、SQL Language Reference 12.1 の 12-13） |
| `PARTITION BY HASH`、`PARTITION BY LIST` | 8.1.5（`hash_partitioning::=`、Oracle8i SQL Reference 8.1.5 の 7-365）、9.0（`list_partitioning::=`、Oracle9i SQL Reference 9.0.1 の 14-15） |
| 式の索引（関数索引） | 8.1.5（`CREATE INDEX`、Oracle8i SQL Reference 8.1.5 の 7-273） |
| 条件としての `REGEXP_LIKE` | 10.1（xxxix ページ、6-27） |
| `LISTAGG ... WITHIN GROUP` | 11.2（5-136） |
| `FROM` の中の `CONTAINERS`、条件としての `JSON_EXISTS` と `JSON_TEXTCONTAINS`、独自の句を持つ `JSON_VALUE` と `JSON_QUERY` | 12.1（19-6、19-9、6-24、6-27、7-162、7-147） |
| 分析ビューの `HIERARCHIES`、`LISTAGG` の `ON OVERFLOW`、独自の句を持つ `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT`、`JSON_OBJECTAGG` | 12.2（19-43、7-191、7-153 から 7-159） |
| `FROM` の中の `SHARDS`、`FROM` の中の `ANALYTIC VIEW`、`OVER (HIERARCHY ...)`、条件としての `JSON_EQUAL` | 18（xxxii ページ、19-47、19-41、19-43、5-4、6-26） |
| 独自の句を持つ `JSON_MERGEPATCH`、`JSON_SERIALIZE`、`JSON_TRANSFORM` | 19（第 7 章 151、165、177 ページ、E96310-34） |
| 独自の句を持つ `JSON_SCALAR` | 20（7-176） |
| 条件としての `TRUE`、`FALSE`、名前、ホスト変数（`BOOLEAN`）、`USING` を持つ `VECTOR_EMBEDDING`、`<->`、`<=>`、`<#>` | 23（ii ページ、第 2 章 34 ページ、第 7 章 490 ページ、第 4 章 2 ページ） |
| ビューの `WITH READ ONLY`、`WITH CHECK OPTION` | 8.0.5（CREATE VIEW、Oracle8 SQL Reference 8.0.5 の 4-364） |
| `DELETE`、`INSERT`、`UPDATE` の副問合せの `WITH READ ONLY`、`WITH CHECK OPTION` | 8.1.5（DELETE、`dml_table_expression_clause::=`、Oracle8i SQL Reference 8.1.5 の 7-438） |
| `CREATE TABLE` の `ORGANIZATION HEAP` と `INDEX` | 8.0.5（CREATE TABLE、Oracle8 SQL Reference 8.0.5 の 4-308） |
| `KEEP`、`NOKEEP`、`SESSION`、`GLOBAL` のいずれかを付けた `CREATE SEQUENCE`、`SHARING`、`SCALE`、`EXTEND`、`NOEXTEND`、`NOSCALE` のいずれか、`SHARD`、`NOSHARD`、`IF NOT EXISTS` のいずれか | 12.1（`create_sequence::=`、SQL Language Reference 12.1 の 15-97）、12.2、18（15-3）、19（3 ページ） |

`ROLLBACK ... FORCE` と `ALTER SESSION SET` は 8.0 より前のものです：Precompilers 1.8 ガイドにあり（付録 F "ROLLBACK (Executable Embedded SQL)"、第 3 章 ALTER SESSION SET）、Oracle8 SQL Reference 8.0.5 にもあります。上のオプションを付けない `CREATE SEQUENCE` も同様です（4-281）。これらと上表の `WITH READ ONLY`、`ORGANIZATION`、`CREATE SEQUENCE` の行はテスト `versions_of_pro_cobol` のものです。

最後の数行はテスト `versions_of_pro_cobol` が確かめます。SQL Language Reference 23ai の構文図の名前に対応する一般的な SQL（`SELECT`、DML、DDL がすべて理解しなければならないもの）は `common_sql_of_oracle_is_understood`（crates/cobaltite-parser/tests/sql_syntax.rs）がテストします。

この表の SQL/JSON 関数には文法の規則があります。その句（それぞれのリリースによる）と、PL/SQL が式の中で禁じるものは [compatibility-notes.md](../../dialects/compatibility-notes/procobol.md#the-other-sqljson-functions) にあります。

プリコンパイラの `FETCH`（`FETCH NEXT C`、`FETCH NEXT ROWSET FROM C FOR n ROWS`）は行制限句ではなく、分析ビューの `QUALIFY(...)`（12.2）は 26 の `QUALIFY` ではありません。文法は表の後のフラッシュバック句（`AS OF`、`VERSIONS BETWEEN`）と結合のパーティションを受け付けるので、どちらも別名とはしません。`CONNECT BY` の `PRIOR`、`INSERT ALL` と `GROUP BY ALL` の `ALL`、`UPDATE` と `DELETE` の結合の `FROM` か `USING` は名前ではないので、PL/SQL の予約語として報告しません。

ほかの形式は、各リリースの SQL Reference で判定します（テスト `oracle_sql_of_pro_cobol`）。

報告するもの（この構文を持つ名前はないため）：

- 独自の句を持つ関数の呼出し：括弧の中で値の直後に来る語、または文字列の直前に来る語。たとえば `JSON_VALUE(D, '$.a' RETURNING NUMBER)`。利用者の関数は `name ( [DISTINCT | ALL] expr, ... )` で、これを持てません（user_defined_function::=、SQL Reference 9.2 の 6-222）。
- 条件としての `REGEXP_LIKE`、`JSON_EXISTS`、`JSON_TEXTCONTAINS`、`JSON_EQUAL` の呼出し。23 より前は利用者の関数は条件になれません："Oracle SQL does not support calling of functions with boolean parameters or returns"（9.2 の 6-222）。
- 単独で条件になる `TRUE`、`FALSE`、名前、ホスト変数。たとえば `WHERE TRUE` や `CASE WHEN :X THEN`。23 より前は値は条件になれません。
- `FROM` の表としての `CONTAINERS(...)` と `SHARDS(...)`、`HIERARCHIES (...)`、`ANALYTIC VIEW (...)`、`OVER (HIERARCHY ...)`。それぞれのリリースより前の表参照とウィンドウにはこの形がありません。

報告しないもの（名前でありうるため。プリコンパイラは受け付け、データベースが判断します）：

- 括弧の中が式だけの呼出し。たとえば `REGEXP_SUBSTR(A, 'x')`、`JSON_VALUE(D, '$.a')`、`VECTOR_DISTANCE(A, B, COSINE)`。利用者の関数も同じ構文で、"anywhere SQL functions can appear"（9.2 の 6-222）。
- `CONNECT_BY_ISCYCLE` と `CONNECT_BY_ISLEAF`（10.1）、値としての `TRUE` と `FALSE`（23）。それより前のリリースの予約語にはどれもないので（9.2 の付録 C、C-1 から C-4）、列や引数のない関数でありえます（Name Precedence、9.2 の 6-224）。
- 23 からは、条件としての任意の関数の呼出し。関数が `BOOLEAN` を返せるためです。

SQL Language Reference 26 の第 7 章で独自の句を持つほかの関数も、同じように報告します。その句とともに初めて SQL Reference に載ったリリースによります（同じテスト、ページは `forms.rs`）。式だけの呼出しは、上と同じく報告しません。

| 関数または句 | 最初のリリース |
| --- | --- |
| `TRANSLATE ... USING`、`CHR ... USING NCHAR_CS` | 8.0.5（Oracle8 SQL Reference 8.0 の 3-48、3-25） |
| `EXTRACT (datetime)`、たとえば `EXTRACT(YEAR FROM D)`。`KEEP (DENSE_RANK FIRST ...)` | 9.0（6-57。6-59） |
| `XMLAGG`、`XMLCOLATTVAL`、`XMLELEMENT` とその `XMLATTRIBUTES`、`XMLFOREST` | 9.2（6-210 から 6-217） |
| `FIRST_VALUE` と `LAST_VALUE` の括弧の中の `IGNORE NULLS` | 10.1（7-79） |
| `USING` を持つ `PREDICTION`、`PREDICTION_COST`、`PREDICTION_DETAILS`、`PREDICTION_PROBABILITY`、`PREDICTION_SET`、`CLUSTER_ID`、`CLUSTER_PROBABILITY`、`CLUSTER_SET`、`FEATURE_ID`、`FEATURE_SET`、`FEATURE_VALUE`。`XMLPARSE`、`XMLPI`、`XMLQUERY`、`XMLROOT`、`XMLSERIALIZE`、`XMLTABLE` | 10.2（5-29 から 5-126。5-227 から 5-232） |
| `COLLECT ... ORDER BY`、`PREDICTION_BOUNDS`、`XMLCAST`。条件としての `XMLEXISTS` | 11.1（5-49、5-179、5-334。5-344） |
| `RESPECT NULLS`、引数の後または `LAG` と `LEAD` の中の `IGNORE NULLS`。`NTH_VALUE` の `FROM FIRST` または `LAST` | 11.2（5-103、5-124、5-167） |
| `CLUSTER_DETAILS`、`CLUSTER_DISTANCE`、`FEATURE_DETAILS`。`OVER` を持つデータ マイニング関数 | 12.1（7-44、7-48、7-111。p. xxxiii） |
| `DEFAULT ... ON CONVERSION ERROR` と `CAST` の書式。`VALIDATE_CONVERSION`、`APPROX_MEDIAN`、`APPROX_PERCENTILE`（`DETERMINISTIC`）、`FEATURE_COMPARE` | 12.2（p. xxxvi、7-51。7-395、7-30、7-33、7-119） |
| `PARTITION BY` と `ORDER BY` を持つ `APPROX_RANK` | 18（7-40） |
| `FROM_VECTOR`、`VECTOR_SERIALIZE`（`RETURNING`）、`VECTOR_CHUNKS`、`TIME_BUCKET`（`ON OVERFLOW`） | 23（第 7 章の 168、493、477、412 ページ） |
| `PASSING` を持つ `GRAPHQL` | 26（第 7 章の 194 ページ） |

この章のほかの関数は、括弧の中が式か文字列だけです。たとえば `DATEADD (DAY, 1, D)` と `CALENDAR_YEAR (D)`（26）。これらの句の語のうち文法が名前とするもの、つまり `EXTRACT` のフィールド、呼出しの中の `ORDER BY` の後の `ASC` と `DESC`、データ マイニング関数の `INTO` は、PL/SQL の予約語として報告しません。

SQL マクロ（19）は `SQL_MACRO` で宣言します。この句は "can appear in the following SQL statement: CREATE FUNCTION Statement" です（"SQL_MACRO Clause"、PL/SQL Language Reference 19 の第 13 章 154 ページ、E96448-09）。プログラムは `CREATE FUNCTION` を埋め込めるので（"Creating Stored Subprograms"、Programmer's Guide 19 の 6-16。8.0.5 から 26 も同じ）、そこでは次のようにします。

- `SQL_MACRO` は 19 より前に報告します。
- `SQL_MACRO (SCALAR)` と `SQL_MACRO (TABLE)` は、`TYPE =>` の有無にかかわらず 21 より前に報告します（PL/SQL Language Reference 21c の 14-166）。
- マクロの呼出しは報告しません。ほかの関数の呼出しと同じだからです。`FROM` の中で（表マクロ）、または 21 からはほかの関数が書ける所で（スカラー マクロ）。

Pro*COBOL には PL/SQL の単位を作る文を埋め込めます。`OR REPLACE` と、`EDITIONABLE` または `NONEDITIONABLE` は、あってもなくてもかまいません（Pro\*COBOL Programmer's Guide 10.2、"Creating Stored Subprograms"、6-15、6-16。PL/SQL Language Reference 23 の第 15 章）。

| 単位 | プログラムでの書き方 | データベースが受け取るテキスト |
| --- | --- | --- |
| `PROCEDURE`、`FUNCTION`、`PACKAGE`、`PACKAGE BODY`、`TYPE BODY`、ブロックを持つ `TRIGGER` | 静的 | 最後の `END` の後にセミコロンが付く |
| `TYPE`、`CALL` を持つ `TRIGGER` | 静的 | 末尾にセミコロンが付かない |
| すべて | `EXECUTE IMMEDIATE` または `PREPARE` のテキスト | プログラムにあるとおり。`END` で終わる単位にはそこにセミコロンが必要で、なければデータベースは無効な単位を作ります。`CALL` を持つトリガーには付けられません |

- 文法はパッケージを PL/SQL の規則で読みます。そのため `:=` は代入で、ホスト変数ではありません。
- トリガーの `:NEW` と `:OLD` は、`EXECUTE IMMEDIATE`、または `PREPARE` と `EXECUTE` でだけ使えます。静的な文ではコロンの後の名前はホスト変数なので、`:NEW.A` は未定義として拒否されます。
- コンパイルできない単位はエラーではありません。"The failure generates a warning, not an error"（6-16）。データベースはそれを無効なまま残します。手続き、関数、パッケージ、パッケージ本体の静的な `CREATE` のあとでは、SQLCODE は 0、SQLSTATE は 01000、SQLWARN0 と SQLWARN5 は "W" です（8-9）。`WHENEVER SQLWARNING` と、ORASTXTF が 2 の ORACA も、これに従います。
- データベースがほかの文を同じ警告 ORA-24344 で終えたときの値を、ガイドは述べていません。型、型本体、トリガーの `CREATE`、`CREATE FORCE VIEW`、`ALTER ... COMPILE`、そして `EXECUTE IMMEDIATE` と `PREPARE` のすべてのテキストです。これは `USQ120` の点で、既定では、データベースが文を実行したあとにプログラムが止まります。`--unspecified USQ120=measured` は同じフラグを立て、警告を出します（[規定されていない動作](../../unspecified-behaviour.md)）。
- 記述ファイルの回答では、`sqlwarn = [5]` がこの 2 つのフラグを立てます。`sqlstate = "01000"` がなければ、SQLSTATE は 00000 のままです。

  ```toml
  [[sql]]
  statement = "CREATE PROCEDURE P1 ..."
  sqlcode = 0
  sqlstate = "01000"
  sqlwarn = [5]
  ```

テスト：`the_units_of_plsql_which_a_program_makes_6_15_8_9` と tests/oracle/packagebody（データベース。run、コンパイルしたプログラム、Java）、`create_package_body_of_pro_cobol`、`sqlwarn5_by_an_answer_8_9`、`replace_in_exec_sql_is_no_replace_statement`。

次も決定により報告しません：

- 別名か位置による `GROUP BY`（23）。構文（名前か定数）は前のリリースと同じです。23 より前はデータベースが名前を判断し、定数を値とします。23 からは、位置はパラメータ `group_by_position_enabled` が true のときだけ数えられ、デフォルトは false です（SQL Language Reference 23ai の "Changes in This Release" p. ii と、第 19 章 SELECT の "Restrictions on the GROUP BY Clause"）。

## Pro*COBOL で先に宣言するもの

次のものは、プリコンパイラがプログラムを作らないので、実行の前に拒否します。「前」はソースの中の位置であり、制御の順ではありません。

- カーソルの `DECLARE CURSOR` より前の、そのカーソルの `OPEN`、`FETCH`、`CLOSE`、`CURRENT OF`（Pro\*COBOL Programmer's Guide 10.2、5-10、E-18）。
- 名前の先頭 31 文字が同じ 2 つのカーソル。有効なのは 31 文字までなので（5-9）、同じカーソルを 2 回宣言したことになります。
- `FOR UPDATE` のカーソルの `WITH HOLD`（3-11、E-18）。ソースのどこかで `CURRENT OF` に使うカーソルも同じです。プリコンパイラが `FOR UPDATE` を加えるからです（3-16）。
- 名前の `DECLARE ... DATABASE` より前の、その名前の `AT` や `CONNECT ... AT`（3-5、E-19）。`AT` の後のホスト変数に宣言はいりません。
- `RELEASE` を付けた、セーブポイントへの `ROLLBACK TO` と `ROLLBACK FORCE`（3-14、E-56、E-57）。

**影響を受けるプログラム。** 例は `apps/cobaltite-cli/tests/oracle-statements/` のプログラムで、新しい結果を示します。`PST-380` から `PST-389` は `crates/cobaltite-interp/tests/sql/ref_data.rs` に、`PST-390` からは同じフォルダーの `cases.rs` とパーサーの `sql_insert.rs`、`sql_syntax.rs` にあります。

| プログラムの書き方 | 以前の結果 | 新しい結果 | 対処 | 例 |
| --- | --- | --- | --- | --- |
| ソースで `DECLARE` より上でカーソルを使う | 実行した | 実行の前に拒否 | `DECLARE` を上に移す。制御がそこを通る必要はない | `PST063`、`PST224` |
| 31 文字目より後だけが違う名前のカーソルが 2 つある | 2 つのカーソル | 実行の前に拒否 | 一方の名前を、もっと前で違うものにする | `PST064`、`PST226` |
| `WITH HOLD ... FOR UPDATE` のカーソルを宣言する | 実行した | 実行の前に拒否 | `WITH HOLD` を外すか、`CURRENT OF` の代わりに ROWID を使う（7-14） | `PST067` |
| `WITH HOLD` のカーソルを宣言し、`CURRENT OF` に使う | 実行した | 実行の前に拒否 | `WITH HOLD` を外すか、`CURRENT OF` の代わりに ROWID を使う（7-14） | `PST268` |
| `DECLARE DATABASE` のない名前を `AT` に使う | 実行した | 実行の前に拒否 | その上に `EXEC SQL DECLARE <名前> DATABASE END-EXEC` を加える | `PST123`、`PST233` |
| `ROLLBACK TO ... RELEASE` でトランザクションを終える | 実行した | 実行の前に拒否 | `ROLLBACK WORK RELEASE` か、`RELEASE` のない `ROLLBACK TO` を使う | `PST142`、`PST147` |
| プレースホルダーが 2 回現れる動的ブロックを、ホスト変数 1 つで実行する | 両方にその値 | `EXECUTE` でプログラムが止まり（`USQ123`）、メッセージが書き方を示す | 現れるたびにホスト変数を 1 つ与える（9-22）。ブロックが値を与える箇所が 1 つまでなら同じ変数を繰り返し（`:A := :A + 1` には `USING :X, :X`）、2 つなら別の変数を与える | `PST240`、`PST239`、`PST238` |
| 2 つのプレースホルダーに値を与える動的ブロックを、両方に同じホスト変数を与えて実行する | 最後のものの値。両方が同じ名前ならプログラムが止まった | `EXECUTE` でプログラムが止まる（`USQ125`） | それぞれに自分のホスト変数を与える | `PST262`、`PST275`、`PST272` |
| 動的ブロックが書くプレースホルダーと、その後の読むだけの別の名前のプレースホルダーに、同じホスト変数を与える | ホスト変数は元の値のまま | ブロックが書いた値 | 不要。元の値を残すには 2 つ目のホスト変数を使う | `PST276` |
| 回答（`--input`）で実行し、動的な文にプレースホルダーより多いか少ないホスト変数を与える | 回答の結果 | データベースと同じく、`EXECUTE` か `OPEN` でプログラムが止まる（`USQ123`） | プレースホルダーごとにホスト変数を 1 つ与える（9-11） | `PST084`、`PST096` |
| 記述子の項目を WITH MAX より大きい `VALUE` で設定する、または `VALUE` 0 で取り出す | プログラムが止まった | -2147 で、プログラムは続く | 1 から WITH MAX までの番号を与え、SQLCODE を調べる | `PST110`、`PST111` |
| 記述子の項目を WITH MAX より大きい `VALUE` で取り出す | 1403 | `GET` でプログラムが止まる（`USQ124`） | COUNT までの項目だけを取り出すか、`--unspecified USQ124=unguaranteed` で 1403 を受け入れる | `PST254`、`PST263` |
| 記述子に WITH MAX より大きい `COUNT` を設定する | プログラムが止まった | -2148 で、プログラムは続く。COUNT は変わらない | もっと大きい WITH MAX で記述子を割り当て、SQLCODE を調べる | `PST112` |
| WITH MAX より列の多い文を DESCRIBE する | プログラムが止まった | プログラムは DESCRIBE で止まる（`USQ161`） | もっと大きい WITH MAX で記述子を割り当てるか、`--unspecified USQ161=unguaranteed` を与える。後者では COUNT が -n、SQLCODE 0 で、警告を出す | `PST114`、`PST256`、`PST257` |
| Method 4 の名前が MAX-VNAMEL より長い | プログラムは DESCRIBE で止まった（`USQ030`） | 名前は MAX-VNAMEL に切り詰められる。その後でその CUR-VNAMEL を読むプログラムはそこで止まる（`USQ160`） | CUR-VNAMEL を読まないなら不要。それ以外は CUR-VNAMEL を読まないか、`--unspecified USQ160=unguaranteed` を与える。後者では CUR-VNAMEL が保存された切り詰められた名前の完全な文字数で、警告を出す | `PST-401` から `PST-416` |
| プロジェクトファイルやコマンド行で `USQ030` または古い名前 `unspecified.sql.describe-name-too-long` を設定する | 設定が受け入れられた | 実行の前に拒否：`USQ030 is no longer a point, so remove this setting: ...` | 設定を削除する | `retired_usq030_setting_is_refused` |
| 記述子に `COUNT = 0` を設定する | 0 | -2148。COUNT は変わらない | 項目の数を与える。項目がなければ `USING` を書かない | `PST113`、`PST255` |
| 記述子に `LENGTH = 0` を設定する | 0 | -2150。その文は何も設定しない | ホスト変数の長さを与える | `PST258` |
| 割り当てていない記述子を使う、または 2 回割り当てる | プログラムが止まった | -2145 か -2146 で、プログラムは続く | SQLCODE を調べるか、WHENEVER SQLERROR を有効にする | `PST108`、`PST259` |
| ある `CALL` でパラメーターに `REF` を使い、別の引数の後の `CALL` でその記述子を使う | 後の `CALL` の引数を使った | `SET` を実行した `CALL` の引数を使う | 各 `CALL` の引数を使うには、`CALL` ごとに `SET` を繰り返す | `PST-380`、`PST-389` |
| 呼び出されたプログラムでパラメーターに `REF` または `DATA` を使い、呼び出し側でその記述子を使う | プログラムが止まった。Java では値が失われた | その引数を使う | 不要 | `PST-381`、`PST-383`、`PST-385` |
| 項目に `REF` を使った後、そのレコードを `SET ADDRESS OF` で動かす | 新しい場所を使った | `SET` の時点の場所を使う | `SET ADDRESS OF` の後に `SET` を繰り返す | `PST-384` |
| パラメーター付き節のパラメーターに `REF` を使い、`PERFORM` の後でその記述子を使う | プログラムが止まった。Java では値が失われた | 引数を使う。Java への変換は拒否する | Java に変換するには、項目そのものに `REF` を使う | `PST-400` |
| `CANCEL` したプログラムの項目、または終わった呼び出しの LOCAL-STORAGE の項目に `REF` を使った記述子を使う | 続行し、値が失われた | `FETCH`、`EXECUTE`、`OPEN` でプログラムが止まる | 項目を WORKING-STORAGE に置き、`CANCEL` しない | `PST-386` |
| `INSERT ... SET`、`BY NAME`、`BY POSITION` を使う、または `VALUES` の 2 行目以降にホスト変数がある | 実行前に拒否しました（前の 3 つはホスト変数があるとき） | データベースが実行します。23ai より前のデータベースは自分のエラーを返します | 何もしません | `PST-390`～`PST-393` |
| 同じ文を、23 より前のバージョンの厳密モードで検査する | 「not understood」と報告するか、報告しませんでした | そのバージョンにない形として報告します | 使うリリースのバージョンを指定するか、1 行の `VALUES` か問合せにします | `PST-395` |
| システム権限の `GRANT` や `REVOKE`、`IDENTIFIED BY` のある `GRANT`、または以前は認識できなかったほかの形の `GRANT` を使う | 実行前に「not understood」として拒否しました | データベースが実行します | 何もしません | `PST-399` |
| RETURNING のある動的な INSERT、UPDATE、DELETE を、そのホスト変数を `USING` に書いて実行する | -925 | `EXECUTE` でプログラムが止まる | `INTO DESCRIPTOR` を使う | `PST249`、`PST105` |

1 つのホスト変数を、ブロックの複数のプレースホルダーに与えることができます（6-14）。ホスト変数は、ブロックが書くプレースホルダーの値になります。ブロックが読むだけのものは値を与えません（9-22、`PST239`、`PST271`）。ブロックがそのうち 2 つに違う値を与えたとき、どちらが残るかを述べるページはありません（`USQ125`）。

- ブロックのテキストが両方に値を与えるとき、プログラムはブロックの前で止まり、データベースは何もしません（`PST262`、`PST275`）。
- 両方が呼び出しの引数のとき、プログラムはブロックの後で止まり、メッセージはブロックが実行されたことを示します。ブロックがコミットしたものはデータベースに残り（`PST273`）、ほかの変更は、プログラムが COMMIT なしに終わるのでロールバックされます（3-14、`PST272`）。1 つのホスト表を 2 つの OUT パラメータ（`PST278`）、または IN OUT と OUT のパラメータ（`PST277`）に与えたときも同じです。IN と OUT のパラメータに与えたときは、OUT の値になります（`PST274`）。自律型ブロックでも同じです（`PST279`）。このためにブロックの前でデータベースに問い合わせます。そのときデータベースが返すエラー（接続の切断など）は、その `EXECUTE` のエラーになります。
- `--unspecified USQ125=unguaranteed` では、ブロックが値を与える最後のプレースホルダーの値になり、警告を出します（`PST264`、`PST266`）。

テスト：`what_pro_cobol_refuses_by_the_source_5_9_5_10_3_5_3_11_3_14`、`declared_in_another_program_of_the_source_5_10_3_5_e_18`、`declarations_of_pro_cobol_in_a_copybook`、`another_number_of_host_variables_9_11_9_22_usq123`、`programs_which_are_refused`。

## 一つのソースのプログラム

カーソルと準備された文は、同じソースファイル中のすべてのプログラムで使え、カーソルの宣言はその中で 1 回しかできません。3 つのプリコンパイラの文書がいずれもそう述べています。`DECLARE` を持つプログラムとは別のプログラムでの `OPEN` は、問い合わせがホスト変数を持つ場合、拒否します。そこでどのホスト変数を指すのかが述べられていないからです。ただし `OPEN` が `USING` を持つ場合は除きます。そのホスト変数は、Db2 の SQL Reference の `DECLARE CURSOR` と同じく、問い合わせのホスト変数の値を一対一で与えます。エントリでは、ホスト変数は引き続き問い合わせ中の名前で書きます。

## COMMIT の後と SQLCA

`COMMIT` の後の `WITH HOLD` のないカーソル、および `ROLLBACK` の後のすべてのカーソルは、データベースによって閉じられることも閉じられないこともあります。そのため、その時点の `FETCH` には専用のエントリが必要です。同じ理由で、開いているカーソルを開くとエラーになります。

`SQLCA` の登録集は、`--preprocess` で見つからなければならず、組み込みのものには `--sql` が必要です。`--sql hirdb` では、HiRDB のプリプロセッサが追加するので、登録集なしで存在し、すべてのプログラムで同じものです。アドレスが 64 ビットの方言では拒否します。そこでは数値がオペレーティングシステムに依存するからです。

- [Pro*COBOL の SQLCA と回答](sqlca.md)
- [Pro*COBOL のオプション](procobol-options.md)
- [Pro\*COBOL のデータベース](databases.md#procobol-のデータベース)
- [COBOL でよく使うデータベース](databases.md#cobol-でよく使うデータベース)
- [PL/SQL インタープリター](interpreters.md#plsql-インタープリター)
- [T-SQL インタープリター](interpreters.md#t-sql-インタープリター)
- [OpenESQL](openesql.md)
