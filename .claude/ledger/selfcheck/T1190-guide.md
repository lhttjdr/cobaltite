# T1190: text for the guide, in the commit of the code

Each program below was run in MF, IBM and GnuCOBOL: selfcheck/T1190-logs/design-remedy.log. A test runs them and compares the message.

## docs/using/input/sqlca.md, the line "`JUSTIFIED` has no effect" (en 196, zh and ja 198)

en: - An item with `JUSTIFIED` is a host variable from release 12.1 on (release notes of 12.1, bug 9266470). The text is at the left, with blanks behind it: no page tells its place for such an item, it is inferred from 4-4 and 4-24. Up to 11.2 Pro\*COBOL refuses the item with PCB-00214, and so does Cobaltite with `--sql oracle:8.0.5` to `oracle:11.2`: [what to do](#justified-host-variables), which also puts the text at the right.

zh: - 从 12.1 版起，带 `JUSTIFIED` 的数据项可以作宿主变量（12.1 发行说明，bug 9266470）。文本靠左存放，后面补空格：没有手册说明这种数据项里文本的位置，这是从 4-4 和 4-24 推断的。11.2 及更早的 Pro\*COBOL 以 PCB-00214 拒绝它，Cobaltite 用 `--sql oracle:8.0.5` 至 `oracle:11.2` 时也拒绝：[处理办法](#justified-host-variables)，用同样的办法也能让文本靠右。

ja: - `JUSTIFIED` の付いた項目は、リリース 12.1 からホスト変数にできます（12.1 のリリースノート、バグ 9266470）。テキストは左に置かれ、後ろは空白です。この種の項目での位置を述べたページはなく、4-4 と 4-24 からの推論です。11.2 までの Pro\*COBOL は PCB-00214 で拒否し、Cobaltite も `--sql oracle:8.0.5` ～ `oracle:11.2` では拒否します：[対処](#justified-host-variables)。右に寄せる方法も同じです。

## A new part of the same page, before "Programs whose numbers and texts change"

### en

<a id="justified-host-variables"></a>

### Host variables with JUSTIFIED

**With `--sql oracle:8.0.5` to `oracle:11.2`, or that version of `pro-cobol` in the project, a program whose SQL uses an item with `JUSTIFIED` stops before it runs.** It ran before. Without a version, with 1.8, and from 12.1 on, nothing changes. If the program is precompiled with 12.1 or later, give that version: `--sql oracle:12.1`. An item in a group counts too, if the SQL names the group.

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)
```

**The SQL reads the item** (`VALUES`, `WHERE`, `USING`, `PREPARE FROM`): move it to an item without the clause first. The statement gets the same characters as before, and an indicator stays as it is.

```cobol
       01 A-SQL PIC X(5).
...
           MOVE A TO A-SQL.
           EXEC SQL INSERT INTO EMP VALUES (:A-SQL) END-EXEC.
```

**The SQL fills the item** (`INTO` of `SELECT` and `FETCH`): take the text with its length, and move it back.

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
       01 A-IND PIC S9(4) COMP.
...
           EXEC SQL SELECT ENAME INTO :A-SQL:A-IND FROM EMP
           END-EXEC.
           IF SQLCODE = 0
               MOVE SPACES TO A
               IF A-IND NOT < 0 AND A-SQL-LEN > 0
                   MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
               END-IF
           END-IF.
```

- `A` has `   AB` for "AB", and spaces for an empty text and for NULL. Without a row it keeps what it had.
- Leave none of the tests out: without them the `MOVE` stops the program at a NULL, an empty text or without a row, or moves the text of the row before.
- `MOVE A-SQL TO A` of a plain `PIC X(5)` is no help: it moves the blanks too, and the text stays at the left.

**A PL/SQL block or `CALL`** needs the length before it starts (11.2, 6-1). Put this in front, and the same `IF` behind it:

```cobol
           MOVE A TO A-SQL-ARR.
           MOVE 5 TO A-SQL-LEN.
           MOVE 0 TO A-IND.
```

- **A host table:** give it a table without the clause, and one of indicators, and do the same for each element, after a `SELECT` up to `SQLERRD(3)`.
- **A group:** describe a second group with such an item in the place of `A`, use it in the SQL, and move item by item.
- **`CONNECT`:** give the text without the blanks in front, in an item with `VARYING`.

### zh

<a id="justified-host-variables"></a>

### 带 JUSTIFIED 的宿主变量

**使用 `--sql oracle:8.0.5` 至 `oracle:11.2`，或在项目里把 `pro-cobol` 设为这些版本时，如果 SQL 用到带 `JUSTIFIED` 的数据项，程序在运行前停止。** 以前可以运行。不写版本、版本为 1.8，或版本为 12.1 及以后时，没有变化。如果程序实际用 12.1 或更新的版本预编译，请写明该版本：`--sql oracle:12.1`。SQL 使用整个组时，组里的数据项同样算在内。

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)
```

**SQL 读取该数据项**（`VALUES`、`WHERE`、`USING`、`PREPARE FROM`）：先把它移到不带该子句的数据项。语句得到的字符与以前相同，指示变量不变。

```cobol
       01 A-SQL PIC X(5).
...
           MOVE A TO A-SQL.
           EXEC SQL INSERT INTO EMP VALUES (:A-SQL) END-EXEC.
```

**SQL 写入该数据项**（`SELECT` 和 `FETCH` 的 `INTO`）：连同长度一起取回文本，再移回去。

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
       01 A-IND PIC S9(4) COMP.
...
           EXEC SQL SELECT ENAME INTO :A-SQL:A-IND FROM EMP
           END-EXEC.
           IF SQLCODE = 0
               MOVE SPACES TO A
               IF A-IND NOT < 0 AND A-SQL-LEN > 0
                   MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
               END-IF
           END-IF.
```

- 文本为 "AB" 时，`A` 为 `   AB`；空文本和 NULL 时为空格；没有行时保持原值。
- 这些判断一个也不能省：省掉后，遇到 NULL、空文本或没有行时，`MOVE` 会使程序停止，或者移动上一行的文本。
- 用普通的 `PIC X(5)` 再 `MOVE A-SQL TO A` 没有用：空格也会一起移动，文本仍然靠左。

**PL/SQL 块或 `CALL`** 在开始之前就需要长度（11.2，6-1）。在它前面加上下面几行，后面用同样的 `IF`：

```cobol
           MOVE A TO A-SQL-ARR.
           MOVE 5 TO A-SQL-LEN.
           MOVE 0 TO A-IND.
```

- **宿主表：** 另设一个不带该子句的表和一个指示变量表，对每个元素做同样的处理；`SELECT` 之后处理到 `SQLERRD(3)` 为止。
- **组：** 再描述一个组，在 `A` 的位置放这样的数据项，在 SQL 中使用它，然后逐项移动。
- **`CONNECT`：** 用带 `VARYING` 的数据项给出去掉前面空格的文本。

### ja

<a id="justified-host-variables"></a>

### JUSTIFIED の付いたホスト変数

**`--sql oracle:8.0.5` ～ `oracle:11.2`、またはプロジェクトの `pro-cobol` でその版を指定した場合、SQL が `JUSTIFIED` の付いた項目を使うプログラムは実行前に止まります。** 以前は動いていました。版を指定しない場合、1.8 の場合、12.1 以降の場合は変わりません。実際に 12.1 以降でプリコンパイルしているなら、その版を指定してください：`--sql oracle:12.1`。SQL が集団項目を使うときは、その中の項目も対象です。

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)
```

**SQL が項目を読む場合**（`VALUES`、`WHERE`、`USING`、`PREPARE FROM`）：先に、この句のない項目に転記します。文に渡る文字は以前と同じで、標識変数もそのままです。

```cobol
       01 A-SQL PIC X(5).
