# 没有最大次数的表：`OCCURS UNBOUNDED`

程序怎样使用运行时才知道大小的表，以及 Cobaltite 拒绝这种表时应改什么。

相关：[出现次数](occurs-count.md) · [各方言执行什么](../dialects/compatibility/execution.md) · [全部文档](../README.md)

**带 `OCCURS UNBOUNDED` 的表没有自己的存储区。它在 `LINKAGE SECTION` 中，存储区是参数的，或由 `SET ADDRESS OF` 给出。超出该存储区时运行结束。** `run`、`compile` 和 `java` 的行为相同。

## 哪些方言可以使用

| 方言 | 起始版本 | 依据 |
| --- | --- | --- |
| `MF` | Visual COBOL 和 Enterprise Developer 3.0 | HRLHLHPDF40F |
| `IBM` | Enterprise COBOL 5.1 | Enterprise COBOL 6.5 Language Reference，第 208–210 页 |
| `GC` 及其各标准 | 这里的所有版本 | cobc 3.2 实测 |

- `MF` 2.3 Update 2 及更早的版本、`ISO:1985` 和其他方言拒绝它：`which this dialect or release does not have`。

## 示例

用 `MF`、`IBM` 和 `GC` 都显示 `amounts 123` 和 `total 06`：

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9(4) value 3.
       01 needed        pic 9(4).
       01 at-table      pointer.
       linkage section.
       01 amounts.
          03 amount     pic 9 occurs 1 to unbounded depending on used.
       procedure division.
           compute needed = used * length of amount(1).
           allocate needed characters returning at-table.
           set address of amounts to at-table.
           move 1 to amount(1).
           move 2 to amount(2).
           move 3 to amount(3).
           display "amounts " amounts.
           call "adds" using used amounts.
           goback.
       end program shows.
       identification division.
       program-id. adds.
       data division.
       working-storage section.
       01 i             pic 9(4).
       01 total         pic 99 value 0.
       linkage section.
       01 how-many      pic 9(4).
       01 numbers.
          03 one-number pic 9 occurs 1 to unbounded
                        depending on how-many.
       procedure division using how-many numbers.
           perform varying i from 1 by 1 until i > how-many
             add one-number(i) to total
           end-perform.
           display "total " total.
           goback.
       end program adds.
```

- `ALLOCATE` 需要字节数：各次出现的字节数，加上记录中表前面内容的字节数。
- 次数超过存储区能容纳的数量时，运行结束。如果在 `DISPLAY` 之前执行 `move 9 to used`：`AMOUNTS goes up to byte 9, but there are only 3 bytes from the address of its record on`。
- 在 Java 中，`STRING` 等不一定会用到全部操作数的语句同样使运行结束，但文本不同。`WORKING-STORAGE SECTION` 中有 `01 shown pic x` 时，执行 `move 9 to used` 之后，`string amount(9) delimited by size into shown` 给出 `a record is used up to byte 9 of its storage, which has only 3 bytes`。处理方法相同：为存储区留出足够空间，或改正次数。

## 会被拒绝的写法，以及应写什么

此时什么都不执行。

| 消息 | 应写什么 |
| --- | --- |
| `has OCCURS UNBOUNDED, which only an item of the LINKAGE SECTION can have` | 把记录移到 `LINKAGE SECTION`，并像上面那样给它存储区；或写出最大次数：`occurs 1 to 1000 depending on used` |
| `cannot be passed BY CONTENT, as it has OCCURS UNBOUNDED` | 用 `BY REFERENCE` 传递 |
| `cannot be in ALLOCATE, as it has OCCURS UNBOUNDED` | 像上面那样使用 `ALLOCATE … CHARACTERS` 和 `SET ADDRESS OF` |
| `has OCCURS UNBOUNDED and the number of its occurrences in it`（`MF`、`GC`） | 语句（包括 `EXEC CICS` 和 `EXEC DLI` 的 `INTO`）改变了整个组项，而 `DEPENDING ON` 后面的项就在其中。先设置次数，再逐个设置各次出现；或把该项声明在记录之外 |
| `the index … of a table of more than 65535, with OLDINDEX` | 去掉 `OLDINDEX`，或写出最大次数 |

- 对 `IBM`，次数在组项之内时也可以改变整个组项：长度取决于语句开始时的次数（第 210 页）。
- 对 `MF`，没有页面说明它的长度，所以是 `URR069` 这一点（[手册没有说明的行为](../unspecified-behaviour.md)）。`--unspecified URR069=unguaranteed` 按语句开始前的次数决定长度，并给出警告。
- 尚不支持：另一个表中的这种表、对这种组项的 `INITIALIZE` 和 `XML PARSE`。在 Java 中还不支持：一个记录中有两个这种表、对这种表的 `SORT`、字符函数中的下标 `ALL`（`function max(e(all))`）、使用 `SSRANGE"3"` 时组项或其某次出现中运行时长度可能为 0 的部分（`l(1:cnt)`）、方法或 `INVOKE` 中的这种组项。

## 与旧版 Cobaltite 的区别

- 带 `OCCURS UNBOUNDED` 的程序以前被拒绝，现在可以运行。
- 有最大次数的表以及其他参数的结束位置与以前相同：这类程序不会因此停止。
- 在 Java 中，带 `OCCURS` 的 `EXTERNAL` 记录从第三次出现起的地址，以及由使用较短 `EXTERNAL` 记录的程序给出的地址，都能到达整个记录，与 `run` 相同。前者以前会以 `a record is used, but its address is not that of any storage` 结束运行。无需修改程序。
- 该子句在 `LINKAGE SECTION` 之外时，`cobaltite check` 报告错误。
- 次数、长度或位置没有最大值时，`cobaltite layout` 显示 `*`，图中有 `unbounded`（[图](../ai/graph-export/README.md)）。
- 对 `IBM`，对表元素使用 `LENGTH OF` 不需要下标，例如 `length of amount * used`，结果是一次出现的长度（Enterprise COBOL 6.5 Language Reference，第 23 页）。以前会被拒绝。
