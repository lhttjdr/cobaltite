# T1379: words for the guide, the evidence and the places to turn round

The author of the code takes these words; the example was run (`T1379-logs/guide-example.log`).

## docs/using/input/openesql.md, "Errors of cursors, NULL and EXECUTE IMMEDIATE" (en, zh, ja)

1. The bullet on `SQLERRMC` (en line 303) becomes:

- en: `SQLERRMC` after -19516 is "Cursor is duplicated" (hqm1742952528237), and after -19425 "NULL value returned but no indicator variable supplied" (`dbdata.htm` of Server Express 2.0 and 4.0 SP2; the table of 12.0 has no line for it). No page has a text for -19519: a program which looks at it is refused, and so is `SQLERRD(3)` after -19425.
- zh: -19516 之后的 `SQLERRMC` 是 "Cursor is duplicated"（hqm1742952528237），-19425 之后是 "NULL value returned but no indicator variable supplied"（Server Express 2.0 和 4.0 SP2 的 `dbdata.htm`；12.0 的表中没有这一行）。没有页面给出 -19519 的文本：查看它的程序被拒绝，-19425 之后查看 `SQLERRD(3)` 的程序也一样。
- ja: -19516 の後の `SQLERRMC` は "Cursor is duplicated"（hqm1742952528237）、-19425 の後は "NULL value returned but no indicator variable supplied" です（Server Express 2.0 と 4.0 SP2 の `dbdata.htm`。12.0 の表にはこの行がありません）。-19519 のテキストを示すページはなく、それを見るプログラムは拒否します。-19425 の後の `SQLERRD(3)` も同じです。

2. The bullet on the host variable (en line 304) becomes:

- en: No page tells what the host variable has after such a NULL. The run goes on after the `FETCH`, and ends where a program of the run uses the item before it has another value: `D is used, but what is in it is not known, as it comes from a NULL without an indicator`. With `run` and compiled this is also so for an item to which it was moved, and in a program which got it. Java ends earlier, not yet otherwise: at a `MOVE` or `STRING` of the item, at a `CALL` which passes it to a program that uses it, when a program which got the NULL into its parameter comes back, and where a known part of the item is used. `SELECT INTO` of such a NULL is refused, as its page does not tell of it.
- zh: 没有页面说明取到这样的 NULL 之后宿主变量的内容。`FETCH` 之后运行继续；如果某个程序在该项得到新值之前使用它，运行在那里结束：`D is used, but what is in it is not known, as it comes from a NULL without an indicator`。使用 `run` 和编译后的程序时，对接收了该项内容的其他项以及得到该项的其他程序也是如此。Java 目前结束得更早：在对该项执行 `MOVE` 或 `STRING` 时，在 `CALL` 把它传给会使用它的程序时，在把 NULL 取到参数中的程序返回时，以及在使用该项中已知的部分时。`SELECT INTO` 取到这样的 NULL 时被拒绝，因为它的页面没有提到。
- ja: そのような NULL の後にホスト変数が何を持つかを示すページはありません。実行は `FETCH` の後も続き、項目が別の値を得る前にどれかのプログラムがそれを使うと、そこで終わります：`D is used, but what is in it is not known, as it comes from a NULL without an indicator`。`run` とコンパイルしたプログラムでは、項目を移した先の項目や、項目を受け取ったプログラムでも同じです。Java は今のところもっと早く終わります：項目の `MOVE` か `STRING`、項目を使うプログラムに渡す `CALL`、NULL をパラメーターに取り出したプログラムからの戻り、項目の分かっている部分の使用のところです。`SELECT INTO` のそのような NULL は、ページが述べていないため拒否します。

3. In "Who is affected" the row "Fetches a NULL without an indicator, interpreted or in Java" stays; two rows come behind it:

