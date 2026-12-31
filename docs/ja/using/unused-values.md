# `check` や `lint` が使われない値について違うことを言うとき

プログラムを変えていないのに、`cobaltite check` や `cobaltite lint` の指摘 `DAT001`、`DAT002`、`DAT003` が古い版の Cobaltite より増えた、または減ったときに知っておくことです。

関連：[lint](lint.md) · [グラフ](../ai/graph-export/README.md#古い版が書いたグラフ) · [文書の目次](../README.md#文書の目次)

**指摘は、文がその項目に実際に行うことに従います：PL/SQL が読むだけのホスト変数には値が必要で、呼ばれるプログラムやメソッドが受け取る項目は使われたものとします。** プログラムの実行は以前と同じで、違うのは指摘だけです。

## 影響を受ける文

| 文 | 古い版 | 現在 |
| --- | --- | --- |
| Pro\*COBOL：`EXEC SQL CALL` や PL/SQL ブロックで読まれるだけのホスト変数（`:A + 1` など） | 指摘なし | 項目が値を得ることがなければ `DAT003` |
| Pro\*COBOL：ホスト変数に値を与えるだけの PL/SQL ブロック（`:A := 1` など） | 指摘なし | その値が使われなければ `DAT001` |
| Pro\*COBOL：`EXECUTE ... USING` のホスト変数で、準備したテキストが値を与えうるもの：PL/SQL ブロック、`CALL`、`RETURNING`、またはファイルの中でリテラルでないテキスト | ほかで値を得なければ `DAT003` | 指摘なし |
| Micro Focus：`INVOKE` の `RETURNING` の後の項目 | ほかで使われなければ `DAT001` | 指摘なし：メソッドが項目をその値とともに受け取る |
| Micro Focus：メソッドの後の括弧の中の引数 `OB::M(A)` | A が値を得ることがなければ `DAT003` | `INVOKE OB "M" USING A` と同じく指摘なし：メソッドが値を与えることがある。`BY VALUE`、`BY CONTENT`、式の中は以前と同じ |
| Micro Focus：`INVOKE A AS C "m"` の項目 | ほかで A が値を得なければ `DAT003`。A がそれまで指していたプログラムに `CAL002` | 指摘なし：メソッドは A を読むことも、値を与えることもある。その前に A を使えば `DAT002`、後の `CALL A` には `CAL001`（[例](#違う指摘invoke--as-の項目)） |
| Db2 と OpenESQL：コロンのない SQLDA（`DESCRIBE S1 INTO DA` など） | DA を指す文がないかのように、`SQLN` に `DAT001`、`SQLD` に `DAT003` | `:DA` と同じく指摘なし。DA の記述がなければ `DA is not defined` |
| Micro Focus：添字付きの `T(1)::E(2)` | 表 T も同じように使われたものとし、`COMPUTE` の後の E には指摘なし | `E(1 2)` と同じ：E と T のほかの項目に `DAT001`、`DAT003` |
| Micro Focus：プロパティの `GETTER` と `SETTER` の後の文 | 指摘なし | メソッドと同じく `DAT001`、`DAT003` |
| Micro Focus：`SELF::N` | ほかで N を名指さなければ `lint` が `DAT010`（参照されない） | 指摘なし：N は参照されている |
| Micro Focus：クラス C の中の `C::N`（[その STATIC の項目](methods.md#クラスの名前で指す項目)） | ほかで N を名指さなければ `lint` が `DAT010` | 指摘なし：N は参照されている |
| Micro Focus：`WAIT T`（T はほかで名前が出ないスレッドポインターかイベントポインター） | `lint` は T に `DAT010`（参照されない）を知らせた | 何も知らせない：WAIT は T を読み取る |
| `SET N TO LENGTH OF A`（A はほかで名前が出ない） | `lint` は A に `DAT010`（参照されない）を知らせた | 何も知らせない：A は名前が出ている。定義のない A は `A is not defined` と知らせる |
| `SET N TO LENGTH OF A` か `SET IX TO LENGTH OF A` | `run`、`compile`、`java` はプログラムを拒否した：`A is not defined` | 実行できる：N は A の長さを受け取る |
| Micro Focus：`WAIT FOR TH RETURNING A STATUS N`（後で A と N を読まない） | `check` は何も知らせない。TH がほかで名前が出なければ `lint` は TH に `DAT010` | A と N に `DAT001`。TH に `DAT010` は出ない |
| `SET LENGTH OF L TO N`、`ACCEPT ... CURSOR N` | N が値を得ないとき N に `DAT003` | 同じ。これらの文、`WAIT`、`CREATE`、`CATCH`、`SORT`、`MERGE` について新しく知らせる書き込みは、`CONSTANT` の項目でもプログラムを拒否しない |
| `INITIALIZE G REPLACING NUMERIC DATA BY 5` | G の中のすべての項目が値を受け取るとみなした | その項類の項目だけ（HRLHLHPDF90B）：値を受け取らない他の項目には `DAT003` |
| `FUNCTION LENGTH(X)` | X は使われたとみなした | `LENGTH OF X` と同じく長さだけを使う（HRLHLHPDF70O）：X の値がほかで使われなければ `DAT001`、この関数だけでは `DAT003` は出ない |
| Micro Focus：`SPECIAL-NAMES` の `CURSOR IS` の項目で、プログラムのどの `ACCEPT` も `ACCEPT X` のように画面を使わない場合 | 指摘なし | 項目が値を得れば `DAT001`：この項目を使うのは画面からの `ACCEPT` だけ（HRLHLHPDF801） |
| Micro Focus：画面からの `ACCEPT` で `UPDATE`、`SECURE`、`NO-ECHO` がないものの項目（`ACCEPT X AT 0101` など） | ほかで使われなければ `DAT001` | 指摘なし：この文は項目の内容を表示する。その前に、値のない X を使う別の文（`ADD 1 TO X` など）があれば、その文に `DAT002`（[例](#減る指摘画面からの-accept)） |
| RM/COBOL：`CALL` の `GIVING` の後の項目 | ほかで使われなければ `DAT001` | 指摘なし：プログラムが項目をその値とともに受け取る |
| Micro Focus：`CALL 'SUB' USING A RETURNING A` で、SUB の見出しに `RETURNING` がなく、SUB がパラメーターを使う場合 | 指摘のない版と、`DAT002` の版がある | `CALL` の前に A に値がなければ `DAT002` |
| `ACCEPT A FROM B`（B は項目） | `B is given a value, but it is never used`（`DAT001`）で、正しくない | 指摘なし。ほかで B に値がなければ `B is used, but never given a value`（`DAT003`）。ただし GnuCOBOL は初期値がある |
| `DISPLAY A UPON B`（B は項目、ACUCOBOL-GT のハンドルも含む） | 指摘なし | `ACCEPT` と同じく `DAT003` |
| 画面の `ACCEPT` の `ACCEPT ... ON EXCEPTION M` | ほかで M に値がなければ `DAT003` | 指摘なし。後で M を使わなければ `DAT001` |
| `JSON PARSE D INTO G SUPPRESS X OF G` | G の残りが使われていれば X に `DAT001` | 指摘なし |
| `DISPLAY` または `ACCEPT` ... `PIC` ... `DEPENDING ON N`（GnuCOBOL） | 名前を探さない：N を使わないので `MOVE` で N に `DAT001`。未定義の N は示さない | N は使用され値も与えられたものとする：`DAT001` なし。N を記述していなければ `check` が未定義と示す |
| `DISPLAY` または `ACCEPT` ... `PIC` ... `LOCALE SIZE IS N`（GnuCOBOL、ILE、Hitachi、ISO 2002 以降） | N を使わないので `MOVE` で N に `DAT001`。ほかで値なく N を読めば `DAT003`（ILE、Hitachi、ISO 2002 以降。GnuCOBOL にはない）。未定義の N は示さない | N は使用され値も与えられたものとする：`DAT001` なし、ほかで N を読んでも `DAT003` なし。N を記述していなければ `check` が未定義と示す |
| `ENTER "f" OF B USING A`（B は項目） | ほかで B を使わなければ `DAT001`（書き込みが B に値を与える） | ほかで B に値を与えず読みもしなければ指摘なし。B を読んで値がなければ `DAT003`（GnuCOBOL を除く）。前の `MOVE` は、B を読むものがなければ `DAT001` のまま |
| `EXHIBIT A UPON B`、`REPLY A UPON B`（Hitachi）、`CALL "S" OF B`（Tandem）、`GENERATE N`、`CALL N "S"` または `ENTRY N "E1"`（呼び出し規約で `SPECIAL-NAMES` にない）、名前が項目のもの | 指摘なし：グラフは `any` で、使用かつ値ありと数える | 項目に値が与えられて読まれなければ `DAT001`、読まれて値がなければ `DAT003`（GnuCOBOL を除く） |
| `CALL ... BY VALUE LENGTH OF (A)` | ほかで A に値がなければ `DAT003` | `LENGTH OF A` と同じく指摘なし |
| `PERFORM Q-S (A N + 1)`、`PERFORM Q-S (FUNCTION UPPER-CASE(N))`、`ENTER ... USING FUNCTION UPPER-CASE(N)`：式または関数の中の N は読み取りとして扱う | 指摘なし：`any` を使用かつ値ありと数える | N に値がなければ、ほかの読み取りと同じく `DAT003`。単独の項目 A は変わらない |
| `WAIT`、`RETRY`、`CATCH`、`CREATE`、`RESET`、同期項目の `OPEN`、`RECEIVE ... BEFORE TIME` とほかの新しいアクセス | 指摘なし：`any` を使用かつ値ありと数える | 新しい書き込みが読まれなければ `DAT001`、新しい読み取りに値がなければ `DAT003` |
| `WAIT FOR N`（N をスレッドまたはイベントポインタとして読む） | 名前を照合しない：`check` は N に何も言わない | N はデータ項目：記述がなければ `N is not defined` |
| Micro Focus：修飾名か添字付きのスレッドポインター・イベントポインターの `WAIT`（`WAIT T OF G`、`WAIT TT(1)`） | 構文解析できず、プログラムは拒否された | 構文解析でき、`run`、`compile`、`java` は未対応として拒否する（`not supported: WAIT T OF G`） |
| `DISPLAY` ... `CURSOR`・`PROMPT`・`BEFORE TIME`・`TIME-OUT`・`FIRST FIELD` の M、`START` ... `STARTING`・`ROLLING`・`TERMINAL` の M、`ACCEPT` の `FROM` 形式（`ENVIRONMENT`、`ESCAPE KEY`、`STANDARD OBJECT`）の後の `ON EXCEPTION M` | M が値を得ないとき M に `DAT003` | 何も知らせない（`any`） |
| `START ... INDICATORS ARE B`（ILE） | B に値がなければ `DAT003` | 指摘なし（`any`） |
| `INVOKE ... ON EXCEPTION N`（Fujitsu、IBM）とスレッドの `START ... ON EXCEPTION N`（Micro Focus） | その前に句がなければ N に値がなければ `DAT003`。その前に `RETURNING` か `GIVING`（`INVOKE`）、または `RETURNING`、`IDENTIFIED`、`STATUS`（`START`）があれば、後で N を読まなければ `DAT001` | 指摘なし（`any`） |
| `OCCURS DEPENDING ON` の表の件数が、同じレコードのある項目への書き込みと別の項目の読み取りの間で変わる場合（[下の例](#減る指摘レコードで件数が項目を動かすとき)） | 書いた項目に `DAT001`、読む項目に `DAT003`。実行するとある項目のバイトが別の項目に現れるにもかかわらず | 指摘なし：書き込みから読み取りまでの経路で変わる件数は、ある項目のバイトを別の項目の位置に置くことがあります（SC27-8713-03 206 ページ、HRLHLHPDF40F） |

- Micro Focus：プログラム、メソッド、節、利用者関数が受け取る項目の隣の項目：指摘は残り、後に[語句](#指摘に付く語句プログラムに渡した記憶域)が付きます。
- このような `CALL` の `RETURNING` の後の項目が値を得るのは、プログラムの終了時です（HRLHLHPDF804）。
- ストアドプロシージャの引数（`CALL P(:A)` の `:A` など）は読まれることも書かれることもあるので、指摘はありません。
- INVOKE がどのメソッドを指すかは見ないので、メソッドが A を読むだけのとき（"size" など）も `DAT003` は出ません。
- 根拠：Pro\*COBOL Programmer's Guide 10.2 の 6-3 ～ 6-9、6-16、9-22、HRLHLHDPF602、HRLHLHPDF801、HRLHLHEXAM04、HRLHLHCLANU045F001、Enterprise Developer 11.0 の GUID-DC9A6B61 と GUID-C5989ABA、RM/COBOL Language Reference 12 の p. 283、Server Express 4.0 SP2 の clintr0k、Db2 12 for z/OS SQL Reference SC27-8859-02 の p. 1985、Enterprise Developer 11.0 の ELF1742952514882。

## 新しい指摘：CALL に同じ項目が 2 回ある場合

```cobol
       identification division.
       program-id. pays.
       data division.
       working-storage section.
       01 amount  pic s9(9) comp-5.
       procedure division.
       main-paragraph.
           call "sub" using amount returning amount
           display amount
           stop run.
       end program pays.
       identification division.
       program-id. sub.
       data division.
       linkage section.
       01 p  pic s9(9) comp-5.
       procedure division using p.
       main-paragraph.
           display p
           move 3 to return-code
           goback.
       end program sub.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `amount` | `AMOUNT is used by SUB, but it is not given a value before that` | 指摘のない版と、同じ指摘の版がある |

`sub` が `amount` を表示する時点では、まだ値がありません。3 が入るのは `sub` の終了時です。`CALL` の前に `amount` に値を与えてください。

## 新しい指摘：Pro\*COBOL

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 amount  pic 9(4).
       01 result  pic 9(4).
       01 total   pic 9(4).
       procedure division.
       main-paragraph.
           exec sql call p1(:amount + 1) end-exec
           exec sql execute
               begin :result := 1; end;
           end-exec
           move 1 to total
           display total
           stop run.
```

| 項目 | `cobaltite check --dialect MF --sql oracle` | 古い版 |
| --- | --- | --- |
| `amount` | `AMOUNT is used, but never given a value` | 指摘なし |
| `result` | `RESULT is given a value, but it is never used` | 指摘なし |

文の前で `amount` に値を与えてください。`result` は文の後で使うか、取り除いてください。意図どおりなら、その行で規則を無効にします（[lint](lint.md)）。

## なくなった指摘：Pro\*COBOL

```cobol
       identification division.
       program-id. prep.
       data division.
       working-storage section.
       01 result  pic 9(4).
       procedure division.
       main-paragraph.
           exec sql
               prepare s1 from 'begin :x := 5; end;'
           end-exec
           exec sql execute s1 using :result end-exec
           display result
           stop run.
```

古い版：`RESULT is used, but never given a value`。`cobaltite check --dialect MF --sql oracle` は `result` について指摘しません：ブロックが値を与えます。

## なくなった指摘：Micro Focus

```cobol
       identification division.
       program-id. inv.
       environment division.
       object section.
       class-control.
           chararray is class "chararry".
       data division.
       working-storage section.
       01 obj    object reference.
       01 result pic 9(9) comp-5.
       procedure division.
           invoke chararray "new" returning obj
           move 1 to result
           invoke obj "size" returning result
           stop run.
```

古い版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect MF` は `result` について指摘しません。

## なくなった指摘：RM/COBOL

```cobol
       identification division.
       program-id. giv.
       data division.
       working-storage section.
       01 result pic s9(4) binary.
       procedure division.
       main-paragraph.
           move 1 to result.
           call "sub" giving result.
           stop run.
```

古い版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect RM` は `result` について指摘しません。

## 新しい指摘：Micro Focus

```cobol
       identification division.
       program-id. nat.
       data division.
       working-storage section.
       01 g.
          05 t occurs 3.
             10 e pic 9 occurs 2.
             10 f pic 9.
       procedure division.
           move 3 to t(1)::e(2)
           display f(1)
           stop run.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `f` | `F is used, but never given a value` | 指摘なし |
| `e` | `E is given a value, but it is never used` | 同じ |

```cobol
       class-id. acct.
       working-storage section.
       01 total  pic 9(4).
       method-id. add-one.
       procedure division.
           move 2 to self::total.
       end method.
       property-id. pr binary-long.
       local-storage section.
       01 rate   pic 9(4).
       01 seen   pic 9(4).
       getter.
           move 1 to seen
           display rate.
       end property.
       end class.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `seen` | `SEEN is given a value, but it is never used` | 指摘なし |
| `rate` | `RATE is used, but never given a value` | 指摘なし |

`cobaltite lint --dialect MF` は、`self::total` が名指す `total` に `DAT010` を出しません。古い版は `data item TOTAL is never referenced` と言います。

## 新しい指摘：CURSOR IS の項目

```cobol
       identification division.
       program-id. asks.
       environment division.
       configuration section.
       special-names.
           cursor is cur.
       data division.
       working-storage section.
       01 cur     pic 9(4).
       01 answer  pic x(10).
       procedure division.
       main-paragraph.
           move 101 to cur
           accept answer
           display answer
           stop run.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `cur` | `CUR is given a value, but it is never used` | 指摘なし |

`accept answer` は画面からの入力ではないので、カーソルは `cur` の位置に移りません。画面を使うつもりなら `accept answer at 0101` と書けば、指摘は消えます。そうでなければ `cur` とその句を取り除きます。画面名、`AT`、`FROM CRT`、`WITH`、`MODE IS BLOCK`、`EXCEPTION` 句のどれかがある `ACCEPT` は画面からの入力です。プログラムに `CONSOLE IS CRT` がある場合も同じです。

## 減る指摘：画面からの ACCEPT

```cobol
       identification division.
       program-id. enters.
       data division.
       working-storage section.
       01 city    pic x(10).
       01 street  pic x(10).
       procedure division.
       main-paragraph.
           move "Tokyo" to city
           accept city at 0101
           move "Ginza" to street
           call "form" using street
           stop run.
       end program enters.
       identification division.
       program-id. form.
       data division.
       linkage section.
       01 field   pic x(10).
       procedure division using field.
       main-paragraph.
           accept field at 0201
           goback.
       end program form.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `city` | 指摘なし | `CITY is given a value, but it is never used` |
| `street` | 指摘なし | `STREET is given a value, but it is never used` |

- **何かを入力する前に、欄には "Tokyo" が表示されます。**`form` では "Ginza" です。既定では、欄は "before any data entry is allowed" の時点で表示されます（HRLHLHPDF801、Server Express 4.0 SP2 の uiadcf）。そのため、画面からの `ACCEPT` が表示するだけの値も使われたものとします。入力した後ほかで使われない項目にも、指摘はありません。
- **値のない項目でも、`ACCEPT` に新しい指摘は出ません。**`UPDATE` があれば、これまでどおり `DAT003` です。
- **`SECURE` か `NO-ECHO` があり `UPDATE` がないときは以前と同じです**：空白だけが表示されます（HRLHLHPDF50Q）。そのため `accept city at 0101 with secure` と書くと、`city` の `DAT001` は残ります。
- **指令 `MS` があり `UPDATE` がないときは以前と同じです**：欄は空白で始まります（HRLHLHDMSO01U909）。[画面からの入力ではない](#新しい指摘cursor-is-の項目) `ACCEPT`（`accept city` など）も以前と同じです。
- ADISCTRL で `ACCEPT` の前の表示を止めている場合、値は表示されませんが、やはり指摘はありません。Cobaltite はこのファイルを読みません。

## 違う指摘：INVOKE ... AS の項目

```cobol
       identification division.
       program-id. sends.
       data division.
       working-storage section.
       01 c        object reference.
       01 new-text pic x(8) value "NEWP".
       01 shown    pic x(8).
       01 early    pic x(8).
       01 prog     pic x(8).
       procedure division.
           invoke shown as c "setValue" using new-text
           display shown
           display early
           invoke early as c "setValue" using new-text
           move "OLDP" to prog
           invoke prog as c "setValue" using new-text
           call prog using shown
           stop run.
       end program sends.
       identification division.
       program-id. oldp.
       procedure division.
           goback.
       end program oldp.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `shown` | 指摘なし | `SHOWN is used, but never given a value` |
| `early` | `EARLY is used before it is given a value` | `EARLY is used, but never given a value` |
| `prog` | `the programs which prog names are not all known: PROG is set by INVOKE; it can name OLDP` | `OLDP has only 0 parameters, but gets 1 argument` |

"setValue" は項目に値を与えます。そのため `shown` には値があり、`early` は表示が早すぎ、`call prog` は `oldp` 以外のプログラムを呼ぶことがあります。`early` には `display` の前に値を与えてください。`prog` が指しうるどのプログラムもその引数を受け取るなら、`prog` を変える必要はありません。

## 指摘に付く語句：プログラムに渡した記憶域

**Micro Focus では、`DAT001`、`DAT002`、`DAT003` の終わりに `, unless it is reached through A, which T gets` が付くことがあります。** プログラムは、`p(1:n)` のように、受け取った項目の隣のバイトを使えます（HRLHLHEXAM04）。`check` はどのバイトかを追わないので、指摘が当たらないことがあると伝えます。

```cobol
       identification division.
       program-id. gives.
       data division.
       working-storage section.
       01 rec.
          05 first-byte  pic x.
          05 rest        pic x(7).
       01 n  pic 9(4) comp-5 value 8.
       procedure division.
       main-paragraph.
           move "a" to first-byte
           move "bcdefgh" to rest
           call "shows" using first-byte n
           stop run.
       end program gives.
       identification division.
       program-id. shows.
       data division.
       linkage section.
       01 p  pic x.
       01 n  pic 9(4) comp-5.
       procedure division using p n.
       main-paragraph.
           display p(1:n)
           goback.
       end program shows.
```

| 項目 | `cobaltite check --dialect MF` | 古い版 |
| --- | --- | --- |
| `rest` | `REST is given a value, but it is never used, unless it is reached through FIRST-BYTE, which SHOWS gets` | `REST is given a value, but it is never used` |

`shows` は `rest` も表示するので、値は使われており、この指摘は無視できます。指摘をなくすには、レコード全体を渡します：`call "shows" using rec n`。

- **語句が付くのは、項目を越えることのあるものがファイルの中にある場合だけです：** 連絡節の項目の `p(1:n)` のような部分参照、ファイルの中にないプログラム、別のプログラムに含まれていてその `CALL` からは指定できないプログラム、名前の分からないプログラムの `CALL`、`INVOKE`、利用者関数です。`shows` が `display p n` なら、指摘に語句は付きません。アプリケーションのファイルをすべて一緒に `check` に渡してください。
- **項目を受け取るもの：** `T`（プログラム、節、関数）、`T or U`、`the called program`（呼ばれるプログラム）、`the method "go"`（メソッド）、`the invoked method`（呼び出されるメソッド）。`ADDRESS OF A` では、語句は `, unless it is reached through the address of A` です。`IF ADDRESS OF A = P` のように比較するだけのアドレスには語句は付きません。`INVOKE A AS C "go"` では、メソッドが A を受け取ります。
- **道が 3 つ以上あれば、** 最初の 2 つと `, or in another way` です。
- **値渡しと内容渡しの引数** は写しなので、語句は付きません。
- **`DAT010`**（どの文も名指さない項目）にも付きません。プログラムがどこに届いても正しいからです。
- コード、位置、重大度は変わらないので、ソースの抑制コメントはそのまま有効です。文面全体を比べるスクリプトは、この語句を考えに入れてください。

## 減る指摘：レコードで件数が項目を動かすとき

**件数の変化により、レコードのある項目に書いた内容が別の項目に現れる場合、`check` と `lint` は指摘しません。**

```cobol
       identification division.
       program-id. moves.
       data division.
       working-storage section.
       01 n    pic 9 value 3.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n.
          05 tail pic xx.
       procedure division.
       main-paragraph.
           move 4 to n
           move "3" to t(3)
           move 2 to n
           display tail
           stop run.
```

| 項目 | `cobaltite check --dialect IBM` | 以前のバージョン |
| --- | --- | --- |
| `t` | 指摘なし | `T is given a value, but it is never used` |
| `tail` | 指摘なし | `TAIL is used, but never given a value` |

`n` が 4 のとき、`move "3" to t(3)` は `g` の 3 バイト目に書きます。`move 2 to n` の後は表が短くなり、`tail` はそこから始まるので、3、4 バイト目を表示します。書き込みから読み取りまでの経路で変わる件数は、ある項目のバイトを別の項目の位置に置くことがあります（SC27-8713-03 206 ページ、ODOSLIDE は HRLHLHPDF40F）。
