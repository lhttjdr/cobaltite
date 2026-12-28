# 运行的状态被拒绝时（Micro Focus）

Cobaltite 拒绝 `STOP RUN` 或 `GOBACK` 的 `GIVING` 或 `RETURNING` 之后的数据项时，应该修改或设置什么。

相关：[GIVING 之后可以写什么，附依据](../dialects/compatibility/execution.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**运行的状态需要一个大小与 `RETURN-CODE` 相同的 `COMP-5` 数据项，通常是 `PIC S9(9) COMP-5`。** 手册要求“the type and usage that is expected by the operating system”（HRLHLHPDFC06），没有说明其他数据项会让系统得到什么。

受影响的有：

- 任何程序中的 `STOP RUN GIVING`。在程序运行之前拒绝。
- 最先运行的程序中的 `GOBACK GIVING`，以及带 `EXITPROGRAM"GOBACK"` 时该程序中的 `EXIT PROGRAM GIVING`。程序会运行，到该语句时以这条消息结束。
- 不受影响：被其他程序调用的程序中的 `GOBACK GIVING` 和 `EXIT PROGRAM GIVING`、整数、`RETURN-CODE`，以及没有 `GIVING` 的语句。

<a id="from-the-message-to-the-remedy"></a>
## 从消息到解决办法

| 消息中有 | 原因 | 怎么做 |
| --- | --- | --- |
| `… after GIVING as the status of the run, as it is not COMP-5`（`UCA041`） | 数据项是 `COMP`、`COMP-3`、`DISPLAY`、组、文本或数据项的一部分 | [使用 COMP-5 数据项或 RETURN-CODE](#the-item-is-not-comp-5)，或者[接受 `UCA041`](#accept-the-point) |
| `… as it is not an integer`（`UCA041`） | `COMP-5` 数据项的 `PICTURE` 中有小数位或 `P` | 使用整数，做法与第一行相同 |
| `… as it is not COMP-5 and cannot be moved to a number` | 数据项是指针或地址 | 给出一个数字 |
| `… has to have the … bytes of the status of the run, which RTNCODE-SIZE gives` | 数据项比 `RETURN-CODE` 长或短 | [修改 PICTURE 或指令](#the-item-has-another-size) |
| `… does not fit in the … bytes of the status of the run` | 整数太大 | 给出更小的整数 |

<a id="the-item-is-not-comp-5"></a>
## 数据项不是 COMP-5

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
not supported: RC after GIVING as the status of the run, as it is not COMP-5 (UCA041 …)
```

- **办法 1：** 把数据项描述为 `01 RC PIC S9(9) COMP-5 VALUE 4.`
- **办法 2：** 数据项保持不变，把数字放入 `RETURN-CODE`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           MOVE RC TO RETURN-CODE
           GOBACK.
       END PROGRAM JOB.
```

<a id="the-item-has-another-size"></a>
## 数据项的大小不同

**大小就是 `RETURN-CODE` 的大小，由指令 `RTNCODE-SIZE` 给出：2、4（默认）或 8 字节。** IBM 的方言设置 2，`P64` 设置 8。

```cobol
      $SET RTNCODE-SIZE"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP-5 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)
```

- **办法：** 2 字节用 `PIC S9(4) COMP-5`，4 字节用 `PIC S9(9) COMP-5`，8 字节用 `PIC S9(18) COMP-5`，或者改用另一个 `RTNCODE-SIZE`。
- 被其他程序调用的程序返回的数据项，大小是地址的大小，即 4 或 8 字节，与 `RTNCODE-SIZE` 无关。如果一个程序两种方式都用，而两个大小不同，请使用 `RETURN-CODE`。

<a id="accept-the-point"></a>
## 接受这个点

**使用级别 `unguaranteed` 时，状态是把数据项 `MOVE` 到 `COMP-5` 数据项的结果，并给出警告。** 不保证 Micro Focus 的编译器也这样做。只用于一条命令：

```
cobaltite run --dialect MF --unspecified UCA041=unguaranteed JOB.cbl
```

用于整个项目，写在 `cobaltite.toml` 中：

```toml
[unspecified]
rules = { UCA041 = "unguaranteed" }
```

`measured` 不能接受它，因为 Micro Focus 没有允许测量的来源。完整说明见[配置](../unspecified-behaviour.md#配置)。
