# Micro Focus 的文件：文件夹、`WRITE ADVANCING` 和 `USE`

使用 Micro Focus 方言的程序，`OPEN OUTPUT` 得到的状态与旧版 Cobaltite 不同时，或 `WRITE ADVANCING` 被拒绝时，应修改什么；还包括[同时有带和不带 `ADVANCING` 的 `WRITE` 的报表](#同时有带和不带-advancing-的-write-的报表)、[相对文件的记录 0](#write-相对文件的记录-0-得到-9129)、[带 `NOT OPTIONAL` 的 `OPEN EXTEND`](#open-extend-会创建带-not-optional-的文件) 和[使运行结束的文件语句](#使运行结束的文件语句)。

相关：[磁盘已满](input/README.md#磁盘已满micro-focus) · [兼容性](../dialects/compatibility/execution.md#open-output-and-folders) · [全部文档](../README.md)

## `OPEN OUTPUT` 给出 9/009 或 9/021

**在 `OPEN OUTPUT` 之后查询 `"30"` 或 `"37"` 的程序，必须改为查询新的状态。**

| `OPEN OUTPUT` 的名字 | 旧版 | 现在 | 状态的字节 |
| --- | --- | --- | --- |
| 不存在的文件夹中的文件 | 30 | 9/009 | `X"3909"` |
| 一个文件夹 | 37 | 9/021 | `X"3915"` |

- 受影响：使用 Micro Focus 方言并有 `OPEN OUTPUT` 的程序，任何组织方式都一样。
- 同样受影响：`SORT` 和 `MERGE` 的 `GIVING`，它以输出方式打开文件。没有 `USE` 过程时，运行像以前一样结束，消息中是 9/009 或 9/021，而不是 30 或 37。
- 要在不存在的文件夹中创建文件的 `OPEN I-O` 和 `EXTEND` 也给出 9/009（[文件状态](file-statuses.md)）。
- 不受影响：`OPEN INPUT`，其他方言，以及只查询状态是否为 `"00"` 或是否以 `"0"` 开头的程序。
- 没有 `FILE STATUS` 也没有 `USE` 过程时，运行像以前一样结束。消息中现在是 `failed with the status 9/009` 或 `9/021`。

第二个字节是数值，不是字符。下面的程序查询这两种状态：

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/list.txt"
               organization line sequential file status is file-state.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       working-storage section.
       01 file-state.
          03 state-1    pic x.
          03 state-2    pic x comp-x.
       procedure division.
       main-paragraph.
           open output f
           evaluate true
               when file-state = "00"
                   display "open"
                   close f
               when state-1 = "9" and state-2 = 9
                   display "the folder is not there"
               when state-1 = "9" and state-2 = 21
                   display "the name is that of a folder"
               when other
                   display "another error"
           end-evaluate
           stop run.
```

没有文件夹 `reports` 时，它显示 `the folder is not there`。

## 行顺序文件的 `WRITE ADVANCING` 被拒绝

消息的开头是：

```text
not supported: WRITE AFTER ADVANCING for the file F, which is LINE SEQUENTIAL
```

没有手册说明 `AFTER ADVANCING`、`BEFORE ADVANCING PAGE` 和 `BEFORE ADVANCING 0 LINES` 向这类文件写出哪些控制字符。旧版拒绝这类文件的所有 `ADVANCING`，所以只有 `BEFORE ADVANCING` 有变化。行数为 1 时会执行，使用 UNIX 的规则时更多行也会执行：结束该行，并在其后留下空行。行数是数据项时，如果其值为 0，运行就在该 `WRITE` 处结束。

- 使用 UNIX 的规则时，改写成 `BEFORE ADVANCING`，把空行放在前一行之后。从 Object COBOL 4.1 起可以这样写：

```cobol
       identification division.
       program-id. lines2.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       procedure division.
       main-paragraph.
           open output f
           move "Title" to r
           write r before advancing 2 lines
           move "first line" to r
           write r
           close f
           stop run.
```

- 或者接受它：`--unspecified UFI042=unguaranteed`。这时每条记录都有行结束符，`AFTER` 在记录之前为每行写一个 x"0A"，`PAGE` 写 x"0C"。读取该文件的程序会为每个多出的 x"0A" 读到一条空记录，并在 x"0C" 处被拒绝，因为它是控制字符。

使用 Windows 的规则（`platform = "windows"`）时，2 行或更多的 `BEFORE ADVANCING` 也被拒绝；行数是数据项时在该 `WRITE` 处拒绝。没有手册说明空行是 x"0D0A" 还是只有 x"0A"。

```text
not supported: WRITE BEFORE ADVANCING 2 LINES for the file F, which is LINE SEQUENTIAL
```

`UFI042=unguaranteed` 为每个空行写 x"0D0A"。也可以把每个空行写成一条全为空格的记录，这在两个平台上都一样：

```cobol
           move "Title" to r
           write r
           move spaces to r
           write r
```

使用 COBOL 3.2 及更早版本的方言（例如 `MF:COBOL-3.2`）时，这类文件的所有 `ADVANCING` 都被拒绝，因为其手册禁止这样写。请把空行写成一条全为空格的记录，不带 `ADVANCING`。消息是：

```text
WRITE with ADVANCING is not possible for F: in COBOL 3.2 and earlier a file which is LINE SEQUENTIAL must not have BEFORE or AFTER
```

## 针对 `INPUT`、`OUTPUT`、`I-O` 或 `EXTEND` 的 `USE`

这类程序无需任何设置即可运行。如果 `cobaltite.toml` 或命令行中仍有 `URR014` 或 `URR015`，命令会停止：

```text
URR014 is no longer a point, so remove this setting
```

请删除该设置。结果与 `unguaranteed` 时相同，只有[对已打开的文件执行 `OPEN`](#对已打开的文件执行-open且每种方式都有-use) 时不同。使用这两个点的长名字（例如 `unspecified.run.declaratives-after-close-mf`）时，提示也一样。

## 针对 `SORT` 和 `MERGE` 的文件的 `USE`

**`USING` 或 `GIVING` 的文件需要 `USE` 过程时，`SORT` 和 `MERGE` 会执行它，无论它指名文件还是打开方式。** 旧版在出错处结束运行，不执行任何过程。

没有 `in.txt` 时，下面的程序显示 `in.txt: status 35` 并结束：

```cobol
       identification division.
       program-id. sorts.
       environment division.
       input-output section.
       file-control.
           select in-file assign to "in.txt"
               organization line sequential file status is file-state.
           select out-file assign to "out.txt"
               organization line sequential.
           select sort-file assign to "sort.tmp".
       data division.
       file section.
       fd in-file.
       01 in-rec        pic x(20).
       fd out-file.
       01 out-rec       pic x(20).
       sd sort-file.
       01 sort-rec      pic x(20).
       working-storage section.
       01 file-state    pic xx.
       procedure division.
       declaratives.
       in-errors section.
           use after error procedure on in-file.
       in-errors-1.
           display "in.txt: status " file-state
           stop run.
       end declaratives.
       main-section section.
       main-paragraph.
           sort sort-file on ascending key sort-rec
               using in-file giving out-file
           display "sorted"
           stop run.
```

`OPEN` 或 `CLOSE` 失败后，过程返回时 `SORT` 从下一个文件继续执行。出错的文件不提供记录，也得不到记录，因此即使运行正常结束，**输出中也可能缺少记录**：过程只显示状态是不够的。`SORT-RETURN` 也不会反映出来：这样的 `SORT` 之后它是 0。请在过程中设置自己的数据项，并在该语句之后检查。

要结束 `SORT`，请在过程中执行 `MOVE 16 TO SORT-RETURN`。它不会立即结束，而是在下一条记录处结束；程序在该语句之后继续，`SORT-RETURN` 为 16：

| 过程所属的文件 | `SORT` 仍会做什么 |
| --- | --- |
| `USING` 的文件，后面还有一个 | 打开后一个文件并读取第一条记录；不打开 `GIVING` 的任何文件 |
| `USING` 的最后一个文件 | 打开 `GIVING` 的第一个文件，该文件为空 |
| `GIVING` 的文件，后面还有一个 | 打开后一个文件，该文件为空 |
| `GIVING` 的最后一个文件 | 没有手册说明，运行结束：`not supported: the end of SORT or MERGE with 16 in SORT-RETURN, which no RELEASE or RETURN is left for`。`--unspecified UFI060=unguaranteed` 接受它：语句结束，16 保留 |

- `INPUT PROCEDURE` 在最后一次 `RELEASE` 之后设为 16 时，`SORT` 以同样的方式结束：`GIVING` 的第一个文件为空。在 `OUTPUT PROCEDURE` 的最后一次 `RETURN` 之后，则与 `GIVING` 的最后一个文件之后相同。
- 在下一个 `SORT` 之前执行 `MOVE 0 TO SORT-RETURN`：以 16 开始的 `SORT` 会被拒绝。
- 转换为 Java 时拒绝 `SORT-RETURN`。

对 `GIVING` 的文件，`WRITE` 超出文件边界（24、34、9/007）之后不再写入，文件被关闭，语句继续执行。其他 `READ` 或 `WRITE` 失败之后，以及 `MERGE` 的其他错误之后，没有手册说明如何继续，过程返回时运行就结束：

```text
not supported: going on with SORT or MERGE after the USE procedure, as opening IN-FILE failed with the status 35
```

- 像上面那样在过程中结束运行，或在 `SORT` 之前先打开文件，查看它是否存在。
- 或者接受它：`--unspecified UFI043=unguaranteed`。出错的文件不再处理，语句用已有的记录继续执行。这时输出中可能缺少记录。

## 对已打开的文件执行 `OPEN`，且每种方式都有 `USE`

以不同于当前的方式再次 `OPEN` 一个已打开的文件，状态为 41。如果只有一个 `USE` 过程适用于这两种方式，就执行它。如果程序对两种方式各有一个，没有手册说明执行哪一个，运行就在该处结束。旧版执行的是文件当前打开方式的那个，从不执行针对新方式的过程：

```text
not supported: OPEN OUTPUT of the file F, which is open INPUT, where there is a USE procedure for each of the two modes
```

- 再次打开之前先关闭文件，或写一个指名该文件的 `USE` 过程。
- 或者接受它：`--unspecified UFI044=unguaranteed`。执行的是文件当前打开方式的那个过程。

## 编译后的程序中没有值的 `RELATIVE KEY`

顺序访问时，只有 `READ` 和 `WRITE` 设置 `RELATIVE KEY` 数据项，它之前的值不被使用。旧版编译出的程序会读取它；数据项没有 `VALUE` 时，`WRITE` 以错误 163 结束运行。现在这类程序会写出记录，与 `cobaltite run` 相同。无需修改任何内容。

## `WRITE` 相对文件的记录 0 得到 9/129

**对此判断 24 或使用 `INVALID KEY` 的程序需要改为判断新状态。** `RELATIVE KEY` 为 0 时，`WRITE` 得到 9/129，即相对文件的记录 0（emrunt），其字节为 `X"3981"`。旧版得到 24，并执行 `INVALID KEY`。适用于 Micro Focus 的方言。

既没有 `FILE STATUS` 也没有 `USE` 过程时，运行在该 `WRITE` 处结束。下面的程序显示 `there is no record 0`，不显示 `invalid key`：

```cobol
       identification division.
       program-id. record0.
       environment division.
       input-output section.
       file-control.
           select out-file assign to "out.dat" organization relative
               access random relative key record-number
               file status is file-state.
       data division.
       file section.
       fd  out-file.
       01  r pic x(4).
       working-storage section.
       01  record-number pic 9(4) value 0.
       01  file-state.
           03  state-1 pic x.
           03  state-2 pic x comp-x.
       procedure division.
           open output out-file
           write r from "aaaa"
               invalid key display "invalid key"
           end-write
           if state-1 = "9" and state-2 = 129
               display "there is no record 0"
           end-if
           close out-file
           stop run.
```

## `OPEN EXTEND` 会创建带 `NOT OPTIONAL` 的文件

**在 `OPEN EXTEND` 之后用 35 判断文件不存在的程序，需要改为判断 05。** `NOT OPTIONAL` 只对 `OPEN I-O` 起作用（HRLHLHPDF209），所以 `EXTEND` 会创建不存在的文件，状态为 05。旧版得到 35，不创建文件。适用于 Micro Focus 的方言。`OPEN I-O` 仍然得到 35；使用 `NOOPTIONAL-FILE` 时，`EXTEND` 也是 35。

如果不希望创建文件，请先用 `OPEN INPUT`，文件不存在时得到 35。下面的程序显示 `the file was not there`：

```cobol
       identification division.
       program-id. extends.
       environment division.
       input-output section.
       file-control.
           select not optional log-file assign to "log.dat"
               file status is file-state.
       data division.
       file section.
       fd  log-file.
       01  r pic x(4).
       working-storage section.
       01  file-state pic xx.
       procedure division.
           open extend log-file
           if file-state = "05"
               display "the file was not there"
           end-if
           write r from "aaaa"
           close log-file
           stop run.
```

## 使运行结束的文件语句

这些语句在旧版本的 Cobaltite 中可以运行。手册对它们给出两种结果，或者没有给出结果，所以现在默认在该处结束运行：

| 消息 | 改写方法 | 或者接受它 |
| --- | --- | --- |
| `not supported: OPEN of the file G (f.dat), which another SELECT of the run unit closed WITH LOCK` | `CLOSE` 时不写 `WITH LOCK` | `UFI064=unguaranteed`：打开文件，与以前相同 |
| `not supported: REWRITE of the file F, whose length is not that of the record which was read` | 保持记录的长度不变 | `UFI067=unguaranteed`：44，与以前相同 |

设置方法是 `--unspecified <编号>=unguaranteed`。在项目中写在 `cobaltite.toml` 里，由 `cobaltite run --project . program.cbl` 读取：

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UFI067 = "unguaranteed" }
```

**`START WITH SIZE`、`OPEN INPUT REVERSED` 和 `DELETE FILE` 可以运行，但有三种情况没有页面说明。** 运行在那里以 `UFI065`、`UFI066` 或 `UFI069` 结束，`--unspecified` 的任何级别都不接受它们。旧版本拒绝所有使用这些写法的程序。

| 消息 | 处理办法 |
| --- | --- |
| `not supported: START of the file F WITH SIZE 3, where the key has 2 bytes` | 长度取 1 到键的长度 |
| `not supported: READ of the file F, which was opened REVERSED and ends with a part of a record` | 读取文件时不用 `REVERSED`，或改正文件，使它以完整的记录结尾 |
| `not supported: DELETE FILE of the file F (f.dat), which another SELECT or another run has open` | 先在另一个 `SELECT` 或另一次运行中 `CLOSE` 该文件 |


## Micro Focus 的文件名

Micro Focus 在打开文件之前映射 `ASSIGN` 中的名字。本节讲的是 Object COBOL 4.1（`MF:OC-4.1`），以及注明之处的 COBOL 3.2（`MF:COBOL-3.2`）；之后的版本有[自己的规则](../dialects/compatibility/execution.md#文件的环境变量micro-focus)，在那里 `"$file1"` 也会找 `file1`。开头的 `$` 强制映射（Object COBOL 4.1 的 fhname 的 2.3.5，以及 COBOL 3.2 的 System Reference 第 51 页）：`"$file1"` 依次找 `dd_file1` 或 `DD_file1`，再找变量 `$file1`。都没有设置时，`OPEN` 得到状态 35，不创建文件，也不找 `file1`。只有开头的 `$` 特殊：`x/$y` 只映射 `x`。

值含 `;` 的 `dd_` 变量是路径列表（Object COBOL 4.1 的 fhname 的 2.3.1）：`OPEN INPUT` 和 `OPEN I-O` 取存在该文件的第一条路径，`OPEN I-O`、`OPEN OUTPUT` 和 `OPEN EXTEND` 在哪个路径都没有该文件时在第一个目录中创建它。COBDATA 不作用于带分隔符的路径。

对 `ASSIGN TO EXTERNAL UT-Z`，最后一个连字符之后的部分给出变量名：先找 `dd_`、`DD_`，再找 `$` 变量，再找变量本身（2.3.2）。同时把 `$Z` 和 `Z` 设为不同文件的程序，现在读 `$Z` 的文件，以前读 `Z` 的文件；只设置 `Z` 时不变。

在 `OPEN` 时、创建文件之前，以下情况被拒绝，消息如下；只设置了 `file1` 的 `$file1`，单独的 `$` 或 `$dir/file1`，值带管道或 `&` 的 `$`（Object COBOL 4.1 里还包括 `;`），设置了 COBDATA 时列表中的裸路径，以及以 `;` 结尾而文件只在去掉该元素的名字处的列表：

```text
not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search for F, while later pages look for F (HHFLCHNAME06, mgfile)
not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 takes as one element, and no page tells what $ before a separator or alone does
not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names" (2.3.5 of fhname, Object COBOL 4.1)
not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether COBDATA applies to the paths of a list (2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01)
not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does, and the page does not tell whether it stands for the current directory (2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009)
```

Java 不翻译 COBOL 3.2：`MF:COBOL-3.2` 的文件在翻译程序时被拒绝。

规则文件给出 UNIX 平台，`DIR/f.txt` 的分隔符需要它。例子中有一个 `$` 文件、一个在第二条路径的列表文件、一个在第一条路径创建的列表文件、一个没有变量的 `$` 文件和一个 EXTERNAL `$Z`。它显示 `dd: 00`、`ONE`、`list: 00`、`TWO`、`made`、`none: 35`、`ext: 00` 和 `DOL`，并创建内容为 `NEW` 的 `a/g.txt`：

```cobol
       identification division.
       program-id. mfnames.
       environment division.
       input-output section.
       file-control.
           select from-dd assign to "$FILE1"
               organization line sequential file status state.
           select from-list assign to "DIR/f.txt"
               organization line sequential file status state.
           select made-list assign to "DIR/g.txt"
               organization line sequential file status state.
           select missing assign to "$NONE"
               organization line sequential file status state.
           select from-external assign to external ut-Z
               organization line sequential file status state.
       data division.
       file section.
       fd  from-dd.
       01  rec-dd pic x(3).
       fd  from-list.
       01  rec-list pic x(3).
       fd  made-list.
       01  rec-made pic x(3).
       fd  missing.
       01  rec-missing pic x(3).
       fd  from-external.
       01  rec-external pic x(3).
       working-storage section.
       01  state pic xx.
       procedure division.
           open input from-dd
           display "dd: " state
           if state = "00"
               read from-dd
               display rec-dd
               close from-dd
           end-if
           open input from-list
           display "list: " state
           if state = "00"
               read from-list
               display rec-list
               close from-list
           end-if
           open output made-list
           display "made"
           if state = "00" or state = "05"
               move "NEW" to rec-made
               write rec-made
               close made-list
           end-if
           open input missing
           display "none: " state
           open input from-external
           display "ext: " state
           if state = "00"
               read from-external
               display rec-external
               close from-external
           end-if
           stop run.
```

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

```sh
mkdir -p a b
printf 'ONE\n' > f1.txt
printf 'TWO\n' > b/f.txt
printf 'DOL\n' > dol.txt
printf 'LIT\n' > lit.txt
env dd_FILE1=f1.txt dd_DIR='a;b;' Z=lit.txt '$Z=dol.txt' \
    cobaltite run --rules unix-mf.toml --dialect MF:OC-4.1 mfnames.cbl
```

## 同时有带和不带 `ADVANCING` 的 `WRITE` 的报表

**在磁盘上的记录顺序文件中，不带 `ADVANCING` 的 `WRITE` 只写记录区，不写其他内容，即使该文件的其他 `WRITE` 带有该短语。** 只有对打印机，它才相当于 `AFTER ADVANCING 1 LINE`（HRLHLHPDFC0E）；其他文件中除 `ADVANCING` 的控制字符外没有别的控制字符（COBOL for UNIX 5.0 的 system-reference-2-54）。

- 受影响：使用 Micro Focus 方言、用两种 `WRITE` 写同一个文件的程序，例如标题用 `AFTER ADVANCING PAGE`，各行不带该短语。该文件在磁盘上，记录为固定格式；它不是 `LINE SEQUENTIAL`，没有 `LINAGE`，也没有指定给 `PRINTER` 或 `LINE ADVANCING FILE`。`check` 和 `lint` 用 [`FIL003`](#是哪个-write) 指出每个这样的 `WRITE`。
- 同样受影响：带该短语的 `WRITE` 从未执行的文件。其中只有记录。
- 不受影响：所有 `WRITE` 都带该短语或都不带的文件；可变格式的文件（`RECORDING MODE V`、`RECORD VARYING`、`"F"` 以外的 `RECMODE`、没有 `RECORDING MODE F` 的 `OCCURS DEPENDING ON`）；EBCDIC 数据；设备、进程、`LPT1` 和 `LPT2`；其他方言。

```cobol
       identification division.
       program-id. mixed.
       environment division.
       input-output section.
       file-control.
           select f assign to "report.txt".
       data division.
       file section.
       fd f.
       01 r             pic x(8).
       procedure division.
       main-paragraph.
           open output f
           move "Heading" to r
           write r after advancing page
           move "line 1" to r
           write r
           move "line 2" to r
           write r
           close f
           stop run.
```

| `report.txt` | 字节；`<FF>` 是 x"0C"，`<LF>` 是 x"0A"，`<CR>` 是 x"0D" |
| --- | --- |
| 旧版 | `<FF>Heading <LF>line 1  <LF>line 2  <LF>` |
| 现在 | `<FF>Heading line 1  line 2  <LF>` |

- 比文件中最长的记录短的记录，后面跟着记录区的其余部分。如果那里有别的内容，请先把空格送入记录区。即使没有语句给过其余部分值，也会写出；目前还没有消息指出这一点。
- 按记录读取这种文件的程序，只有在第一个带该短语的 `WRITE` 之前才能得到完整的记录。
- 没有手册逐个说明该短语写出的字节，也没有说明最后一个 `AFTER` 之后 `CLOSE` 时的 `<LF>`。它们与旧版相同。
- 带该短语写出的记录和旧版一样保持自身长度，尽管固定长度记录的文件“the entire record area is written to the file”（HRLHLHPDFC0E）。这是我们目前的选择，尚未改变。如果这样的记录比记录区短，文件中就有两种长度的记录。

### 是哪个 WRITE

**对这样的文件中每个不带该短语的 `WRITE`，`cobaltite check` 给出备注，`cobaltite lint` 给出警告，代码为 [`FIL003`](lint.md#规则)。** `check` 的退出码不变；`lint` 以 1 结束。对上面的程序，`check --dialect MF mixed.cbl` 给出：

```text
mixed.cbl:17:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
mixed.cbl:19:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
```

- 只有运行时才知道的文件名，例如数据项中的名称或由 `dd_` 映射的名称，按磁盘上的文件处理。从源代码可以看出是设备、`LPT1`、`LPT2` 或进程的名称，不会提示。
- 不提示：带和不带该短语的 `WRITE` 位于不同源文件中的 `EXTERNAL` 文件。`check` 和 `lint` 每次只看一个源文件。
- 出于同样的原因，如果另一个源文件中的程序把 `EXTERNAL` 文件描述为可变格式（例如 `RECORDING MODE V`），虽然结果没有变化，也会提示：只要运行写入该文件，不带该短语的每条记录仍然另起一行（`UFI052`）。
- 如果记录本来就应该首尾相接，请在 `lint` 中关闭它：在 `WRITE` 之前写注释 `*> cobaltite-lint: allow-next FIL003`，或用 `allow-file FIL003`，或用 `--rule FIL003=off`。

**怎么办**，如果每条记录都应独占一行：

- 在每个 `WRITE` 中都写上该短语，并且全部用 `AFTER` 或全部用 `BEFORE`：`AFTER ADVANCING 1 LINE` 与 `BEFORE ADVANCING 1 LINE` 并用会把两条记录放在同一行。文件就与旧版写出的相同，即 `<FF>Heading <LF>line 1  <LF>line 2  <LF>`：

```cobol
           write r after advancing 1 line
```

- 或者，对于要打印的文件，把它作为打印文件。这时不带该短语的 `WRITE` 会另起一行。文件是 `<CR><FF>Heading<CR><LF>line 1<CR><LF>line 2<CR>`，记录末尾没有空格：

```cobol
           select f assign to line advancing file "report.txt".
```

多个程序共用的 `EXTERNAL` 文件见[编译后的程序](compiled.md#external-文件有的用-advancing有的不用)。
