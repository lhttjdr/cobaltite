# 描述程序的输入

本文是英文版 [`docs/input.md`](../input.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

`cobaltite run --input case.toml PROG.cbl` 按一个文件的描述执行程序：`ACCEPT` 得到什么、文件在哪里、程序以什么参数被调用、日期和时间、各开关的初始状态，以及不存在的程序会做什么。

**文件中没有说明的内容，一旦程序需要它就是错误。** 不会臆造任何东西。如果应当发生别的情况，文件必须如下所述明确写出。

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs
switches = "101"                      # UPSI-0 and UPSI-2 are on
debugging = false                     # no USE FOR DEBUGGING

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

键 `format` 是格式的版本，与[规则文件](semantic-rules.md)中的相同。任何未知的键都是错误。程序结束后，会报告文件中有但未被用到的内容，因为那可能是写错了。

| 键 | 没有它时 | 可以写什么 |
| --- | --- | --- |
| `accept` | `ACCEPT` 是错误 | 文本的列表，或 `"standard-input"`；此时带字面量的 `STOP` 也从中读取一行 |
| `keys` | 屏幕上的 `ACCEPT` 需要终端 | 文本的列表，屏幕上的每个 `ACCEPT` 一个，见[下文](#按键) |
| `arguments` | 使用命令行是错误 | 文本的列表，用于从 `ARGUMENT-VALUE`、`ARGUMENT-NUMBER` 和 `COMMAND-LINE` 进行的 `ACCEPT` |
| `environment` | 读取环境变量是错误，除非程序已设置了它 | 一个表，给出每个变量的文本，或对不存在的变量给出 `false`：`environment = { HOME = "/home/me", DEBUG = false }` |
| `now` | 读取日期或时间是错误 | 带有与格林尼治时差的日期和时间，或 `"computer"` |
| `tick` | 时间保持不变 | 程序每次读取日期或时间时经过多少秒，用于靠此等待的程序；仅当 `now` 是日期和时间时可用 |
| `switches` | 测试开关是错误，除非程序已设置了它 | 一个文本，从 `UPSI-0` 或 `SWITCH-0` 起每个开关一个 0 或 1；其后的开关为关 |
| `debugging` | 一旦可能执行带 `USE FOR DEBUGGING` 的节就是错误 | `true` 或 `false`：是否执行，相当于 GnuCOBOL 的 `COB_SET_DEBUG` 和 IBM 的运行时选项 `DEBUG` |
| `files` | 打开不在其中的文件是错误 | 各文件的路径 |
| `other-files` | | `"environment"`：不在 `files` 中的文件按没有描述时的方式查找 |
| `parm` | | 作业控制中 `PARM` 的文本。程序得到两个字节的长度，然后是文本 |
| `parameters` | 使用参数是错误；对 `cobaltite sql`，其中的内容未知 | 见下文；不能与 `parm` 同时使用 |
| `calls` | 调用不存在的程序是错误，带 `ON EXCEPTION` 也是 | 见下文 |
| `communication` | 带 `CD` 的程序需要 `--mcs` | 见下文 |
| `sql` | 执行 SQL 是错误 | 见下文 |
| `other-sql` | 在 `sql` 中没有答复的 SQL 是错误 | 见下文 |
| `bfiles` | 打开或读取 Pro\*COBOL 的 BFILE 是错误 | BFILE 的文件，见下文「Pro\*COBOL 的 LOB」 |
| `not-found` | 100；`--sql oracle` 时为 END_OF_FETCH 的值：1403，MODE=ANSI 时为 100 | 没有行（剩余）时的 `SQLCODE`；见下文 Pro\*COBOL 的选项（Pro\*COBOL Programmer's Guide 10.2，14-14） |

程序写的文件会被写出。除屏幕外，`DISPLAY` 不受描述影响。

## 按键

`keys` 给出屏幕上每个 `ACCEPT` 所键入的内容；`--dialect MF` [支持屏幕](compatibility.md#micro-focus-的屏幕)，`--dialect GC` [也支持](compatibility.md#gnucobol-的屏幕)：

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

字符按原样键入。`{{}` 表示一个左花括号，其他的有 `{Enter}`、`{Tab}`、`{BackTab}`、`{Left}`、`{Right}`、`{Up}`、`{Down}`、`{Home}`、`{End}`、`{Backspace}`、`{Delete}`、`{Insert}`、`{ClearField}`、`{ClearToEnd}`、`{Undo}`、`{Esc}`、`{PgUp}`、`{PgDn}` 以及 `{F1}` 到 `{F12}`。如果 `ACCEPT` 在全部键入之前就结束，或者不结束，都是错误。

此时屏幕有 25 行、每行 80 列。在每个 `ACCEPT` 处和结束时，屏幕的当前内容以文本形式写到标准输出。其中不含颜色。使用 `keys = []` 可以执行只显示内容的程序。

## 值

数据项的命名与 COBOL 中相同：`A`、`"A OF B"`、`"A(1, 2)"`。如果多于一个单词，TOML 需要引号。数字项需要数字，其他所有数据项需要文本。文本像 `MOVE` 那样在其后补空格。编辑数据项按原样得到其字符。

值必须放得下：如果会丢失字符或数字位，就是错误。`{ hex = "000C" }` 为任何数据项按原样给出字节，且字节数必须与该数据项的字节数完全相同。

## 参数

每个参数有参数的名字，以及表示全部内容的 `value` 或表示其中各数据项的 `values`。如果这些不是全部内容，`rest` 说明其余部分的内容：`"spaces"`、`"low-values"`、`"initialized"`（数字为零，其他为空格），或 `"unknown"`。没有它就是错误。末尾的参数可以省略；此时调用程序时不带这些参数，`cobaltite sql` 除外（见下文）。

`"unknown"` 的内容只能作为字符继续传送，即通过字符到非 JUSTIFIED 字符的 MOVE；传送到的目标此时也是未知的。对它的其他任何使用都会以指出该参数的错误结束程序：比较、算术、DISPLAY、STRING、INSPECT、对不在本次运行中的程序的调用，或文件语句。它可以放入动态 SQL 语句的文本中，该语句此时只部分已知（见下文）。编译后的程序没有它。

如果程序在 `USING` 之后有 `COMMAREA`，它也以同样方式描述。对于带 `EXEC CICS` 的程序，它改为写在 `cics.commarea` 中。

## CICS

表 `cics` 给出 `EXEC CICS` 所提供的内容：文件、队列、来自终端的内容等。见 [cics.md](cics.md)。

## IMS

表 `ims` 给出 DL/I 提供给 `EXEC DLI`、`CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'` 的内容：PCB、数据库及其段和记录，以及输入消息。见 [dli.md](dli.md)。PCB 就是程序的参数，所以这样的描述没有 `parameters` 或 `parm`。

## 调用

给定源程序中的程序会被执行。对其他程序的每个条目对应它的一次调用，按文件中的顺序。使用 `repeat = true` 时，它适用于从那时起的所有调用。

`sets` 包含调用方程序的数据项，或外层程序的 `GLOBAL` 数据项。它们必须在调用方 `BY REFERENCE` 传递的内容之中。不在 `sets` 中的内容保持其值。`return-code` 放入 `RETURN-CODE`；没有它时为 0，与不设置它的程序相同。如果 `CALL` 带有指定数据项的 `RETURNING`，则 `returning` 给出该数据项的值，并且没有 `return-code`，因为此时不设置 `RETURN-CODE`。使用 `missing = true` 时程序无法被调用，与 `ON EXCEPTION` 的情形相同。

## 消息

对于使用[通信模块](communication.md)的程序，给出程序启动前已存在的消息：

```toml
[communication]
configuration = "mcs.toml"            # the queues, terminals and destinations
started-by-queue = ["ORDERS", "EAST"] # only for a CD with INITIAL; or started-by-terminal

[[communication.messages]]
queue = ["ORDERS", "EAST"]            # all names of the queue; or terminal = "T1" for a CD FOR I-O
source = "T1"                         # the terminal which it is from; not known without it
text = "ONE ORDER"
times = 3                             # three of them; one without it

[[communication.messages]]
queue = ["ORDERS", "EAST"]
segments = ["A MESSAGE ", "WITH TWO SEGMENTS"]
ends-group = true
```

这需要 `now`，因为消息带有到达时的日期和时间。发往已禁用的队列或来自已禁用终端的消息，在程序启用它时到达。程序结束后会报告程序未接收的内容，以及发往没有文件或队列的目的地的内容。

## SQL

这里没有数据库，也没有任何部分知道语句做什么：`EXEC SQL` 得到文件中为其文本给出的内容。没有描述时，不执行使用 SQL 的程序。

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

`statement` 逐词比较，不区分大小写，不计空格和换行；`...` 代表任意若干词。它可以是程序中原样的语句，例如 `OPEN C1` 或 `EXECUTE S1 ...`，也可以是该语句所执行的语句：游标的查询，或交给 `PREPARE` 或 `EXECUTE IMMEDIATE` 的文本。每个条目对应一次执行，按文件中的顺序；使用 `repeat = true` 时适用于从那时起的所有执行。

| 语句 | 需要什么 |
| --- | --- |
| `SELECT ... INTO`、`VALUES ... INTO`、`SET :A = ...` | 含一行的 `rows`，或不含行表示“未找到” |
| `OPEN` | `rows`，由各 `FETCH` 语句依次取得 |
| `FETCH`、`CLOSE` | 游标已打开时无需任何内容；但也可以有自己的条目 |
| `DESCRIBE`、`PREPARE ... INTO` | `columns`，见下文 |
| 带宿主变量的 `CALL` | `sqlcode`，以及列出它所改变的变量的 `sets`：`sets = { WS-RATE = 1.08 }` |
| Pro*COBOL 的 `EXECUTE BEGIN ... END;`（PL/SQL 块） | 与 `CALL` 相同：`statement = "EXECUTE BEGIN ..."` |
| Pro*COBOL 的 `CALL ... INTO` | 与 `CALL` 相同，另加含一行的 `rows`，给出返回的值，或不含行 |
| Pro*COBOL 的带 `RETURNING ... INTO` 的 `INSERT`、`UPDATE`、`DELETE` | 与 `SELECT ... INTO` 相同：含一行的 `rows`，或不含行表示“未找到” |
| 其他任何语句 | `sqlcode`；没有条目时，按 `other-sql` 所述 |

有 `rows` 时，若没有 `sqlcode` 则为 0。一行为每个宿主变量给出一个值，对结构则为其中每个数据项给出一个值。表在每个出现中得到一行。`{ null = true }` 需要指示变量，并使该变量保持原值。还可以有以下内容：

- `sqlstate`：没有它时，对 0 和“未找到”分别为 `00000` 或 `02000`。对任何其他 `SQLCODE`，如果没有它而某个程序使用了 `SQLSTATE`，就是错误。
- `row-count`：用于 `SQLERRD(3)`，规则相同，在 `INSERT`、`UPDATE`、`DELETE` 和 `MERGE` 之后。
- `message`：用于 `SQLERRM`，没有它时为空。

一个条目可以只针对语句所用宿主变量的特定值，对 `OPEN` 还包括游标查询中的宿主变量。文本相同的其他条目针对其他值：

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number or { null = true }
rows = [["SMITH"]]
```

`with` 中的名字按语句中的写法书写；表中的一个写作 `"NAMES(2)"`，结构中的一个写作 `"REC.ID"`。如果语句没有使用它，就是错误。

在 `OPEN ... USING` 中，`with` 里的名字是游标查询的宿主变量的名字。`USING` 中的表为它的每个元素给出一个值，即 `NAME(1)` 到 `NAME(n)`：`n` 是 `FOR :n OPEN` 中的数目，没有它时为最小那张表的全部元素。答案写不写 `FOR :n` 都可以。

### 多行，以及非下一行

带 `PRIOR`、`FIRST`、`LAST`、`CURRENT`、`BEFORE`、`AFTER`、`ABSOLUTE` 和 `RELATIVE` 的 `FETCH` 需要带 `SCROLL` 的游标。越过两端的 `FETCH` 之后游标所在的位置，按 Db2 的 SQL Reference 处理。该文档对最后一行之后的 `NEXT` 和第一行之前的 `PRIOR` 给出了两种说法，所以此时与之相关的 `FETCH` 需要自己的条目。

| | Db2：`FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle 和 HiRDB：带表的 `FETCH C INTO ...` |
| --- | --- | --- |
| 行数 | 按 `FOR` 所述，否则与上一个行集相同 | 与最短的表相同，或按 `FOR :N FETCH` 所述 |
| 剩余行少于此数 | 放入表中，并且结果为“未找到” | 相同 |
| `SQLERRD(3)` | 本次 `FETCH` 的行数 | 游标到目前为止的全部行数 |

由语句的形式决定，而不是由 `--sql` 决定。行集需要游标上的 `WITH ROWSET POSITIONING`。如果之前的行数不足，`PRIOR ROWSET` 给出 `SQLCODE` 20237。

在最后一行之后以及 `FETCH LAST` 之后，Db2 在 `SQLERRD(1)` 和 `SQLERRD(2)` 中给出带 `INSENSITIVE` 或 `SENSITIVE STATIC` 的游标有多少行。这里只把 `SQLERRD(2)` 设为该数字。此时查看 `SQLERRD(1)` 的程序会被停止：SQL Reference 说它也含有该数字，而其他文档说两者合为一个双字。在不清楚 Db2 是否在那里给出该数字时，查看其中任何一个的程序也会被停止：

- 在另一个停在最后一行上的 `FETCH` 之后；
- 对于没有 `INSENSITIVE` 和 `SENSITIVE STATIC` 的游标，此时取决于 Db2；
- 在有自己条目的 `FETCH` 之后。

带表的 `SELECT ... INTO` 在行数少于出现次数时需要 `sqlcode`，因为文档没有说明这种情况。带表的 `INSERT`、`UPDATE`、`DELETE` 和 `EXECUTE` 是一次执行，行数取最短的表，或按 `FOR :N INSERT`、`FOR :N ROWS`（Db2）或 `BY :N ROWS`（HiRDB 的 `EXECUTE`）所述。对 `INSERT ... VALUES`，如果其条目没有 `row-count`，则 `row-count` 就是该数字。`statement` 可以省略语句前的 `FOR :N`。

### Pro*COBOL 的伪类型

`SQL-CURSOR`、`SQL-CONTEXT`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 和 `SQL-BFILE` 是 Pro*COBOL 的伪类型，用于没有 PICTURE 的宿主变量（G Table 4-6，4-12、4-25、6-23、12-6、13-5）。预编译器把它们换成什么，手册大多没有说明：`SQL-CURSOR` 变量「在 Pro*COBOL 生成的代码中实现为一个 COBOL 组项」（6-22），但没有给出它的字段；其余的是指向 `ALLOCATE` 所分配内存的句柄（E-7、E-37）。查过 8.0.5 到 26 的 Programmer's Guide、12.1 到 23 的 Release Notes、Precompilers 1.8 Programmer's Guide 和 Pro*COBOL 1.8 Supplement：没有哪个版本说得更多。这里把它们当作不透明的句柄：`SQL-CONTEXT` 占 4 字节，与手册示例中传给子程序、在子程序里重新声明为 `SQL-CONTEXT` 的 `S9(9) COMP` 项相同（12-5、12-6），并作为 9 位的带符号二进制数；其余的与方言的地址等长，并作为指针项，所以 COBOL 语句不对它们做运算，输入的描述也不会把值放入它们。

### Pro*COBOL 的句柄与运行时上下文

`ALLOCATE :v` 和 `FREE :v` 接受 `SQL-CURSOR`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 或 `SQL-BFILE` 的宿主变量，`CONTEXT ALLOCATE :c` 和 `CONTEXT FREE :c` 接受 `SQL-CONTEXT` 的宿主变量（E-7、E-14、E-15、E-37、13-6）；其他类型的变量被拒绝。它们都不访问数据库：`ALLOCATE` 把一个不为 0 的新句柄放入变量，`FREE` 把它交还。`CONTEXT FREE` 把空指针（0）放入变量（E-15）；`FREE` 不这样做，因为手册没有这样说。对没有分配或已经释放的句柄执行 `FREE` 会使运行停止，因为手册只说它必须已经分配（E-15、E-37）。定位器表的 `ALLOCATE` 和 `FREE` 作用于 `FOR :n` 所说的那么多个元素，没有 `FOR` 时作用于全部（13-6）。

`CONTEXT USE :c` 和 `CONTEXT USE DEFAULT` 像 `WHENEVER` 一样，作用于源代码中位于其后的可执行语句（12-6、E-15）。每个运行时上下文有自己的连接（12-7 的示例 1），因此这里也有自己的预编译语句、打开的游标和描述符：在一个上下文中打开的游标，在另一个上下文中不是打开的。在 `CONTEXT USE :c` 之后、而 `:c` 没有分配时执行语句，会使运行停止（12-6、E-15）。

`ENABLE THREADS` 需要预编译选项 THREADS=YES，否则被拒绝（E-27）。它必须执行一次，且在所有其他可执行语句之前（12-6、E-27）；第二次执行，或在其他语句之后执行，会使运行停止，因为手册没有说是哪个错误。THREADS=YES 时，除 `ENABLE THREADS`、`CONTEXT ALLOCATE` 和 `CONTEXT FREE` 外，每个可执行语句都必须位于某个上下文（不是 `DEFAULT`）的 `CONTEXT USE` 之后，否则像预编译器一样拒绝（12-5、14-29）。线程本身不在这里启动：启动线程的是 COBOL，不是 SQL。

游标变量的 `FETCH :cv` 和 `CLOSE :cv` 能被解析，但被拒绝：游标变量的查询是在 PL/SQL 块或存储过程中打开的（6-22 到 6-26），两者都不给出它的行。

### Pro*COBOL 的 LOB

`SQL-BLOB`、`SQL-CLOB` 或 `SQL-NCLOB` 的定位器由 `ALLOCATE` 得到一个空的 LOB（13-5）；`SQL-BFILE` 的定位器在 `LOB FILE SET` 或某个语句给它文件之前没有文件（13-6）。把 LOB 取进这种宿主变量的语句，从它的回答中取值：CLOB 或 NCLOB 是文本，BLOB 是文本或 `{ hex = "..." }`，BFILE 是 `"directory/filename"`，在第一个 `/` 处分开。NULL 是未初始化的定位器，不需要指示变量（13-8）。反过来，`VALUES` 或 `WITH` 中的定位器给数据库的是 CLOB 的文本、BLOB 的字节的十六进制（每个字节两位大写数字）或 `directory/filename`，未初始化时为 NULL。`SQL-ROWID` 的宿主变量同样保存回答给它的文本。

BFILE 的文件写在输入的描述中，按 `LOB FILE SET` 或 `BFILENAME` 给出的 `DIRECTORY` 别名和 `FILENAME` 查找，两者必须完全相同，大小写也要相同：

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # 或文本
```

LOB 语句（13-8 到 13-19、E-42 到 E-50）不访问数据库就执行。数量和偏移量对 BLOB 和 BFILE 以字节计，对 CLOB 和 NCLOB 以字符计；偏移量从 1 开始，默认也是 1（13-7、13-8）：

- `READ` 从偏移量处读入缓冲区。缓冲区的长度是 `WITH LENGTH`，否则是宿主变量的长度、`VARCHAR` 的文本部分，或 `EXEC SQL VAR` 的长度字段之后的部分；字符按 UTF-8 放入，只放得下的那么多。数量为 0 或大于缓冲区时按轮询方式读：每个 `READ` 给出下一段，到达末尾的那一段给出 NOT FOUND（1403，或 MODE 规定的值），数量是这最后一段的长度（13-15、13-20）。一次读完时，只有偏移量在末尾之后才给出 NOT FOUND。定长缓冲区中的 CLOB 用空格补齐；BLOB 则保留缓冲区其余部分原样。BFILE 必须已由该定位器打开（13-16）。
- `WRITE` 把缓冲区写到偏移量处，带 `APPEND` 时写到末尾；如果位置在末尾之后，先填零字节或空格。`ONE`（默认）写入数量所指的部分，缓冲区必须有这么多；`FIRST`、`NEXT` 和 `LAST` 把每段接在上一段之后写入，`LAST` 把总数放进数量，总数不得少于 `FIRST` 的数量（13-17）。带偏移量的 `NEXT` 和 `LAST` 被拒绝，因为手册中那里没有偏移量。
- `COPY` 和 `LOAD FROM FILE` 到源的末尾就停止，不报错，空隙用零字节或空格填充（13-10、13-14）。`LOAD` 把文件的字节作为 UTF-8 不经转换放入 CLOB，并像 `READ` 一样要求 BFILE 已由该定位器打开；手册没有对 `LOAD` 这样说。
- `ERASE` 用零字节或空格覆盖到末尾为止，并返回覆盖了多少（13-12）；`TRIM` 到比当前长度更长是错误（13-17）；`APPEND` 追加同一类型的 LOB（13-8）。
- `ASSIGN` 使两个定位器指向同一个 LOB 或文件（13-9）；BFILE 只对打开它的那个定位器是打开的（13-14）。
- `CREATE TEMPORARY` 给出一个空的临时 LOB，`FREE TEMPORARY` 释放它，并使定位器成为未初始化（13-10、13-13）。
- `OPEN` 以 READ ONLY（默认）或 READ WRITE 打开 LOB，`CLOSE` 关闭它；对内部 LOB 这属于 LOB 本身，对 BFILE 属于定位器（13-14）。同时最多打开 32 个 LOB 和 10 个 BFILE，后者是 `SESSION_MAX_OPEN_FILES` 的默认值。`FILE CLOSE ALL` 关闭所有 BFILE（13-12）。
- `DESCRIBE` 把各属性放入对应的宿主变量，SQLERRD(3) 给出个数（13-18、13-19）。`DIRECTORY` 和 `FILENAME` 被截断以适应宿主变量，此时其指示变量得到原来的长度。`CHUNKSIZE` 被拒绝，因为它由数据库决定。
- `ENABLE BUFFERING`、`DISABLE BUFFERING` 和 `FLUSH BUFFER` 记录是否启用了缓冲；写入立即生效，但与 LOB Buffering Subsystem 一样，对这种定位器执行 `ASSIGN`、`READ`、`WRITE` 以外的语句、写到末尾之后、在 `FLUSH` 之前 `DISABLE BUFFERING` 以及在 `FLUSH` 之前 `COMMIT` 都被拒绝（13-7、13-11）。

手册称为错误、但没有说是哪个错误的，会使运行停止：未初始化的 LOB 或 BFILE；未分配的定位器；`APPEND`、`ASSIGN` 和 `COPY` 中类型不同；只用于内部 LOB 的地方用了 BFILE，或反之；写入以 READ ONLY 打开的 LOB 或写入 BFILE；关闭没有打开的东西；LOB 打开时 `COMMIT`（13-9）；以及一个语句中混用不同数据库的定位器（13-7）。手册没有说明的情况也使运行停止：修改 `ALLOCATE` 给出的、不属于任何表的空 LOB；修改其行没有被锁定的表中的 LOB（锁定由 `FOR UPDATE`，或由给出它的 `RETURNING` 所在的 `INSERT` 或 `UPDATE` 完成，13-5）；在其事务由 `COMMIT`、`ROLLBACK` 或数据定义语句结束之后使用表中 LOB 的定位器（13-3）；以及打开已经打开的东西。`ROLLBACK` 丢弃打开着的 LOB（13-9）。超过 4 GB 的数量或偏移量也是错误（13-7）。

### Pro*COBOL 的 COMMIT

`COMMIT` 的 `COMMENT 'text'` 和 `FORCE 'text' [, integer]` 是二选一，`RELEASE` 写在 `COMMIT [WORK]` 或 `COMMENT` 之后，不在 `FORCE` 之后（G E-11）：
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`。
带 `COMMENT` 的 `COMMIT` 与普通 `COMMIT` 一样结束当前事务；`COMMIT FORCE` 只提交处于 in-doubt 状态的那个事务，不影响当前事务，所以不会关闭 FOR UPDATE 的游标（G 3-17、E-11）。

### DESCRIBE

只填写 Db2 的 `SQLDA`，并带有列名：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` 和 `length` 是 `SQLTYPE` 和 `SQLLEN`，对十进制数是精度和小数位数。不是查询的语句有 `columns = []`。带 `columns` 的条目只用于 `DESCRIBE`，所以 `OPEN` 需要另一个带 `rows` 的条目。如果 `SQLN` 小于列数，只有 `SQLD` 说明这一点；如果数据库会这样做，请加上 `sqlcode = 236`。字符或图形字符的列（`SQLTYPE` 448 到 473）需要其 `ccsid`，它放入 `SQLDATA` 的最后两个字节；对 `FOR BIT DATA` 为 65535。大对象被拒绝（报错）。带描述符的 `OPEN`、`FETCH` 和 `EXECUTE` 需要作为指针的 `SQLDATA` 和 `SQLIND`。长 8 字节、以 `X'0000'` 开头、第 5 和第 6 字节为标志 `X'0001'` 的 `SQLNAME` 描述一个宿主变量数组，第 7 和第 8 字节是其元素个数：行集的 `FETCH` 需要它们，单行的 `FETCH` 填入第一个元素，`EXECUTE ... FOR n ROWS` 从每个数组取 `n` 个。此时最后一个 `SQLVAR` 用于行数，带标志 `X'0002'`。

### Pro*COBOL 的描述符

使用 `--precompiler-option DYNAMIC=ANSI`（或 `MODE=ANSI`）时，Pro*COBOL 自行保存 ANSI 动态 SQL 的描述符：
`ALLOCATE`、`DEALLOCATE`、`SET` 和 `GET DESCRIPTOR`，`DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`，以及 `EXECUTE` 和 `OPEN` 的 `USING [SQL] DESCRIPTOR`，以及 `FETCH` 的 `INTO [SQL] DESCRIPTOR`（Pro\*COBOL Programmer's Guide 10.2，第 10 章）。`EXECUTE` 和 `OPEN` 的 `INTO DESCRIPTOR` 会被拒绝：手册没有说明 `RETURNING` 的宿主变量属于哪个描述符。没有该选项时它们会被拒绝。描述符在程序运行期间一直存在；`GLOBAL` 的对所有文件可见，`LOCAL` 的（默认）只对分配它的文件可见。

`DESCRIBE OUTPUT` 需要带 `columns` 的回答，每一列写明数据库对该列的说明：

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` 是数据库给出的类型码：`TYPE_CODE=ORACLE` 时为 Oracle 类型，`TYPE_CODE=ANSI` 时为 Table 10-1 的 ANSI 码或 Oracle 码的相反数。`oracle-length` 是 `LENGTH`，NCHAR 时按字符计，其余按字节计。其余为可选项：`precision`、`scale`、`nullable`（列可以为 NULL 时为 1）、`octet-length`、`internal-length`、`character-set`、`national-character`（NCHAR 或 NVARCHAR2 为 2，字符列为 1，其余为 0）。一列要么写 Db2 的 `type` 和 `length`，要么写这些，不能都写。`DESCRIBE INPUT` 给出 `COUNT` 和绑定变量的名字，即语句文本中的写法。

Oracle 动态 SQL Method 4 的 SQLDA 是程序自身声明的一个组项，名字不带冒号和引号： `DESCRIBE [SELECT LIST FOR] statement INTO group`、 `DESCRIBE BIND VARIABLES FOR statement INTO group`，以及 `OPEN`、 `EXECUTE` 和 `FETCH` 的 `USING DESCRIPTOR group`（Pro\*COBOL Programmer's Guide 10.2，第 11 章；尚未支持的内容见 `docs/todo.md` #22）。 `DESCRIBE BIND VARIABLES FOR` 从已准备语句的文本中取得占位符的名字，所以不需要回答。 `DESCRIBE SELECT LIST FOR` 需要带 `columns` 的回答，与 `DESCRIBE OUTPUT` 相同；对 SQLDA 而言 `nullable` 是必需的，NUMBER 列还需要 `precision` 和 `scale`。 `OPEN` 和 `EXECUTE ... USING DESCRIPTOR` 从 SQLDA 指向的缓冲区读取绑定变量的值，并按语句文本中的名字匹配回答； `FETCH ... USING DESCRIPTOR` 按 SQLDA 给出的类型和长度把各行放入这些缓冲区。

### 同一源文件的程序

游标和已准备的语句可以由同一源文件中的所有程序使用，并且一个游标在其中只能声明一次。三种预编译器的文档都这样说明。如果查询带有宿主变量，在 `DECLARE` 所在程序以外的程序中执行 `OPEN` 会被拒绝（报错），因为没有说明此时指的是哪些宿主变量，除非 `OPEN` 带有 `USING`。`USING` 的宿主变量按一一对应给出查询中宿主变量的值，与 Db2 SQL Reference 中的 `DECLARE CURSOR` 相同；在条目中它们仍使用查询中的名字。

### COMMIT 之后，以及 SQLCA

在 `COMMIT` 之后，不带 `WITH HOLD` 的游标，以及在 `ROLLBACK` 之后的任何游标，可能关闭也可能不关闭，取决于数据库。所以此时 `FETCH` 需要自己的条目。出于同样的原因，打开已打开的游标是错误。

`SQLCA` 的拷贝簿必须能被找到，需要 `--preprocess`，内置的则需要 `--sql`。使用 `--sql hirdb` 时，不需要拷贝簿它也存在，因为 HiRDB 的预处理器会加入它；所有程序中是同一个。对于地址为 64 位的方言，它被拒绝（报错），因为其中的数字取决于操作系统。

### Pro*COBOL 的选项

改变程序行为的 Pro*COBOL 选项，按其命令行的写法给出：`--precompiler-option MODE=ANSI`（可重复），或在 `cobaltite.toml` 的 `[source]` 或 `[[override]]` 中写 `precompiler-options = ["MODE=ANSI"]`。它们只用于 `sql = "oracle"`。命令行上的排在项目的之后。MODE 设定其 Table 14-1 中的选项，除非这些选项在同一层或更后一层给出（Pro\*COBOL Programmer's Guide 10.2，14-3）。一个都没有时，按 MODE=ORACLE。

| 选项 | 改变什么 |
|---|---|
| `MODE` | ORACLE、ANSI、ANSI14 或 ANSI13（也可写 ISO、ISO14、ISO13），设定其余选项（Table 14-1）。ANSI 和 ANSI14 时，状态变量是 `SQLCODE`、`SQLSTATE` 还是 SQLCA，取决于声明了哪些、声明在哪里，按 Table 8-5（8-28）；它不支持的组合会被拒绝。ANSI 时已打开的游标不会再次打开（5-11），没有指示变量时截断文本不算错误（5-5）。 |
| `CLOSE_ON_COMMIT` | YES：COMMIT 和 ROLLBACK 关闭所有没有 WITH HOLD 的游标（5-11、14-11）。 |
| `DECLARE_SECTION` | YES：只有 Declare Section 中的数据项才是宿主变量（2-15、14-13）。 |
| `END_OF_FETCH` | 100 或 1403：没有行时的 `SQLCODE`（14-14）。描述中的 `not-found` 优先。 |
| `DYNAMIC`、`TYPE_CODE` | ANSI：用于 ANSI 动态 SQL 的描述符（10-9）。 |
| `UNSAFE_NULL` | YES：没有指示变量时，NULL 使宿主变量保持原样，其内容随后视为未知（5-4、14-30）。只能与 MODE=ORACLE 一起用。 |
| `THREADS` | YES：允许 `ENABLE THREADS`，且每个可执行语句都必须位于某个运行时上下文的 `CONTEXT USE` 之后（12-5、14-29）。它不是 MODE 的微选项；默认值为 NO。 |

只影响列表、消息或运行速度的选项（如 HOLD_CURSOR）不起作用；其他选项会被拒绝，手册不允许同时出现的取值也会被拒绝。源代码中的 `EXEC ORACLE OPTION` 只能写那些不起作用的选项，因为手册规定上表中的选项只能来自命令行或配置文件。MODE=ANSI14 时，手册在 3-11 和 3-12 说 COMMIT 和 ROLLBACK 关闭所有游标，而其 Table 14-1 说 CLOSE_ON_COMMIT 为 NO：这样的游标可能已关闭，对它的 FETCH 需要描述中给出回答。

## 查找动态 SQL

桌面应用程序在 **Data** 下的 **Execute to find SQL…** 中做同样的事，并在其图中显示表。在命令行上，`cobaltite sql --input a.toml --input b.toml PROG.cbl` 为每个描述执行一次程序，并打印程序拼出的语句及其表：

```
PROGRAM PROG
  PROG.cbl:21:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM CUST2023
          with a.toml
      DELETE FROM CUST2024
          with b.toml
  PROG.cbl:28:5: PREPARE S1 FROM :TXT
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes CUST2023, with a.toml
      CLEAR writes CUST2024, with b.toml
```

前一组表总是成立。后一组只是这些输入所导致的结果：其他输入可能导致其他 SQL，所以未知的部分仍标为未知。程序显示的内容不会列出。程序写的文件会被写出，并供下一个输入使用。

如果某个描述缺少内容，程序就在那里以错误结束。到那时为止找到的内容仍会打印，退出状态为 3。这往往正是编写描述的方法：错误会说明下一步需要什么。使用 `--all` 时，还会按执行顺序打印每个 SQL 语句，以及其宿主变量的值。

描述中没有的参数对 `cobaltite sql` 也存在，就像它对整个参数写了 `rest = "unknown"` 一样。文本部分来自这种字节的动态语句，在打印时每个未知的部分写作 `…`，其表由其余部分找出，例如 `CLEAR writes CUST2023, from part of the text, with a.toml`。其余部分不做任何猜测：语句做什么是未知的，因此它放入 SQLCA 或宿主变量中的内容也是未知的，使用这些内容（如 WHENEVER 所做的那样）会结束程序。这种语句的游标不能打开，也不能被描述。全部来自这种字节的语句是未知的 SQL。

对于 Pro*COBOL（`--sql oracle`），其后用 `@` 指名数据库链接的表或过程，例如 `SCOTT.EMP@REMOTE.EXAMPLE.COM`，显示为 `SCOTT.EMP through the database link REMOTE.EXAMPLE.COM`。对于其他数据库，`@` 是名字的一部分。
对 Pro*COBOL，`AT` 和数据库名写在答案所对应的语句前面：`AT REMOTE DELETE FROM T1` 需要 `statement = "AT REMOTE DELETE ..."`，因为 `DELETE ...` 的答案是给默认数据库的。用 `AT :DB-NAME` 时写成 `"AT :DB-NAME DELETE ..."`，再用 `with = { DB-NAME = "ORACLE1" }` 区分不同的数据库。游标的 `OPEN` 带有其 `DECLARE` 的 `AT`；`PREPARE`、`EXECUTE` 和 `DESCRIBE` 带有其语句的 `DECLARE STATEMENT` 的 `AT`。`COMMIT` 和 `ROLLBACK` 只关闭同一数据库上的游标。表显示为 `EMP at the database REMOTE`。

## Micro Focus 的指令

不读 Micro Focus IDE 的项目文件（`.cblproj`、`.mfproj`），也不读其项目属性中的设置，例如其中的 `DIALECT`。这类设置所表达的内容，写成 Micro Focus 的指令：每条指令是 `$SET` 之后的文本，写在 `cobaltite.toml` 或命令行中。它们只用于方言 `mf`。

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives 'DIALECT"OSVS" USE"proj"' PROG.cbl
```

`DIRECTIVES"file"`、`DIR"file"` 和 `USE"file"` 在其所在之处读入一个指令文件。文件先在项目文件夹中找（命令行时为当前文件夹），再到环境变量 `COBDIR` 的文件夹中找；名字没有扩展名时先试 `.dir`。

指令按 Micro Focus 手册（Visual COBOL 8.0 的 GUID-BC811861）的顺序生效，后面的覆盖前面的：

1. `cobol.dir`：先在当前文件夹中找，再到 `COBDIR` 下的 `etc` 中找；给出 `NOCOBOLDIR` 时不读。
2. `$COBDIR/etc/cobopt` 中的 `-C` 选项，然后是环境变量 `COBOPT` 中的。手册注明这两项仅适用于 UNIX，所以只在 UNIX 上读取。
3. `cobaltite.toml` 的指令和命令行的指令。
4. 源程序中的 `$SET`。
