# PERFORM、NOT 或 SET TO TRUE 的结果出乎意料时（Micro Focus）

本文是英文版 [`docs/using/control-flow.md`](../../using/control-flow.md) 的翻译，以英文版为准。

由于 Micro Focus 关于 `PERFORM`、缩写条件或 `SET … TO TRUE` 的规则，程序的运行与预期不同或中途停止时，应该修改什么。

相关：[规则及其页面](../dialects/compatibility/README.md#micro-focus-的-perform缩写条件和-set-to-true) · [CALL 被拒绝时](calls.md) · [文档目录](../README.md#文档目录)

**使用 `--dialect MF` 时，Cobaltite 在 `run`、编译的程序和 Java 中都遵循 Micro Focus 的页面。** 其他方言有其他规则，所以请选择程序当初面向的编译器的方言。

## 哪些程序受影响

| 程序中有 | 结果 |
| --- | --- |
| 用 `GO TO` 离开 `PERFORM` 的范围 | [该 `PERFORM` 保持活动](#用-go-to-离开-perform) |
| 执行自身的过程 | 可以运行，每个 `PERFORM` 回到自己的位置 |
| 缩写条件中 `>=`、`<=` 或 `<>` 之前的 `NOT` | [`NOT` 只对一个关系有效](#缩写条件中的-not)，`--dialect IBM` 也是如此 |
| 对 `JUSTIFIED` 项或编辑项使用 `SET … TO TRUE` | [字面量按 `VALUE` 的方式放置](#set-to-true)，`--dialect IBM` 和 `RM` 也是如此 |

## 早期构建与现在的结果

以下程序在 Cobaltite 的早期构建中可以运行，现在得到另一个结果、中途停止，或者终于可以运行。编译的程序和 Java 也是如此。

| 程序 | `--dialect` | 早期 | 现在 |
| --- | --- | --- | --- |
| 执行自身三层、之后显示 `B` 的段落 | MF | `B` 两次 | `B` 三次 |
| 用 `GO TO` 离开后又再次执行的 `PERFORM`；以后控制通过 `GO TO` 或顺序执行到达它的末尾 | MF | 继续到下一个段落 | 回到被离开的那个 `PERFORM` 之后 |
| `IF A = 9 OR NOT >= 5 OR 3`，其中 `A` 是 5 | MF, IBM | 假 | 真 |
| `SET XA TO TRUE`，其中 `X` 是 `PIC X(3) JUSTIFIED`，`XA` 是 `VALUE "A"` | MF, IBM, RM | `[  A]` | `[A  ]` |
| `SET E7 TO TRUE`，其中 `E` 是 `PIC ZZ9`，`E7` 是 `VALUE "7"` | MF, IBM, RM | `[  7]` | `[7  ]` |
| `SET E0 TO TRUE`，其中 `E` 是 `PIC ZZ9 BLANK WHEN ZERO`，`E0` 是 `VALUE 0` | MF | 空格 | 运行之前拒绝（`UDT061`） |
| `IF G ALPHABETIC`，其中组 `G` 的长度为 0 | MF | 真 | 在该处停止（`UDT060`） |
| 两个语句之间的 `$SET OLDNEXTSENTENCE` | MF | 拒绝 | 其后的 `NEXT SENTENCE` 与 `CONTINUE` 作用相同 |

要得到第一个 `SET` 的早期结果，请写 `MOVE "A" TO X`。对于 `NOT`，请写出完整的条件。对于被离开的 `PERFORM`，请[让其范围正常结束](#用-go-to-离开-perform)。

## 从消息到办法

| 消息中有 | 办法 |
| --- | --- |
| `PERFORM nested too deeply: 10000000 of them have not come back; …`，在 Java 中为 `PERFORM or CALL nested too deeply: …` | 让范围[正常结束](#用-go-to-离开-perform)，不要用 `GO TO` 离开 |
| `not supported: SET of a condition-name of …, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 …` | [改用 `MOVE`，或设置该点](#set-to-true) |
| `not supported: a class condition for …, a group which has the length 0 (UDT060 …` | 先测试该组不为空：`IF N > 0 AND G ALPHABETIC`，其中 `N` 是 `DEPENDING ON` 后面的项。没有设置可用，因为 Micro Focus 的两个页面互相矛盾 |

## 用 GO TO 离开 PERFORM

只有最后执行且尚未返回的 `PERFORM`，其范围的末尾才被识别。因此下面用 `GO TO` 离开 `CHECK-N` 之后，`STEP-1-EXIT` 的末尾不被识别：控制继续进入 `CHECK-N`，程序显示 `OK`、`CHECKED` 和 `BACK`。

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'OK'.
```

请让每个范围自己结束，然后再测试它的结果。下面的程序只显示 `BACK`：

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N THRU CHECK-N-EXIT
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO CHECK-N-EXIT.
           DISPLAY 'OK'.
       CHECK-N-EXIT.
           EXIT.
```

## 缩写条件中的 NOT

`NOT` 只在 `GREATER`、`>`、`LESS`、`<`、`EQUAL` 和 `=` 之前是运算符的一部分。如果想要别的含义，请写出完整的条件。

| 写法 | 含义 |
| --- | --- |
| `A = 9 OR NOT >= 5 OR 3` | `A = 9 OR NOT (A >= 5) OR A >= 3` |
| `A = 9 OR NOT > 5 OR 3` | `A = 9 OR NOT (A > 5) OR NOT (A > 3)` |

## SET TO TRUE

条件名的字面量按 `VALUE` 子句的方式放置：在 `JUSTIFIED` 项中从左边开始，在编辑项中不编辑。数字字面量会被编辑。如果要让值右对齐或经过编辑，请改用 `MOVE`。

对带 `BLANK WHEN ZERO` 的项使用数字字面量 0，默认拒绝，因为页面没有说明该项得到的是零还是空格（[UDT061](../unspecified-behaviour.md#已登记的点)）。

- 最好的办法：对该项 `MOVE 0 TO`，结果是空格。
- 不改源程序而得到空格，会有警告，并且不保证 Micro Focus 的行为相同：

```sh
cobaltite run --dialect MF --unspecified UDT061=unguaranteed PROG.cbl
```

在项目中写在 `cobaltite.toml` 里：

```toml
[unspecified]
rules = { UDT061 = "unguaranteed" }
```
