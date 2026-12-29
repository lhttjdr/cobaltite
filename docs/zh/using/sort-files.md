# 程序在对文件的 `SORT` 或 `MERGE` 处停止

`check` 或运行报告 `SORT and MERGE of a file cannot be in …` 或 `MERGE names the file … twice`，或者 `USING`、`GIVING` 的文件出错后程序的走向与旧版 Cobaltite 不同时，应了解的内容。

相关：[`check` 的消息](json.md) · [带 `OCCURS DEPENDING ON` 的组项](occurs-count.md) · [全部文档](../README.md)

**对文件的 `SORT` 或 `MERGE` 不能写在声明部分，也不能写在 `INPUT PROCEDURE` 或 `OUTPUT PROCEDURE` 中。`USING` 或 `GIVING` 的文件出错时，执行该文件的 `USE` 过程。** 旧版 Cobaltite 会执行这样的 `SORT`；出错时即使有 `USE` 过程，也会结束运行。

## 哪些程序受影响

方言：`MF`、`IBM`、`RM` 和 `ISO:1985`。对 `GC` 只有一处变化：在 `SORT` 之后对已关闭的文件执行 `READ` 时，按打开方式指定的 `USE` 过程取 `SORT` 打开该文件时的方式，与 cobc 3.2 相同（实测）。对表的 `SORT` 可以写在上述所有位置。

| 程序中的写法 | 旧版 | 现在 |
| --- | --- | --- |
| 声明部分中对文件的 `SORT` 或 `MERGE` | 执行 | 被 `check`、`run`、`compile` 和 `java` 拒绝 |
| 同上，在 `INPUT PROCEDURE` 或 `OUTPUT PROCEDURE` 中 | 执行 | 被这四个命令拒绝 |
| 同上，在这种过程所 `PERFORM` 的段落中 | 执行 | 运行在该处结束：`the SORT or MERGE of … is executed in a procedure of that of …, where there can be none` |
| 同上，在用 `GO TO` 或 `GOBACK` 离开这种过程之后（见下文） | 执行 | 运行在该处以同样的消息结束 |
| `MERGE` 中同一文件名出现两次 | 执行 | 被这四个命令拒绝 |
| `USING` 或 `GIVING` 的文件出错，且有 `USE` 过程 | 运行以 `… for SORT failed with the status …` 结束 | 执行 `USE` 过程 |
| 同上，没有 `USE` 过程 | 运行结束 | 与以前相同 |

- 对 `MF`，`USE` 过程执行到末尾后 `SORT` 继续进行；如何继续、`SORT-RETURN` 中的 16 怎样结束它、运行在哪里停止，见[文件](files.md)。
- 对其他方言，此时运行结束：`not supported: SORT and MERGE after the USE procedure for … came to its end, …`。对 `IBM`，如果过程把 16 放入 `SORT-RETURN`，则结束的是 `SORT`，接着执行其后的语句。
- 这种过程所调用的程序中的 `SORT` 会被执行，不会被拒绝：这是已知的限制。

依据是手册：Micro Focus 关于 `SORT` 和 `MERGE`（HRLHLHPDFC04、HRLHLHPDFA01）以及 `SORT-RETURN`（HRLHLHCLANU020）的页面，Enterprise COBOL 6.4 Language Reference 第 396 页和第 447 至 453 页，RM/COBOL 12 Language Reference 第 346 页和第 410 页。X3.23-1985 的规则相同。

## 示例

第二个 `SORT` 写在第一个的 `OUTPUT PROCEDURE` 中：

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select a assign to "a.dat".
           select b assign to "b.dat".
           select s1 assign to "s1.tmp".
           select s2 assign to "s2.tmp".
       data division.
       file section.
       fd a.
       01 ar            pic 9(2).
       fd b.
       01 br            pic 9(2).
       sd s1.
       01 r1            pic 9(2).
       sd s2.
       01 r2            pic 9(2).
       procedure division.
       main-section section.
       main-paragraph.
           open output a.
           move 3 to ar.
           write ar.
           move 1 to ar.
           write ar.
           close a.
           sort s1 ascending key r1 using a output procedure show-all.
           stop run.
       show-all section.
       show-paragraph.
           sort s2 descending key r2 using a giving b.
           return s1 at end stop run end-return.
           display r1.
           return s1 at end stop run end-return.
           display r1.
```

`check`、`run`、`compile` 和 `java` 报告 `SORT and MERGE of a file cannot be in a procedure of a SORT or MERGE`。

## 用 `GO TO` 或 `GOBACK` 离开的过程

只有最后一个过程执行到末尾，`SORT` 才结束。如果用 `GO TO` 离开过程，程序仍处于该过程之中，这时对另一个文件的 `SORT` 或 `MERGE` 会使运行结束。在过程中执行 `GOBACK` 或 `EXIT PROGRAM`，而下一次 `CALL` 该程序时又对另一个文件排序，也是如此。

把示例中的第二个 `SORT` 去掉，并改用这个过程：

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to after-sort end-return.
           display r1.
           go to show-paragraph.
       after-section section.
       after-sort.
           sort s2 descending key r2 using a giving b.
           display "sorted".
           stop run.
```

| 旧版 | 现在 |
| --- | --- |
| `01`、`03`、`sorted` | `01`、`03`，然后运行结束：`the SORT or MERGE of S2 is executed in a procedure of that of S1, where there can be none` |

让过程执行到末尾，把后续内容写在第一个 `SORT` 之后。这里把 `sort s2 …` 一行放到 `sort s1 …` 一行之后，过程写成：

```cobol
       show-all section.
       show-paragraph.
           return s1 at end go to show-end end-return.
           display r1.
           go to show-paragraph.
       show-end.
           exit.
```

- 在被调用的程序中，把 `GOBACK` 写在 `SORT` 之后，不要写在它的过程中。
- 对 Micro Focus，在过程中执行 `move 16 to sort-return` 也会结束 `SORT`，时间是下一次 `RETURN` 或 `RELEASE`。

## 怎么办

- 把第二个 `SORT` 写在第一个之前或之后。示例中把它那一行移到 `sort s1` 之前，程序就显示 `01` 和 `03`。
- 如果它需要该过程返回的记录，就在过程中把记录写入一个文件，在第一个 `SORT` 之后再对该文件排序。
- 在 `MERGE` 中，每个文件只写一次。要覆盖正在读取的文件，请在 `GIVING` 后写另一个文件，之后再改名。
- 在 `USING` 或 `GIVING` 的文件的 `USE` 过程中，用 `stop run` 结束程序；对 `MF` 和 `IBM` 也可以用 `move 16 to sort-return` 结束 `SORT`。对 `MF` 的 `MERGE` 只能用 `stop run`。`RM` 和 `ISO:1985` 没有 `SORT-RETURN`。
