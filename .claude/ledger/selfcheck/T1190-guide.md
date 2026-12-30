# T1190: text for the guide, in the commit of the code

## docs/using/input/sqlca.md, the line "`JUSTIFIED` has no effect" (196)

en: - An item with `JUSTIFIED` is a host variable from release 12.1 on (release notes of 12.1, bug 9266470). The text is at the left, with blanks behind it: no page tells its place for such an item, it is inferred from 4-4 and 4-24. Up to 11.2 Pro\*COBOL refuses the item with PCB-00214 (Database Error Messages 8.0.5 to 11.2), and so does Cobaltite with `--sql oracle:8.0.5` to `oracle:11.2`: [what to do](#justified-host-variables).

zh: - 从 12.1 版起，带 `JUSTIFIED` 的数据项可以作宿主变量（12.1 发行说明，bug 9266470）。文本靠左存放，后面补空格：没有手册说明这种数据项里文本的位置，这是从 4-4 和 4-24 推断的。11.2 及更早的 Pro\*COBOL 以 PCB-00214 拒绝它（Database Error Messages 8.0.5 至 11.2），Cobaltite 用 `--sql oracle:8.0.5` 至 `oracle:11.2` 时也拒绝：[处理办法](#justified-host-variables)。

ja: - `JUSTIFIED` の付いた項目は、リリース 12.1 からホスト変数にできる（12.1 のリリースノート、バグ 9266470）。文字列は左詰めで入り、後ろに空白が付く。この種の項目での位置を述べた資料はなく、4-4 と 4-24 からの推定である。11.2 までの Pro\*COBOL は PCB-00214 で拒否し（Database Error Messages 8.0.5 ～ 11.2）、Cobaltite も `--sql oracle:8.0.5` ～ `oracle:11.2` では拒否する：[対処](#justified-host-variables)。

## A new part of the same page, before "Programs whose numbers and texts change"

en:

<a id="justified-host-variables"></a>

### Host variables with JUSTIFIED

**With `--sql oracle:8.0.5` to `oracle:11.2`, or that `kind` of `pro-cobol` in the project, a program whose SQL uses an item with `JUSTIFIED` stops before it runs.** It ran before. Without a version, and from 12.1 on, nothing changes.

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item without the clause in the SQL statement, as A-SQL PIC X(5) VARYING, and MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
```

Let the SQL fill an item without the clause, and move the text:

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
...
           EXEC SQL SELECT ENAME INTO :A-SQL FROM EMP END-EXEC.
           MOVE A-SQL-ARR (1:A-SQL-LEN) TO A.
```

`A` has `   AB` then. A `MOVE` of a `PIC X(5)` moves its blanks too, and leaves the text at the left. If the program is precompiled with 12.1 or later, give that version instead: `--sql oracle:12.1`. An item in a group counts too, if the SQL names the group.

zh:

### 带 JUSTIFIED 的宿主变量

**使用 `--sql oracle:8.0.5` 至 `oracle:11.2`，或在项目里这样设置 `pro-cobol` 时，如果 SQL 用到带 `JUSTIFIED` 的数据项，程序在运行前停止。** 以前可以运行。不写版本，或版本为 12.1 及以后时，没有变化。（代码与消息同英文。）让 SQL 写入不带该子句的数据项，再移动文本；这样 `A` 为 `   AB`。`MOVE` 一个 `PIC X(5)` 会连空格一起移动，文本仍靠左。如果程序实际用 12.1 或更新的版本预编译，请改写版本：`--sql oracle:12.1`。SQL 使用整个组时，组里的数据项同样算在内。

ja:

### JUSTIFIED の付いたホスト変数

**`--sql oracle:8.0.5` ～ `oracle:11.2`、またはプロジェクトの `pro-cobol` でその版を指定した場合、SQL が `JUSTIFIED` の付いた項目を使うプログラムは実行前に止まる。** 以前は動いていた。版を指定しない場合と 12.1 以降では変わらない。（コードとメッセージは英語版と同じ。）この句のない項目に SQL で受け取り、文字列を転記する。`A` は `   AB` になる。`PIC X(5)` をそのまま `MOVE` すると空白も移るので、文字列は左詰めのままである。実際に 12.1 以降でプリコンパイルしているなら、その版を指定する：`--sql oracle:12.1`。SQL が集団項目を使うときは、その中の項目も対象になる。

## The row "gets a text into a `JUSTIFIED` item" of the table (219)

What to do, en: "[Move only the text](#justified-host-variables)"; zh: "[只移动文本](#justified-host-variables)"; ja: "[文字列だけを転記する](#justified-host-variables)". Today's remedy, a MOVE from an item without JUSTIFIED, leaves the text at the left when both have the same length.

## Others

- docs/evidence/sql.md, "Neighbours in the same chapter": PCB-00214 with its releases, bug 9266470, and Oracle7 Server Messages 7.3, chapter 4, without a message for 1.8 (https://docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch4a.htm).
- docs/dialects/compatibility/README.md (en, zh, ja), Pro\*COBOL: JUSTIFIED host variables: refused 8.0.5 to 11.2, taken from 12.1.
- A test runs the two programs and compares the message.
