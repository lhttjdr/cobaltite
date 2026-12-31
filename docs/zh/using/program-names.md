# CALL 会找到哪个程序

`CALL` 找不到程序，或找到的程序与较早的 Cobaltite 不同，以及 `PROGRAM-ID` 中的 `AS` 或 `CANCEL` 被拒绝时，应该修改什么。

相关：[CALL 因原型被拒绝时](calls.md) · [自己的规则文件](rule-files.md) · [规则](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

**只有下列源程序受影响：`PROGRAM-ID` 中有 `AS`；嵌套程序调用自己的名字；对不存在的程序或运行时系统的例程（例如 `MQCONN`）执行 `SET … TO ENTRY`；在 Java 中，对尚未返回的程序执行 `CANCEL`，由 `entryCallback` 调用 `INITIAL` 程序，或有两个同名的程序；对 Micro Focus，使用指令 `CASE` 或 `FOLD-CALL-NAME"LOWER"`，或者用源文件名 `CALL`、`CANCEL`，或者有多个文件的程序 `PROGRAM-ID` 相同，或者在 UNIX 上从级别 16 起和只写 `MF` 时使用默认的 `CASE`。** 较早的 Cobaltite 忽略 `AS`。`AS` 的其他影响，例如指令 `MAPNAME` 会改变的名字，见 [AS 后带有名称的程序](calls.md#a-program-with-a-name-after-as)。

| 源程序中有 | 方言 | 原来的结果 | 现在的结果 | 办法 |
| --- | --- | --- | --- | --- |
| `S2 AS "EXTY"` 和 `CALL "S2"` | 全部 | 调用了该程序 | `there is no program "S2"` | [调用 `"EXTY"`](calls.md#a-program-with-a-name-after-as) |
| `S2 AS "EXTY"` 和 `CALL "EXTY"` | 全部 | 找不到程序，因此执行 `ON EXCEPTION` | 调用该程序 | 无需修改，除非这个 `CALL` 指的是另一个程序 |
| 嵌套程序中有 `AS` | GnuCOBOL 以外 | 忽略 `AS` | 拒绝：`AS "…" in the PROGRAM-ID of …, which is in another program and cannot have it` | [去掉 `AS`](#as-in-a-contained-program) |
| `S2 AS "EXTY"`，另有程序 `EXTY`，且有语句使用名字 `"EXTY"` | 全部 | 调用了 `EXTY` | 拒绝：`there are several programs EXTY` | [更改其中一个名字](#as-with-the-name-of-another-program) |
| 同一程序的两个副本有相同的 `AS`，且有语句使用 `AS` 后的名字 | 全部 | 找不到程序，因此执行 `ON EXCEPTION` | 运行在该处停止：`there are several programs EXTY` | [只向命令提供一个副本](#without-as) |
| 两个同名的程序，或两个同名的 `ENTRY` | 全部，在 Java 中 | 翻译被拒绝 | 与 `cobaltite run` 一样，只在使用该名字的语句处停止运行 | [更改其中一个名字](#without-as) |
| 嵌套程序调用自己的名字 | 全部 | 见[该节](#a-contained-program-which-calls-its-own-name) | | |
| 对不存在的程序执行 `SET … TO ENTRY` | Micro Focus | 运行在 `SET` 处停止 | 继续运行，到 `CALL` 该地址时停止 | [补上该程序](#set-to-entry-of-a-missing-program) |
| 对运行时系统的例程（例如 `MQCONN`）执行 `SET … TO ENTRY`，并 `CALL` 该指针 | Micro Focus | `CALL` 使运行停止，消息是 `there was no program "MQCONN"` | 运行前给出警告；`CALL` 使运行停止，并说明是哪个例程 | [改用什么写法](#set-to-entry-of-a-routine) |
| 对尚未返回的程序执行 `CANCEL` | 全部，在 Java 中 | `CANCEL` 不起作用 | 与 `cobaltite run` 一样，运行在该处停止：`MAIN is cancelled before it came back`。对 IBM 来说，没有被动态 `CALL` 过的程序（例如主程序）保持不变 | 去掉该 `CANCEL` |
| `entryCallback` 调用的 `INITIAL` 程序 | Micro Focus，在 Java 中 | 每次调用都保留上一次调用的值 | 与 `cobaltite run` 一样，每次调用都从初始值开始（HRLHLHPDFX02） | 无需修改。要保留这些值，请去掉 `INITIAL` |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有 `CALL "sub"`、`CANCEL "sub"`、`SET … TO ENTRY "sub"` 或 `ADDRESS OF PROGRAM "sub"` | Micro Focus | 在该语句处停止运行，编号 `UCA082` | 找到该程序 | 无需修改 |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有带 `ON EXCEPTION` 的 `CALL "SUB"`、`CANCEL "SUB"`、`SET … TO ENTRY "SUB"` 或 `ADDRESS OF PROGRAM "SUB"` | Micro Focus | 在该语句处停止运行，编号 `UCA082` | 找不到：执行 `ON EXCEPTION`，`CANCEL` 不起作用，`SET` 给出错误过程的地址，`CALL` 该地址时说明 `there was no program "SUB" when SET gave it the address`，`ADDRESS OF PROGRAM` 给出 `NULL` 并带警告 | [写同样的大小写或使用 `NOCASE`](#small-letters-with-case) |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有不带 `ON EXCEPTION` 的 `CALL "sub"` 或 `CALL "SUB"` | Micro Focus | `CALL "sub"` 停止运行，`CALL "SUB"` 调用该程序 | `CALL "sub"` 调用它；`CALL "SUB"` 使运行结束：`there is no program "SUB"` | [写同样的大小写或使用 `NOCASE`](#small-letters-with-case) |
| 有 `CASE` 或在 UNIX 上的默认值，`PROGRAM-ID. sub.` 不带引号，并且用字面量或数据项执行 `CHAIN "SUB"` | Micro Focus | 链接到了该程序 | 找不到：执行 `ON EXCEPTION`；没有它时运行结束：`there is no program SUB` | [写相同的字母或 `NOCASE`](#the-default-on-unix) |
| 有 `CASE`，`PROGRAM-ID. sub.` 同时有 `PROGRAM-ID "SUB"` 或不带引号的 `PROGRAM-ID SUB`，并且有 `CALL "SUB"` | Micro Focus | `UCA082`，或者调用了另一个程序 | 名字按大小写区分：调用 `SUB`，或者都找不到 | 无需修改，或换一个名字 |
| 有 `CASE`，调用原型 `f` 不带引号，并且有 `CALL "f"` 或 `CALL "F"` | Micro Focus | 程序 `"f"` 旁的 `"f"` 调用，或 `CALL "F"`，得到 `UCA082` | 原型只有一个名字 `f`：只对 `CALL "f"` 有效 | [写同样的大小写，或在原型中加引号](#small-letters-with-case) |
| 使用 `FOLD-CALL-NAME"LOWER"`、`"UPPER"`、`NOCASE` 或与它们一起使用 `CASE`，并且有独立的调用原型或程序原型 | Micro Focus | 原型名字与程序名字不同 | 两个名字都按各自文件的规则，因而相符 | 无需修改 |
| 有 `CASE`、`MAPNAME`、`PROGRAM-ID. sub-1.` 和 `CALL "SUB-1"` | Micro Focus | 调用了该程序 | `there is no program "SUB01"`：`MAPNAME` 给出 `sub01`，而 `CALL "SUB-1"` 指向 `SUB01` | 写 `CALL "sub-1"` |
| 使用 `NOCASE` 的文件中有不带 `ON EXCEPTION` 的 `CALL`，被调用的 `PROGRAM-ID. sub.` 在使用 `CASE` 的文件中 | Micro Focus | 调用了该程序 | 找不到：`NOCASE` 文件要求 `SUB`，程序是 `sub` | 写成 `PROGRAM-ID. "SUB".`，或者两个文件使用相同的指令 |
| 使用 `NOCASE` 的文件中有带 `ON EXCEPTION` 的 `CALL`，被调用的 `PROGRAM-ID. sub.` 在使用 `CASE` 的文件中 | Micro Focus | 执行 `ON EXCEPTION` | 执行 `ON EXCEPTION`：`NOCASE` 文件要求 `SUB`，程序是 `sub` | 写成 `PROGRAM-ID. "SUB".`，或者两个文件使用相同的指令 |
| 有 `CASE`，没有 `PROGRAM-ID` 的程序所在文件的名字含小写字母，例如 `sub.cbl` | Micro Focus | 名字是 `SUB` | 名字是 `sub`，与文件名的写法一致（HRLHLHPDFX01、HRCDRHCDIR1R） | 写 `CALL "sub"`，或者使用 `NOCASE` |
| 有 `CASE`，用大小写不同的名字指内含程序 | Micro Focus | 找不到，或者调用了独立程序 | 调用内含程序（HRLHLHPDFX02） | 给独立程序换一个名字 |
| 有 `CASE`，调用原型是 `"f"`，而语句是 `CALL "F"` | Micro Focus | 原型有效 | 原型无效 | 使用相同的大小写 |
| 不同文件分别使用 `CASE` 和 `NOCASE`，并且 `CALL` 一个 `ENTRY` | Micro Focus | 按 `ENTRY` 所在文件的规则查找 | 按 `CALL` 所在文件的规则查找 | 两个文件使用相同的指令 |
| 不使用 `CASE` 的 `FOLD-CALL-NAME"LOWER"`，并且 `SET … TO ENTRY` 的名字中有大写字母 | Micro Focus | 找到该程序 | 在该语句处拒绝，编号 `UCA082`：该指令不影响这个名字（HRCDRHCDIR3F） | 名字写成小写 |
| 有 `CASE`，`PROGRAM-ID. "sub".` 带引号，而语句是 `CALL "SUB"` | Micro Focus，`check` 和 `lint` | 参数与 `sub` 的参数比较，命令可能因此失败 | 不对参数作任何提示，因为运行时不会调用任何程序 | [无需处理](#arguments-with-case) |
| 有 `CASE`，两个程序的名字只差大小写：`"sub"` 和 `"SUB"` | Micro Focus，`check` 和 `lint` | 不对参数作任何提示 | 与运行时调用的程序的参数比较，可能报错 | [改正参数](#arguments-with-case) |
| 有 `CASE`，`CALL` 的数据项中的名字与程序的大小写不同 | Micro Focus，`check`、`lint` 和图 | 比较参数，命令可能因此失败 | 不作任何提示，图中为 `not-found` | [无需处理](#arguments-with-case) |
| 有 `CASE`，一个数据项有 `"sub"` 和 `"SUB"`；或者重定义其值的表中有小写的名字 | `check`、`lint` 和图；表的情况适用于所有方言 | 不对参数作任何提示 | 与每个程序的参数比较，可能报错 | [改正参数](#arguments-with-case)。GnuCOBOL 中表里的名字与 `PROGRAM-ID` 大小写不同时无需处理：运行时不会调用任何程序，而 `check` 还不知道这一点 |
| 有 `CASE`，而 `CALL` 的名字与程序或 `ENTRY` 的大小写不同 | Micro Focus，`analyze` 的图 | 有指向它的 `CALLS` 边；同时有 `"sub"` 和 `"SUB"` 时指向两者，标为 `ambiguous` | 只有指向运行时所调用程序的边；没有这样的程序时为 `not-found` | [重新建立图的索引](#arguments-with-case) |
| `CASE` 与 `FOLD-CALL-NAME` 同时使用 | Micro Focus | 以 `UDI005` 拒绝 | 按指令转换名字的大小写（HRCDRHCDIR3F） | 无需修改 |
| `CALL "FOO"` 带 `ON EXCEPTION`，`FOO.cbl` 的第一个程序有另一个 `PROGRAM-ID` | Micro Focus | 执行 `ON EXCEPTION` | 调用该程序 | [无需处理，或给文件换个名字](#a-program-called-by-the-name-of-its-file) |
| 同上，不带 `ON EXCEPTION` | Micro Focus | 运行停止：`there is no program "FOO"` | 调用该程序 | 无需处理 |
| 一次运行中既用 `PROGRAM-ID`、指针或作为主程序进入一个程序，又用它的文件名 | Micro Focus | 文件名找不到任何程序 | 运行停止：`UCA083` | [只用一个名字](#a-program-called-by-the-name-of-its-file) |
| 用文件名 `CANCEL` 一个以 `PROGRAM-ID` 或指针进入的程序 | Micro Focus | 不起作用 | 运行停止：`UCA083` | [写 `PROGRAM-ID`，或去掉 `CANCEL`](#a-program-called-by-the-name-of-its-file) |
| 多个文件的程序 `PROGRAM-ID` 相同，例如 `RATES.cbl` 和它的副本 `RATES-OLD.cbl`，并有 `"RATES"` 的 `CALL`、`CANCEL` 或 `CHAIN` | Micro Focus | 运行停止：`there are several programs RATES` | 使用 `RATES.cbl` 的程序；副本已装载时运行停止 | [不用改，或者给每个程序各自的 `PROGRAM-ID`](#a-copy-of-a-program) |
| 同样的文件，并有运行从不到达的 `CALL "RATES"` | Micro Focus | 运行到结束 | 对找到的程序，凡是在运行前或翻译为 Java 时会被拒绝的，对这个 `CALL` 也同样拒绝：例如调用约定不同（`UCA019`），或者在 Java 中参数比形式参数短 | [更正 `CALL`，或者不提供 `RATES.cbl`](#a-copy-of-a-program) |
| 同样的文件，并用数据项 `CALL` `"RATES-OLD"` | Micro Focus，Java 中 | 运行停止：`RATES-OLD cannot be called here` | 调用副本 | 不用改 |
| 不同文件夹中有两个 `FOO.cbl`，并有 `CALL "FOO"` | Micro Focus | 执行 `ON EXCEPTION` | 运行停止：`there are several programs FOO` | [只把一个交给命令](#a-program-called-by-the-name-of-its-file) |
| UNIX、`CASE`，`bar.cbl` 中有 `PROGRAM-ID. BAR.`，并有 `CALL "BAR"` 和 `CALL "bar"` | Micro Focus | `"bar"` 执行 `ON EXCEPTION` | 运行在第二个语句停止：`UCA083` | [写相同的大小写](#a-program-called-by-the-name-of-its-file) |
| 在 Java 中，`CALL "FOO"` 调用的 `FOO.cbl` 第一个程序含有 `LINKAGE SECTION` 中不是参数、却被设置地址的记录 | Micro Focus，在 Java 中 | 执行 `ON EXCEPTION`，或者运行停止：`there is no program "FOO"` | 翻译被拒绝：`not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE` | 使用 `cobaltite run` 或编译后的程序 |
| 按文件名调用时的参数 | Micro Focus，`check` 和 `lint` | 没有提示 | 进行比较，可能报错 | 改正参数 |
| 规则文件既没有 `extends`，也没有 `finding-programs` | 全部 | 程序会执行 | 带有嵌套程序的源程序被拒绝 | [补上这条规则](#a-rule-file-without-the-rule) |

<a id="as-in-a-contained-program"></a>
## 嵌套程序中的 AS

**只有不在其他程序中的程序才能带有 `AS`**（Micro Focus：HRLHLHPDFX02）。这时，用 `AS` 后的名字能找到它。在 GnuCOBOL 中，嵌套程序也可以带有 `AS`。`INNER.cbl` 会被拒绝，什么都不执行：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "INNER"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER AS "EXTI".
       PROCEDURE DIVISION.
           DISPLAY "found"
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF INNER.cbl
```

```
AS "EXTI" in the PROGRAM-ID of INNER, which is in another program and cannot have it
```

- **办法：** 去掉 `AS "EXTI"`。`CALL "INNER"` 保持不变。

<a id="as-with-the-name-of-another-program"></a>
## AS 后的名字与另一个程序相同

**如果一个程序的名字与另一个程序 `AS` 后的名字相同，使用这个名字的语句会在运行之前被拒绝。** 一次运行中，不包含在其他程序中的两个程序不能同名（HRLHLHCLANU008），手册也没有说明这里指的是哪一个。如果名字在数据项中，运行到该语句时停止。`TWO.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           DISPLAY "start"
           CALL "EXTY"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S2 AS "EXTY".
       PROCEDURE DIVISION.
           DISPLAY "S2"
           GOBACK.
       END PROGRAM S2.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTY.
       PROCEDURE DIVISION.
           DISPLAY "EXTY"
           GOBACK.
       END PROGRAM EXTY.
```

```sh
cobaltite run --dialect MF TWO.cbl
```

```
there are several programs EXTY
```

- **办法：** 要调用程序 `EXTY`，去掉 `AS "EXTY"`；或者更改其中一个名字。
- 如果没有语句使用 `EXTY` 这个名字，这两个程序不会被拒绝。
- 翻译成 Java 时，拒绝的语句与 `cobaltite run` 相同，其他的都不拒绝。

<a id="without-as"></a>
**没有 `AS` 时，两个同名的程序只在有语句使用这个名字的地方使运行停止**，在 Java 中也是如此：两个文件可以各自带有同一个程序的副本。`AS` 相同的两个副本也算作这样的程序。对 Micro Focus，如果有文件叫这个名字，`CALL`、`CANCEL` 和 `CHAIN` 就使用那个文件的程序：[程序的副本](#a-copy-of-a-program)。运行之前，`check` 会指出每个这样的语句：

```sh
cobaltite check --json --for run,compile --dialect MF TWO.cbl
```

如果把 `TWO.cbl` 中的 `PROGRAM-ID. S2 AS "EXTY".` 换成 `PROGRAM-ID. EXTY.`，运行会显示 `start`，然后在 `CALL` 处停止，`check` 则给出 ID 为 `run.program.shared-name` 的警告：

```
there are several programs EXTY, so a run which gets to this statement ends there: two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008)
```

- **办法：** 含有该程序的文件只向命令提供一个，或者更改其中一个程序的名字。
- 对于包含在其他程序中的两个程序，警告给出另一个原因：它们在同一个编译单元中不能同名（HRLHLHPDFX02）。
- 两个程序有同名的 `ENTRY` 时，运行以同样的方式停止，在 Java 中也是如此：`there are several entry points …`。

<a id="a-contained-program-which-calls-its-own-name"></a>
## 嵌套程序调用自己的名字

**嵌套程序 `T` 中的 `CALL "T"` 是否找到 `T` 自己，取决于它是否递归**（HRLHLHCLANU008）。如果找不到自己，`CALL` 会找到同名的独立程序，或找不到程序。

| 嵌套程序 | 方言 | 原来的结果 | 现在的结果 | 办法 |
| --- | --- | --- | --- | --- |
| 递归，没有 `COMMON` | GnuCOBOL 以外 | 调用独立的 `T`，或找不到程序 | 调用自己 | 要调用独立程序，请给它另一个名字 |
| 有 `COMMON`，不递归 | GnuCOBOL 以外 | 运行停止：`T is called again before it came back, but it is not RECURSIVE` | 调用独立的 `T`；没有时，`there is no program "T"` | 如果应该调用自己，请使它成为递归程序 |
| 两者都不是 | GnuCOBOL | 调用独立的 `T`，或找不到程序 | 调用自己，运行停止：`T is called again before it came back, but it is not RECURSIVE` | 给独立程序另一个名字。cobc 3.2 调用的也是嵌套程序 |

在 Micro Focus 中，带有 `LOCAL-STORAGE SECTION` 的程序，以及递归程序中的程序，是递归的。`SCOPE.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "T"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION.
           ADD 1 TO N
           DISPLAY "inner " N
           IF N < 2 CALL "T" END-IF
           GOBACK.
       END PROGRAM T.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       PROCEDURE DIVISION.
           DISPLAY "separate"
           GOBACK.
       END PROGRAM T.
```

```sh
cobaltite run --dialect MF SCOPE.cbl
```

```
inner 1
inner 2
```

较早的 Cobaltite 显示 `inner 1` 和 `separate`。如果需要这个结果，请把独立程序的 `PROGRAM-ID` 和 `T` 中的 `CALL` 改为另一个名字，例如 `T2`。

<a id="set-to-entry-of-a-missing-program"></a>
## 对不存在的程序执行 SET TO ENTRY

**在 Micro Focus 中，对不存在的程序执行 `SET … TO ENTRY` 会得到一个错误过程的地址**（HRLHLHPDFC03）。`SET` 之后的语句会执行，`CALL` 该地址时运行停止。该地址不是 `NULL`。`ENTRY.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       PROCEDURE DIVISION.
           SET P TO ENTRY "NOPE"
           DISPLAY "after SET"
           CALL P
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ENTRY.cbl
```

```
after SET
P is called, but there was no program "NOPE" when SET gave it the address (HRLHLHPDFC03)
```

较早的 Cobaltite 在 `SET` 处停止，消息是 `there is no program "NOPE"`，不会显示 `after SET`。

- **办法：** 把具有该名字的程序也交给命令，或改正名字。

<a id="set-to-entry-of-a-routine"></a>
## 对运行时系统的例程执行 SET TO ENTRY

**在 Micro Focus 中，指针不能调用运行时系统的例程**，例如 `MQCONN`、`CBLTDLI`、`SQLADR`、`CBLDCRPC` 或 `MFU_ASSERT_FAIL`。`SET` 得到一个不是 `NULL` 的地址，其后的语句会执行。`CALL` 该指针时运行停止，带 `ON EXCEPTION` 时也一样。`ROUTINE.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 LEN PIC S9(9) COMP VALUE 1794.
       01 PRE PIC S9(9) COMP VALUE 0.
       01 SCA PIC S9(9) COMP VALUE 0.
       PROCEDURE DIVISION.
           SET P TO ENTRY "SQLPRC"
           DISPLAY "address set"
           CALL P USING LEN PRE SCA
           DISPLAY PRE
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF --sql oracle ROUTINE.cbl
```

```
address set
P is called, but it has the address that SET ... TO ENTRY gave for "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite
```

名字是文字时，`run`、`test`、`compile`、`java` 以及带 `--for run` 或 `compile` 的 `check --json` 在第一条语句之前给出警告。使用 `--json` 时，ID 是 `run.program.routine-address`。名字在数据项中时，只有 `CALL` 会说明。

```
warning: SET ... TO ENTRY "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run
```

- **办法：** 在 `CALL` 中写名字，这里是 `CALL "SQLPRC" USING LEN PRE SCA`，它显示 `+000000007`。这种 `CALL` 需要什么、在哪里可以运行，见下表。
- 或者把具有该名字的程序也交给命令：指针会得到它的地址。
- 或者，对 `run` 和编译后的程序，在输入描述中用 [`[[calls]]`](input/README.md#调用) 回答该名字；`MFU…` 例程不行。在 Pro\*COBOL 程序中，这样会执行 SQLLIB 例程本身，不使用该回答。`compile` 不知道该描述，因此仍会警告。
- 只设置或比较该指针的程序会运行到结束。

| 例程 | 用名字 `CALL` 时需要什么 | `run` | 编译后 | Java |
| --- | --- | --- | --- | --- |
| `SQLADR`、`SQLPRC` 等 SQLLIB 例程 | Pro\*COBOL 程序：`--sql oracle` | 是 | 是 | 是 |
| `CBLTDLI`、`AIBTDLI` | 输入描述中的 [`ims`](input/README.md#ims) | 是 | 是 | 否 |
| `MQCONN` 等 MQI 调用 | 输入描述中的 [`[mq]`](../execution/communication.md#ibm-mq-the-mode-ibm-mq)，以及队列管理器 | 是 | 是 | 否 |
| `CBLDCRPC` 等 OpenTP1 例程 | 输入描述中的 [`[opentp1]`](input/README.md#opentp1)（编译后的程序仅限单进程部分） | 是 | 是 | 否 |
| `MFU_ASSERT_FAIL` 等单元测试例程 | [`cobaltite test`](../execution/mfunit.md) 的测试用例 | `test` | `test --compiled` | `test --java` |

有些例程用名字 `CALL` 时也会被拒绝，例如 `MQSUB`、`CBLDCADT` 和 `MFU_GET_FILE`。对它们只有其他办法有效。

<a id="address-of-program"></a>
## ADDRESS OF PROGRAM

**在 Micro Focus 中，`ADDRESS OF PROGRAM` 给出该名字的独立程序的地址；没有这样的程序时为 `NULL`**（HRLHLHCLANU045F012），从级别 12 开始（Net Express 4.0、Server Express 4.0）。它可以用作 `SET` 的值，用在带 `=` 和 `NOT =` 的条件中，也可作 `EVALUATE` 的主体或写在 `WHEN` 之后，以及 `INITIALIZE … REPLACING PROGRAM-POINTER` 的 `BY` 之后。`ADDRESS.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 N PIC X(8) VALUE "RATE".
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF PROGRAM N
           IF P = NULL
               DISPLAY "no RATE"
           ELSE
               CALL P
           END-IF
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ADDRESS.cbl
```

```
no RATE
```

```
warning: ADDRESS OF PROGRAM N: no separate program "RATE" was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times)
```

- **该警告**说明 `NULL` 是因为没有把程序交给命令。名字是文字时，警告出现在第一条语句之前；名字在数据项中时，出现在运行之后。其 ID 是 `run.program.not-given`。
- **能找到的程序：** 只有不包含在其他程序中的程序。内含程序或 `ENTRY` 的名字得到 `NULL`；`SET … TO ENTRY` 可以找到 `ENTRY`。
- **对该程序执行 `CANCEL` 之后**，对指针的 `CALL` 会停止运行（HRLHLHPDF804）。请重新设置指针。
- **名字的大小写**与 `SET … TO ENTRY` 相同：使用 `CASE` 时名字按原样（[小写字母](#small-letters-with-case)）；使用 `FOLD-CALL-NAME"LOWER"` 时名字写成小写。同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，大写字母是 `UCA082` 点。
- **例程：** 库例程或运行时系统的例程（例如 `MQCONN`）会使运行在该处停止：在 Cobaltite 中，指针不能调用它。
- **尚不支持，在运行之前拒绝：** 作为 `CALL` 或 `INVOKE` 的实参、在 `GIVING` 之后、使用程序原型，以及使用国家文字或国家数据项（例如带 `NSYMBOL"NATIONAL"` 的 `N"S"`）。在 Java 中还包括条件里名字在数据项中的情况；请先用 `SET` 把地址放进指针。

<a id="small-letters-with-case"></a>
## 使用 CASE 时的小写字母

**使用 `CASE` 时，不带引号的 `PROGRAM-ID` 或原型保持原样。** `HRCDRHCDIR1R` 不改动外部名字；COBOL for UNIX on HP MPE/iX 5.0 的用户指南中的例子（`user-guide-24`）对 `program-id. mainprog.` 使用 `CALL "mainprog"`，而不用 `CALL "MAINPROG"`。因此 `CALL "sub"` 找到 `PROGRAM-ID. sub.`，而 `CALL "SUB"` 找不到程序。`SMALL.cbl`：

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "sub" ON EXCEPTION DISPLAY "none" END-CALL
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --dialect MF SMALL.cbl
```

```
sub
none
```

不带 `ON EXCEPTION` 的 `CALL "SUB"` 会使运行结束。`CAPITALS.cbl`：

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "SUB"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --dialect MF CAPITALS.cbl
```

```
there is no program "SUB"
```

```sh
cobaltite check --json --for run,compile --dialect MF SMALL.cbl
```

- **解决办法：** 写同样的大小写，或者在没有两个名字只差大小写时对所有文件设置 `NOCASE`。`SMALL.cbl` 用 `CALL "sub"` 时显示 `sub` 和 `none`，把 `$SET CASE` 改成 `$SET NOCASE` 时显示 `sub` 和 `sub`。
- `PROGRAM-ID. "sub".` 和 `END PROGRAM "sub".` 按原样保持名字 `sub`；加引号后，名字在任何方言中都是确定的。
- 使用 `FOLD-CALL-NAME"UPPER"` 或 `"LOWER"` 并同时使用 `CASE` 时，`CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 中的名字会转换大小写，`SET … TO ENTRY` 中的名字保持原样。只有不使用 `CASE` 时，该 `SET` 中带大写字母的名字才是 `UCA082` 点（见[后面的行](#arguments-with-case)）。
- 内含程序用任何大小写都能找到（`HRLHLHPDFX02`）。
- `cobaltite check --json --for run,compile` 对使用 `CASE` 的 `CALL`、`CANCEL` 或 `SET` 不给 `run.program.letters` 警告；只有当同时使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，对 `SET … TO ENTRY` 或 `ADDRESS OF PROGRAM` 中带大写字母的名字才给警告。
- `UCA082` 的级别不会改变使用 `CASE` 的语句：名字总是按原样使用。

<a id="arguments-with-case"></a>
### check、lint 和图中的参数

**`check` 和 `lint` 按名字的大小写，把 `CALL` 的参数与运行时调用的程序比较。** `LETTERS.cbl` 运行时显示 `none`，所以不对 `A` 作任何提示：

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "SUB" USING A ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite check --dialect MF LETTERS.cbl
```

改成 `CALL "sub"` 后会调用该程序，命令失败并显示：

```
SUB uses 5 bytes of L, but A has only 2 bytes
```

- 有 `"sub"` 和 `"SUB"` 两个程序时，以大小写与 `CALL` 相同的那个为准。
- 不带引号的程序 `PROGRAM-ID. sub.` 只对 `CALL "sub"` 算数：`CALL "SUB"` 找不到程序，`check` 也不对参数作任何提示。
- 在 Micro Focus 的文件与其他方言的文件之间，每个名字按自己文件的规则：使用 `CASE` 时，`CALL "sub"` 找不到 IBM 文件中的 `PROGRAM-ID. SUB.`。
- 程序优先于另一个程序中同名的 `ENTRY`，与运行时相同，`NOCASE` 时也是如此：现在参数会与该程序比较，以前不作任何提示。
- `cobaltite analyze` 的图按同样的规则连接：`LETTERS.cbl` 没有 `CALLS` 边，它的 `CALL` 的 `unknown` 含有 `not-found`，缺少的程序是 `missing:SUB`。改成 `CALL "sub"` 后，边指向 `program:SUB`：id 都用大写。源程序无需修改；用旧的图建立的索引需要重新建立；旧的基础层会被拒绝，请用 `analyze -o` 重新写。
- 尚未支持：GnuCOBOL 的文件之间，以及使用 `PGMNAME(LONGMIXED)` 的 IBM 文件之间，名字的大小写。`check`、`lint` 和图在那里接受任何大小写的程序，因此可能提示实际上没有程序接收的参数。
- 数据项中的名字也按大小写判断，不论它来自 `VALUE`、`MOVE`、常量还是表。在 `LETTERS.cbl` 中加上 `01 PGM PIC X(8).` 后，这些语句给出同样的消息，而 `MOVE "SUB"` 时没有：

```cobol
           MOVE "sub" TO PGM
           CALL PGM USING A ON EXCEPTION DISPLAY "none" END-CALL
```

- 得到 `"sub"` 和 `"SUB"` 的数据项指两个程序，参数与每一个比较。`CAL001` 按原来的大小写写出名字：`it can name sub`。

### 在 check、lint 和图中使用 UNIX 上的默认值

**在 UNIX 上使用默认的 `CASE`（`platform = "unix"`）时，`check` 和 `lint` 按运行所调用的程序比较 `CALL` 的实参，图也有相同的边。** `cobaltite check --rules unix.toml SHORT.cbl` 以 `SUB uses 5 bytes of L, but A has only 2 bytes` 失败；写成 `CALL "SUB"` 时没有提示，图中为 `not-found`。`SHORT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "sub" USING A
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite check --rules unix.toml SHORT.cbl
```

`find`、`export`、语言服务器的搜索以及 `lint` 的规则 `SCP003` 和 `SCP004` 在默认值下仍不区分字母（GRF-145）。

<a id="a-program-called-by-the-name-of-its-file"></a>
## 按文件名调用的程序

**对于 Micro Focus，如果没有别的东西使用该名字，`CALL` 和 `CANCEL` 也接受源文件的名字（不含扩展名）：** 没有这个名字的程序、`ENTRY`、例程，输入描述中也没有相应的回答。被调用的是文件中的第一个程序，不论它的 `PROGRAM-ID` 是什么。`MAIN.cbl`：

```cobol
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "ORDERS" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
```

以及 `ORDERS.cbl`：

```cobol
       PROGRAM-ID. TAKE-ORDER.
       PROCEDURE DIVISION.
           DISPLAY "order"
           GOBACK.
```

```sh
cobaltite run --dialect MF MAIN.cbl ORDERS.cbl
```

运行显示：

```
order
```

- 一次运行只用一个名字：在 `CALL "ORDERS"` 之后，`CALL "TAKE-ORDER"` 会使运行停止，因为手册没有规定同一个文件的两个名字会有什么结果：

```
not supported: CALL of TAKE-ORDER, the name of a program which this run has under its file name ORDERS: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL
```

- **解决办法：** 在每个 `CALL` 和 `CANCEL` 中写同一个名字。`CANCEL` 之后可以用任何一个名字调用该程序。
- 用另一个名字 `CANCEL` 也同样使运行停止：`CALL "ORDERS"` 之后 `CANCEL "TAKE-ORDER"`，以及 `CALL "TAKE-ORDER"` 之后 `CANCEL "ORDERS"`，包括通过指针的 `CALL` 或主程序。用文件名 `CANCEL` 一个没有装载的程序什么也不做。
- 如果这不是想要的程序，请给文件换个名字，或者不要把它交给命令。
- 在 UNIX 上文件名区分大小写，而且没有 `CASE` 时 `CALL` 中的名字是大写的：`CALL "orders"` 找到 `ORDERS.cbl`，找不到 `orders.cbl`。在 Windows 上只有使用 `CASE` 时才区分大小写。规则没有给出平台时与 UNIX 相同。
- `SET … TO ENTRY` 和 `ADDRESS OF PROGRAM` 不接受文件名。在命令中或 `IDENTIFICATION DIVISION` 之前使用 `PROGID-INT-NAME`，或用 `INT`、`GNT`、`OBJ` 给出其他名字时，文件没有自己的名字（[指令](directives.md#程序中间的指令)）。
- 尚未支持：用文件名的 [`CHAIN`](calls.md#chain-语句)，会被拒绝；名字中的文件夹或扩展名，如 `CALL "FOO.int"`；项目的索引（`find`、`export`）和语言服务器不知道文件名；没有被调用的程序的 `ENTRY` 使运行结束；`entryCallback` 的 `"active"` 和 `"finalize"` 只按程序自己的名字查找；所有给出的源程序都算作已装载；`CALL` 短语中的内容在运行前检查，即使该短语永远不执行，也可能因此被拒绝。

<a id="a-copy-of-a-program"></a>
### 程序的副本

**有多个程序的 `PROGRAM-ID` 相同时，Micro Focus 的 `CALL`、`CANCEL` 和 `CHAIN` 使用文件名就是该名字的那一个。** 调用时才装载的程序按其文件名查找（Server Express 2.0 的 `prcall` 2.1.1.1）。命令中文件的顺序没有影响。`START.cbl`：

```cobol
       PROGRAM-ID. START-RATES.
       PROCEDURE DIVISION.
           CALL "RATES"
           STOP RUN.
```

`RATES.cbl`：

```cobol
       PROGRAM-ID. RATES.
       PROCEDURE DIVISION.
           DISPLAY "rates"
           GOBACK.
```

以及它的副本 `RATES-OLD.cbl`，`PROGRAM-ID. RATES.` 相同，显示 `old rates`：

```sh
cobaltite run --dialect MF START.cbl RATES.cbl RATES-OLD.cbl
```

运行显示：

```
rates
```

- 副本用它的文件名调用：`CALL "RATES-OLD"`，在 `CALL "RATES"` 之后也可以。
- 副本已装载时，`CALL "RATES"` 使运行停止，`CANCEL "RATES"` 也一样。如果在 `CALL "RATES"` 之前有 `CALL "RATES-OLD"`，运行会显示 `old rates`，然后停止：

```
not supported yet: CALL of RATES, the program of the file RATES, while this run has another program RATES, that of the file RATES-OLD: which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own
```

- **解决办法：** 给每个程序各自的 `PROGRAM-ID`，这里是在 `RATES-OLD.cbl` 中写 `PROGRAM-ID. RATES-OLD.`。或者在 `CALL "RATES"` 之前写 `CANCEL "RATES-OLD"`。
- 主程序从一开始就已装载：如果它的 `PROGRAM-ID` 与 `RATES.cbl` 相同，而文件是另一个名字，`CALL "RATES"` 也同样停止。
- 没有 `PROGRAM-ID` 的程序以文件名为名字，算作文件名是该名字的那一个。
- 如果文件不能说明是哪一个，运行仍以 `there are several programs RATES` 停止：没有文件叫这个名字，或者不同文件夹中有两个；或者其中一个程序没有自己的文件名，例如使用 `PROGID-INT-NAME`、是源程序中后面的程序，或者在 `RATES.old.cbl` 中。
- `SET … TO ENTRY`、`ADDRESS OF PROGRAM`、`entryCallback` 的 `"active"` 和 `"finalize"`，以及 OpenTP1 的服务都不指文件：有两个程序 `RATES` 时，它们使运行停止。
- 对找到的程序，凡是在运行前或翻译为 Java 时会被拒绝的，即使运行从不到达 `CALL "RATES"` 也同样拒绝，与只有 `RATES.cbl` 时一样。例如，如果 `RATES.cbl` 使用调用约定 1024 而 `CALL` 没有，则什么也不执行：

```
not supported: RATES has the call convention 1024, but is called with 0, by which the COBOL system may become corrupt (HRLHLHPDF804, HRLHLHDPF602)
```

- **解决办法：** 更正 `CALL` 或 `RATES.cbl`。如果想要的是副本，就不要把 `RATES.cbl` 交给命令：这时 `RATES-OLD.cbl` 是唯一的程序 `RATES`。
- `check`、`lint` 和图使用与运行相同的程序。因此参数会与它的形式参数比较，以前没有提示的地方现在可能是错误。

<a id="the-default-on-unix"></a>
## UNIX 上的默认值

**在 UNIX 上，从级别 16 起和只写 `MF` 时，Micro Focus 的默认值是 `CASE`（HRCDRHCDIR1R）。** 在 Windows 上和级别 15 及以前，默认值是 `NOCASE`。是平台打开这个默认值：在规则文件中写 `platform = "unix"`（[设置平台](copybooks.md#设置平台)），用 `--rules unix.toml` 或 `cobaltite.toml` 中的 `rules = ["unix.toml"]` 指定。源程序中、命令行上、`cobol.dir`、`cobaltite.toml` 和规则文件中都没有 `CASE` 和 `NOCASE` 时，默认值是 `CASE`。`cobaltite rules` 只显示规则文件，所以 `run.program-names` 仍显示 `any-case`（[值来自哪里](rule-files.md#值来自哪里)）。

`DEFAULT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

使用 `unix.toml` 时显示 `NONE` 和 `DONE`；使用 `windows.toml` 时显示 `IN S` 和 `DONE`；没有平台时也显示 `IN S` 和 `DONE`：

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```toml
format = 1
name = "windows-mf"
extends = ["MF"]
platform = "windows"
```

```toml
format = 1
name = "plain-mf"
extends = ["MF"]
```

```sh
cobaltite run --rules unix.toml DEFAULT.cbl
```

```sh
cobaltite run --rules windows.toml DEFAULT.cbl
```

```sh
cobaltite run --dialect MF DEFAULT.cbl
```

在 UNIX 上按级别（`--rules unix.toml`）：级别 12 和 15 显示 `IN S`，级别 16、17、18、24 和只写 `MF` 时显示 `NONE`：

```sh
cobaltite run --rules unix.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF DEFAULT.cbl
```

Windows 上和没有平台时在每个级别都仍是 `IN S`：

```sh
cobaltite run --rules windows.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --dialect MF:LEVEL-24 DEFAULT.cbl
```

Without a platform and with `MF` alone the same program, saved as `ALONE.cbl`, also shows `IN S` and `DONE`, with the warning which names `run.program-names`:

```sh
cobaltite run --dialect MF ALONE.cbl
```

胜过默认值的设置显示 `IN S`：程序之前的 `NOCASE`、`--directives NOCASE`、`cobaltite.toml` 中的 `NOCASE`、`cobol.dir` 中的 `NOCASE`，以及规则文件中的 `run.program-names = "any-case"`。`NOCASE.cbl`：

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml NOCASE.cbl
```

```sh
cobaltite run --rules unix.toml --directives NOCASE DEFAULT.cbl
```

```sh
cobaltite run --rules unix.toml --directives CASE DEFAULT.cbl
```

```toml
format = 1
name = "anycase"
extends = ["MF"]
platform = "unix"

[run]
program-names = "any-case"
```

```sh
cobaltite run --rules anycase.toml DEFAULT.cbl
```

在项目的 `cobaltite.toml` 中 `[source]` 下写 `directives = ["NOCASE"]` 并写 `rules = ["unix.toml"]` 时，`cobaltite run --project . PROJ.cbl` 显示 `IN S`；文件夹中的 `cobol.dir` 写有 `NOCASE` 时，`cobaltite run --rules unix.toml COBDIR.cbl` 显示 `IN S`。

在程序之前或在程序内写 `$SET CASE` 会被接受，因为它不改变设置：`INSIDE.cbl` 使用 `unix.toml` 显示 `A B`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           DISPLAY "A B"
      $SET CASE
           GOBACK.
       END PROGRAM M.
```

```sh
cobaltite run --rules unix.toml INSIDE.cbl
```

在程序内写 `$SET NOCASE` 会被拒绝：把 `NOCASE` 移到程序之前或程序之外，或者保留默认值（[指令](directives.md#程序中间的指令)）。

### 变化的地方

在 `platform = "unix"`、级别 16 及以上或只写 `MF`，且没有 `CASE`、`NOCASE` 或规则文件的 `run.program-names` 值时：

| 源程序 | 以前 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| 名字字母不同的独立程序或 `ENTRY`，带 `ON EXCEPTION` | 找到 | 执行短语：`there is no program "…"` | 写相同的字母，或在所有文件中设置 `NOCASE` |
| 同上，不带短语 | 找到 | 运行结束：`there is no program "…"` | 相同的字母，或 `NOCASE` |
| 字母不同的 `CANCEL` | 取消 | 不起作用 | 相同的字母，或 `NOCASE` |
| 字母不同的 `SET ... TO ENTRY` | 找到 | 给出错误过程的地址；其 `CALL` 以 `P is called, but there was no program "…" when SET gave it the address (HRLHLHPDFC03)` 停止 | 相同的字母，或 `NOCASE` |
| 字母不同的 `WHENEVER ... DO CALL`（Pro\*COBOL） | 找到 | `DO CALL` 是不带短语的 `CALL`：运行以 `there is no program "…"` 结束 | 相同的字母，或 `NOCASE` |
| 字母不同的调用原型或程序的 `AS` 名 | 找到 | 只按写出的名字计入：`CALL "F"` 不计入原型 `f`，`pp AS "sub"` 调用 `sub` | 相同的字母、在原型中加引号，或 `NOCASE` |
| `MAPNAME` 配合 `sub-1` 与 `CALL "sub-1"` 或 `CALL "SUB-1"` | 两个调用都找到 `sub-1` | `CALL "sub-1"` 映射为 `sub01` 并找到；`CALL "SUB-1"` 名为 `SUB01`，不是 `sub01`：运行以 `there is no program "SUB01"` 结束 | `CALL "sub-1"`，或 `NOCASE` |
| `TRUNCCALLNAME"8"` 配合 `abcdefghij` | 与写了 `CASE` 时相同 | 与写了 `CASE` 时相同：`CALL "abcdefghij"` 调 `abcdefghij` 在运行前被拒绝；只有 `abcdefgh` 时找到 `abcdefgh` | 改名字，或 `NOCASE` |
| 字母不同的 `entryCallback` 的 `active` 和 `finalize` | 任何字母都为真 | 按写出的名字的字母：`sub` 的 `active` 对 `"sub"` 为真，对 `"SUB"` 为假 | 相同的字母，或 `NOCASE` |
| 字母不同的 `CHAIN`（字面量或数据项） | 找到 | 找不到：执行 `ON EXCEPTION`；没有它时运行结束：`there is no program …` | 相同的字母，或 `NOCASE` |
| 字母不同的 `ADDRESS OF PROGRAM` | 找到 | 为 NULL，并给出警告 `ADDRESS OF PROGRAM "SUB": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)` | 相同的字母，或 `NOCASE` |
| 调用值中为其他字母的数据项的 `CALL` | 找到 | 找不到 | 值写成相同的字母，或 `NOCASE` |
| 文件名中为其他字母、没有 `PROGRAM-ID` 的文件 | 找到 | 找不到（文件名按原样） | 按写出的文件名，或 `NOCASE` |
| 只有字母不同的两个程序 | 停止：有多个程序 | 各按自己的字母 | 什么都不用做，或让名字有更多不同 |
| `PROGRAM-ID. sub.` 不带引号与 `CALL "SUB"` | 找到 | 找不到：`there is no program "SUB"`；`CALL "sub"` 仍找到 | `CALL "sub"`，或 `NOCASE` |
| `FOLD-CALL-NAME"UPPER"` 配合对 `sub` 的 `SET ... TO ENTRY "sub"` | 找到 | 在 `CALL P` 处停止，消息为 `P is called, but there was no program "sub" when SET gave it the address (HRLHLHPDFC03)` | 在 `SET` 中写相同的字母，或写 `NOFOLDCALLNAME` |
| `FOLD-CALL-NAME"LOWER"` 配合 `SET ... TO ENTRY "SUB"` 或 `"ENT"` | 以 `UCA082` 停止 | 在 `CALL P` 处停止，消息为 `P is called, but there was no program "SUB" when SET gave it the address (HRLHLHPDFC03)` | 在 `SET` 中写相同的字母，或写 `NOFOLDCALLNAME` |
| `DIALECT"ENTCOBOL"` 或 `DIALECT"ANS85"` 配合对 `S` 的 `SET ... TO ENTRY "s"` | 找到 | 在 `CALL P` 处停止，消息为 `P is called, but there was no program "s" when SET gave it the address (HRLHLHPDFC03)` | 在 `SET` 中写相同的字母，或在方言之后写 `NOCASE` |
| 输入描述以其他字母应答该名字 | 应答 | `CALL` 找不到程序，运行结束，带 `ON EXCEPTION` 时也一样，因为描述中没有提到这个名字 | 在描述中写相同字母的名字，或 `NOCASE` |
| 程序开始之后的 `$SET CASE` | 拒绝：不在程序之前 | 接受（不改变设置） | 无 |
| 程序开始之后的 `$SET NOCASE` | 接受 | 拒绝：`not supported: the option NOCASE, which is not before a program: its page lets it be in any $SET (HRCDRHCDIR1R), but only one before a program is done here` | 把 `NOCASE` 移到程序之前或程序之外 |

按所写方式运行的补救办法：

- 在运行的所有文件中设置 `NOCASE`。`TWO-M.cbl` 和 `TWO-S.cbl`：

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.
```

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml TWO-M.cbl TWO-S.cbl
```

同样的两个文件去掉 `$SET NOCASE` 后，使用 `unix.toml` 显示 `NONE`，没有它时显示 `IN S`。

- 在 `PROGRAM-ID` 中加引号，并在 `CALL` 中写相同的字母。`QSUB.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite run --rules unix.toml QSUB.cbl
```

- 在 `CALL` 中写相同的字母。`SAME.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml SAME.cbl
```

只加引号不能让 `CALL "SUB"` 找到 `sub`。

其他方言在 `platform = "unix"` 时保持自己的规则：GnuCOBOL 显示 `NONE`，IBM 和 ISO 1985 显示 `IN S`，使用 Micro Focus 规则的 ACUCOBOL-GT 显示 `NONE`：

```toml
format = 1
name = "gc-unix"
extends = ["GC"]
platform = "unix"
```

```toml
format = 1
name = "ibm-unix"
extends = ["IBM"]
platform = "unix"
```

```toml
format = 1
name = "iso-unix"
extends = ["ISO1985"]
platform = "unix"
```

```sh
cobaltite run --dialect GC --rules gc-unix.toml DEFAULT.cbl
cobaltite run --dialect IBM --rules ibm-unix.toml DEFAULT.cbl
cobaltite run --dialect ISO:1985 --rules iso-unix.toml DEFAULT.cbl
cobaltite run --dialect ACU --rules unix.toml DEFAULT.cbl
```

**`CHAIN` 与 `CALL` 一样取名字。** 在默认值下或写了 `CASE` 时，`CHAIN.cbl` 显示两次 `none` 然后结束运行；写成 `CHAIN "sub"`，或在程序之前写 `$SET NOCASE`，则显示 `sub`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC X(3) VALUE "SUB".
       PROCEDURE DIVISION.
           CHAIN "SUB" ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN N ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN "SUB"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml CHAIN.cbl
```

```
there is no program SUB
```

`cobaltite run` 使用生成代码的名字：名字来自生成的 `.int` 的程序按其字母找到。没有页面说明 `CASE` 在 Generate 阶段或对 `.int` 的作用；一条社区回答 KB 3791 说 Generate 阶段的指令对 `.int` 无效，这里引用它而没有页面依据。

<a id="a-rule-file-without-the-rule"></a>
## 规则文件中没有这条规则

**不继承任何方言的规则文件，要处理带有嵌套程序的源程序，就需要 `finding-programs`。** 没有时，消息中有：

```
there is no rule for run.finding-programs
```

- **办法：** 补上这条规则，或继承一个方言。值为 `"gnucobol"` 时，与 GnuCOBOL 一样，嵌套程序可以带有 `AS`，并且总能用自己的名字找到自己；其他情况为 `"standard"`：

```toml
[run]
finding-programs = "standard"
```
