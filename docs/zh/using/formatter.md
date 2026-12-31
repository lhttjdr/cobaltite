# 格式化：`cobaltite format`（设计）

`cobaltite format` 的设计：它只改变源文件的版式。

相关：[lint](lint.md) · [json](json.md) · [ai-loop](../ai/ai-loop.md) · [文档目录](../README.md#文档目录)

`cobaltite format` 只改变 COBOL 源文件的版式，不改别的。本页是它的设计，按最后一节的步骤实现，每一步都带测试；所有步骤都已完成。

## 保证什么

- **程序不变。** 结果的语法树与输入的语法树相同，只有空白、换行和记号的列不同。每次运行写入前都检查这一点，测试对它格式化的每个文件也检查。
- **格式化两次与格式化一次结果相同**（幂等），由测试检查。
- **只改本文件。** 文件不经预处理就解析，所以 COPY 带进来的内容以及 REPLACE、REPLACING 生成的内容都不在其中。COPY 语句保持原样；副本只有作为给定的文件时才会被格式化。
- **不能格式化的就拒绝，并说明原因。** 不猜测，文件保持原样。拒绝的情况：
  - 解析器没有理解的文本（`unknown` 节点、被跳过的记号；`not_understood`）；
  - 无法判断的源格式；
  - 文件的编码无法容纳的字符；
  - 字符 x"00" 之后的制表符（见[不改动的部分](#不改动的部分)）：读取时制表符变成空格，结果中就不会再有它；
  - 第 8 列起既不在字面量中也不在注释中的 x"00"：它不是 COBOL。
- 只是描述项或语句一部分的 copybook 保持原样并列出，不会因此使退出码为 1（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)）。

## 源格式

每一行的格式以解析器的判断为准：由选项设定，Micro Focus 的 `$SET SOURCEFORMAT"..."` 和 `>>SOURCE FORMAT` 在文件中切换，格式化跟随切换。它从不改变一行的格式：固定格式转自由格式是另外的选项，不在本设计内。

固定格式（以及 VARIABLE，其程序文本没有右边界）：

| 列 | 内容 | 处理 |
|---|---|---|
| 1–6 | 序号区 | 默认保留；`--renumber[=STEP]` 重新编号（000010、000020……，STEP 默认 10）。只给序号区是数字的行编号，断成两行的行两部分各得一个号；没有序号的行仍然没有。 |
| 7 | 指示区 | 保留。注释行（`*`、`/`）、调试行（`D`）、续行（`-`）和指令行（`$`）不重排。 |
| 8–72 | A 区和 B 区 | 排版：部、节、段的标题，层号 01 和 77，FD 等从 A 区（第 8 列）开始；其余在 B 区（第 12 列或之后）。 |
| 73– | 标识区 | 保留，列不变。 |

文本会超过第 72 列的行在记号之间断开，绝不在字面量内部断开。放不下的字面量留在原来的行上。在第 72 列断开的行在 B 区续行，序号区留空。

记号之间用一个空格；`.`, `,`, `;`, `)` 之前不留空格，`(` 之后不留空格；原文中相邻的记号保持相邻（`X"41"`、`A(1:2)`、`PIC $(3)9`、`:TAG:`），冒号前原有的空格保留（`INTO :W`），数字与后面紧跟数字的逗号之间的空格也保留（`1 ,2`）。

语句按语法树排版：每条语句单独一行，嵌套语句多缩进一个 `--indent`，`ELSE`、`WHEN` 和范围结束词（`END-IF`、`END-EVALUATE` 等）与所属语句对齐。同一行上的多条语句拆开，跨几行的语句放得下就合并。从同一源行拆出的行，第一段保留该行的序号区和标识区；其余各段序号区留空（`--renumber` 时重新编号），没有标识区。合并行时保留第一行的区。

自由格式：没有区，也没有要保留的列。部、节、段的标题、数据项和语句从第 1 列开始；嵌套语句按 `--indent` 缩进，在右边界断开的行再多缩进一级。会以 `*`、`/` 或 `D` 加空格开头的行从第 2 列开始，因为它们在第 1 列表示注释行或调试行。除非 `--width N` 指定，否则没有右边界。`$SET SOURCEFORMAT` 和 `>>SOURCE FORMAT` 可以在文件中切换格式：每行按解析器给它的格式排版，指令行原样保留。

## 不改动的部分

- 注释行和行尾注释：跟随它们所在的行。
- EXEC 块内部的文本（见下文）。
- 字面量（包括续行的字面量），以及 COPY REPLACING 和 REPLACE 的伪文本。
- 编译器指令行。
- Micro Focus 和 GnuCOBOL 的制表符除外：它们的编译器把制表符读作空格，格式化就写出这些空格，字面量和注释中也一样，所以被移动的字面量保持原来的值。对字面量会报告所在的行：`a tab in a literal becomes the spaces which the compiler reads for it`。需要真正的制表符时，请先写成 `X"09"`。
- 成员的名字，即 `::` 之后的名字，即使它是保留字：`--case` 不改 `S::Close()`。
- 编译器不当作文本的字符，原样留在文件中：
  - 字面量中被转义字符之前的 x"00"（Micro Focus 的 `NULL-ESCAPE`，GUID-4B78F3D5），以及注释中、第 1 至 7 列和第 73 列之后的 x"00"；
  - 结束源程序的 x"1A"（`EOF-1A`，GUID-F58A04C3）以及它之后的全部内容；
  - 双字节空格（在 `NODBSPACE` 下也一样）和换页符，在注释、`EXEC` 块中和行尾也保留。
- 含续行字面量、注释行或其他原样保留的行的句子逐行排版。

## EXEC SQL 和 EXEC CICS

EXEC 块（`EXEC SQL`、`EXEC CICS` 以及其他 EXEC 语句，到 `END-EXEC`）使用单独的规则：

- EXEC 行从所属 COBOL 语句的缩进开始：固定格式为 B 区加嵌套缩进，自由格式为第 1 列加嵌套缩进。
- 中间各行与第一行移动相同的列数，保持相对版式；只有 `END-EXEC` 的行与 EXEC 行对齐。
- 块内什么都不改：空格、大小写（`--case` 不作用于它）、字面量和宿主变量都保持原样。单行的块保持单行，块不在 `--width` 处断开。
- 固定格式下，如果移动块会让某行到第 8 列之前或超过第 72 列，该块所有行都留在原列。
- 使用 Micro Focus 和 GnuCOBOL 时，如果块中某行的首个文本之后有制表符，该块连同制表符都保持原样：运行程序时，`EXEC SQL` 字面量中的制表符[仍会被询问](input/procobol-options.md#procobol-tab)。所在的句子逐行排版。
- 带续行的块，或在逐行排版的句子中的块，保持原样。如果它从另一个句子所在的行开始，就单独成为一行，列不变。

## 编码和宽度

文件按它自己的编码读写（`--encoding` 或项目的编码）。

- 列数按读取器的算法计算，所以第 7 列和第 72 列的边界对 DBCS 文本同样成立：
  - 方言 MF、IBM、GC 以及 Pro\*COBOL 按源程序编码的字节计数，UTF-8 也一样（`Dialect::counts_bytes`；页面见 [input.md](input/README.md#源程序的编码)）：EUC 的半角片假名占两列，Shift_JIS 的 § 和 × 占两列，UTF-8 的 é 占两列、あ 占三列；
  - 否则按 Koopa：全角字符两列，半角字符一列（`char_width_in_columns`）。
  - 测试：`columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes`、`columns_are_bytes_of_shift_jis_section_and_times_where_the_dialect_counts_bytes` 和 `columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`（apps/cobaltite-cli/tests/format.rs），也测试 Pro\*COBOL：带 Pro\*COBOL 的 ILE 也按字节计数，单独的 ILE 不按字节；`the_command_with_a_project_counts_bytes_of_each_file` 测试项目中每个文件各自的编码。
- 未知的编码会被拒绝，因为无法按它的字节计数列（测试 `an_unknown_encoding_is_refused`）。
- 双字节字面量、注释和名字保持原编码的字节；断行和填充按列数计算，不按字符数。
- 文本无法按原编码写回的文件（`encode_with` 失败）会被拒绝。
- 编码中有两个代码的字符保持文件中的代码，因为对 Micro Focus 来说这是两个不同的字符（Visual COBOL 的 HRLHLHDBCS01S007）。Shift_JIS（CP932）中这类字符有 ≒（X'8790' 和 X'81E0'）、纊（X'ED40' 和 X'FA5C'）等。
  - 读取时按位置记录每个这类字符的代码；结果按同样的顺序写回这些代码，字面量和注释都一样。
  - 格式化只移动空格和换行、改变保留字的大小写，所以这些字符的顺序不变。顺序不同的结果（格式化的缺陷）会被拒绝，因为那时它们的代码无法确定。
  - 测试：`two_code_characters_of_shift_jis_keep_their_codes` 和 `two_code_characters_changed_by_the_result_are_refused`（apps/cobaltite-cli/tests/format.rs）。

## 风格选项

先少后多：

- `--indent N`：嵌套语句缩进的列数（默认 3）。超过第 72 列继续的语句再多缩进一级。
- `--case upper|lower|keep`：当前方言的保留字大写、小写或保持原样（默认 `keep`）。用户定义的名字、字面量、注释、标识区、EXEC 块和原样保留的行从不改变。
- `--one-statement-per-line`：每条语句单独一行（默认开启）；`--no-one-statement-per-line` 保持源文件的行。
- `--renumber[=STEP]`：如上表。
- `--width N`：自由格式的右边界列数（默认没有）。列数的算法与固定格式相同：方言按字节计数时按编码的字节计数（[编码和宽度](#编码和宽度)）。
- `--check`：不写入，打印会改变的内容；有改变则失败。
- `--project <dir>`：按项目对每个文件的设置读取（`cobaltite.toml` 及其 overrides：方言、格式、编码、SQL、copybook 扩展名），与 `check`、`lint` 相同，但从不预处理。项目已有设置的选项（如 `--dialect`、`--encoding`）不能与它同时使用。

## 工作方式

1. 不经预处理解析文件。语法树保留每个记号：注释、序号、空白和每行的行尾。
2. 有没理解的内容就拒绝。
3. 遍历语法树，按上述规则逐行排列记号：语句按嵌套缩进，EXEC 块按自己的规则。序号区、指示区、标识区和注释原样复制。
4. 解析结果，比较两棵树，逐节点、逐记号比较，忽略空白、行尾、序号区、标识区和位置。有差异说明格式化有缺陷：不写入文件，并报告差异。以下各项从树的单词中看不出来，也一并比较：
   - EXEC 块的各行，连同其中的空格；
   - 除 `--case` 改变的保留字以外，每个单词的大小写；
   - 控制字符和双字节空格，以及记号是否包含全部文本。
5. 写入文件，或在 `--check` 下打印差异。

## 步骤

1. 本设计。
2. 已完成。命令和往返：只把记号原样写回的 `cobaltite format`，带语法树比较和幂等测试，让检查先于任何规则存在。
3. 已完成。固定格式：A 区和 B 区，序号区和标识区，`--renumber`。
4. 已完成。语句：嵌套语句的缩进，每行一句，长行断行。
5. 已完成。保留字的大小写。
6. 已完成。自由格式，以及文件中 `SOURCEFORMAT` 的切换。
7. 已完成。编码：含 DBCS 字面量和注释的 Shift_JIS 与 EUC 样例。
8. 已完成。EXEC SQL 和 EXEC CICS 的版式，使用单独的规则。

每一步的测试都格式化测试套件（NIST、GnuCOBOL）和 Micro Focus 手册中的样例，并对每个样例检查上述两项保证。

## 在 MF 与 Pro*COBOL 代码上的检验

在非 NIST 的 Micro Focus 与 Pro*COBOL 代码上运行了格式化器。**没有已知的缺陷**：每个能解析的文件在四种变体（默认、`--renumber`、`--case upper`、`--case lower`）下格式化后语法树相同，再次格式化字节也相同。所有拒绝都是因为解析器无法解析文件（8 个不是完整程序的内联片段）；这些文件保持原样。

| 语料 | 文件数 | 每种变体格式化 | 每种变体拒绝 | 每种变体幂等 |
|---|---:|---:|---:|---:|
| 生成的 Pro*COBOL 程序（`parse_speed write-corpus`，200 个约 120 行的程序，MF，共享副本，EXEC SQL） | 200 | 200 | 0 | 200/200 |
| 生成的副本（`RECnn.cpy`、`ERRnn.cpy`） | 24 | 24 | 0 | 24/24 |
| `apps/cobaltite-cli/tests/oracle` 的 Pro*COBOL 样例（使用各自的选项） | 39 | 39 | 0 | 39/39 |
| `crates/cobaltite-parser/tests` 的 MF 样例（11 个自由格式，6 个固定格式：12 个 `.cbl`、5 个 `.CPY`） | 17 | 17 | 0 | 17/17 |
| `crates/cobaltite-interp/tests` 与 `crates/cobaltite-java/tests` 的 Rust 字符串字面量中的完整程序（123 个自由格式、7 个固定格式，去重） | 130 | 122 | 8 | 122/122 |

每种变体都在新副本上运行一次，再在结果上运行一次：第二次运行改变 0 个文件，字节相同（共 1640 个“文件 × 变体”）。生成程序没有序号，保留字本来就是大写，所以 `--renumber` 和 `--case upper` 的字节与默认相同；`--case lower` 只改保留字（用户定义的名字、字面量、EXEC SQL/CICS 文本和 COPY REPLACING 伪文本不变）。生成程序中没有句子退回逐行排版；每个程序的 4 条 `COPY ... REPLACING` 语句按设计保持原样。

按原因统计的拒绝（四种变体合计）：

| 原因 | 次数 | 文件 |
|---|---:|---|
| 解析器未理解文本 | 0 | — |
| 无法解析 | 32（8 × 4） | 8 个不是完整程序的内联片段（测试中拼接生成） |
| 结果与原程序不同（格式化器缺陷） | 0 | — |
| 原编码无法写回 | 0 | — |
| 重新编号超过 999999 | 0 | — |

oracle 样例 `nls.cbl` 是 Shift_JIS 文件，用 `--encoding Shift_JIS` 格式化
（`--dialect ibm --sql oracle --encoding Shift_JIS`）：退出码 0，字节仍是 Shift_JIS，再运行一次没有变化。生成程序的 EXEC SQL 块保持其文本（空格、大小写、宿主变量），随所属语句整体移动；`IF` 或内联 `PERFORM` 中的多行块遵循上面的规则。

发现并修好了两处缺陷：

- 含不可断开记号组（如下标 `(WS-INDEX)`）的长表达式在错误位置断开，或让整个句子退回逐行排版，丢掉嵌套语句的缩进（`PERFORM` 中的 `COMPUTE ... ON SIZE ERROR ...`）。必须连在一起的相邻记号组现在整体移到下一行。
- 冒号前的空格被去掉，`INDEXED BY :TAG:-IX` 变成 `INDEXED BY:TAG:-IX`，20 个带 `:TAG:` 占位符的 `RECnn.cpy` 副本全部被当作“结果改变”拒绝。冒号现在保留两侧原有的空格，相邻时（如 `A(1:2)`）仍不留空格。

本节的检验是测试 `apps/cobaltite-cli/tests/format_corpus.rs`。`cargo test -p cobaltite-cli --test format_corpus` 在几秒内格式化一个小语料（20 个生成的程序及其副本、部分 oracle 与 MF 样例、40 个提取的程序）并检查同样的性质。`cargo test -p cobaltite-cli --test format_corpus -- --ignored --nocapture` 格式化表中的全部语料，检查表中的每个数字，以及没有文件因为解析器未理解文本而被拒绝、只有 8 个内联片段因为无法解析而被拒绝（16 线程的机器上约 12 秒）。

## 已知限制

- 只有解析器理解整个文件时才格式化。一些 Pro*COBOL SQL 形式还不在语法中（例如 `MODEL` 子句规则中的 FOR 循环和 ORDER BY），这样的文件被拒绝并保持原样。
- 含续行字面量、注释行或其他原样保留的行的句子逐行排版；这时嵌套语句的缩进不由语法树计算。
- EXEC 块不在 `--width` 处断开；固定格式下，如果移动块会超过第 72 列（或到第 8 列之前），整块留在原列。
