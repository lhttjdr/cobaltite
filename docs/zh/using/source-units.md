# 什么都不执行的源程序

Micro Focus 的程序以前以状态 0 结束却没有任何输出，现在被拒绝；或者 `check` 说没有程序。本页说明这时该怎么办，以及如何检查只是描述项一部分的 copybook。

相关：[CALL 会找到哪个程序](program-names.md) · [JSON 输出](json.md) · [图的导出](../ai/graph-export/units.md) · [文档目录](../README.md#文档目录)

**新增的拒绝只有一种：程序之前的文本，也就是写在启动运行的程序或类的头之前的某个部或部的一部分。** Micro Focus 方言以前把它当作一个独立的程序执行，它什么都不做，后面的程序从未启动。**其他源程序的结果与以前相同，只是按文件名执行的 `CALL` 不再找到这样的文本；其中一些有新的警告。** 只是描述项一部分的 copybook 不再是错误。

| 源程序中有 | 方言 | 原来的结果 | 现在的结果 | 办法 |
| --- | --- | --- | --- | --- |
| 程序之前的文本：启动运行的源程序中，环境部或数据部的任何内容写在程序的 `IDENTIFICATION DIVISION` 头之前，或这个头出现两次 | Micro Focus | 状态 0，什么都没有执行；只有 `SELECT` 和 `FD` 缺少其中一个时被拒绝 | `run`、`compile`、`java`、`check` 和 `lint` 都拒绝，状态 1 | [把这段文本放到消息所说的位置](#text-before-the-program) |
| 同样的文本直接写在 `PROGRAM-ID` 之前，没有这个头：`CLASS-CONTROL. … PROGRAM-ID. SHOW.` | Micro Focus | 被拒绝，但消息没有说明原因；对于 `FILE SECTION` 和 `SCREEN SECTION`，`check` 什么都不说。如果只有 `ENVIRONMENT DIVISION` 头，或是数据部的其他节，则与第一行相同，在另一个源程序中则与那一行相同 | 被拒绝；消息说明原因 | [把这段文本放到消息所说的位置](#text-before-the-program) |
| 同一源程序的两个程序之间的文本；写在需要它的类之前的 `CLASS-CONTROL` | Micro Focus | 被拒绝，但消息没有说明原因 | 被拒绝；消息说明原因 | [把这段文本放到消息所说的位置](#text-before-the-program) |
| 程序之前的文本位于运行的另一个源程序中（`run MAIN.cbl LIB.cbl` 中的 `LIB.cbl`），并且不属于以前就被拒绝的情况 | Micro Focus | 运行继续；按文件名执行的 `CALL`（`LIB`）会找到这段文本，什么都不做 | 运行继续，并有警告。对 `CALL` 来说没有程序 `LIB`：执行 `ON EXCEPTION`，或者运行停在那里。`check` 和 `lint` 报告问题，状态 1 | 同上。与以前一样，只有当文本后面的程序没有 `IDENTIFICATION DIVISION` 头时，其他源程序中的 `CALL` 才能找到它；有这个头时，它被包含在文本之中 |
| 同样的情况，使用 `--rules MF` | 其他方言，例如 `--dialect IBM` | 与 Micro Focus 相同 | 与 Micro Focus 相同；消息中没有页面 | 同上 |
| 程序 `SHOW` 没有 `END PROGRAM`，以环境部的节或段、`FILE SECTION` 或 `SCREEN SECTION` 结尾，紧接着就是下一个程序的 `PROGRAM-ID` | Micro Focus | 被拒绝，但消息没有说明原因；对于 `FILE SECTION` 和 `SCREEN SECTION`，`check` 什么都不说 | 被拒绝；消息说明原因 | 在那个 `PROGRAM-ID` 之前写上 `END PROGRAM SHOW.` |
| 其他没有过程部、也没有 `END PROGRAM` 的程序 `SHOW`，后面还有另一个程序 | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | 如果它本来就什么都不做，写上 `END PROGRAM SHOW.`；否则写上它的 `PROCEDURE DIVISION` |
| 程序 `SHOW` 没有过程部，却包含另一个程序 | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | 在被包含的程序之前写上它的 `PROCEDURE DIVISION` |
| 只有环境部或数据部，或者它带有自己的 `END PROGRAM` | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | 如果是 copybook，无需修改；否则给程序写上 `PROGRAM-ID` 和 `PROCEDURE DIVISION` |
| 最后一个 `END PROGRAM` 之后还有语句，或者另一个程序的文本没有 `PROGRAM-ID` | 全部 | `run` 拒绝；`check` 和 `lint` 什么都不说 | `check`、`lint` 和 `analyze` 也会报告 | 给程序写上 `PROGRAM-ID`，或删除这段文本 |
| 没有程序：空文件、只有注释、只有数据项 | 全部 | `run` 拒绝；`check`、`lint` 和 `analyze` 什么都不说 | `check`、`lint` 和 `analyze` 给出警告：`there is no program; if this is a copybook, …`；状态仍为 0 | copybook 无需修改：使用 copybook 的扩展名（`.cpy`），或用 `-I` 或 `[copybooks]` 的 `paths` 给出它的文件夹，就不会报告。扩展名为 `.cob` 的 `EXEC SQL INCLUDE` 成员也是如此 |
| 只是某个描述项或语句的一部分的 copybook，如 `PIC X(20).`，单独检查或随文件夹一起检查 | 全部 | `check` 和 `lint` 拒绝：`Could not parse NAMEPIC.cpy`，状态 1 | 不报告，状态 0；`--json` 中为 `info` | [连同 copybook 一起检查程序](#a-copybook-which-is-a-part-of-an-entry) |

运行第一行那种源程序的脚本，以前得到状态 0，现在得到 1；用 `check` 或 `lint` 检查程序之前有文本的源程序的脚本也是如此。如果另一个源程序中有这样的文本，运行可能停在以前什么都不做的 `CALL` 上。如果文件夹中有只是描述项一部分的 copybook，而没有其他错误，`check`、`lint`、`format`、`unknown` 和 `detect` 的状态以前是 1，现在是 0。对于有[不认识的描述项文本](#a-copybook-which-is-a-part-of-an-entry)的源程序，`check` 和 `lint` 的状态以前是 0，现在是 1。除此之外状态不变。

<a id="text-before-the-program"></a>
## 写在程序之前的文本

**程序的各部只有一种顺序：标识部、环境部、数据部、过程部**（HRLHLHPDF101）。`CLASS-CONTROL` 是环境部的段（HRLHLHOOXT04）。运行由 `SHOW.cbl` 启动，因此它被拒绝：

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
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); write it behind PROGRAM-ID SHOW, each part in the division it belongs to, which is there once
```

- **办法：** 按消息所说，把这段文本写到 `PROGRAM-ID` 之后。这样 `SHOW.cbl` 会显示 `shown`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **每个部以及其中的每个头只出现一次。** 如果程序本身已有这个部，去掉这段文本的头，把其余内容写到程序中相应的头之下。`DATA DIVISION` 放在环境部之后。
- 第二个 `IDENTIFICATION DIVISION` 头应当删除。
- 在标识部之后也可以不写 `ENVIRONMENT DIVISION` 头，厂商的例子就是这样。
- 注释、指令（`$SET`、`$IF`）和 `REPLACE` 可以写在程序之前。
- 如果文本在 copybook 中，消息给出的是 copybook 的行。

<a id="a-copybook-which-is-a-part-of-an-entry"></a>
## 只是描述项一部分的 copybook

**无法单独读取的 copybook 不是 `check` 和 `lint` 的错误。** 凡是可以写一个词的地方都可以写 `COPY`，仅凭库文本无法判断它是否正确（HRLHLHCOMP02）。`src/NAMEPIC.cpy` 和 `src/CUST.cbl`：

```cobol
           PIC X(20).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTNAME
           COPY NAMEPIC.
       PROCEDURE DIVISION.
           MOVE "Smith" TO CUSTNAME
           DISPLAY CUSTNAME
           GOBACK.
```

```sh
cobaltite check --dialect MF --preprocess src
```

这条命令什么都不报告，状态为 0。`--json` 中有一条诊断，严重程度为 `info`，ID 为 `check.syntax.copybook-part`，位置是解析器停下的地方。

- **单独看不出其中有没有错误**，因此请用 `--preprocess` 检查程序，或者用 `--project`，它会读取 copybook，除非 `expand = false`。语句中的错误，如 `MVOE 2 TO A.`，是复制它的程序的错误。描述项中的错误，如 `PIC X(20) VALU "A".`，也是如此：`check` 和 `lint` 给出 copybook 中的位置 `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`，用语与 `run` 相同；随后在程序的描述项处给出一条 `uncertain`：`the length of CUSTNAME is not known: part of this entry was not understood`。复制了两次的 copybook 只报告一次。
- **描述项中有不认识的文本时，`check` 和 `lint` 以 1 结束**，无论它在程序本身还是在 copybook 中；`check` 失败即停止的脚本会在这些程序上停止，`run` 也拒绝它们。它或者是错误，或者是 Cobaltite 还不接受的写法，例如托管 COBOL 的 `01 D type "System.DateTime".`。错误请改正。有效的写法还不能运行或翻译：不要把这个程序交给 `check`，或者在读取 `--json` 的构建中忽略 ID `check.syntax.not-understood`。
- **只是 `uncertain`、状态为 0 的情况：** 描述项结束之前有内容没有按编译器的方式读取，因此该描述项可能是正确的：
  - 没有执行的 `COPY`、`REPLACE`、`EXEC SQL INCLUDE`、`-INC` 或 `++INCLUDE`：请加上 `--preprocess` 和 copybook 的文件夹。
  - `$IF`、`>>IF` 或 `>>EVALUATE` 的条件在这里没有值，因此所有分支都留在文本中：请给出这个值，对 `$IF NOSUCH = 1` 使用 `--directives "CONSTANT NOSUCH(1)"`。
  - 被拒绝的、决定如何读取源程序的指令，例如 `$SET PREPROCESS(XX)` 或 `SOURCEFORMAT"TERMINAL"`。
  - `WITH DEBUGGING MODE` 之后的调试行，`check` 把它们当作注释：`run` 会说明程序是否正确。
  - 描述项本身含有不属于该编码的字节：请给出正确的 `--encoding`。
- **不加 `--preprocess`** 时不读取 copybook。状态为 0，`CUST.cbl` 有一条警告：`COPY NAMEPIC. in line 6 was not read, so what it brings in is not known here`。
- **什么是 copybook：** 扩展名为 copybook 扩展名（`.cpy`）的文件，或者位于 `COPY` 查找的文件夹中且没有 `PROGRAM-ID` 的文件。这些文件夹是 `-I`、`[copybooks]` 的文件夹，以及有 COBCPY 的方言的 COBCPY 文件夹，由 `COBOPT` 或 `COPYPATH` 设置的也算。其他无法解析的文件都是错误。
- **仍然是错误的：** 无法解析、并且其中有程序、类、函数或其他源单元开头的 copybook：部的头，如 `PROCEDURE DIVISION USING A.`，或 `PROGRAM-ID` 这样的段。Micro Focus 的程序不需要别的头（HRLHLHPDF101）。
- **位于 copybook 文件夹中、没有任何头的 Micro Focus 程序**会被当作 copybook：只有句子的文件，或以 `WORKING-STORAGE SECTION` 开头的文件。它的错误以前报告为状态 1，现在只是信息，状态 0。请写上它第一个部的头 `PROCEDURE DIVISION.` 或 `DATA DIVISION.`，或写上 `PROGRAM-ID`，或不要把它放在 copybook 文件夹中：这样它又会是错误。
- **`run`、`compile`、`java` 和 `check --for` 仍然拒绝**作为源程序给出的这种 copybook；`layout`、`flow`、`uses`、`parse`、`query` 和 `dialects` 也是如此，`batch` 把它计为失败。
- **`format`、`unknown` 和 `detect`** 会列出这个 copybook，状态为 0（以前为 1）：`format` 不改动它，并计入未格式化的文件；`unknown` 单独计数；`detect` 把它放在 `Parts` 行，而不是 `Failed` 行。语言服务器和桌面应用把这条消息显示为信息，而不是错误。

## 哪些仍然是程序

- **没有标识部**的程序以文件名为名（HRLHLHPDFX01）；使用指令 `CASE` 时，[大小写与文件名一致](program-names.md)。如果程序把 `PROGRAM-ID` 直接写在文本不在的 `COPY` 之后（HHCLCHCALL17），就以此命名；写在另一个部之后，或它是原型（`IS EXTERNAL`、`IS PROTOTYPE`）时不是这样，保持原来的结果。紧接在没有 `PROGRAM-ID` 的程序的 `IDENTIFICATION DIVISION` 之前的 `COPY` 不自成一个单元：程序仍以文件名为名。它需要 `PROCEDURE DIVISION` 及其后的语句；在那之前可以有其他部。
- **没有过程部**的程序什么都不做（HRLHLHPDF601）。它有名字并有 `END PROGRAM`，或者文件中只有它时，没有警告。
