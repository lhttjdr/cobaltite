# 程序调用编译器库的例程时

本文是英文版 [`docs/using/library-routines.md`](../../using/library-routines.md) 的翻译，以英文版为准。

程序调用编译器自带的例程（如 `CBL_GET_OS_INFO`、`PC_PRINT_FILE`、`X"91"`、`C$SLEEP`、`CEEDAYS`），而 Cobaltite 没有该例程时，应该做什么。

相关：[设计](../../../design/library-routines.md) · [CALL 被拒绝时](calls.md) · [对调用的回答](input/README.md#调用) · [文档目录](../README.md#文档目录)

**每个这样的 `CALL` 在第一条语句之前以警告列出，运行到达其中一个时在那里结束，有 `ON EXCEPTION` 时也是如此。** Cobaltite 不知道程序所在的系统是否有该例程，所以不替您选择分支。`cobaltite run`、编译的程序和 Java 都是如此，适用于 Micro Focus、GnuCOBOL 和 IBM。

```cobol
identification division.
program-id. PRINTIT.
procedure division.
display "start"
call "PC_PRINT_FILE" on exception display "no printer" end-call
display "end"
stop run.
```

```
PRINTIT.cbl:5:1: warning: CALL "PC_PRINT_FILE": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. The run ends there if it is reached, also with ON EXCEPTION
start
PRINTIT.cbl:5:1: not supported: CALL "PC_PRINT_FILE", a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place, or [[calls]] with program = 'PC_PRINT_FILE' in the description of the input (--input) answers it, with missing = true so that ON EXCEPTION is taken
```

## 应该做什么

| 办法 | `run`、编译的程序 | Java |
| --- | --- | --- |
| [给出同名的程序](#用程序代替例程) | 可以；GnuCOBOL 和编号不行 | 可以；GnuCOBOL 和编号不行 |
| 用 `[[calls]]` [回答调用](#回答调用) | 可以 | 不行 |
| 用 `missing = true` [执行 `ON EXCEPTION`](#执行-on-exception) | 可以 | 不行 |

在 Java 中，编号和 GnuCOBOL 的例程没有代替的办法。

### 用程序代替例程

写一个与例程同名的小程序，与其他程序一起给出，如 `cobaltite run --format FREE --dialect MF PRINTIT.cbl PC_PRINT_FILE.cbl`：

```cobol
identification division.
program-id. PC_PRINT_FILE.
procedure division.
display "printed"
goback.
```

- 对 GnuCOBOL 没有用：即使有同名的程序，cobc 3.2 也调用自己的例程，所以运行同样在那里结束。
- 用这样的程序代替 `CBL_EXIT_PROC` 或 `CBL_ERROR_PROC` 时不登记任何过程：退出过程或错误过程不会执行。

### 回答调用

输入描述说明 `CALL` 做什么，如 `cobaltite run --format FREE --dialect MF --input in.toml PRINTIT.cbl`；编译的程序从 `COBALTITE_INPUT` 读取：

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
return-code = 0
repeat = true
```

编号按源程序中的写法书写，数字用大写：

```toml
format = 1

[[calls]]
program = 'X"91"'
return-code = 0
repeat = true
```

**使用描述时，程序需要的一切外部内容都必须写在其中：**日期、文件以及其他缺少的程序。没有描述时能运行的程序，可能在 `ACCEPT ... FROM DATE` 处停止，直到描述中有 `now`。

### 执行 ON EXCEPTION

如果程序所在的系统没有该例程（如 UNIX 上的 `PC_FIND_DRIVES`），`ON EXCEPTION` 就是正确的分支：

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
missing = true
repeat = true
```

## 在运行之前找出它们

- `check` 以提示报告每一个 `CALL`、`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM`，`lint` 以警告报告：规则 `CAL003`，`lint.call.library-routine`（[lint](lint.md)）。
- `check --for run` 使用该规则的严重程度，警告或错误时退出码为 1。`[lint]` 中的 `rules = { CAL003 = "info" }` 或注释 `cobaltite-lint: allow CAL003` 可以改变它。
- `analyze` 的图中有带例程页面的 `Routine`。
- 数据项中的名字只在其值已知时报告。否则运行在 `CALL` 处结束，之前没有警告。使用 `CHARSET"EBCDIC"` 时，数据项中的字节 `X"91"` 同时也是字母 `j`：先取名为 `j` 的程序，或 `[[calls]]` 中对 `j` 的回答。都没有时，运行在 `CALL` 处结束，有 `ON EXCEPTION` 也一样。字面量或常量 `X"91"` 总是编号，`"j"` 总是名字。

## Cobaltite 有的例程

以下 Micro Focus 例程由 `run`、编译的程序和 Java 执行，所以不执行 `ON EXCEPTION`：

| 例程 | 页面 | 作用 |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52 | 改变数据项开头若干字节的大小写，字节数由长度给出 |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E | 对两个数据项按位运算，或把一个数据项按位取反；`RETURN-CODE` 保持不变 |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | 把八个字节合成一个字节的各位，以及反向操作 |
| `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE`, `CBL_FLUSH_FILE` | HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25 | 按偏移量和字节数读写文件：[字节流文件](#字节流文件) |
| `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE` | HRCLRHCALL1I, HRCLRHCALL1M, HRCLRHCALL1S, HRCLRHCALL3R | 给出文件的大小和日期，复制、删除和重命名文件：[文件、文件夹和名字](#文件文件夹和名字) |
| `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR` | HRCLRHCALL1N, HRCLRHCALL1R, HRCLRHCALL1H, fhdire (Server Express 4.0 SP2), HRCLRHCALL2C | 创建、删除和切换文件夹，并给出当前文件夹 |
| `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME`, `CBL_LOCATE_FILE` | HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T | 拆开文件名，组成文件名，并按环境变量查找文件 |
| `CBL_ALLOC_MEM`, `CBL_FREE_MEM` | HRCLRHCALL1B, HRCLRHCALL27 | 按程序给出的大小分配内存，并收回它：[内存](#内存) |

```cobol
identification division.
program-id. TEXTS.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
call "CBL_TOUPPER" using s by value 3 on exception display "no routine" end-call
display s
stop run.
```

```
ABCdef
```

- **同名的程序或 `[[calls]]` 的回答仍然优先。** 用 `missing = true` 时执行 `ON EXCEPTION`。
- **在运行之前拒绝，即使运行不会到达该 `CALL`**，`check` 也会报告：参数过少或过多、`OMITTED`、长度 `BY REFERENCE` 或放在不是 4 字节（`P64` 时可为 8 字节）二进制整数的数据项中，以及在 `CHARSET"EBCDIC"` 下使用大小写例程（HRCLRHCALL13）。请按页面的形式书写，如 `using s by value length of s`。带这种 `CALL` 的程序见[下文](#早期构建与现在的结果)。
- **在 `CALL` 处拒绝**：超出记录末尾的长度，或负的长度。
- **大小写例程只改变字母 `a` 到 `z` 和 `A` 到 `Z`。** 大于 127 的字节（如“é”中的）保持不变。例程不核对长度与数据项：更长的长度也会改变数据项之后的字节，直到记录末尾（BKPPPPLIBRS092）。如果只指该数据项，请给出 `length of s`。
- **没有页面说明**大小写例程如何处理第二个字节是字母的双字节字符，如 Shift_JIS 的“ア”X"8341"（[UCA042](../unspecified-behaviour.md#已登记的点)），以及两个参数重叠时的结果（`UCA044`）。遇到时运行结束；`--unspecified UCA042=unguaranteed` 保留这样的字符不变，并给出警告。如果数据是 Shift_JIS，请给出 `--encoding Shift_JIS`（或数据的编码），源程序只有 ASCII 时也一样：没有给出或为 UTF-8 时，只要字节不是 UTF-8，任何大于 127 的字节之后会改变的字母都会使运行结束。
- **使用调用约定 1024 时**，这样的 `CALL` 被拒绝（[UCA021](../unspecified-behaviour.md#已登记的点)）。请在 `SPECIAL-NAMES` 中写 `CALL-CONVENTION 0 IS STD`，并写 `CALL STD "CBL_TOUPPER"`。Java 拒绝指令 `DEFAULTCALLS"1024"` 本身：在那里请去掉它。
- **在 Java 中**名字必须是字面量。名字在数据项中时，运行在 `CALL` 处结束。

## 早期构建与现在的结果

除非表中另有说明，编译的程序和 Java 也是如此。

| 程序 | 早期 | 现在 |
| --- | --- | --- |
| 对 Cobaltite [有的](#cobaltite-有的例程)例程的 `CALL`，带 `ON EXCEPTION` | 不作提示就执行该分支，退出码 0，数据项不变 | 执行例程，不执行该分支。要保留该分支，用 `missing = true` 回答调用 |
| 同上，没有 `ON EXCEPTION` | `there is no program "CBL_TOUPPER"` | 执行例程 |
| 对 `CBL_DELETE_FILE`、`CBL_RENAME_FILE`、`CBL_COPY_FILE`、`CBL_CREATE_FILE`、`CBL_WRITE_FILE` 或文件夹例程的 `CALL`，带 `ON EXCEPTION` | 执行该分支，文件不变 | 真正删除、重命名、替换、清空或写入文件，或创建、删除文件夹（`CBL_CREATE_FILE` 会清空已有的文件）：请在单独的文件夹中运行这样的程序，或使用 `--input`，这样它只能使用其中写出的文件 |
| 对这些例程的、其页面不允许的 `CALL`（如没有长度），带 `ON EXCEPTION` | 执行该分支；没有到达该 `CALL` 时可以运行 | 在运行任何内容之前拒绝：按页面的形式书写 `CALL`，或用 `missing = true` 回答它；Java 只能用前一种 |
| 未到达的分支中的 `CALL "CBL_ALLOC_MEM"` 或 `"CBL_FREE_MEM"`，其指针低于 01 层、数据项不是指针、数字 `BY REFERENCE` 传递，或参数个数不同 | 可以运行，并有警告 | 在运行任何内容之前拒绝：按[内存](#内存)中的形式书写 `CALL`；指针低于 01 层时也可用 `--unspecified UCA074=unguaranteed` |
| 地址为 4 字节时，循环中的 `ALLOCATE` 和 `FREE` | 总计 4 GiB 后以 `there are no more addresses` 结束 | 可以运行 |
| 多个大小不是 2 的幂的 `ALLOCATE`，例如三个 300000000 字节的块 | 第三个得到 `NULL`，因为每个都按下一个 2 的幂计算 | 都能得到：按所要求的字节数计算，合计不超过 1 GiB |
| `CALL "CBL_READ_FILE" ... RETURNING RC(I)` 或对其他这类例程的 `CALL`，而例程改变了 `I`：[示例](#returning-之后的数据项) | 状态放入新的 `I` 所指的元素；编译的程序放入旧的 `I` 所指的元素 | 放入 `CALL` 开始时 `I` 所指的元素。需要另一个时，在 `RETURNING` 之后使用没有下标的数据项，`CALL` 之后再 `MOVE` 到 `RC(I)` |
| `CALL "SQLNUL" USING V T S(T)`，或 `"SQLPRC"`、`"SQLPR2"`、`"SQLGLM"`、`"SQLGLS"`，其中一个输出是后面参数的下标 | `run` 把后面的参数放到新的 `T` 所指之处；编译的程序和 Java 放到旧的 `T` 所指之处 | 都放到 `CALL` 开始时 `T` 所指之处。需要另一个时，使用没有下标的数据项，`CALL` 之后再 `MOVE` 到 `S(T)` |
| 这些例程的 `RETURNING RC(I)`，其中 `I` 超出范围；或参数在没有存储的 `LINKAGE` 记录中 | `run` 和 Java 在文件已经创建、清空或删除之后才结束运行 | 运行在触及文件之前结束，消息相同 |
| 对这些例程的 `CALL` 中有第二个字节是字母的字符（如 Shift_JIS 的“ア”），或两个参数重叠，带 `ON EXCEPTION` | 执行该分支 | 运行在 `CALL` 处结束：`--unspecified UCA042=unguaranteed`（`UCA044`）接受它，或用 `missing = true` 执行该分支；Java 只能用前一种 |
| 同上，长度超出记录的末尾 | 执行该分支 | 运行在 `CALL` 处结束：给出数据项的长度，或用 `missing = true`，后者 Java 不接受 |
| 对 Cobaltite 没有的例程的 `CALL`，带 `ON EXCEPTION`，用字面量或数据项 | 不作提示就执行该分支，退出码 0 | 运行在 `CALL` 处结束 |
| 同上，没有 `ON EXCEPTION` | `there is no program "PC_PRINT_FILE"` | 同样在那里结束，并指出例程及其页面 |
| `CALL` 在没有到达的分支或段落中 | 可以运行 | 可以运行，并有警告 |
| 对例程的 `SET ... TO ENTRY` | Micro Focus：`there is no program`，Java 在翻译时拒绝；GnuCOBOL：空地址 | 运行在那里结束，并指出例程 |
| `CALL X"91"` 和其他编号 | 关于 UTF-8 字符的消息；Shift_JIS 源程序中的 `X"A7"` 和 `X"B0"` 则执行 `ON EXCEPTION` | 运行在那里结束，并指出编号及其页面 |
| `CHARSET"EBCDIC"`：`CALL` 内容为 `X"91"` 或 `"j"` 的数据项，或字面量、常量 `X"91"`，且没有程序 `j`；其他编号相同，如 `X"E5"` 和 `V` | 不加说明地走 `ON EXCEPTION`，退出码 0，或报告 `there is no program "j"` | 运行在 `CALL` 处结束并给出编号。对数据项，请提供程序 `j` 或为 `j` 回答该调用；对字面量和常量，请为 `X"91"` 回答。`missing = true` 走该分支 |
| `CANCEL X"91"` | 运行结束 | 什么也不做，与任何没有调用过的程序一样 |
| GnuCOBOL：给出的程序与例程同名 | 被调用 | 运行在 `CALL` 处结束：请给程序换个名字，或回答调用 |
| `cobaltite test` 的测试用例到达对 Cobaltite 没有的例程的 `CALL` | 有 `ON EXCEPTION` 时通过；没有时只有该测试用例出错 | 整个测试运行在那里以退出码 42 结束并指出该测试用例，与所有不支持的内容相同：随测试套件给出一个同名程序 |
| 对有这种 `CALL` 的程序执行 `check --for`、`lint` | 不报告 | 警告，退出码 1 |

带错误 `CALL` 的程序（这里没有长度）被拒绝时的消息：

```cobol
identification division.
program-id. FAULTY.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
display "start"
if s = spaces
    call "CBL_TOUPPER" using s on exception display "no routine" end-call
end-if
stop run.
```

```
FAULTY.cbl:9:5: not supported: CALL "CBL_TOUPPER" with 1 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53)
```

`X"41"` 是名字 `A`，不是编号：与以前一样是缺少的程序。

### RETURNING 之后的数据项

**状态放入 `CALL` 开始时下标所指的元素**，即使例程改变了该下标。这里文件把 2 放入 `i`：

```cobol
identification division.
program-id. HELD.
data division.
working-storage section.
01 file-name pic x(8) value "held.dat".
01 access-mode pic x comp-x value 3.
01 no-flags pic x comp-x value 0.
01 file-handle pic x(4) comp-5.
01 file-offset pic x(8) comp-x value 0.
01 byte-count pic x(4) comp-x value 1.
01 buffer.
    03 i pic 9 value 1.
01 status-codes.
    03 status-code pic x(4) comp-5 occurs 2 value 9.
procedure division.
call "CBL_CREATE_FILE" using file-name access-mode no-flags no-flags file-handle
call "CBL_WRITE_FILE" using file-handle file-offset byte-count no-flags "2"
call "CBL_READ_FILE" using file-handle file-offset byte-count no-flags buffer returning status-code(i)
if status-code(1) = 0 display "occurrence 1, and i is " i end-if
if status-code(2) = 0 display "occurrence 2, and i is " i end-if
stop run.
```

```
occurrence 1, and i is 2
```

## 字节流文件

**这些例程使用系统的文件，或[输入描述](input/README.md)中的文件，与 `OPEN` 相同。** 名字在空格或 `x"00"` 处结束，也可以放在引号中，并经过文件名映射（`dd_NAME`）。文件一直打开，直到 `CBL_CLOSE_FILE` 或运行结束。

下面这个文件的最后一块比 `byte-count` 短。字节会给出，但没有页面说明状态：

```cobol
identification division.
program-id. BYTES.
data division.
working-storage section.
01 file-name pic x(20) value "bytes.dat".
01 access-mode pic x comp-x value 3.
01 deny-mode pic x comp-x value 0.
01 device pic x comp-x value 0.
01 file-handle pic x(4) comp-5.
01 file-offset pic x(8) comp-x value 0.
01 byte-count pic x(4) comp-x value 5.
01 flags pic x comp-x value 0.
01 buffer pic x(10) value "HELLO".
procedure division.
call "CBL_CREATE_FILE" using file-name access-mode deny-mode device file-handle
if return-code not = 0 display "no file" stop run end-if
call "CBL_WRITE_FILE" using file-handle file-offset byte-count flags buffer
move 128 to flags
move all "-" to buffer
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
if file-offset = 5 display "size 5" end-if
display buffer
move 0 to flags file-offset
move 10 to byte-count
move all "." to buffer
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
display buffer
display return-code
call "CBL_CLOSE_FILE" using file-handle
stop run.
```

```
size 5
----------
HELLO.....
```

- **运行在 `display return-code` 处停止**，在显示 `HELLO` 之后：越过文件末尾的读取的状态是未定点 [UCA051](../unspecified-behaviour.md#已登记的点)。请先用标志 128 取得大小，读取的字节不要多于剩下的字节。或用 `--unspecified UCA051=unguaranteed` 接受它：状态为 0，并给出警告。
- **`STOP RUN` 也会查看它**，因为 `RETURN-CODE` 是运行的状态。`MOVE 0 TO RETURN-CODE` 或对这类例程的下一次 `CALL` 会给它新值。
- **状态**是 0，或由两个字节组成的文件状态：在文件末尾为 12592（1/0），文件不存在为 14605（9/013），文件被其他打开占用为 14657（9/065）。其他失败没有页面给出编号：`IF RETURN-CODE NOT = 0` 可以运行，查看编号则是 `UCA053`。
- **标志 128 之后**缓冲区保持调用之前的内容。请删除 `UCA052` 的设置，它不再是未定点：留着它，命令会停止并说明。
- **`check`、`lint` 和 `analyze` 知道 flags 为 128 之后缓冲区没有变化。** 程序在 `CALL "CBL_READ_FILE" ... X"80"` 之后读取缓冲区，而之前没有给它值时，`check` 报告 `DAT003`（在使用处报 `BUFFER is used, but never given a value`，info，退出状态 0）；在 `CALL` 之前读取缓冲区时也一样（在使用处报 `DAT003` 而不是 `DAT002`）；`lint` 把它报告为警告 `DAT003`，退出状态 1。把某个项传给一个程序、该程序再把参数转交给缓冲区时，调用方在使用该项处得到 `DAT003`，图中从该 `CALL` 到缓冲区和该参数都没有 `USES` 边。给缓冲区一个值，例如 `VALUE SPACES`，即可消除。flags 在数据项或 level-78 常量中时，该 `CALL` 仍算作写缓冲区。flags 为 `X"80"` 时，以 `BY CONTENT` 传递的缓冲区没有 `CAL002`；以 `BY CONTENT` 传递的 `file-offset` 有 `CAL002`，因为它收到的大小丢失了。

  ```cobol
  identification division.
  program-id. SIZE.
  data division.
  working-storage section.
  01 file-handle pic x(4) comp-5 value 0.
  01 file-offset pic x(8) comp-x value 0.
  01 byte-count pic x(4) comp-x value 0.
  01 buffer pic x(5).
  procedure division.
      call "CBL_READ_FILE" using file-handle file-offset byte-count x"80" buffer
      display buffer
      stop run.
  ```

  ```
  cobaltite check --format FREE --dialect MF SIZE.cbl
  ```

  ```
  SIZE.cbl:11:13: remark: BUFFER is used, but never given a value [DAT003]
  ```

  写成 `01 buffer pic x(5) value spaces.` 时，该命令不输出任何内容，退出状态为 0。
- **使用 `--input` 时**，描述中没有的文件会使运行结束，除非其中有 `other-files = "environment"`。
- **尚未支持：**库（`.lbr`）中的文件，以及字节锁（`CBL_GET_RECORD_LOCK` 和另外两个例程）。
- **两次运行**只有在都以 deny-mode 1 或 3 读取时才能同时使用一个文件。deny-mode 允许更多时，第二次运行被拒绝，并说明原因。

## 文件、文件夹和名字

**这些例程使用系统的文件和文件夹，`CBL_COPY_FILE` 会替换已有的目标文件。** 使用[输入描述](input/README.md)时，只有其中写出的文件。文件的名字与 `OPEN` 的名字一样经过文件名映射，文件夹的名字不经过。

文件不存在时有编号；其他失败没有页面给出编号：

```cobol
identification division.
program-id. FILES.
data division.
working-storage section.
01 old-name pic x(20) value "old.txt".
01 new-name pic x(20) value "new.txt".
procedure division.
call "CBL_DELETE_FILE" using old-name
if return-code = 14605 display "no such file" end-if
call "CBL_COPY_FILE" using old-name new-name
if return-code not = 0 display "not copied" end-if
call "CBL_CREATE_DIR" using "no/folder"
if return-code not = 0 display "no folder" end-if
display return-code
stop run.
```

```
no such file
not copied
no folder
```

- **运行在 `display return-code` 处停止：** 缺少文件夹时给出哪个编号是未定点 [UCA057](../unspecified-behaviour.md#已登记的点)。对多数程序来说 `IF RETURN-CODE NOT = 0` 就够了。`--unspecified UCA057=unguaranteed` 给出相符的运行时错误的编号（这里是 14601，即 9/009），并给出警告。
- **状态**：成功为 0；文件不存在为 14605（9/013）；复制到只读文件为 14629（9/037）。`STOP RUN` 也会查看它：请在之前写 `MOVE 0 TO RETURN-CODE`。
- **`CBL_CHANGE_DIR`** 为程序之后使用的每个名字改变文件夹，包括 `OPEN`、例程以及 `OPEN` 启动的命令。已打开的文件和输入描述中的路径不变。`CBL_GET_CURRENT_DIR` 按系统的写法给出文件夹，在 Windows 上为 `D:\data\in`。
- **`CBL_CHECK_FILE_EXIST`** 给出最后一次修改的时间。文件不存在时，没有页面说明其详细信息的内容（`UCA059`）。
- **`CBL_JOIN_FILENAME`** 插入“/”，在 Windows 上插入“\”。它不给带空格的名字加引号，而 `OPEN` 需要引号。
- **在 `CALL` 处拒绝，且不改变任何文件**（`UCA060`、`UCA061`），因为没有页面说明结果：带 `*` 或 `?` 的名字（文件夹也是）、对文件夹使用 `CBL_CHECK_FILE_EXIST`、重命名为已有的名字或移到其他文件夹（只有一个名字带文件夹时也是）、运行已打开的文件、把文件复制到它自己、用 `CBL_DELETE_DIR` 删除当前文件夹，以及页面中没有的值。
- **使用 `--input` 时**，描述中没有的文件会使运行结束，例程要创建的文件也是如此。`CBL_CREATE_DIR`、`CBL_DELETE_DIR` 和 `CBL_CHANGE_DIR` 只有在写了 `other-files = "environment"` 时才能运行。
- **另一次运行已打开的文件**不会被删除、重命名或复制：运行结束，并说明原因（`UCA060`）。其他运行只读取的文件可以复制。
- **已结束的运行在文件旁留下的更改**（在 `<name>.cobaltite-records` 中）：每个得到该文件的例程都会在做任何事之前以 `nothing was changed` 结束运行。不要删除它旁边的文件。处理方法取决于消息：
  - `has changes of Micro Focus programs which are not in the data file yet`：在带有其 `SELECT` 的 Micro Focus 程序中以 `I-O` 打开该文件再关闭，更改就会写入文件。
  - `is of a later version of Cobaltite and can have changes which are not in the file yet`：用那个版本做同样的操作。
  - `cannot be read, and it can have changes which are not in the file yet`：给运行程序的用户读写旁边那个文件的权限。
  - `has changes which cannot be read` 或 `has changes for a data file of another length or checksum, so it is not known whether they are in it`：两个文件之一已损坏或被其他东西改动，没有程序能应用这些更改。请从同一份备份恢复这两个文件。
- **中途失败的复制**（例如磁盘已满）会使目标文件为空，或只有源文件的一部分；原来的内容已丢失。如果旧内容重要，请先复制到新的名字。
- **以“/”结尾的名字**绝不是文件的名字：对 `"a.dat/"` 使用 `CBL_DELETE_FILE` 会失败，`a.dat` 保持不变。用这个名称 `OPEN` 时，每种方式的状态都是 30。早期构建生成的 Java 程序会打开 `a.dat`，`OPEN OUTPUT` 还会清空它。如果指的是文件，请去掉“/”。
- **尚未支持：**库（`.lbr`）中的文件，以及数据存储 URL（`sql://`）。

## 内存

**`CBL_ALLOC_MEM` 按程序要求的字节数分配内存，`SET ADDRESS OF` 把 `LINKAGE` 中的记录放到那里，`CBL_FREE_MEM` 收回内存。** 使用已经收回的内存会使运行停止，前提是其地址没有再次分配：4 字节的指针在总计 4 GiB 之后可能再次分配，8 字节的指针则从不。

```cobol
identification division.
program-id. MEMORY.
data division.
working-storage section.
01 mem-pointer pointer.
01 mem-size pic x(4) comp-5 value 64.
01 flags pic x(4) comp-5 value 0.
01 status-code pic x(4) comp-5.
linkage section.
01 work-area pic x(64).
procedure division.
call "CBL_ALLOC_MEM" using mem-pointer by value mem-size flags returning status-code
if status-code not = 0 display "no memory" stop run end-if
set address of work-area to mem-pointer
move "Hello!" to work-area
display work-area(1:6)
call "CBL_FREE_MEM" using by value mem-pointer
display work-area(1:6)
stop run.
```

```
Hello!
```

- **运行在第二个 `display` 处停止**，此前显示 `Hello!`：记录所在的存储已经不存在。
- **状态**为 0；没有这么多内存时为 157，上限是与 `ALLOCATE` 合计 1 GiB；flags 的位 1 与位 2 或位 3 同时设置时为 181。这些情况都不执行 `ON EXCEPTION`。
- **先写入内存，再查看它。** 页面说内存 "not initialized to any value"，因此查看没有写入过的字节会使运行结束（[UCA072](../unspecified-behaviour.md#已登记的点)）。`INITIALIZE` 会跳过 `FILLER`；对整个记录使用 `MOVE SPACES TO` 则全部写入。`--unspecified UCA072=unguaranteed` 给出 `x"00"`，并发出警告。
- **屏幕字段的 `ACCEPT` 会查看数据项，因为它显示其中的内容。** 在新内存中，运行会在 `ACCEPT` 处结束（`UCA072`）：请先对该数据项使用 `MOVE SPACES TO`。使用指令 `MS` 且没有 `UPDATE` 时，字段从空白开始，不需要这样做（HRLHLHDMSO01U909）。
- **`CANCEL` 会释放由该程序分配的内存。** 用 flags 4（位 2）或 1（共享内存）时，内存保留到运行结束。`INITIAL` 程序结束之后如何，没有页面说明：下一次使用会使运行结束（`UCA077`）；可以改用 flags 4。
- **没有页面说明，因此运行在 `CALL` 处结束**：大小为 0（`UCA069`），flags 中有保留位（`UCA070`），共享内存超过 64000 字节（`UCA071`），对 `NULL`（`UCA075`）或对不属于这种内存的地址（`UCA076`）使用 `CBL_FREE_MEM`。状态不为 0 时，原先不是 `NULL` 的指针的值没有说明（`UCA073`）：请在 `CALL` 之前把它设为 `NULL`。
- **`FREE` 不接受这种内存**，`CBL_FREE_MEM` 也不接受 `ALLOCATE` 的内存。类库的 `malloc` 和 `dealloc` 可以与这两个例程配合使用。

**被调用的程序可以自己分配内存，调用方用 `RETURNING ADDRESS OF` 接收它的地址：**

```cobol
identification division.
program-id. MEMCALL.
data division.
working-storage section.
01 mem-size pic x(4) comp-5 value 64.
linkage section.
01 work-area pic x(64).
procedure division.
call "MEMSUB" using mem-size returning address of work-area
display work-area(1:6)
stop run.
end program MEMCALL.
identification division.
program-id. MEMSUB.
data division.
working-storage section.
01 mem-pointer pointer.
01 flags pic x(4) comp-5 value 0.
01 status-code pic x(4) comp-5.
linkage section.
01 mem-size pic x(4) comp-5.
01 mem-area pic x(64).
procedure division using mem-size.
call "CBL_ALLOC_MEM" using mem-pointer by value mem-size flags returning status-code
if status-code = 0
    set address of mem-area to mem-pointer
    move "Hello!" to mem-area
end-if
goback returning mem-pointer.
end program MEMSUB.
```

```
Hello!
```

- **`mem-area` 是 `LINKAGE` 中不属于参数的记录，所以每次 `CALL` `MEMSUB` 时它都没有地址**（HRCDRHCDIR6S）：每次调用中使用之前要先设置它。

**指针必须在 01 层或 77 层**（"Must be level 01"，HRCLRHCALL1B）。更低层的指针在运行之前被拒绝，即使所在分支从未到达；`check` 也会报告：

```cobol
identification division.
program-id. BELOW.
data division.
working-storage section.
01 list-head.
    03 first-node pointer.
01 status-code pic x(4) comp-5.
01 is-wanted pic x value "N".
procedure division.
display "start"
if is-wanted = "Y"
    call "CBL_ALLOC_MEM" using first-node by value 64 0 returning status-code
end-if
stop run.
```

```
BELOW.cbl:12:5: not supported: CALL "CBL_ALLOC_MEM" with FIRST-NODE, which is below level 01
```

消息的后半部分给出解决办法：先分配到 01 层的指针，再用 `SET first-node TO` 赋值。也可以用 `--unspecified UCA074=unguaranteed` 接受它：按 01 层处理，并发出警告。
