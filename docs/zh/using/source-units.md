# 什么都不执行的源程序

Micro Focus 的程序以前以状态 0 结束却没有任何输出，现在被拒绝；或者 `check` 说没有程序。本页说明这时该怎么办。

相关：[CALL 会找到哪个程序](program-names.md) · [JSON 输出](json.md) · [图的导出](../ai/graph-export/units.md) · [文档目录](../README.md#文档目录)

**只有当某个部或部的一部分写在程序或类的头之前时，Micro Focus 的源程序才被拒绝。** 以前这段文本被当作一个独立的程序执行，它什么都不做，后面的程序从未启动。**其他源程序照常运行，其中一些有新的警告。**

| 源程序中有 | 方言 | 原来的结果 | 现在的结果 | 办法 |
| --- | --- | --- | --- | --- |
| `CLASS-CONTROL`、`SPECIAL-NAMES`、`REPOSITORY`、`ENVIRONMENT DIVISION`、`DATA DIVISION` 或第二个 `IDENTIFICATION DIVISION` 写在头之前 | Micro Focus | 状态 0，什么都没有执行 | `run`、`compile`、`java`、`check` 和 `lint` 都拒绝，状态 1 | [把这段文本放到 `PROGRAM-ID` 之后](#text-before-the-program) |
| 程序 `SHOW` 没有过程部，也没有 `END PROGRAM`，后面还有另一个程序 | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | 如果它本来就什么都不做，写上 `END PROGRAM SHOW.`；否则写上它的 `PROCEDURE DIVISION` |
| 程序 `SHOW` 没有过程部，却包含另一个程序 | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | 在被包含的程序之前写上它的 `PROCEDURE DIVISION` |
| 只有环境部或数据部，或者它带有自己的 `END PROGRAM` | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | 如果是 copybook，无需修改；否则给程序写上 `PROGRAM-ID` 和 `PROCEDURE DIVISION` |
| 最后一个 `END PROGRAM` 之后还有语句，或者另一个程序的文本没有 `PROGRAM-ID` | 全部 | `run` 拒绝；`check` 和 `lint` 什么都不说 | `check`、`lint` 和 `analyze` 也会报告 | 给程序写上 `PROGRAM-ID`，或删除这段文本 |
| 没有程序：空文件、只有注释、只有数据项 | 全部 | `run` 拒绝；`check`、`lint` 和 `analyze` 什么都不说 | `check`、`lint` 和 `analyze` 给出警告：`there is no program`；状态仍为 0 | copybook 无需修改：使用 copybook 的扩展名（`.cpy`），或用 `-I` 给出它的文件夹，就不会报告 |

运行第一行那种源程序的脚本，以前得到状态 0，现在得到 1。其他各行的状态不变。

<a id="text-before-the-program"></a>
## 写在程序之前的文本

**程序的各部只有一种顺序：标识部、环境部、数据部、过程部**（HRLHLHPDF101）。`CLASS-CONTROL` 是环境部的段（HRLHLHOOXT04）。`SHOW.cbl` 被拒绝：

```cobol
       CLASS-CONTROL.
           Account IS CLASS "account".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```sh
cobaltite run --dialect MF SHOW.cbl
```

```text
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); put it behind PROGRAM-ID SHOW
```

- **办法：** 按消息所说，把这段文本放到 `PROGRAM-ID` 段之后。这样 `SHOW.cbl` 会显示 `shown`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `ENVIRONMENT DIVISION` 和 `DATA DIVISION` 也放在同一位置。第二个 `IDENTIFICATION DIVISION` 头应当删除。
- 注释、指令（`$SET`、`$IF`）和 `REPLACE` 可以写在程序之前。
- 如果文本在 copybook 中，消息给出的是 copybook 的行。

## 哪些仍然是程序

- **没有标识部**的程序以文件名为名（HRLHLHPDFX01）。它需要 `PROCEDURE DIVISION` 及其后的语句；在那之前可以有其他部。
- **没有过程部**的程序什么都不做（HRLHLHPDF601）。它有名字并有 `END PROGRAM`，或者文件中只有它时，没有警告。