...
           MOVE A TO A-SQL.
           EXEC SQL INSERT INTO EMP VALUES (:A-SQL) END-EXEC.
```

**SQL が項目に入れる場合**（`SELECT` と `FETCH` の `INTO`）：長さと一緒にテキストを受け取り、転記します。

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
       01 A-IND PIC S9(4) COMP.
...
           EXEC SQL SELECT ENAME INTO :A-SQL:A-IND FROM EMP
           END-EXEC.
           IF SQLCODE = 0
               MOVE SPACES TO A
               IF A-IND NOT < 0 AND A-SQL-LEN > 0
                   MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
               END-IF
           END-IF.
```

- "AB" なら `A` は `   AB`、空のテキストと NULL なら空白になります。行がなければ元の値のままです。
- どの判定も省かないでください。省くと、NULL、空のテキスト、行がない場合に `MOVE` でプログラムが止まるか、前の行のテキストが転記されます。
- ふつうの `PIC X(5)` で受けて `MOVE A-SQL TO A` としても効果はありません。空白も転記され、テキストは左のままです。

**PL/SQL ブロックと `CALL`** は、始まる前に長さが必要です（11.2、6-1）。前に次の行を置き、後ろに同じ `IF` を置きます：

```cobol
           MOVE A TO A-SQL-ARR.
           MOVE 5 TO A-SQL-LEN.
           MOVE 0 TO A-IND.
```