- en: `| Fetches a NULL without an indicator, compiled | The run ends at the `FETCH`: "not supported in a compiled program" | The values of the table; the run ends where the item is used, and what the program displayed and wrote before that stays | Look at `SQLSTATE` before the item, or add an indicator |`
- en: `| Reads `SQLERRMC` or `MFSQLMESSAGETEXT` after -19425, or has an `ERRORMAP` which looks for a text of it | The run ends at the look; the record does not fit | The text above; the record fits if the text has what it looks for | Look at the records of the error map which are for any SQLCODE |`
- zh: `| 编译后，取到 NULL 而没有指示变量 | 运行在 `FETCH` 处结束："not supported in a compiled program" | 表中的值；运行在使用该项的地方结束，此前显示和写入的内容保留 | 使用该项之前先查看 `SQLSTATE`，或加上指示变量 |`
- zh: `| 在 -19425 之后读取 `SQLERRMC` 或 `MFSQLMESSAGETEXT`，或有查找其文本的 `ERRORMAP` | 运行在查看处结束；记录不匹配 | 上面的文本；文本含有所查找的内容时记录匹配 | 检查错误映射中适用于任何 SQLCODE 的记录 |`
- ja: `| コンパイルして、標識変数なしに NULL を取り出す | `FETCH` で実行が終わる："not supported in a compiled program" | 表の値。項目を使うところで実行が終わり、それまでに表示したものと書いたものは残る | 項目の前に `SQLSTATE` を見るか、標識変数を加える |`
- ja: `| -19425 の後に `SQLERRMC` か `MFSQLMESSAGETEXT` を読む、またはそのテキストを探す `ERRORMAP` がある | 見るところで実行が終わる。レコードは合わない | 上のテキスト。探すものがテキストにあればレコードが合う | エラーマップの、どの SQLCODE にも合うレコードを確かめる |`

4. Behind the table, a paragraph on the speed:

- en: A compiled run in which some `FETCH` has a host variable without an indicator, or a descriptor, looks before each use of an item whether it is known, in all of its programs. Measured, this took 0 to 3 % of the time while no NULL had come. With an indicator on each host variable there is no such look.
- zh: 编译后的运行中，只要有一个 `FETCH` 带有没有指示变量的宿主变量或描述符，该运行的所有程序在每次使用某项之前都会检查其内容是否已知。实测在没有取到 NULL 时占用 0 到 3 % 的时间。每个宿主变量都有指示变量时没有这种检查。
- ja: コンパイルした実行の中に、標識変数のないホスト変数か記述子を持つ `FETCH` が一つでもあると、その実行のすべてのプログラムが、項目を使う前にその内容が分かっているかを調べます。測定では、NULL が来ないあいだ時間の 0 ～ 3 % でした。どのホスト変数にも標識変数があれば、この検査はありません。

5. The example, behind the answer of `:N, :NAME, :PRICE`, the same code in each language. Command `cobaltite run --dialect MF --input answers.toml PRICE.cbl`; it prints `PENCIL        1.50`, `PAPER     NO PRICE`, `INK          12.00`. The sentence before it:

- en: This program tests `SQLSTATE` before it uses the price, so it runs to its end in each way:
- zh: 这个程序在使用价格之前先检查 `SQLSTATE`，因此以各种方式都能运行到结束：
- ja: このプログラムは価格を使う前に `SQLSTATE` を調べるので、どの方法でも最後まで動きます：

Source and answers: `T1379-logs/PRICE.cbl`, `T1379-logs/answers.toml`.

6. "Tests": the names of the new tests; `a_fetch_of_open_esql_which_gets_null_without_an_indicator_wyi1742952484157` stays there, turned round.

## The exit status and other places where the runtime reads (slice C)

1. `docs/using/input/openesql.md`, "Who is affected", one row more behind the two of point 3:

- en: `| Ends the first program with `GOBACK RETURNING` or `GIVING` of an item which got such a NULL, with `run` | The value which the item had before was the exit status, without a word | The run ends there with "is used, but what is in it is not known", and the status 3 | Move a value to the item where `SQLSTATE` is `22002`, or add an indicator |`
- zh: `| 用 `run` 时，第一个程序以 `GOBACK RETURNING` 或 `GIVING` 结束，而该项取到了这样的 NULL | 退出状态是该项之前的值，没有任何提示 | 运行在那里结束，消息为 "is used, but what is in it is not known"，状态为 3 | `SQLSTATE` 为 `22002` 时给该项赋值，或加上指示变量 |`
- ja: `| `run` で、最初のプログラムが、そのような NULL を受け取った項目の `GOBACK RETURNING` か `GIVING` で終わる | 項目の前の値が終了状態になり、何も表示されない | そこで実行が終わり、メッセージは "is used, but what is in it is not known"、状態は 3 | `SQLSTATE` が `22002` のときに項目へ値を入れるか、標識変数を加える |`

2. `docs/using/input/sqlca.md`, "Programs whose numbers and texts change" (Pro\*COBOL), three rows behind the one of UNSAFE_NULL (en line 337):

