# COPY REPLACING 和 REPLACE 改动什么（Micro Focus）

本文是英文版 [`docs/using/replace.md`](../../using/replace.md) 的翻译，以英文版为准。

`REPLACE` 和 `COPY … REPLACING` 改动程序中的哪些文本、作用到哪里，以及 Cobaltite 拒绝时该怎么做。

相关：[找不到副本时](copybooks.md) · [各方言的执行](../dialects/compatibility/execution.md) · [手册未规定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**如果程序依赖 `REPLACE` 在程序结束之后、在注释项中或对运算符的一部分起作用，或者含有下列写法，就会受影响。** 替换什么以《语言参考》的页面为准。下面的程序包含各种情形：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       AUTHOR. REPLACE ==AMOUNT== BY ==TOTAL==.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC 9(3) VALUE 7.
       01 SHORT-NAME PIC X(4) VALUE "abcd".
       PROCEDURE DIVISION.
           REPLACE ==(1:2)== BY ==(3:1)==
                   ==>== BY ==<==
                   =="old"== BY =="new"==.
           DISPLAY SHORT-NAME(1:2).
           IF AMOUNT >= 6 DISPLAY "large" ELSE DISPLAY "small" END-IF.
           DISPLAY "old".
           DISPLAY "it"
      -    "s".
           CALL "TAIL".
           STOP RUN.
       END PROGRAM ORDERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAIL.
       PROCEDURE DIVISION.
           DISPLAY "old".
           GOBACK.
       END PROGRAM TAIL.
```

```
cobaltite run --dialect MF --preprocess ORDERS.cbl
```

```
c
large
new
it"s
old
```

| 文本 | 结果 | 以前的不同结果 | 页面 |
| --- | --- | --- | --- |
| 单独编译的程序的 `END PROGRAM` 之后的 `REPLACE`，包括 `END PROGRAM` 与前一个句子写在同一行时（`GOBACK. END PROGRAM ORDERS.`） | 在那里结束。请在下一个程序中重新书写 | 最后一行为 `new` | HRLHLHCOMP03 |
| 注释项中（如 `AUTHOR.` 之后）的 `REPLACE` 或 `COPY` | 是注释的一部分。使用 `OSVS` 或 `DOSVS` 时 `COPY` 会被处理 | 会被执行 | HRLHLHCOMP03、HRLHLHCOMP02、HRLHLHDDVS01 |
| `==(1:2)==`、`==W(1:==` | 冒号自成一个文本字，因此能够匹配 | 不匹配 | HRLHLHGLOS01、HRLHLHCLANU904 |
| `==:TAG==`、`==TAG:==`、`==:==` 与 `:TAG:` | 能够匹配，因为 `:TAG:` 是三个文本字。`==:TAG:==` 和 `==TAG==` 与以前一样匹配 | `==:TAG==` 不匹配，`==:==` 只匹配第二个冒号 | HRLHLHCLANU904 |
| `==>==` 遇到 `>=`，`==*==` 遇到 `**` | 不替换：`>=`、`<=`、`<>` 和 `**` 各是一个文本字 | `<=` | HRLHLHGLOS01 |
| `==W==` 与 `W_A`，`==pid==` 与 `#pid`；`COPY … REPLACING` 中也一样 | 不替换：`_` 以及名字前面的 `#` 是文本字的一部分 | `==W== BY ==V==` 得到 `V_A`；得到 `#"z"` 而被拒绝 | HRLHLHCLANU005、tzq1742952433174 |
| `"it"` 与带连字符的行上的 `"s"` | 字面量 `"it""s"`，其中含一个引号 | `its` | HRLHLHCPRO01U070 |
| `EXEC SQL` 中的 `/* it's */` | 注释 | 拒绝 | GUID-EA15DD4C |

- **其他方言：** [`REPLACE` 在哪里结束](#end-of-replace)取决于方言；注释项中的 `REPLACE` 在所有方言中都是注释的一部分。关于 `_` 和 `:TAG:` 的两行对所有方言都成立，因此在 `GC`、`IBM` 和 `RM` 中 `==W==` 也不改变 `W_A`。`#` 只对 Micro Focus 有效。页面和实测见 [REPLACING 与 REPLACE](../dialects/compatibility/execution.md#text-words-of-replacing-and-replace)。
- **解决办法：** 如果程序需要原来的结果，请写出整个名字，如 `==W_A== BY ==V_A==`，或写 `LEADING ==W== BY ==V==`；对整个运算符书写 `==>=== BY ==<===`；字面量分成两部分时，去掉连字符和第二对引号，或写成 `"it" & "s"`。

## EXEC SQL 中的 REPLACE

**使用 Pro\*COBOL 时，如果 `REPLACE` 改动、生成或去掉 `EXEC SQL … END-EXEC` 的文本，程序会被拒绝，`EXEC ORACLE`、`EXEC TOOLS` 和 `EXEC IAF` 也一样。** Pro\*COBOL 指南只说到 `COPY`（GUID-0499C071），其 README 只在读取语法的错误中提到 `REPLACE`（bug 706521、903909 和 7288085），CP 预处理器的页面只说它会返回 `REPLACE` 影响的信息（HRPPRHPREP0F）。没有页面说明 Pro\*COBOL 读到的是 `REPLACE` 之前还是之后的文本，因此这是点 `USR013`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEANUP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       PROCEDURE DIVISION.
           REPLACE ==WORK_T== BY ==ORDERS_T==.
           EXEC SQL DELETE FROM WORK_T END-EXEC.
           STOP RUN.
```

```
cobaltite check --dialect MF --sql oracle --preprocess CLEANUP.cbl
```

```
not supported: REPLACE of text in EXEC SQL, at CLEANUP.cbl:8:33
```

```
cobaltite check --dialect MF --sql oracle --unspecified USR013=unguaranteed --preprocess CLEANUP.cbl
```

- **解决办法：** 在 SQL 中直接写出名字，或在它之前用 `REPLACE OFF` 结束 `REPLACE`。
- **若要接受，** 第二条命令采用替换后的文本，并给出警告。
- **针对副本文件：** 如果 `REPLACE` 在 `COPY` 副本文件的文本上写出块，程序在每个级别都被拒绝，使用 `unguaranteed` 时也一样：[EXEC SQL 与 COPY](input/procobol-options.md#procobol-exec-sql-in-replacing)。
- **副本文件中的 `REPLACE`：** Pro\*COBOL 看不到本身位于 `COPY` 副本文件中的 `REPLACE` 语句。它改动程序中的块或条目时，在每个级别都被拒绝。请在程序中该块或条目之前写 `REPLACE OFF.`，并按最终内容写出其文本。

**出于同样的原因，如果 `REPLACE` 改动宿主变量的条目，该宿主变量会被拒绝**；包含它的组、其中的项，或其 `PICTURE` 或 `OCCURS` 中 78 级的条目也一样，从该组中去掉一个项时也一样。早期的 Cobaltite 会运行这样的程序。消息中的文件名带有目录：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           REPLACE ==TEXT5== BY ==PIC X(5)==.
       01 CITY TEXT5.
           REPLACE OFF.
       PROCEDURE DIVISION.
           EXEC SQL SELECT C INTO :CITY FROM PLACES END-EXEC.
           DISPLAY CITY.
           STOP RUN.
```

```
not supported: the host variable CITY, whose entry is changed by REPLACE, at NAMES.cbl: line 7
```

- **解决办法：** 按最终内容写出条目，这里是 `01 CITY PIC X(5).`，或在它之前用 `REPLACE OFF` 结束 `REPLACE`。
- **若要接受，** `--unspecified USR013=unguaranteed` 采用 `REPLACE` 之后的条目，并给出警告，与以前相同。
- **使用 COMP5=YES 时，** 条目被这样改动的每个 `COMP`、`COMP-4`、`BINARY` 或 `VARYING` 项都被拒绝，即使没有 SQL 语句使用它；去掉 `COMP`、`COMP-4` 或 `BINARY` 的 `REPLACE`（如 `==COMP== BY ==COMP-3==`）也被拒绝：[COMP5](input/procobol-options.md#procobol-comp5)。
- **不受影响：** 没有 COMP5=YES 时，没有 SQL 语句使用的项；以及只改动其他文本的 `REPLACE`，例如改动同一组中 `CITY` 旁边的项。

## 被拒绝的写法

**如果 `COPY` 或 `REPLACE` 的写法是手册页面禁止的，程序就会受影响：它在运行之前以一条消息停止，`check` 也会报告。** 例如：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LISTING.
       PROCEDURE DIVISION.
           REPLACE ==,== BY ====.
           DISPLAY "a", "b".
           STOP RUN.
```

```
cobaltite run --dialect MF --preprocess LISTING.cbl
```

```
not supported: REPLACE ==,==: the text to replace must not be a separator comma or semicolon alone (HRLHLHCOMP03)
```

- **解决办法：** 去掉这个 `REPLACE`，因为分隔用的逗号不起任何作用；或者连同它旁边的字一起替换。

| 写法 | 应写成 | 页面 |
| --- | --- | --- |
| `REPLACE` 的对象为 `====`，或只有空格或注释；`COPY … REPLACING` 也一样 | 要替换的文本，其中至少有一个文本字 | HRLHLHCOMP03、HRLHLHCOMP02 |
| `REPLACE` 的对象只有一个逗号或分号 | 连同它周围的字 | HRLHLHCOMP03 |
| `LEADING` 或 `TRAILING` 带字面量，或带多于一个文本字，如 `LEADING ==:TAG:==`；后一种在 `IBM` 和 `GC` 下也被拒绝 | 字的一部分，并用一个文本字或空文本代替；`:TAG:` 则写不带 `LEADING` 的 `==:TAG:==` | HRLHLHCOMP02、HRLHLHCOMP03 |
| 由 `COPY … REPLACING` 复制的副本中又有 `COPY … REPLACING` | 只在其中一处写 `REPLACING` | HRLHLHCOMP02 |
| 由替换本身生成的 `COPY` 或 `REPLACE` 语句 | 把语句直接写在源程序中 | HRLHLHCOMP02、HRLHLHCOMP03 |
| 带连字符的行在第 8 到 11 列有文本；`X"41"` 的 `X` 和引号分在两行（`N`、`G`、`H` 也一样） | 文本从第 12 列开始；两个字符写在同一行 | HRLHLHCPRO01U070 |
| `REPLACE` 的文本中有超过 322 个字符的文本字；字面量连同引号一起计算 | 较短的文本字，或 `COPY … REPLACING`，它的页面没有这个限制 | HRLHLHCOMP03 |
| 自由格式中超过 256 字节（UTF-8）的行；指定 3.0 之前的版本时，超过 250 个字符的行，双字节字符算两个。注释行可以更长 | 分成两行 | HRLHLHINTR01U008 |

## 自由格式中的长行

**自由格式的源程序中，如果有一行超过 256 字节（UTF-8），就会受影响；`--dialect` 指定 3.0 之前的版本时，界限是 250 个字符，双字节字符算两个。** 该格式的页面规定了一行的最大长度（HRLHLHINTR01U008）。

- **以前不检查：** 读取整行，程序照常运行。
- **现在：** 程序在运行任何语句之前停止并给出消息，`check` 也会报告。
- **不受影响：** 注释行、行尾的空格、其他格式和其他方言。

下面的程序有这样的一行：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

```
cobaltite run --dialect MF --format FREE TOTALS.cbl
```

```
not supported: a line of free format with 274 bytes, as a source line has at most 256 bytes in UTF-8 (HRLHLHINTR01U008)
```

- **解决办法：** 在字面量之外、两个字之间的空格处换行，其他文本不变：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

显示：

```
024
```

<a id="end-of-replace"></a>

## REPLACE 在哪里结束，以及同一行上它后面的内容

**如果程序依赖 `END PROGRAM` 之后仍然有效的 `REPLACE`，或依赖注释项中的 `REPLACE`，就会受影响，任何方言都一样。** 同一行上 `REPLACE` 后面的内容按单独一行来读：另一个 `REPLACE`、`END PROGRAM`、`EXEC SQL`，或 `AUTHOR.` 这样的段落。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       AUTHOR. SMITH. REPLACE =="net"== BY =="gross"==.
       PROCEDURE DIVISION.
           REPLACE =="EUR"== BY =="GBP"==. REPLACE OFF.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       REPLACE =="tax"== BY =="duty"==. END PROGRAM BILLS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
cobaltite run --dialect IBM --preprocess BILLS.cbl
```

```
net
EUR
tax
```

| 程序 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| 同一行上有两个 `REPLACE`，或 `REPLACE` 和 `REPLACE OFF` | 拒绝 | 逐个执行 |
| `REPLACE` 与 `END PROGRAM` 在同一行，后面还有第二个程序；使用下表第一行的方言 | 第二个程序也被替换：`duty` | `REPLACE` 在那里结束 |
| 同上，但 `END PROGRAM` 单独一行；使用这些方言，Micro Focus 除外（它原来就正确） | `duty` | `REPLACE` 在那里结束 |
| 注释项中的 `REPLACE`；所有方言；Micro Focus 只有下面两种写法受影响，其他写法原来就正确 | 会被执行：`gross` | 是注释的一部分 |
| 同一行上为 `REPLACE OFF. AUTHOR. SMITH.`，下一行从第 12 列起为 `REPLACE … .`；所有方言。以前看不到同一行上在 `REPLACE` 之后开始的段落或程序 | 第二个 `REPLACE` 会被执行 | 是注释的一部分 |
| `PROGRAM-ID. BILLS. REPLACE … .`，下一行为 `AUTHOR. SMITH. REPLACE OFF.`；所有方言 | `REPLACE OFF` 会被执行 | 是注释的一部分 |
| `AUTHOR. SMITH.`，下一行从第 8 列起为 `REPLACE … .`，同一行后面有 `REPLACE OFF.`；所有方言。使用 Micro Focus 时，`REPLACE OFF.` 写在再下一行、从第 12 列起也一样 | `REPLACE OFF` 被当作注释的一部分 | 会被执行 |
| 固定格式中，条目后面第 73 至 80 列的 `REPLACE` | 提示 `Could not parse …`，但可以运行 | 不予理会 |
| 续到下一行的 `REPLACE`，其第 73 列有句点 | 拒绝 | 该句点不结束 `REPLACE` |

| 方言 | 如果前面没有另一个 `REPLACE`，它在哪里结束 |
| --- | --- |
| Micro Focus、IBM Enterprise COBOL（不写 `--dialect` 时也是）、ISO 1985、Fujitsu、RM/COBOL、ACUCOBOL-GT、NonStop | 单独编译的程序的 `END PROGRAM` |
| GnuCOBOL、2002 年起的 ISO、ILE COBOL、Hitachi | 源程序的末尾 |

- **解决办法：** 如果程序需要原来的结果，请在下一个程序之前重新书写 `REPLACE`，并把它写在注释项之前：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       REPLACE =="net"== BY =="gross"==.
       AUTHOR. SMITH.
       PROCEDURE DIVISION.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       END PROGRAM BILLS.
       REPLACE =="tax"== BY =="duty"==.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
gross
EUR
duty
```