- **ホスト表：** この句のない表と標識変数の表を用意し、要素ごとに同じことをします。`SELECT` の後は `SQLERRD(3)` までです。
- **集団項目：** `A` の位置にこの句のない項目を置いた集団をもう一つ記述し、SQL ではそれを使い、項目ごとに転記します。
- **`CONNECT`：** 前の空白を除いたテキストを、`VARYING` の付いた項目で渡します。

## The row "gets a text into a `JUSTIFIED` item" of the table (en 219, zh and ja 221)

What to do, en: "[Take the text with its length](#justified-host-variables)"; zh: "[连同长度取回文本](#justified-host-variables)"; ja: "[長さと一緒に受け取る](#justified-host-variables)".

## docs/using/other-results.md, the table of programs which change, behind the other rows of Pro\*COBOL

en: | Pro\*COBOL 8.0.5 to 11.2 (`--sql oracle:8.0.5` to `oracle:11.2`): [a host variable with `JUSTIFIED`](input/sqlca.md#justified-host-variables) | Ran, with the text at the left | Refused before the run (PCB-00214) | Use an item without the clause in the SQL and move the text, or give the version of the precompiler, 12.1 or later |

zh: | Pro\*COBOL 8.0.5 至 11.2（`--sql oracle:8.0.5` 至 `oracle:11.2`）：[带 `JUSTIFIED` 的宿主变量](input/sqlca.md#justified-host-variables) | 可以运行，文本靠左 | 运行前拒绝（PCB-00214） | 在 SQL 中使用不带该子句的数据项，再移动文本；或写明预编译器的版本（12.1 或更新） |

ja: | Pro\*COBOL 8.0.5 ～ 11.2（`--sql oracle:8.0.5` ～ `oracle:11.2`）：[`JUSTIFIED` の付いたホスト変数](input/sqlca.md#justified-host-variables) | 動いた。テキストは左 | 実行前に拒否（PCB-00214） | SQL ではこの句のない項目を使ってテキストを転記する。または、プリコンパイラの版（12.1 以降）を指定する |

## Others

- docs/evidence/sql.md, "Neighbours in the same chapter": PCB-00214 with its releases, the books of 10.1 and 11.1 without it, bug 9266470, and Oracle7 Server Messages 7.3, chapter 4, without a message for 1.8 (https://docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch4a.htm).
- docs/dialects/compatibility/README.md (en, zh, ja), Pro\*COBOL: JUSTIFIED host variables: refused 8.0.5 to 11.2, taken from 12.1.
