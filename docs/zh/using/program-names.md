# CALL 会找到哪个程序

`CALL` 找不到程序，或找到的程序与较早的 Cobaltite 不同，以及 `PROGRAM-ID` 中的 `AS` 或 `CANCEL` 被拒绝时，应该修改什么。

相关：[CALL 因原型被拒绝时](calls.md) · [自己的规则文件](rule-files.md) · [规则](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

**只有下列源程序受影响：`PROGRAM-ID` 中有 `AS`；嵌套程序调用自己的名字；对不存在的程序或运行时系统的例程（例如 `MQCONN`）执行 `SET … TO ENTRY`；在 Java 中，对尚未返回的程序执行 `CANCEL`，由 `entryCallback` 调用 `INITIAL` 程序，或有两个同名的程序；对 Micro Focus，使用指令 `CASE` 或 `FOLD-CALL-NAME"LOWER"`，或者用源文件名 `CALL`、`CANCEL`。** 较早的 Cobaltite 忽略 `AS`。`AS` 的其他影响，例如指令 `MAPNAME` 会改变的名字，见 [AS 后带有名称的程序](calls.md#a-program-with-a-name-after-as)。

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
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有带 `ON EXCEPTION` 的 `CALL "sub"` 或 `CALL "SUB"`，或者对它的 `CANCEL`、`SET … TO ENTRY` | Micro Focus | 名字按原样使用 | 在该语句处拒绝，编号 `UCA082`；如果之前有不带 `ON EXCEPTION` 的 `CALL` 找到过这类程序，则不拒绝 | [给程序名加引号](#small-letters-with-case) |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，同时另有同名的程序 `SUB`、库例程，或者输入描述中对该名字的应答 | Micro Focus | 名字按原样使用 | 在该语句处拒绝，编号 `UCA082` | [给程序名加引号](#small-letters-with-case) |
| 有 `CASE`，正在执行的 `PROGRAM-ID. sub.` 不带引号，并且对名字为 `sub` 或 `SUB` 的 `entryCallback` 使用 `active` 或 `finalize` | Micro Focus | 名字按原样使用 | 在该 `INVOKE` 处拒绝，编号 `UCA082`；如果之前有不带 `ON EXCEPTION` 的 `CALL` 找到过这类程序，则不拒绝 | [给程序名加引号](#small-letters-with-case) |
| 有 `CASE`，`PROGRAM-ID. sub.` 不带引号，并且有不带 `ON EXCEPTION` 的 `CALL "SUB"` | Micro Focus | `there is no program "SUB"` | 调用该程序 | 无需修改 |
| 有 `CASE`，调用原型 `f` 不带引号，同时有程序 `"f"` 或 `"F"` | Micro Focus | 原型有效 | 在 `CALL` 处拒绝，编号 `UCA082` | [给原型的名字加引号](#small-letters-with-case) |
| 使用 `NOCASE` 的文件中有带 `ON EXCEPTION` 的 `CALL`，被调用的 `PROGRAM-ID. sub.` 在使用 `CASE` 的文件中 | Micro Focus | 执行 `ON EXCEPTION` | 在该语句处拒绝，编号 `UCA082` | 写成 `PROGRAM-ID. "SUB".`，或者两个文件使用相同的指令 |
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
**没有 `AS` 时，两个同名的程序只在有语句使用这个名字的地方使运行停止**，在 Java 中也是如此：两个文件可以各自带有同一个程序的副本。`AS` 相同的两个副本也算作这样的程序。运行之前，`check` 会指出每个这样的语句：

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
- **名字的大小写**与 `SET … TO ENTRY` 相同：使用 `CASE` 时见[小写字母](#small-letters-with-case)；使用 `FOLD-CALL-NAME"LOWER"` 时，名字写成小写。
- **例程：** 库例程或运行时系统的例程（例如 `MQCONN`）会使运行在该处停止：在 Cobaltite 中，指针不能调用它。
- **尚不支持，在运行之前拒绝：** 作为 `CALL` 或 `INVOKE` 的实参、在 `GIVING` 之后、使用程序原型，以及使用国家文字或国家数据项（例如带 `NSYMBOL"NATIONAL"` 的 `N"S"`）。在 Java 中还包括条件里名字在数据项中的情况；请先用 `SET` 把地址放进指针。

<a id="small-letters-with-case"></a>
## 使用 CASE 时的小写字母

**使用 `CASE` 时，含小写字母的程序名要加引号。** 不加引号时，一页手册说名字保持原样（HRCDRHCDIR1R），另一页说转换为大写（HRLHLHCLANU005）。如果语句的结果取决于这一点，运行会在该语句处停止。`SMALL.cbl`：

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
CALL of sub, which finds the program sub only if its name is sub and not SUB: without quotation marks and with CASE no page settles which it is (HRCDRHCDIR1R, HRLHLHCLANU005); PROGRAM-ID "sub" or PROGRAM-ID "SUB" does
```

- **解决办法：** 写成 `PROGRAM-ID. "sub".` 和 `END PROGRAM "sub".`，调用原型也一样。这时 `SMALL.cbl` 显示 `sub` 和 `none`。
- 或者对所有文件设置 `FOLDCALLNAME"UPPER"`，前提是没有两个名字只差大小写。`CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 中的名字都会变成大写；`SET … TO ENTRY` 中的名字需要自己写成大写。
- 或者对所有文件设置 `NOCASE`，前提是没有两个名字只差大小写。
- 不带 `ON EXCEPTION` 的 `CALL` 如果找到程序就会运行：假如程序是另一个名字，运行本来就会在那里结束。之后的语句都采用同一个名字，因此大小写不同的 `CALL` 找不到程序。
- `cobaltite check --json --for run,compile` 会在运行之前指出这些语句，ID 为 `run.program.letters`。
- 要接受按原样书写的名字，把 `UCA082` 设为 `unguaranteed`。转换为 Java 时会拒绝这个级别。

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
- 不带引号的程序 `PROGRAM-ID. sub.` 对 `CALL "sub"` 和 `CALL "SUB"` 都算数。把 `UCA082` 设为 `unguaranteed` 时，它的名字是 `sub`：带 `ON EXCEPTION` 的 `CALL "SUB"` 找不到程序，与运行时相同。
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
- 尚未支持：用文件名的 [`CHAIN`](calls.md#chain-语句)，会被拒绝；名字中的文件夹或扩展名，如 `CALL "FOO.int"`；项目的索引（`find`、`export`）和语言服务器不知道文件名；没有被调用的程序的 `ENTRY` 使运行结束；`entryCallback` 的 `"active"` 和 `"finalize"` 只按程序自己的名字查找；有 `CASE` 时，`SUB.cbl` 中 `PROGRAM-ID. sub.` 和带短语的 `CALL "SUB"` 是 UCA082；所有给出的源程序都算作已装载；`CALL` 短语中的内容在运行前检查，即使该短语永远不执行，也可能因此被拒绝。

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
