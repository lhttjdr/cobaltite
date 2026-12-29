# 带 `VALUE OF FILE-ID` 的文件为什么用了别的名称

程序写入或读取的文件与旧版 Cobaltite 不同，且文件描述项中有 `VALUE OF FILE-ID` 时，请看本页。

相关：[文件状态](status.md) · [写出的文件](written-files.md) · [全部文档](../README.md)

**对 Micro Focus，`FD` 中的 `VALUE OF FILE-ID` 决定文件名，即使 `ASSIGN` 中写了别的名称。** 旧版 Cobaltite 忽略该子句，使用 `ASSIGN` 中的名称。

## 哪些程序受影响

- 方言 `MF`（所有版本）：同一文件在 `ASSIGN` 和 `VALUE OF FILE-ID` 中都写了名称的程序。现在打开的是 `VALUE OF FILE-ID` 的文件。`check`、`run`、`compile` 和 `java` 给出警告（`check.files.file-id`），对下面的示例是 `the file REPORT-FILE has the name in its VALUE OF FILE-ID, "described.dat", and not the one in ASSIGN, "assigned.dat"`。该子句的手册页说明它覆盖 `ASSIGN`，并且编译器为此给出消息（HRLHLHPDF40S，COBCH1658）。两处名称相同时没有警告。
- 方言 `RM`，并用规则文件补上其规则中没有的文件规则（`run.files`）时：`ASSIGN` 中只有设备的程序，如 `ASSIGN TO DISC`。以前文件使用 `SELECT` 中的名称，现在使用 `VALUE OF FILE-ID` 的名称。`ASSIGN` 中有名称时没有变化：以它为准（RM/COBOL Language Reference 第 107 页）。
- GnuCOBOL 和其他方言不变：以 `ASSIGN` 中的名称为准。
- `SORT` 的工作文件（`SD`）的名称不起作用。

对 Micro Focus，以下程序以前能运行，现在被拒绝：

- `ASSIGN TO PRINTER` 不带名称，同时有 `VALUE OF FILE-ID`：`PRINTER` 表示打印机，而该子句表示文件。
- `VALUE OF FILE-ID` 中的数据项没有声明（使用 `DIALECT"RM"` 时视为 `PIC X(256)`，并给出提示 `NAM002`；使用该指令的程序尚不能运行）、不是字母数字项或不在 `WORKING-STORAGE SECTION` 中；或者其中的字面量是数字。

不带名称的 `ASSIGN TO DISK` 以前被拒绝，现在使用 `VALUE OF FILE-ID` 中的名称运行（HRLHLHPDF209）。

## 示例

```cobol
       identification division.
       program-id. writes.
       environment division.
       input-output section.
       file-control.
           select report-file assign to "assigned.dat".
       data division.
       file section.
       fd report-file value of file-id is "described.dat".
       01 report-line   pic x(4).
       procedure division.
           open output report-file.
           move "DONE" to report-line.
           write report-line.
           close report-file.
           goback.
```

| 方言 | 写出的文件 |
| --- | --- |
| `MF` | `described.dat` |
| `GC`，以及旧版 Cobaltite 的 `MF` | `assigned.dat` |

## 如何处理

- 要继续使用 `ASSIGN` 中的文件，请从 `FD` 中删去 `VALUE OF FILE-ID`。
- 要在所有方言中都使用 `VALUE OF FILE-ID` 的文件，请在 `ASSIGN` 中也写这个名称。
- 旧版以 `ASSIGN` 中的名称写出的文件仍在原处：如果程序要读取它们，请改名。
- 该名称与 `ASSIGN` 中的名称一样参与映射：变量 `dd_described.dat` 可以指定另一个文件。
