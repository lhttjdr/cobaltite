# 编译后的程序与以前不同时（`cobaltite compile`）

用 `cobaltite compile` 生成的程序停止，或显示的内容与用较早的 Cobaltite 生成的不同时，需要知道什么。在以下各种情况中，`cobaltite run` 的行为与以前相同，编译后的程序现在与它一致。

相关：[编译后的程序](../translation/native.md) · [程序的输入](input/README.md) · [文档目录](../README.md#文档目录)

| 程序 | 以前 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| 有 `EXEC CICS` 或 `EXEC DLI`，或者第一个程序有 `DFHCOMMAREA`，启动时没有输入描述 | 运行到第一个 `EXEC`；如果始终执行不到 `EXEC`，则正常运行到结束，退出码是程序自己的 | 执行任何语句之前就结束，退出码为 3，即使运行永远执行不到 `EXEC` | [给出输入描述](#没有输入描述的-cics-或-dli) |
| IBM 和 Micro Focus：一个程序用 `ADVANCING` 写记录顺序的 `EXTERNAL` 文件，另一个不用 | 写入文件 | 在没有 `ADVANCING` 的 `WRITE` 处结束，退出码为 3 | [在所有程序中写 `ADVANCING`](#external-文件有的用-advancing有的不用) |
| 递归程序，其参数在前一次调用的 `LOCAL-STORAGE SECTION` 中 | 内层调用返回后，参数的值为 `X'00'` | 参数保持原值 | 无需处理 |
| GnuCOBOL：以没有地址的记录作为参数 | 结束：`L is used, but it has no address` | 程序得到地址 `NULL`，与 cobc 3.2 相同 | 无需处理 |

## 没有输入描述的 CICS 或 DL/I

**程序结束，并给出 `EXEC CICS is only executed with a description of the input, which has what it gives`**，`EXEC DLI` 也有类似的消息。用环境变量指定[输入描述](input/README.md)：`COBALTITE_INPUT=case.toml ./program`。一起编译的所有程序都算在内，包括本次运行从不调用的程序：只编译需要的程序，或者给出输入描述。

有 `EXEC CICS` 或 `DFHCOMMAREA` 的程序需要其中的 `[cics]`，读取 COMMAREA 时还要给出它：

```toml
format = 1

[cics]
commarea = { value = '0012' }
```

## 没有行号的消息中的文件名

**关于整个程序、带有 `:0:0:` 的消息，显示的是交给 `cobaltite compile` 的源文件名**，与 `cobaltite run` 相同。较早生成的程序显示它的完整路径，或某个 COPY 文件的完整路径。受影响的是在错误输出中查找该路径的脚本。请重新编译程序，并按给出的名称查找：

```text
sub/orders.cbl:0:0: the program needs CICS, but there is no `cics` in the description of the input
```

## EXTERNAL 文件：有的用 ADVANCING，有的不用

**如果运行中有一个程序用 `ADVANCING` 写该文件，另一个程序中没有该短语的 `WRITE` 会结束运行。**

- IBM：手册有此要求（Enterprise COBOL 6.4 Language Reference 第 474 页）。
- Micro Focus：没有页面禁止这样做，但也没有页面说明会写入什么，所以默认拒绝（`UFI052`）。
  - 使用 `ASSIGN TO PRINTER` 的文件不受影响：在那里，没有该短语的 `WRITE` 相当于 `AFTER ADVANCING 1 LINE`（HRLHLHPDFC0E）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "OPEN"
           WRITE R FROM "aaaa"
           CALL "S"
           WRITE R FROM "cccc"
           CLOSE F
           DISPLAY "END"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           WRITE R FROM "bbbb" AFTER 1
           WRITE R FROM "eeee"
           GOBACK.
       END PROGRAM S.
```

| 结果 | 显示 |
| --- | --- |
| 现在 | `OPEN`，然后是 `writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING` |
| 以前 | `OPEN`、`END` |

**怎么办：** 在所有程序中，给每个缺少该短语的 `WRITE` 写上 `AFTER ADVANCING 1 LINE`，没有该短语的 `WRITE` 在那里就是这个意思。

对于 Micro Focus，程序也可以保持不变。此时文件与以前一样写入，相当于 `AFTER ADVANCING 1 LINE`，并给出警告：

```
cobaltite compile --dialect MF --unspecified UFI052=unguaranteed program.cbl -o program
```
