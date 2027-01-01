# 什么都不执行的源程序

Micro Focus 的程序以前以状态 0 结束却没有任何输出，现在被拒绝；或者 `check` 说没有程序；程序名之后或注释中有头。本页说明这时该怎么办，以及如何检查只是描述项一部分的 copybook。

相关：[CALL 会找到哪个程序](program-names.md) · [JSON 输出](json.md) · [图的导出](../ai/graph-export/units.md) · [文档目录](../README.md#文档目录)

**新增的拒绝有：程序之前的文本，也就是写在启动运行的程序或类的头之前的某个部或部的一部分；以及程序名之后或 `AUTHOR.` 等段之后有文本的[三种程序](#three-kinds-of-programs-which-are-refused)。** Micro Focus 方言以前把程序之前的文本当作一个独立的程序执行，它什么都不做，后面的程序从未启动。**其他源程序的结果与以前相同，只是按文件名执行的 `CALL` 不再找到这样的文本；其中一些有新的警告。** 只是描述项一部分的 copybook 不再是错误。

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
| 固定格式或可变格式中，程序名之后的头，写在同一行，或写在下一行第 12 列及以后：`PROGRAM-ID. SHOW. PROCEDURE DIVISION.` | 全部 | 这个头是注释。Micro Focus：状态 0，什么都没有执行；其他方言拒绝：`SHOW has no PROCEDURE DIVISION`。写在那里的 `LOCAL-STORAGE SECTION` 或 `LINKAGE SECTION` 的数据项属于 WORKING-STORAGE SECTION | 这个头有效，程序运行 | 无需修改：[程序名之后的头](#a-header-behind-the-program-name-or-in-a-comment) |
| 注释中的头：`AUTHOR. ME. PROCEDURE DIVISION.`，或程序名之后没有头的语句 | 全部 | Micro Focus：状态 0，什么都没有执行，也不报告；其他方言拒绝：`SHOW has no PROCEDURE DIVISION` | 同上，并有消息指出位置；对 Micro Focus 是警告 | [让头独占一行](#a-header-behind-the-program-name-or-in-a-comment) |
| 上一行是 `AUTHOR. ME.`，第 8 到 11 列有节、环境部的段（如 `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`），或层号为 01、77 或 78 的数据项，而没有写所属部的头 | 全部 | 是注释：`X is not defined`，其中的子句也不生效 | 有效，程序运行 | 无需修改 |
| 程序名之后写成头的形式的注释；`AUTHOR. ME.` 之后第 8 到 11 列开始、但不是头的行；程序名之后的 `LINKAGE SECTION`，其数据项不是参数 | 全部；第二种不包括 Micro Focus 的 `OSVS` 或 `DOSVS`，也不包括 Hitachi 和 Fujitsu | 能运行 | 被拒绝，状态 1 | [被拒绝的三种程序](#three-kinds-of-programs-which-are-refused) |
| 只有环境部或数据部，或者它带有自己的 `END PROGRAM` | Micro Focus | 状态 0，什么都没有执行 | 同上，并有警告：`a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | 如果是 copybook，无需修改；否则给程序写上 `PROGRAM-ID` 和 `PROCEDURE DIVISION` |
| 最后一个 `END PROGRAM` 之后还有语句，或者另一个程序的文本没有 `PROGRAM-ID` | 全部 | `run` 拒绝；`check` 和 `lint` 什么都不说 | `check`、`lint` 和 `analyze` 也会报告 | 给程序写上 `PROGRAM-ID`，或删除这段文本 |
| 没有程序：空文件、只有注释、只有数据项 | 全部 | `run` 拒绝；`check`、`lint` 和 `analyze` 什么都不说 | `check`、`lint` 和 `analyze` 给出警告：`there is no program; if this is a copybook, …`；状态仍为 0 | copybook 无需修改：使用 copybook 的扩展名（`.cpy`），或用 `-I` 或 `[copybooks]` 的 `paths` 给出它的文件夹，就不会报告。扩展名为 `.cob` 的 `EXEC SQL INCLUDE` 成员也是如此 |
| 只是某个描述项或语句的一部分的 copybook，如 `PIC X(20).`，单独检查或随文件夹一起检查 | 全部 | `check` 和 `lint` 拒绝：`Could not parse NAMEPIC.cpy`，状态 1 | 不报告，状态 0；`--json` 中为 `info` | [连同 copybook 一起检查程序](#a-copybook-which-is-a-part-of-an-entry) |

运行第一行那种源程序的脚本，以前得到状态 0，现在得到 1；用 `check` 或 `lint` 检查程序之前有文本的源程序的脚本也是如此。如果另一个源程序中有这样的文本，运行可能停在以前什么都不做的 `CALL` 上。如果文件夹中有只是描述项一部分的 copybook，而没有其他错误，`check`、`lint`、`format`、`unknown` 和 `detect` 的状态以前是 1，现在是 0。对于有[不认识的描述项文本](#a-copybook-which-is-a-part-of-an-entry)的源程序，`check` 和 `lint` 的状态以前是 0，现在是 1。上面所说的三种程序，状态以前是 0，现在是 1。除此之外状态不变。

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
- **只是 `uncertain`、状态为 0 的情况：** Cobaltite 在读取源程序到该描述项结束时，发现有内容被拒绝、不清楚、缺失或没有执行，因此该描述项可能是正确的：没有 `--preprocess` 的 `COPY`、被拒绝的指令，或 `NOSUCH` 没有值的 `$IF NOSUCH = 1`。请先改正它，这里用 `--directives "CONSTANT NOSUCH(1)"`。
- **不加 `--preprocess`** 时不读取 copybook。状态为 0，`CUST.cbl` 有一条警告：`COPY NAMEPIC. in line 6 was not read, so what it brings in is not known here`。
- **什么是 copybook：** 扩展名为 copybook 扩展名（`.cpy`）的文件，或者位于 `COPY` 查找的文件夹中且没有 `PROGRAM-ID` 的文件。这些文件夹是 `-I`、`[copybooks]` 的文件夹，以及有 COBCPY 的方言的 COBCPY 文件夹，由 `COBOPT` 或 `COPYPATH` 设置的也算。其他无法解析的文件都是错误。
- **仍然是错误的：** 无法解析、并且其中有程序、类、函数或其他源单元开头的 copybook：部的头，如 `PROCEDURE DIVISION USING A.`，或 `PROGRAM-ID` 这样的段。Micro Focus 的程序不需要别的头（HRLHLHPDF101）。
- **位于 copybook 文件夹中、没有任何头的 Micro Focus 程序**会被当作 copybook：只有句子的文件，或以 `WORKING-STORAGE SECTION` 开头的文件。它的错误以前报告为状态 1，现在只是信息，状态 0。请写上它第一个部的头 `PROCEDURE DIVISION.` 或 `DATA DIVISION.`，或写上 `PROGRAM-ID`，或不要把它放在 copybook 文件夹中：这样它又会是错误。
- **`run`、`compile`、`java` 和 `check --for` 仍然拒绝**作为源程序给出的这种 copybook；`layout`、`flow`、`uses`、`parse`、`query` 和 `dialects` 也是如此，`batch` 把它计为失败。
- **`format`、`unknown` 和 `detect`** 会列出这个 copybook，状态为 0（以前为 1）：`format` 不改动它，并计入未格式化的文件；`unknown` 单独计数；`detect` 把它放在 `Parts` 行，而不是 `Failed` 行。语言服务器和桌面应用把这条消息显示为信息，而不是错误。

<a id="a-header-behind-the-program-name-or-in-a-comment"></a>
## 程序名之后或注释中的头

**直接写在程序名之后的头，就开始它的部、节或段，无论写在同一行还是下一行，下一行中从第 12 列开始也可以。** 自由格式中也是如此。`SHOW.cbl` 显示 `shown`：

```cobol
       PROGRAM-ID. SHOW. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **页面：** 头“可以从 B 区开始”（HRLHLHCPRO01U984）；程序名之后的注释只属于 `PROGID-COMMENT` 选择的格式（HRLHLHPDFX02、HRCDRHCDIR94）。IBM 和 ISO 1985 要求头写在第 8 到 11 列：这样的程序照样运行，`--strict` 会报告。
- **有什么变化：** 写在那里的 `LOCAL-STORAGE SECTION` 中的计数器，每次 `CALL` 都重新开始；写在那里的 `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.` 生效。在固定格式、可变格式或 TANDEM 格式中，写在程序名同一行或下一行第 12 列起的 `OPTIONS.` 及其子句，在语言有 OPTIONS 段的 GnuCOBOL 和 ISO 2002 及以后中会被读取；在 Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop 和 ILE 中仍是注释；Fujitsu 和 Hitachi 没有页面说明，也仍是注释。在下一行程序名后的注释结束之处开始的 `OPTIONS.`（第 8 至 11 列；TANDEM 格式中为第 2 至 11 列），以及自由格式中程序名之后（同一行或下一行）的 `OPTIONS.`，无论带子句还是单独出现，在每种方言中都是 OPTIONS 段：不是 OPTIONS 子句的词，或单独 `OPTIONS.` 之后不能跟在后面的词，会使程序由语法分析在那个词处停止（`Incomplete parse`），缺少的结尾句点报告在下一个词（`PROCEDURE DIVISION.`）；子句和单独 `OPTIONS.` 都能运行，`--strict` 在 Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop 和 ILE 中报告 `does not have this options paragraph`，在 GnuCOBOL、ISO 2002 及以后、Fujitsu 和 Hitachi 中不报告。写在那里的 `COPY` 如果找不到 copybook，不加 `--preprocess` 也会报告。
- **仍然是注释：** 不具备头的完整形式的文字，如 `PROCEDURE DIVISION OF THE OLD PROGRAM.` 或 `THIS IS A COMMENT.`；以及下方第 8 到 11 列还有同一个部、节或段的头，因为程序中每个头只有一次。

**写在 `AUTHOR.` 等段之后、从第 12 列开始的内容是注释，头也不例外。** 下面的程序与以前一样什么都不做，但现在会说明；对 Micro Focus，状态仍为 0：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:2:23: warning: SHOW has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind AUTHOR (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own
```

- 注释中的其他部或节，如果程序里没有另外写，也会报告：`LOCAL-STORAGE SECTION is in the comment behind AUTHOR here`。
- 其他方言与以前一样拒绝没有过程部的程序；拒绝的消息指出位置。
- `check` 和 `lint` 把它报告为 `uncertain`，ID 为 `check.program.lost-header`。

<a id="three-kinds-of-programs-which-are-refused"></a>
### 被拒绝的三种程序

**这些程序以前能运行，现在 `run`、`compile` 和 `java` 以状态 1 拒绝。**

**1. 程序名之后写了数据部的某个节，但其中的描述项不属于这个节。** 以前它们被当作 WORKING-STORAGE SECTION 的数据项。LINKAGE SECTION 中不是参数的数据项没有存储空间（HRLHLHPDF307）：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. LINKAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

```text
SHOW.cbl:4:28: not supported: WORD, as it does not have storage of its own
```

- `FILE`、`REPORT` 和 `COMMUNICATION SECTION` 中没有 `FD`、`RD` 或 `CD` 的描述项，以及 `SCREEN SECTION`，也是如此。
- **办法：** 写成 `WORKING-STORAGE SECTION`，或在 `PROCEDURE DIVISION USING` 中写上这个数据项：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. WORKING-STORAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

**2. 程序名之后的注释写成了头的形式，而程序下方没有这个部、节或段。** 没有 `PROGID-COMMENT` 时，任何方言在那里都没有注释（HRLHLHPDFX02）：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl: error: 1:41: Incomplete parse.
```

- 如果是段，如 `SPECIAL-NAMES. NONE.`，消息为 `not understood: NONE`。
- 程序名之后同一行或下一行第 12 列起的 `OPTIONS.`，在固定格式、可变格式或 TANDEM 格式中，在 GnuCOBOL 和 ISO 2002 及以后中在那里是头，因为这些语言有 OPTIONS 段；在自由格式中，以及在下一行程序名后的注释结束之处（第 8 至 11 列；TANDEM 格式中为第 2 至 11 列），每种方言都把它读作 OPTIONS 段。不是 OPTIONS 子句的词，或单独 `OPTIONS.` 之后不能跟在后面的词，会使程序由语法分析在那个词处停止（`Incomplete parse`），与 `AUTHOR.` 之后的独立一行相同；子句之后缺少的句点报告在下一个词（`PROCEDURE DIVISION.`）。
- **办法：** 改成注释行（自由格式中在行前加 `*>`）。在固定格式或可变格式中，Micro Focus 也可以用指令 `PROGID-COMMENT` 保持原样：

```cobol
       PROGRAM-ID. SHOW.
      * DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

**3. `AUTHOR.` 等段之后有一行从第 8 到 11 列开始，但不是头。** “下一个从 A 区开始的行，开始下一个非注释项”（HRLHLHPDFX01）：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
       OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:3:8: this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header (HRLHLHPDFX01); begin it in column 12, or make it a comment line with * in column 7
```

- 使用 Micro Focus 的 `OSVS` 和 `DOSVS` 时，这样的行仍是注释；Hitachi 和 Fujitsu 也是如此，因为读过的页面没有别的说法。在这些情况下，头同样结束注释。
- 如果语言有 OPTIONS 段，`OPTIONS.` 及其子句就是头：GnuCOBOL（按 cobc 3.2 实测；INTERMEDIATE ROUNDING 仅按其手册）和 ISO 2002 及以后。在那里，这一行结束注释，并读取该段；不是 OPTIONS 子句的词，或单独 `OPTIONS.` 之后不能跟在后面的词（如 `OPTIONS. NONE.`），会使程序由语法分析在那个词处停止，而不是给出这条消息；子句之后缺少的句点报告在下一个词处（下一行的 `PROCEDURE DIVISION.`，固定格式 4:8，自由格式 4:1）。Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop 和 ILE 没有 OPTIONS 段：对它们给出上面的消息，与任何不是头的行一样。Fujitsu 和 Hitachi 没有页面说明该段是否存在：在 `AUTHOR.` 之后它和以前一样仍是注释；在 `PROGRAM-ID.` 之后单独一行时，该段和带子句时一样被读取，单独的 `OPTIONS.` 也是如此，`--strict` 什么都不说。`SPECIAL-NAMES`、`SOURCE-COMPUTER`、`OBJECT-COMPUTER` 和 `REPOSITORY` 在所有方言中都是头：它们按独立一行解析，其子句生效（`SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`、`SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`），不是其子句的词会被拒绝（`SPECIAL-NAMES. NONE.`）。
- 自由格式中，注释与以前一样到行尾结束；现在的消息说明原因：`in free format the comment-entry of AUTHOR ends with its line`。下一行上的 `OPTIONS.` 及其子句或单独的 `OPTIONS.`，在 GnuCOBOL 和 ISO 2002 及以后会被读取；在 Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop、ILE、Fujitsu 和 Hitachi 中给出上面针对自由格式的消息。固定格式中开始的注释之后，自由格式的行也是如此；这种情况以前能运行。
- **办法：** 让这一行从第 12 列开始：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
           OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `check`、`lint` 和编辑器把它报告为问题，ID 为 `check.syntax.text-behind-comment`。

## 哪些仍然是程序

- **没有标识部**的程序以文件名为名（HRLHLHPDFX01）；使用指令 `CASE` 时，[大小写与文件名一致](program-names.md)。如果程序把 `PROGRAM-ID` 直接写在文本不在的 `COPY` 之后（HHCLCHCALL17），就以此命名；写在另一个部之后，或它是原型（`IS EXTERNAL`、`IS PROTOTYPE`）时不是这样，保持原来的结果。紧接在没有 `PROGRAM-ID` 的程序的 `IDENTIFICATION DIVISION` 之前的 `COPY` 不自成一个单元：程序仍以文件名为名。它需要 `PROCEDURE DIVISION` 及其后的语句；在那之前可以有其他部。
- **没有过程部**的程序什么都不做（HRLHLHPDF601）。它有名字并有 `END PROGRAM`，或者文件中只有它时，没有警告。