- en: `| ends the first program with `GOBACK RETURNING` or `GIVING` of an item which got a NULL without an indicator with UNSAFE_NULL=YES, with `run` | the exit status was the value which the item had before | the run ends there with a message, and the status is 3 | Use an indicator, or `NVL` in the query, or give the item a value |`
- en: `| is compiled, and has such an item, or an SQLERRD which is not known, as LINE, COLUMN, SIZE, colour or TIME-OUT of the screen | the old value was used | it ends there | The same |`
- en: `| passes RETURN-CODE by reference to a program which gets such a NULL into it, and then looks at RETURN-CODE, with `run` | it stopped | RETURN-CODE has the code of the program called, as it is given back after the CALL | Nothing |`
- zh: `| 用 `run` 时，第一个程序以 `GOBACK RETURNING` 或 `GIVING` 结束，而该项在 UNSAFE_NULL=YES 时取到了没有指示变量的 NULL | 退出状态是该项之前的值 | 运行在那里结束并给出消息，状态为 3 | 使用指示变量，或在查询中使用 `NVL`，或给该项赋值 |`
- zh: `| 已编译，并把这样的项或内容未知的 SQLERRD 用作屏幕的 LINE、COLUMN、SIZE、颜色或 TIME-OUT | 使用了旧值 | 在那里结束 | 同上 |`
- zh: `| 用 `run` 时，把 RETURN-CODE 按引用传给一个把这样的 NULL 取入其中的程序，然后查看 RETURN-CODE | 运行停止 | RETURN-CODE 是被调用程序的返回码，因为它在 CALL 之后返回 | 无 |`
- ja: `| `run` で、UNSAFE_NULL=YES のとき標識変数なしに NULL を受け取った項目の `GOBACK RETURNING` か `GIVING` で最初のプログラムが終わる | 項目の前の値が終了状態になった | そこでメッセージとともに実行が終わり、状態は 3 | 標識変数か、問い合わせの `NVL` を使う。または項目に値を入れる |`
- ja: `| コンパイルして、そのような項目か、内容の分からない SQLERRD を、画面の LINE、COLUMN、SIZE、色、TIME-OUT に使う | 古い値が使われた | そこで終わる | 同じ |`
- ja: `| `run` で、そのような NULL を受け取るプログラムに RETURN-CODE を参照で渡し、その後 RETURN-CODE を見る | 実行が止まった | RETURN-CODE は、CALL の後に戻される、呼び出されたプログラムのコード | なし |`

3. `docs/using/status.md`, one line at the end of its list "Not affected" (en, zh, ja): an item which is not known, as after a NULL without an indicator, ends the run with status 3 where it is given back.

### Code

| File | Change |
| --- | --- |
| `crates/cobaltite-interp/src/lib.rs`, end of `run_at` | behind the `match self.given`, before `self.number(&area)`: `self.check_known(&[&area]).map_err(\|p\| p.at(id, &ended_at))?`. One look for both arms; `check_all` in the arm of RETURN-CODE stays, as it asks for undefined bytes only |
| the same, `given_back`, behind `if let Some(given)` | `self.check_known(&[return_code])?` |
| the same, where a program came back: the two arms `None` of `match left.returning` | `self.defines(&range)` in place of `self.undefined.defines(range.clone())` |
| `crates/cobaltite-llvm/src/emit.rs`, `End::Leave`, `has_area`, `given` is `None`, before `self.source(...)` | `self.check_known(&[&programs[program].return_code])` |
| the same, behind the `memmove` of RETURN-CODE for a CALL without RETURNING (`is_same_number`) | `self.knows(&at, &from.size.to_string())` |
| `crates/cobaltite-llvm/src/emit/cics.rs`, `cics_locator` | `Entry::Number`: `self.check_known(&unknown::expression_uses(n))` first. `Entry::Place`, if not `with_numbers`: `check_known` of `place_uses(p)` without its last |

`T1379-logs/trial2.patch` is the tree with which the rows ran; its `MUT` switches are for the controls and do not go into the code.

## docs/using/input/sql.md, table "These fields can be not known" (en, zh, ja)

One row more: OpenESQL, `SQLERRD(3)`, -19425: a NULL without an indicator in a `FETCH` with `ANSI92ENTRY`. And one: OpenESQL, `SQLERRMC`, `SQLERRML`, -19519: a `FETCH` of a cursor which is not open, with `ANSI92ENTRY`.

## docs/evidence/sql.md:518 (English only)

- NULL: wyi1742952484157 (`FETCH`; 9.0: heq1743705265507) has the SQLCODE, the SQLSTATE and `SQLWARN2`. The text of -19425, "NULL value returned but no indicator variable supplied", is in the SQLCODE table of `dbdata.htm`, column Message, of Server Express 2.0 and 4.0 SP2 (`classic`, Japanese); the same table of 12.0 (hqm1742952528237) and of Server Express 5.1 has no line for it.
- Searched without result: what the host variable has then, and a NULL in `SELECT INTO` (ahi1742952516498): all pages of 12.0 with "null" or "indicator"; all `db*.htm` of Server Express 2.0 and 4.0 SP2 (`classic`), Net Express 5.0 and 5.1 WP1, with `dbhost.htm` ("Indicator Variables", "Null Values"). Their examples use an indicator, or only insert.
- The web, five queries in English, Japanese and Chinese ("OpenESQL FETCH null value host variable without indicator variable contents", the text of -19425 in quotes, "OpenESQL SELECT INTO NULL no indicator variable SQLSTATE 22002", and the same in Japanese and Chinese): Yahoo! JAPAN gave copies of the pages above (`SE/books/dbdata.htm`, `SE50/dbhost.htm`, `HRDBRHESQL0I`) and pages of other vendors. Bing gave nothing on the subject to a script, DuckDuckGo asked for a check, which was not passed. Without a browser: the one of the agents did not start.

## The programs of the rows

`T1379-logs/null_cases.txt` has them in the form of `apps/cobaltite-cli/tests/library/mod.rs`; it goes to `apps/cobaltite-cli/tests/openesql_null_cases.txt`, and a test like `order_of_bytes_behind_an_sqlda` runs it. The harness of openesql_sqlda.rs needs one more thing: `java stops` with `--- java` and `--- java out`, and `--- java` beside `java yes` (the words of Java). ONI-031 to 034 are tests of their own: ODBC, check and graph, the LLVM IR (`T1379-logs/em.py` has its programs), the guide. So are ONI-050, where `run` and a compiled program differ, and the ACCEPT of a field TO E1(N) of ONI-053, whose output has a dump of the screen (`T1379-logs/sweep.py`: `q-prepare`, `q-immediate`, `t-section-to`, `t-section-to-untouched`). The harness has to compare the exit status too, 3 where a case is told: ONI-038 ends with 7 today, which is no success either. A row has `java no` where one of its programs is refused in Java or ends earlier there.

## Places which tell the state before (P9)

| Where | What |
| --- | --- |
| `apps/cobaltite-cli/tests/compile.rs:2087` to 2115 | the test asserts the defect: turned round, compiled as `run`, SQLCODE only and SQLSTATE; its comment too |
| `apps/cobaltite-cli/tests/sql_compiled.rs:39` (T1314, not in this branch) | the entry `null_without_an_indicator_in_fetch_of_open_esql_...` goes; the second of the two tasks which is joined takes it out, `tests_which_are_not_yet_end_as_told` asks for it |
| `crates/cobaltite-interp/tests/sql/cases.rs:12517` | the pair `SQLERRMC` goes from the refused fields; the text is checked there, for Rust and Java |
| the ODBC test `null_without_an_indicator_in_fetch_through_odbc_wyi1742952484157` | `SQLERRMC` displayed too (ONI-031) |
| `design/cases/opentp1-openesql.tsv` OES-024 | compiled `yes` with the test turned round (now `read`) |
| `crates/cobaltite-ir/src/unknown.rs` | head of the file (lines 24 to 26) and the doc of `can_arise`: "..., and those which get a NULL without an indicator in a FETCH of OpenESQL (wyi1742952484157)" |
| `design/unknown-contents.md:33`, `:280`, `design/opentp1-openesql.md:57`, `design/procobol-runtime.md:104` | changed with the design |
| `crates/cobaltite-native/src/sql.rs:209` | the comment: "What `cobaltite_ir::unknown::can_arise` does not tell, as the rest of a VARRAW (USQ078): the code could not tell the program which looks at it." The refusal stays for that |
| `crates/cobaltite-description/src/sql/open_esql_errors.rs` and `CobolSql.java:10311` | `message` in place of `message_not_known`, with the page and year; the words of `SQLERRD(3)` stay |
| `crates/cobaltite-description/src/sql.rs:87`, doc of `mark_not_known` | "and the host variables which a block of PL/SQL leaves undefined, or which get a NULL without an indicator" |
