# 描述程序的输入

本文是英文版 [`docs/using/input/README.md`](../../../using/input/README.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

为 `cobaltite run` 描述程序输入的文件（`ACCEPT`、文件、参数、日期、不存在的程序），以及 `EXEC SQL` 如何执行：Pro*COBOL 的规则、真实的 Oracle 数据库、PL/SQL 解释器、OpenESQL、查找动态 SQL 和 Micro Focus 的指令。

相关：[precompilers](../../execution/precompilers.md) · [cics](../../execution/cics.md) · [dli](../../execution/dli.md) · [communication](../../execution/communication.md) · [文档目录](../../README.md#文档目录)

`cobaltite run --input case.toml PROG.cbl` 按一个文件的描述执行程序：`ACCEPT` 得到什么、文件在哪里、程序以什么参数被调用、日期和时间、各开关的初始状态，以及不存在的程序会做什么。

![程序从外部得到的内容](../../../using/input/input-model.svg)

程序从外部使用的每一样东西，都由描述中的一个键来回答。其中有些可以由描述改为交给真实的对象（计算机本身、磁盘上的文件、Oracle 数据库），或交给 Cobaltite 的替身（PL/SQL 解释器、`cobaltite-mcs` 的队列）；给出的源码中已有的程序则直接执行。

**文件中没有说明的内容，一旦程序需要它就是错误。** 不会臆造任何东西。如果应当发生别的情况，文件必须如下所述明确写出。

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs
switches = "101"                      # UPSI-0 and UPSI-2 are on
debugging = false                     # no USE FOR DEBUGGING

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

键 `format` 是格式的版本，与[规则文件](../../execution/semantic-rules.md)中的相同。任何未知的键都是错误。程序结束后，会报告文件中有但未被用到的内容，因为那可能是写错了。

| 键 | 没有它时 | 可以写什么 |
| --- | --- | --- |
| `accept` | `ACCEPT` 是错误 | 文本的列表，或 `"standard-input"`；此时带字面量的 `STOP` 也从中读取一行 |
| `keys` | 屏幕上的 `ACCEPT` 需要终端 | 文本的列表，屏幕上的每个 `ACCEPT` 一个，见[下文](#按键) |
| `arguments` | 使用命令行是错误 | 文本的列表，用于从 `ARGUMENT-VALUE`、`ARGUMENT-NUMBER` 和 `COMMAND-LINE` 进行的 `ACCEPT` |
| `environment` | 读取环境变量是错误，除非程序已设置了它 | 一个表，给出每个变量的文本，或对不存在的变量给出 `false`：`environment = { HOME = "/home/me", DEBUG = false }` |
| `now` | 读取日期或时间是错误 | 带有与格林尼治时差的日期和时间，或 `"computer"` |
| `tick` | 时间保持不变 | 程序每次读取日期或时间时经过多少秒，用于靠此等待的程序；仅当 `now` 是日期和时间时可用 |
| `switches` | 测试开关是错误，除非程序已设置了它 | 一个文本，从 `UPSI-0` 或 `SWITCH-0` 起每个开关一个 0 或 1；其后的开关为关 |
| `debugging` | 一旦可能执行带 `USE FOR DEBUGGING` 的节就是错误 | `true` 或 `false`：是否执行，相当于 GnuCOBOL 的 `COB_SET_DEBUG` 和 IBM 的运行时选项 `DEBUG` |
| `files` | 打开不在其中的文件是错误 | 各文件的路径 |
| `other-files` | | `"environment"`：不在 `files` 中的文件按没有描述时的方式查找 |
| `parm` | | 作业控制中 `PARM` 的文本。程序得到两个字节的长度，然后是文本 |
| `parameters` | 使用参数是错误；对 `cobaltite sql`，其中的内容未知 | 见下文；不能与 `parm` 同时使用 |
| `calls` | 调用不存在的程序是错误，带 `ON EXCEPTION` 也是 | 见下文 |
| `communication` | 带 `CD` 的程序需要 `--mcs` | 见下文 |
| `sql` | 执行 SQL 是错误 | 见下文 |
| `other-sql` | 在 `sql` 中没有答复的 SQL 是错误 | 见下文 |
| `error-maps` | OpenESQL 的 `ERRORMAP` 是错误 | 错误映射，见下文「OpenESQL」 |
| `bfiles` | 打开或读取 Pro\*COBOL 的 BFILE 是错误 | BFILE 的文件，见下文「Pro\*COBOL 的 LOB」 |
| `not-found` | 100；`--sql oracle` 时为 END_OF_FETCH 的值：1403，MODE=ANSI 时为 100 | 没有行（剩余）时的 `SQLCODE`；见下文 Pro\*COBOL 的选项（Pro\*COBOL Programmer's Guide 10.2，14-14） |

程序读取的环境变量不在 `environment` 中时，运行停止；未设置的变量写作 `false`：`environment = { "SEC-ENV" = false }`。消息中也这样说明。

Cobaltite 自身环境中的 ORACLE_HOME 会影响 Pro\*COBOL：该 Oracle 的 `pcbcfg.cfg` 中的选项会生效，因此同一个程序在设置了它的机器上可能得到不同的结果，或被拒绝。如何查看、覆盖或不使用该文件，见 [设置了 ORACLE_HOME 时](procobol-options.md#procobol-oracle-home)。

程序写的文件会被写出。除屏幕外，`DISPLAY` 不受描述影响。

## 源程序的编码

`--encoding Shift_JIS`（或项目的 `encoding`，或 `COBALTITE_ENCODING`）给出读取源程序和副本文件所用的编码，默认是 UTF-8。

- 未知的编码被拒绝，绝不当作 UTF-8 读取：`--encoding` 报 "Unknown encoding"，`COBALTITE_ENCODING` 报 "Unknown encoding in COBALTITE_ENCODING"，都在读取任何文件之前（退出码 2）。
- 在语言服务器中，不属于任何项目的文件和没有 `cobaltite.toml` 的项目因这样的 `COBALTITE_ENCODING` 拒绝其文件，只报告一次；有 `cobaltite.toml` 的项目则报告它，代替编码不同的警告（[自有编码的副本文件](#copybook-encodings)）。
- 字母数字字面量的字节就是它在源程序中的字节，在 VALUE、MOVE 和比较中也是如此；`DISPLAY` 和文件按原样输出数据项的字节，不做转换。
- N 和 G 字面量以及 Micro Focus 的 `PIC N` 不受此影响。
- Pro*COBOL 宿主变量的文本则使用 NLS_LANG 的字符集，见 [Pro*COBOL 的 SQLCA 与回答](sqlca.md#procobol-的-sqlca-与回答)。
- Micro Focus 的 `SOURCE-ENCODING` 和 `RUNTIME-ENCODING` 见 [compatibility.md](../../dialects/compatibility/README.md)。

对于方言 MF、IBM 和 GC，以及凡是 Pro\*COBOL 读取源程序的地方，固定格式和可变格式的列按源程序编码的字节计数，UTF-8 也一样。因此半角片假名在 Shift_JIS 中占一列，在 EUC 中占两列，Shift_JIS 的 § 占两列，UTF-8 的 é 占两列、あ 占三列（[evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns)、[evidence.md](../../evidence/README.md#utf8-source-columns)）：

- Micro Focus：FLAGEUC 的消息 1092，Shift_JIS 的半角片假名在 EUC 中扩展为两个字节，使源代码移位（Visual COBOL 8.0，HRCDRHCDIRCH）；可变格式的一行有“250 single-byte or 125 double-byte characters”（HRLHLHINTR01U999）。
- IBM：列是“a byte position within a print line or within a reference format line”（Enterprise COBOL 6.4 Language Reference，SC27-8713-03，术语表，第 809 页）。
- GnuCOBOL：cobc 3.2 按字节计数，实测了 `-std=default`、`mf`、`ibm`、`cobol85`、`cobol2002`、`cobol2014`、`rm`、`mvs`、`bs2000`、`xopen`、`ibm-strict`、`mf-strict` 和 `rm-strict`，可变格式（`-fformat=variable`）也一样。
- Pro\*COBOL：按字节，这是用户的决定（见 [COMP5 与 FORMAT](procobol-options.md#comp5-与-format)）。
- `COPY` 的副本文件和 `EXEC SQL INCLUDE` 的成员与程序本身一样计数。可变格式也一样，它的第 1 到 6 列和第 7 列与固定格式一样是序号和指示符。
- UTF-8：MF、IBM 和 GC 也按它的字节计数，而不是按字符，也不是按 Koopa 的宽度（[evidence.md](../../evidence/README.md#utf8-source-columns)）：
  - Micro Focus，依据是间接的（◐）：没有页面给出 UTF-8 源程序中固定格式列的单位。它对 Unicode 源程序行唯一的度量是自由格式的“256 bytes of source when represented in UTF8 encoding”（Visual COBOL 12.0，`qEqyn_rdUHZxTI1S~ofKyA`；3.0 起的 `HRLHLHINTR01U008`），术语表把列定义为存放一个 USAGE DISPLAY 字符所需的存储（`UlZubuEfG3a7MzmmzMWEYg`）。
  - IBM：COBOL for Linux on x86 1.2 按区域设置（locale）的代码页编译，其中包括 UTF-8（SC28-3118-01，第 201 和 205 页），列是“a byte position”（SC28-3117-01，第 648 页）。Enterprise COBOL for z/OS 只读取 EBCDIC 源程序（SC27-8714-03，第 353 页）。
  - GnuCOBOL：cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，固定格式和可变格式都按 UTF-8 的字节计数（实测）。
  - Pro\*COBOL 从 11.1 起仍然拒绝 UTF-8 中任何非 ASCII 的字符，这样的行只给出它的消息（测试 `pro_cobol_utf8_non_ascii_still_refused_once`）。
  - 测试：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs），`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol），`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）。
- 制表符按这些字节计到它的制表位，所以制表符前一个两字节的字符占到制表位为止的两列（[evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)）：
  - Micro Focus，依据间接证据（◐）：`SOURCETABSTOP` 把制表符填充到“下一个指定的制表位”（HRCDRHCDIRCE），制表符在划分区域之前展开（GUID-66D06BD6），而列是字节（HRCDRHCDIRCH）。
  - IBM：没有页面说明制表符如何读；项目的制表符长度和制表位按它的列计，即字节。
  - GnuCOBOL：cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，把制表符停在按 UTF-8 和 Shift_JIS 字节计的 8 的倍数处（实测），到那里为止都是空格，[字面量中也一样](../other-results.md#gnucobol-字面量中的制表符)。
  - 测试：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs），`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- 其他方言（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）在任何编码下都保持 Koopa 的列：半角字符一列，全角字符两列。没有找到这些方言的手册对此有说明。
- 格式化程序（`cobaltite format`）按同样的列计数（docs/using/formatter.md，编码与宽度）。语言服务器不需要读取器的列：它拿到的位置在行内按字符计数（测试 `definitions_after_euc_half_width_katakana_are_at_the_name` 和 `definitions_after_utf8_characters_are_at_the_name`，apps/cobaltite-lsp/tests/server.rs）。
- 测试：`fixed_format_columns_count_bytes_of_the_encoding`、`byte_columns_in_copybooks_includes_and_variable_format` 和 `pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs），`source_columns_count_bytes_of_the_encoding`（crates/cobaltite-cobol），`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

固定格式或可变格式的一行中，有文本不知道属于哪个区时，程序不执行；只读取程序的命令改为给出警告（[evidence.md](../../evidence/README.md#characters-across-the-end-of-an-area)）：

- 空格和制表符以外的字符跨过一个区的末尾：固定格式中第 6、7 或 72 列之后，可变格式中第 6、7 或 250 列之后（注释行中为第 6 或 7 列之后），TANDEM 中第 1 列之后。固定格式的 Pro\*COBOL 块中的行改用 Pro\*COBOL 的规则（[块中的区边界](procobol-options.md#procobol-block-area-ends)）。测试 `characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`variable_format_ends_at_column_250`。
  - 列按字节计数时（MF、IBM 和 GC，以及 Pro\*COBOL），没有找到说明编译器把这样被分开的字符归入哪个区的页面。Micro Focus 从 Object COBOL 4.1 查到 Visual COBOL 12.0，只说明程序员要保证 DBCS 代码的两半不被分开（HRLHLHDBCS01S015；Server Express 4.0 SP2，`lhdbcs01.htm`），以及 B 区按字节到第 72 列为止（COBCH0570，`qfg1742953180060`）；Enterprise COBOL 不允许 DBCS 的字、字面量和注释延续到下一行（SC27-8713-03，第 12、48、58 和 117 页）；对 GC，cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，第 6 或 7 列之后拒绝这样的行（“invalid indicator”），第 72 列之后保留该字符的前几个字节，这些字节不是字符：在字面量之外是未定义的字，在续写的字面量中被编译进去（实测，EUC-JP 和 Shift_JIS 与 UTF-8 相同）。
  - 在 MF、IBM 和 GC 中，这样被分开的 UTF-8 字符同样被拒绝（测试 `utf8_characters_across_an_area_are_refused`）。Micro Focus 对被分开的 UTF-8 字节序列没有规定；IBM COBOL for Linux on x86 不允许含多字节字符的字和字面量延续到下一行（SC28-3117-01，第 12 和 48 页）；cobc 3.2 在第 6 或 7 列之后报“invalid indicator”，在第 72 列（可变格式中为第 250 列）之后保留该字符的前几个字节，它们不再构成字符（实测）。Cobaltite 不执行这样的字节。
  - 其他情况（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）下，这种字符的列数是 Cobaltite 自己的约定，全角字符两列，这些方言的手册没有给出。拒绝依据的是这个约定，而不是上面的页面。
  - 不拒绝：注释行（第 7 列为 `*` 或 `/`）中第 72 列的末尾，因为其文本全是注释；Micro Focus 第 1 列为 `*` 或控制字符的整行注释（GUID-66D06BD6）；跨过第 72 列的全角空格（U+3000），它两边都是空白，前提是那里没有未结束的字面量：该行没有留下未闭合的字面量，也不是续行。字面量一直取到第 72 列，所以字面量中跨过该列的空格会被拒绝。调试行（`D`）在 WITH DEBUGGING MODE 下是程序文本，照常检查。
  - 在 FIXED 的 EXEC SQL 块中，Pro\*COBOL 用自己的消息拒绝这样的字符（[COMP5 与 FORMAT](procobol-options.md#comp5-与-format)），只给出这一条消息（测试 `pro_cobol_refuses_a_character_across_an_area_once`）。
- 列按字节计数时，第 72 列末尾之前（可变格式中为第 250 列；注释行中为第 7 列）出现字节数未知的字符：表示不是该编码字符的字节的 U+FFFD（UTF-8 也一样），EUC-JP 中 JIS X 0212 的字符（三个字节，无法编码回去），或由长度不同的字节序列表示的字符。其后只有空白、且无论有几个字节都在该列之前结束时，照常接受。测试 `characters_of_unknown_bytes_in_the_areas`、`characters_of_unknown_bytes_in_variable_format`。
- 列按字节计数时，UTF-16（`--encoding UTF-16LE`、`UTF-16BE`）的固定格式和可变格式：一个字符有两个或四个字节，没有手册说明那里的列是什么。Micro Focus 可以读取这样的源程序（`SOURCE-ENCODING"UTF16"`，GUID-8D8BB85B），该页对列没有说明。它对 Unicode 源程序行唯一的度量是自由格式的 256 个 UTF-8 字节（Visual COBOL 12.0，`qEqyn_rdUHZxTI1S~ofKyA`）。自由格式可以执行。测试 `fixed_format_in_utf_16`。

可变格式的程序文本在第 250 列结束，按上述的列计数；其后的文本不是程序文本（[evidence.md](../../evidence/README.md#variable-format-column-250)）：

- GC：忽略，与 cobc 3.2 相同（用 `-fformat=variable` 和 `-std=default`、`mf`、`ibm` 实测：第 248 到 250 列的 `'B'` 被显示，第 251 到 253 列的不显示）。
- MF：拒绝。Micro Focus 把可变格式的一行限制为 "250 single-byte or 125 double-byte characters"（HRLHLHINTR01U999；Visual COBOL 12.0，`OBGYGeKWSP4ZyaeXvNcpBQ`），没有找到说明编译器如何处理其后文本的页面。
- IBM：拒绝。IBM 没有可变格式：其扩展源格式的 B 区到第 252 列结束（COBOL for Linux on x86 1.2，SC28-3117-01，第 45 页，`SRCFORMAT`），是另一种格式，Cobaltite 不支持。`PROCESS` 或 `CBL` 语句中的 `SRCFORMAT` 被拒绝：它只能交给 cob2、写在 COBOPT 或配置文件中（SC28-3118-01，第 284 页）。
- 其他方言：拒绝，因为它们的页面没有给出这种行的长度。Pro\*COBOL 改为给出自己的消息（IRECLEN，见 [COMP5 与 FORMAT](procobol-options.md#comp5-与-format)）。
- 不拒绝：第 250 列之后的空白，以及注释行（第 7 列为 `*` 或 `/`）。制表符按其到达的列计数，副本文件与程序相同；自由格式没有这样的结尾。
- 测试 `variable_format_ends_at_column_250`（apps/cobaltite-cli/tests/input.rs）。

在 IBM 方言中，含多字节字符（在源程序编码中多于一个字节的字符）的字面量不能续写：续写这种字面量的续行被拒绝，无论该字符在换行之前还是之后。

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"（COBOL for Linux on x86 1.2，SC28-3117-01，第 48 页）。Enterprise COBOL 6.4 对 DBCS 字符说法相同（SC27-8713-03，第 58 页）。
- 十六进制表示的字面量可以续写；它们不含这样的字符。
- DBCS 字面量（`G"`）同样不能续写（第 48 页）；中间的空白行或注释行不算结束（空白行可以出现在任何位置，SC28-3117-01，第 51 页）。
- Micro Focus 续写混合字面量，即含 DBCS 字符的字母数字字面量："A mixed literal cannot be continued across lines. This restriction has been removed"（HRLHLHDBCS01S015）。它拒绝续写 N 字面量，其 "can not be split over two lines"（HRLHLHDBCS01S012），以及 DBCS 字面量（`G"`），其 "cannot be continued across lines"（HRLHLHDBCS01S013；到 Visual COBOL 11.0 的日文页面相同）。
- GC 全部续写；cobc 3.2 也是如此（实测，[evidence.md](../../evidence/README.md#utf8-source-columns)）。
- 测试 `ibm_literals_with_multibyte_characters_are_not_continued`（apps/cobaltite-cli/tests/input.rs）。

不是该编码字符的字节，在读入的地方都会报告：源程序、copybook（COPY）、`-INC` 或 `++INCLUDE` 的成员，以及 EXEC SQL INCLUDE 的成员。读入时像 Koopa 一样用一个 U+FFFD 代替它们，所以解析结果和原始语法树不变。

- 消息在其 U+FFFD 的位置（与解析器其他消息相同的行和列）给出字节和编码：`` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``。
- 解析和 `check` 给出警告。执行时（`run`、`compile` 以及其他所有执行），程序文本中的字节（A 区和 B 区、字面量、PICTURE、名字、不是注释的 copybook 文本）使程序被拒绝，什么也不执行。注释行、行内注释（`*>`）、注释项、序号区或标识区中的字节不会改变运行的内容：它们仍只是警告，其文本以 "; in a comment, which does not change what runs" 结尾。旧代码的注释常有乱码。所有方言都一样。
- `--json` 给它的 ID 是 `check.encoding.bytes`（[json.md](../json.md)），并给出 `in`：`comment` 或 `program`；`analyze` 把它列在 manifest 中该单元的 `bad_bytes` 下（[graph-export.md](../../ai/graph-export/README.md)）。每个文件不论被复制多少次只报告一次。
- `cobaltite format` 拒绝这样的文件，并给出第一处字节和所在行。
- 语法文件（`.kg`）不论源程序的编码如何都是 UTF-8：不是 UTF-8 字符的字节是一个指明该文件的错误。
- 语言服务器把打开的文档的文本（编辑器以自己的编码解码）与以项目编码读取的磁盘文件比较，不一致时警告（测试 `editor_text_against_the_file_in_the_encoding_of_the_project`，apps/cobaltite-lsp/tests/server.rs）：
  - 文本相同：磁盘上不是该编码字符的字节，在其 U+FFFD 处以十六进制给出；
  - 以另一种编码（UTF-8、Shift_JIS、EUC-JP、GBK、Big5、EUC-KR、windows-1252、UTF-16LE）解码字节得到该文本：编辑器以该编码读文件，而 `check`、`run` 和它的 copybook 以项目编码读；警告在第一处不同的行；
  - 文本中没有这样的字节可以解释的 U+FFFD，例如编辑器放入的或键入的。
- 测试：`crates/cobaltite-parser/tests/bad_bytes.rs`（把 Shift_JIS 当作 UTF-8 读、把 EUC-JP 当作 Shift_JIS 读、copybook、-INC 和 EXEC SQL INCLUDE），`apps/cobaltite-cli/tests/bad_bytes.rs`（`check --json`、`run --json`、`analyze`），`shift_jis_stays_shift_jis`（apps/cobaltite-cli/tests/format.rs）。

以下情况会被拒绝，因为这时源程序的字节无法得知：

- 字面量中有不是该编码字符的字节，例如没有 `--encoding` 时把 Shift_JIS 文件当作 UTF-8 读取；
- 该编码中有不止一种字节序列表示的字符，而源程序中它的码位无法得知（见下一段）。
- Pro\*COBOL 的 `WHENEVER ... DO CALL` 的名字也一样，它像 CALL 的字面量那样以源程序的字节传递：ｱ 在 Shift_JIS 中是 X'B1'，不是 UTF-8 的字节（测试 `whenever_do_call_in_the_encoding_of_the_source`）；
- Pro\*COBOL 语句的文本也一样，但只限于数据库原样保存其字节的情况（[与数据库相同的字符集](sqlca.md#与数据库相同的字符集)）。

源程序编码中有不止一种码位的字符，在字面量中保持源程序中的码位。Shift_JIS 中 ≒ 是 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 是 X'ED40'（NEC 选定 IBM 扩展）和 X'FA5C'（IBM 扩展）；解码后每对都成为同一个字符。

- 对 Micro Focus 来说两个码位是两个字符：DBCS 字符按字节比较（HRLHLHDBCS0ZU902、HRLHLHDBCS01S007），RUNTIME-ENCODING 与源程序编码相同时字面量不转换（SOURCE-ENCODING GUID-8D8BB85B、RUNTIME-ENCODING GUID-12D27CD2）。因此 X'8790' 的 `MOVE '≒'` 不等于 X'81E0' 的字面量。
- 读取器按位置记录每个这样的字符的码位，源程序和每个 copybook 都记录；字面量取自身 token 的码位，跨续行字面量、COPY 和 COPY REPLACING 都成立。一个字面量可以同时有两种码位。
- 解释器中适用于 VALUE、88 值、MOVE、比较、DISPLAY、WRITE FROM、`ALL` 和 78 常量中的字母数字字面量。编译后的程序和 Java 从 IR 取得相同的字节，显示和写出的也相同；EXEC SQL 文本尚未覆盖。
- `analyze` 的图能区分两种码位：`Statement` 的文本中有编码回去得不到的码位时带 `bytes`，即源程序中文本的十六进制（[graph-export.md](../../ai/graph-export/README.md#有两种码位的字符)）。
- 拒绝：不是从文件读取的文本（例如语言服务器从编辑器得到的文本）；字面量所在节点中某字符出现在多处且码位不同、无法得知字面量是哪一个（例如名字中有 X'ED40' 的 纊、字面量中有 X'FA5C' 的 78 常量）；含有这种字符的国家字面量（`N"…"`），因为其运行时的值来自一个没有任何页面指明表的转换（HRLHLHCLANU014F003）。
- 测试：`crates/cobaltite-interp/tests/two_code_literals.rs`；编译后：`apps/cobaltite-cli/tests/compile/two-codes-mf.cbl`，字节见 `two-codes-mf.bytes`；Java：`crates/cobaltite-java/tests/two_code_literals.rs`。

<a id="characters-written-as-another"></a>

Cobaltite 把字符写成源文件编码的字节时，只用解码后能回到同一字符的代码：编码器给出的代码解码后变成另一个字符的，不给代码并拒绝，消息中的编码名照原样给出（`sjis` 仍是 `sjis`）。

- Shift_JIS 和 EUC-JP：¥（U+00A5）、‾（U+203E）和 −（U+2212）。
- ISO-2022-JP：− 和 63 个半角片假名 U+FF61 至 U+FF9F。其编码器把它们写成 JIS X 0208 的全角片假名（ｱ 写成 ア，解码为 U+30A2；12.2.2 "ISO-2022-JP encoder"，index ISO-2022-JP katakana）。

- 适用于描述文件中的文本（CICS 输入、`cics.assign` 等）、类库给出的名字，以及 cobaltite-core 的 `encode_with` 编码的其他一切；`encoded_length` 和 `encoder_bytes` 对它们也不给代码。
- WHATWG Encoding Standard 的编码器把 ¥ 写成 X'5C'，‾ 写成 X'7E'，− 写成 －（U+FF0D）的代码 X'817C' 和 X'A1DD'（12.1.2 "EUC-JP encoder"、12.3.2 "Shift_JIS encoder"，2026-12-21 版）。
- 其解码器把这些代码读成 `\`、`~` 和 －，与 CP932 的映射相同（unicode.org MICSFT/WINDOWS/CP932.TXT，0x5C、0x7E、0x817C），所以这些字节会变回别的字符。
- Java 运行时同样拒绝（`Cobol.bytesIn`、类库给出的名字），因为它的代码来自它的解码器。
- `\`、`~` 和 － 本身照旧写出。ISO-2022-JP 中 ¥ 和 ‾ 有自己的代码（JIS X 0201 罗马字），解码后回到它们；Shift_JIS 和 EUC-JP 有半角片假名（ｱ 是 X'B1' 和 X'8EB1'）。
- 测试：`characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2`（crates/cobaltite-core）、`cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）、`class_names_in_the_encoding_of_the_source_clbase06` 检查 Java 中的编码名（crates/cobaltite-java/tests/names_in_source_encoding.rs）。调查记录：[evidence.md](../../evidence/README.md#characters-written-as-another)。

同一程序的源文件编码不同时，`cobaltite java` 会拒绝，因为它把所有源文件的字面量按同一种编码转换。

由字面量给出的名字，是该字面量在源文件编码中的字符，与源文件中写的程序名相同。用 `--encoding Shift_JIS` 读入的源文件中，`ENTRY "日本語"` 就是入口点 日本語。

- 适用于 ENTRY（HRLHLHPDF902）、EXTERNAL 数据、METHOD-ID（HRLHLHOOXT07）、CLASS-CONTROL 中类的文件、类的 Java 名、EXEC CICS 的 MAP，以及 MAPNAME 生成的名字（HRCDRHCDIR8X）。
- CALL 或 CANCEL 中的国家字面量同样按源文件编码传递。
- 入口点名字 127 字节的上限（HRPGRHPROG03）按源文件编码的字节计数：60 个汉字在 Shift_JIS 中是 120 字节，在 UTF-8 中是 180 字节。
- 使用 `CHARSET"EBCDIC"` 时，名字是 EBCDIC 字面量对应的 ASCII 字符，与 CALL 的处理相同（HRCDRHCDIR1T）。ASCII 以外的字节被拒绝：没有页面说明它们在名字中是什么字符（查阅了 HRCDRHCDIR1T 和 Server Express 2.0 的 prnals 8.11）。
- 使用 MAPNAME 时拒绝：PROGRAM-ID、ENTRY、CALL 和 CANCEL 中含 ASCII 以外字符且超过 8 字节的名字。MAPNAME 保留“前八个字符”，没有页面说明双字节字符算一个还是两个（Visual COBOL 11.0 的 HRCDRHCDIR8X；Object COBOL 4.1 和 Server Express 2.0 到 5.0 的 cyadir）。8 字节以内的名字两种算法结果相同。
- 源文件不是 UTF-8 时，国家字面量（`N"…"`）是它的字符；降级时不再因内部错误而中止。
- 降级（lowering）时拒绝：含有不是该编码字符的字节的名字，如十六进制字面量可能给出的：`ENTRY X"81FD": bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。
- 测试文件 `crates/cobaltite-interp/tests/names_in_source_encoding.rs`（Shift_JIS 和 EUC-JP）。

`cobaltite run` 在运行时也按源文件编码读取程序给出的名字，因此 `CALL "日本語"`，或 N 中存有 日本語 时的 `CALL N`，都能找到程序 日本語。

- 适用于 CALL 和 CANCEL（程序或入口点）、INVOKE（方法）、ASSIGN 中文件的名字、环境变量的名字和值、"respondsTo"、"implements" 以及 Callback 和 SortedCollection 的方法所取的名字，以及 ENABLE 和 DISABLE 的 KEY。
- 在 UNIX 上，文件名按程序的字节原样交给文件系统：Shift_JIS 的 `ASSIGN "データ.txt"` 打开名字为 X'8366815B835E2E747874' 的文件，而不是 UTF-8 的名字。在 Windows 上文件系统得到的是字符。字节仍会被检查：不是该编码字符的字节会被拒绝。
- 程序在环境变量中设置的路径（Micro Focus 的文件名映射会读取它，BKFHFHNAMEU002）也一样。来自运行环境的路径与名字的其余部分按字节拼接。
- 在 UNIX 上，环境变量的名字和值也是字节：`DISPLAY "dd_日本" UPON ENVIRONMENT-NAME`、ACCEPT FROM ENVIRONMENT，以及文件名映射查找的变量（`dd_` 加元素、COBDATA、MFEXTMAP、COBDIR）都使用程序的字节。COBDATA 的各个文件夹（HRENRHENVV01）按这些字节探测，mfextmap.dat（BKFHFHNAMES016、BKFHFHNAMES017）也按这些字节读取，其内容同样是字节。在 Windows 上名字是 UTF-8，因此那里的 mfextmap.dat 按 UTF-8 匹配。
- 分隔符、`$`、运行时配置中的引号和转义字符（`filename_quote_char`、`filename_escape_char`）以及忽略大小写的字母，只在该编码的字符开头处识别：Shift_JIS 字符的第二个字节，例如 表 的 X'5C' 或 タ 的 X'5E'，都不算。
- 在 ISO-2022-JP 中，汉字的字节是 ESC $ B 之后的 ASCII 字节（WHATWG Encoding Standard 12.2.1），因此它们也不算分隔符、引号或 `$`：`filename_quote_char` `|` 包住 日（ESC $ B F| ESC ( B）时会给它加引号。名字中保留有字节 X'2F' 的汉字时，在 UNIX 上 OPEN 映射它时被拒绝，在打开任何文件之前：UNIX 把这个字节当作文件夹的分隔符，所以 渥.dat（ESC $ B 0/ ESC ( B .dat）会是另一个文件（`not supported: the file 渥.dat, a character of whose name has the byte X'2F' among its bytes, which UNIX takes as the separator of folders (UFI015 ...`），在每一级都是如此，因为没有页面说明这样的名字如何交给 UNIX（点 `UFI015`；搜索记录见 [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567)）。在 Windows 上文件系统得到的是字符的 UTF-8，因此这条规则不适用。由 `dd_渥` 映射的元素不受影响。测试 `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1`（crates/cobaltite-runtime/src/files.rs）和 `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002`。
- 在语句执行任何操作之前拒绝：含有不是该编码字符的字节的名字，例如 Shift_JIS 中的 `CALL X"81FD"`：`not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。消息中会指出数据项（`the name of the program in N`），以及环境变量和文件。
- 编译后的程序（`cobaltite compile`）以同样方式读取，并以同样的消息拒绝同样的名字：源文件的编码写入程序中。测试用例为 `apps/cobaltite-cli/tests/compile` 中的 `names-shift-jis-mf`（以字面量和数据项对日文 PROGRAM-ID 和 ENTRY 的 CALL 与 CANCEL，ASSIGN 中的文件）和 `names-shift-jis-oo-mf`（日文 METHOD-ID 的 INVOKE，类的文件）。
- [通信模块](../../execution/communication.md)中 CD 区域里的名字（SYMBOLIC QUEUE、SUB-QUEUE-1 到 3、SOURCE、TERMINAL、DESTINATION）也按该编码读取，因为它们是 12 个字符位置的项（Server Express 4.0 SP2 的 atcomm）。不是该编码字符的字节在语句询问消息控制系统之前即被拒绝：`not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。放入其中的名字（`--started-by`、`--started-by-terminal` 以及收到的消息的名字）按该编码写入；在该编码下 12 个字节容纳不下的名字，或含有该编码没有的字符的名字，会被拒绝，而不是截断。编译后的程序相同（测试用例 `mcs-names-shift-jis` 和 `mcs-names-euc-jp`）；测试文件 `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs`。
- 尚未支持：`cobaltite java`。
- 测试文件 `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs`（Shift_JIS 和 EUC-JP）。

<a id="placeholders"></a>

**没有被填入的占位符。** 程序中的 `WS-(TAG)-X` 是错误，除非 `COPY REPLACING` 或 `REPLACE` 填入 `(TAG)`：否则它读作三个名字的差。受影响的是含有这种名字、供其他程序复制、却单独作为程序检查的源文件。

- 消息以 `(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it` 结尾。
- 请用 `--preprocess` 检查复制它的程序，或给该源文件加上副本文件的扩展名（`.cpy`），因为单独的副本文件可以含有占位符。
- `REC.cpy` 中有 `01 WS-(TAG)-X PIC X.` 时，下面的语句得到 `WS-A-X`：

  ```cobol
  COPY REC REPLACING ==(TAG)== BY ==A==.
  ```
- 测试：`a_placeholder_which_nothing_filled_in_hrlhlhcomp02`（crates/cobaltite-interp），`the_placeholder_of_the_user_guide_hrlhlhcomp02`（crates/cobaltite-parser）。

<a id="copybook-encodings"></a>

**有自己编码的 copybook。** `cobaltite.toml` 中带 `encoding` 的 `[[override]]` 也按 copybook 和成员（COPY、`-INC`、`++INCLUDE`、EXEC SQL INCLUDE）自己的路径适用，而不只适用于它列出的程序。这样的成员用它自己的编码读取，列也按该编码的字节计数。

- 匹配该路径的最后一个 `[[override]]` 生效。没有匹配的成员与以前一样，用复制它的程序的编码读取。
- 与程序编码相同、只是名称不同（`sjis` 和 `Shift_JIS`）的成员不算有自己的编码。
- 不是该成员编码字符的字节按上文报告，并写明该编码。
- 执行时（`run`、`compile`、`java`），若这样的成员在程序文本中有 ASCII 以外的字符，程序被拒绝。Cobaltite 会把它的字面量转换成程序的编码，但没有编译器这样做。Micro Focus 用一个 `SOURCE-ENCODING` 读取一次编译的所有文件，只有文件的字节顺序标记能覆盖它（GUID-8D8BB85B，Visual COBOL 11.0），没有手册提到编码不同的 copybook。注释不算。解析和 `check` 给出警告。
- 没有 `cobaltite.toml` 时，项目的编码只是从程序推测的，因此改用 `COBALTITE_ENCODING`。有 `cobaltite.toml` 时保留它给文件的编码；`COBALTITE_ENCODING` 不同时在标准错误输出上警告一次。`--encoding` 与 `--project` 一起使用时仍被拒绝。
- 测试：`copybooks_in_encodings_of_their_own_guid_8d8bb85b`、`names_of_the_same_encoding` 和 `a_detected_project_gives_no_encoding`（crates/cobaltite-project）；`shift_jis_copybook_under_a_utf8_program_guid_8d8bb85b`、`utf8_copybook_under_a_shift_jis_program_guid_8d8bb85b`、`the_same_encoding_by_another_label` 和 `cobaltite_encoding_and_the_encoding_of_the_project`（apps/cobaltite-cli/tests/project_encoding.rs）。

<a id="byte-order-mark"></a>

**UTF-8 的字节顺序标记使其文件成为 UTF-8。** 以字节 X'EFBBBF' 开头的程序、copybook 或成员用 UTF-8 读取，不管项目的编码、`--encoding` 或 `[[override]]` 怎么说。它的列按 UTF-8 的字节计数。Micro Focus 的 `SOURCE-ENCODING` "can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8, UTF-16"（GUID-8D8BB85B，Visual COBOL 11.0；`eY4vVVGe4sV0CftO_viVtA`，12.0）。

- 带标记的程序文件是 UTF-8 程序：`check`、`run`、`compile` 和 `java` 都按 UTF-8 读取和运行它，它的字面量是 UTF-8，与 `SOURCE-ENCODING"UTF8"` 相同。
- 标记只对它自己的文件有效。没有标记的 copybook 仍用源的编码读取。
- 文件与其程序这样不一致时，执行时该文件程序文本中 ASCII 以外的字符被拒绝，与带 `[[override]]` 的 copybook（见上）一样；没有手册说明这样的字面量是什么。无标记程序下带标记的 copybook、带标记程序文件下无标记的 copybook 都是如此。注释不算；解析和 `check` 给出警告。请两者都加标记，或都不加。
- 源本来就是 UTF-8 时，标记不改变任何东西。
- 不是 UTF-8 字符的字节报告为 "no character of UTF-8, the encoding of the file by its byte order mark"。
- `cobaltite format` 用 UTF-8 读写这样的文件，并保留标记。
- 语言服务器与编辑器一样读取该文件，因此不报告差异。它还会在文档第一行报告与 `cobaltite.toml` 给文件的编码不同的 `COBALTITE_ENCODING`，与命令行在标准错误输出上报告的一样；带标记的文件，消息会说明标记。
- 以 UTF-16 字节顺序标记（小端 X'FFFE'，大端 X'FEFF'）开头的文件被拒绝，并写明该标记；但若它本来就用该 UTF-16 读取（`--encoding` 或 `encoding`），则标记不进入文本。Micro Focus 会用 UTF-16 读取它；用其他编码读取会把并非文本的字节当成文本。
- 测试：`byte_order_mark_makes_a_file_utf8_guid_8d8bb85b` 和 `byte_order_mark_of_utf16_guid_8d8bb85b`（crates/cobaltite-core）；`copybook_with_a_byte_order_mark_is_utf8_guid_8d8bb85b`、`bad_bytes_of_a_copybook_with_a_byte_order_mark_guid_8d8bb85b` 和 `program_with_a_byte_order_mark_is_utf8_guid_8d8bb85b`（crates/cobaltite-parser/tests/source_bytes.rs）；`copybook_with_a_byte_order_mark_under_a_shift_jis_program_guid_8d8bb85b`、`program_with_a_byte_order_mark_guid_8d8bb85b` 和 `byte_order_mark_of_utf16_is_refused_guid_8d8bb85b`（apps/cobaltite-cli/tests/project_encoding.rs）；`a_byte_order_mark_keeps_utf8_under_shift_jis_guid_8d8bb85b`（apps/cobaltite-cli/tests/format.rs）；`byte_order_mark_of_utf8_in_a_shift_jis_project_guid_8d8bb85b`（apps/cobaltite-lsp/tests/server.rs）和 `cobaltite_encoding_against_the_project`（apps/cobaltite-lsp/tests/environment.rs）。

<a id="line-endings"></a>

**所有行都以 CR LF 结束、或都以 LF 结束的源文件按原样读取；两者混用、或含有不结束行的 CR 的源文件是[手册未规定的行为](../../unspecified-behaviour.md#已登记的点)中的点，默认拒绝：Micro Focus 方言中是 `USR001`，GC 以外的其他方言中是 `USR002`。** 对 GC，下面 GnuCOBOL 的读法是规则。

- GnuCOBOL 的读法：每个 LF 结束一行，前面有没有 CR 都一样，单独的 CR 不结束行。GnuCOBOL 3.2 这样读取（实测：两种文件中 LF 和 CR LF 都结束行；注释行中的单独 CR 使该行其余部分也成为注释；只有 CR 的文件是一行）。
- Micro Focus 对一种格式作了规定：在 `SOURCEFORMAT"TERMINAL"` 下，"the line ends when a carriage-return or new-line is found"（GUID-69AC447D）。所以这样的源文件不是点；该格式本身因这里不读取而被拒绝（HRCDRHCDIR63）。
- 对 FIXED、VARIABLE 和 FREE 格式，Micro Focus 没有页面说明：`USR001`。`--unspecified USR001=unguaranteed`（或 `cobaltite.toml` 的 `[unspecified]`）按该页面的方式读取：CR、LF 和 CR LF 各自结束一行。警告中写明该页面。这时只有 CR 的文件所有行以同样方式结束，但这是按策略选择的读法，所以也会得到警告（默认在其第一个 CR 处被拒绝）。
- 其他方言：ISO 把行交给实现者（ISO/IEC FCD 1989:2001，6 Reference format，规则 1c），它们的编译器也没有页面说明：`USR002`。`--unspecified USR002=unguaranteed` 按 GnuCOBOL 的方式读取，并给出不保证的警告。
- Micro Focus 文件处理器的页面讲的是行顺序文件，不是源文件。查找记录见[证据](../../evidence/README.md#源文件的换行符t04112026-12-25)。
- 被拒绝时，`run`、`compile`、`java` 和 `test` 不执行也不翻译该文件的任何部分。`check`、`lint`、`flow`、`uses` 和 `layout` 把拒绝报告为该文件的错误，不报告该文件的其他任何内容：被拒绝的读法不产生诊断。位置是第一个不同换行符或单独 CR 的位置。
- 读法随每个文件的方言而定，与编码相同：在 `[[override]]` 给部分文件指定其他方言的项目中，每个文件按自己的方言读取和判定（`Dialect::cr_ends_lines`，为该文件的解析设定）。
- `COBALTITE_LINE_ENDINGS` 自己给出换行符：按它读取，不询问点，所以不会有警告为未使用的读法写明 GUID-69AC447D。
- `analyze`、`export` 和 `find` 通过后端读取，后端与命令行一样判定：被拒绝的文件不产生图和索引，只在其位置把拒绝作为该文件的错误报告。被接受时按 `run` 的方式读取。
- 被接受的点的警告在 `analyze` 的 manifest 中，不在图中：即该单元的 `warnings` 列表，每条的形式与 `check --json` 的诊断相同（`id` 为 `USR001`，`kind` 为 `unspecified`，以及 `name`、`class`、`level`、`source`、`position`），同时输出到标准错误。警告 `check.source.lone-cr` 也在其中（[units.md](../../ai/graph-export/units.md)）。`export` 和 `find` 不输出文档，所以把警告输出到标准错误。
- `parse`、`query`、`batch`、`unknown` 和 `dialects` 与 `check` 一样判定：被拒绝时，关于该文件只报告拒绝（没有树、命中或行），且运行失败（退出码 1，`batch --expected` 也是如此）。这些命令不接受 `--unspecified`，所以在这里只有 GC 读取这样的文件。桌面应用的解析和批处理也作判定：被拒绝时只显示拒绝；被接受时警告在消息中。编辑器中的文本按其自身设置对单独 CR 的读法读取。
- 单独的 CR 不被当作行结束时（GC，或接受 `USR002`），同一行后面还有文字的单独 CR 会得到警告 `check.source.lone-cr`。那些文字属于这一行，所以在注释指示符之后它们是注释，尽管编辑器可能把它们显示在单独的一行。
- 以前文件的第一种换行符是唯一的换行符，所以在 CR LF 文件中出现单独的 LF 之后，报告的行号少一。
- 不属于编码字符的字节，其位置也按同样方式数行；设置了 `COBALTITE_LINE_ENDINGS` 时使用其中的换行符。
- 语言服务器按解析器的行映射解析器给出的位置，这些行按文件的方言读取：按 GnuCOBOL 的方式，或在接受 `USR001` 时单独的 CR 也结束一行。编辑器在单独的 CR 处也结束一行（语言服务器协议也是如此），所以在单独 CR 不结束行的地方，其后的位置显示在编辑器中更靠后的一行。语言服务器既不报告 `USR001` 也不报告 `USR002`。
- `cobaltite.toml` 中 `[parser]` 的 `line-endings` 默认为 `"13-10,10"`，即上面的读法（接受 `USR001` 时也包括单独的 CR），`sticky-line-endings` 默认为 false。语法文件的记号保持 Koopa 的换行符（CR LF、CR、LF，sticky）。
- 测试：
  - apps/cobaltite-cli/tests/line_endings.rs：`mixed_endings_are_refused_by_default_usr001_usr002`、`mixed_endings_unguaranteed_usr002`、`micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`、`every_command_decides_the_line_endings_usr001_usr002`、`the_refusal_comes_before_the_parse_usr001_usr002`、`a_project_decides_each_file_with_its_dialect_usr001_usr002`、`cobaltite_line_endings_asks_no_point`、`terminal_format_ends_lines_at_a_cr_guid_69ac447d`、`terminal_format_from_outside_guid_69ac447d`、`gnucobol_reads_mixed_endings_as_measured`、`a_copybook_with_mixed_endings_usr002`、`analyze_decides_the_line_endings_usr001`、`export_decides_the_line_endings_usr001`、`parse_and_query_decide_the_line_endings_usr001_usr002` 和 `bad_bytes_follow_cobaltite_line_endings`。
  - crates/cobaltite-core：`cobol_source_ends_lines_at_lf_and_cr_lf_usr002`、`mixed_endings_and_lone_cr_are_found_usr001`、`micro_focus_ends_lines_at_a_lone_cr_guid_69ac447d` 和 `reading_checked`；Koopa 的 golden（tests/golden.rs）。
  - 其他：`indexes_follow_the_lines_of_the_reader`（crates/cobaltite-parser）；`mixed_line_endings_usr002`（crates/cobaltite-backend/tests/backend.rs，`[parser]` 的默认值）和 `the_parse_of_a_file_decides_the_line_endings_usr001_usr002`（桌面应用的解析和批处理）和 `the_text_of_an_editor_is_read_as_its_settings_say_usr001_guid_69ac447d`；`places_of_the_parser_after_a_lone_cr_and_mixed_endings` 和 `places_of_the_parser_where_a_cr_ends_a_line_usr001_guid_69ac447d`（apps/cobaltite-lsp）。

## Micro Focus 的 BASIS 机制

<a id="the-basis-mechanism"></a>

**Micro Focus：由源文件之外给出 `PREPROCESS(BASIS)` 时，被解析的文件是编辑控制文件，编译的是它对首行所指主题程序的编辑结果。** 其中的 `INSERT` 和 `DELETE` 语句按第 1 至 6 列的序号编辑该程序。结果像任何源程序一样继续经过 `COPY`、`REPLACE` 和指令，每行在消息中保留自己的文件和行号。

- 依据的页面：The BASIS Mechanism、The BASIS Statement、The DELETE Statement 和 The INSERT Statement（Enterprise Developer 2.1 至 11.0 的 HRLHLHCOMP0C 至 0F；Visual COBOL 12.0 的 VXx5lDb2L5_aJr7hhpO9UQ、vTyNVv4vLDFqVfCDM8LkGA、XgQvFVBOD_q4sctJW7NFmA 和 Eyib1hIrzBjB2zK04Q40MQ），以及 Sequence Numbers（HRLHLHCPRO01U979）。
- `BASIS` 是第一行。每个语句从第 1 至 66 列开始，前面可有位于第 1 至 6 列、后跟空格的序号；标识区不读。
- 列按源程序的字节计，与其他固定格式处相同：Shift_JIS 的双字节字符占两列。
- 文本名转为大写；字面量写在双引号中，带文件夹的字面量按原样读取。写在单引号中的字面量是错误：手册把双引号和单引号列为两个字符（HRLHLHCLANU002），非数字字面量“由双引号或单引号”界定（HRLHLHCLANU014F001），所以“用双引号括起”并没有说单引号也可以。
- `DELETE` 接受 6 位数字和范围 `n-m`，之间用逗号分隔；其后的行放在最后一个被省略的行的位置。完全位于 B 区、后面没有有效序号的 `DELETE` 是 COBOL 的 `DELETE`。
- `INSERT n` 把其后的行放在序号为 `n` 的行之后；后面至少要有一行。
- 这些语句用大写，各占一行，只用于固定格式。违反这些规则的语句在其所在行报错，什么也不编译。
- `INSERT` 和 `DELETE` 的序号不是升序时给出 COBCH0019 "BASIS line number sequencing error"（puk1742953141611；HRERRHSERR0Y），什么也不编译。
- 编辑后程序中的 `COPY` 按编辑控制文件（即被编译的文件）查找副本。
- `$SET` 中的 `PREPROCESS(BASIS)` 被拒绝，因为 BASIS 语句必须是第一行。没有该指令时不接受 `BASIS`、`INSERT` 和 `DELETE`，因为页面从 5.0 起要求它。

**页面未规定的地方是[手册未规定的行为](../../unspecified-behaviour.md)的点，默认拒绝。** 拒绝时两个文件都不编译，错误写明该点及其检索记录。

| 代码 | 内容 | `unguaranteed` 时 |
| --- | --- | --- |
| `UDI069` | 5.0 之前（`MFLEVEL` 低于 20）的该机制，其页面没有写明开启它的指令 | 与 5.0 起相同：由源文件之外给出 `PREPROCESS(BASIS)` |
| `USR003` | 不带文件夹或带相对文件夹的字面量 | 在工作文件夹中 |
| `USR004` | 文本名所指的文件 | 大写的名字，不加扩展名，在工作文件夹中 |
| `USR005` | 主题程序中没有任何行具有的 `INSERT` 或 `DELETE` 序号 | 这些行放在序号更小的最后一行之后 |
| `USR006` | 由 `INSERT` 或 `DELETE` 编辑、而第 1 至 6 列不是升序 6 位数字的主题程序 | 无：任何级别都拒绝 |
| `USR007` | `BASIS` 与第一个 `INSERT` 或 `DELETE` 之间的行 | 放在主题程序第一行之前 |
| `USR008` | `PREPROCESS(BASIS)` 与另一个预处理器同时使用 | 先编辑，再由另一个预处理器处理 |
| `USR009` | COBCH0019 之后编译器如何处理该文件（页面没有给出其严重级别） | 无：任何级别都拒绝 |
| `USR010` | 用 `PREPROCESS(BASIS)` 编译、首行不是 BASIS 语句的源程序 | 按原样编译 |

- 检索记录：[evidence](../../../evidence/README.md#micro-focus-the-basis-mechanism-t0483-2026-12-25)。
- 5.0 之前的级别：3.0 和 4.0 是 `MFLEVEL` 19，5.0 是 20（crates/cobaltite-rules 的 `releases/MF.toml`）。
- 测试：crates/cobaltite-parser/tests/basis.rs（每个语句和每个点，在默认级别和另一级别下）；`micro_focus_basis_and_insert_in_fixed_format_hrlhlhcomp0d` 和 `micro_focus_library_includes`（crates/cobaltite-parser/tests/dialects.rs）；crates/cobaltite-rules/src/options.rs 中 `PREPROCESS(BASIS)` 的用例；`basis_points_follow_the_policy_of_the_settings_usr007`（crates/cobaltite-backend/tests/backend.rs）。

## 按键

`keys` 给出屏幕上每个 `ACCEPT` 所键入的内容；`--dialect MF` [支持屏幕](../../dialects/compatibility/screens.md#micro-focus-的屏幕)，`--dialect GC` [也支持](../../dialects/compatibility/screens.md#gnucobol-的屏幕)：

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

字符按原样键入。`{{}` 表示一个左花括号，其他的有 `{Enter}`、`{Tab}`、`{BackTab}`、`{Left}`、`{Right}`、`{Up}`、`{Down}`、`{Home}`、`{End}`、`{Backspace}`、`{Delete}`、`{Insert}`、`{ClearField}`、`{ClearToEnd}`、`{Undo}`、`{Esc}`、`{PgUp}`、`{PgDn}` 以及 `{F1}` 到 `{F12}`。如果 `ACCEPT` 在全部键入之前就结束，或者不结束，都是错误。

此时屏幕有 25 行、每行 80 列。在每个 `ACCEPT` 处和结束时，屏幕的当前内容以文本形式写到标准输出。其中不含颜色。使用 `keys = []` 可以执行只显示内容的程序。

## 值

数据项的命名与 COBOL 中相同：`A`、`"A OF B"`、`"A(1, 2)"`。如果多于一个单词，TOML 需要引号。数字项需要数字，其他所有数据项需要文本。文本像 `MOVE` 那样在其后补空格。编辑数据项按原样得到其字符。

值必须放得下：如果会丢失字符或数字位，就是错误。`{ hex = "000C" }` 为任何数据项按原样给出字节，且字节数必须与该数据项的字节数完全相同。

<a id="digits-of-numbers"></a>
数字保留所写的全部数字位，最多 38 位，否则被拒绝。

- 带小数点或指数：`9223372036854775808.0`、`123456789.123456789`、`1.25e1`。末尾的零不计，因此 `12.50` 就是 12.5。
- 不带小数点的整数为 TOML 的 64 位整数。更大的整数会被拒绝并指出行号；请在末尾加上 `.0`。
- 需要超过 38 位（含小数点后的位数）的数字会被拒绝并指出行号。在 Pro*COBOL 回答的 `rows` 和 `sets` 中，可以是 [Oracle 的任何 NUMBER](sqlca.md#数字)，最多 40 位。
- Java 相同。测试：`numbers_keep_their_digits_t0653`、`numbers_of_answers_keep_their_digits_t0653_4_5_4_31`、`numbers_with_too_many_digits_t0653`。

使用 Micro Focus 的 `CHARSET"EBCDIC"` 时，文本和数字和所有数据一样以 EBCDIC 放入；含 ASCII 以外字符的文本在运行开始前被拒绝（[兼容性](../../dialects/compatibility/README.md)，`CHARSET"EBCDIC"`）。

<a id="texts-of-the-description"></a>
描述中的这些文本以其字符在程序源码编码（`--encoding`）中的字节放入程序数据，与其字面量相同。RUNTIME-ENCODING 是源码编码时，Micro Focus 不转换字面量（GUID-12D27CD2，SOURCE-ENCODING GUID-8D8BB85B），程序从外部得到的内容也是该编码。

- 因此在 `--encoding Shift_JIS` 或 `EUC-JP` 下，`accept = ['日本語']` 填满 `PIC X(6)`，并等于字面量 `"日本語"`；在 UTF-8 中它是 9 字节。
- 这适用于 `ACCEPT` 的值（HRLHLHPDF801）、`parm`（其长度按这些字节计算，读取描述时也一样：11000 个汉字在 Shift_JIS 中放得下，虽然在 UTF-8 中是 33000 字节）、`parameters` 的值、`calls` 设置和返回的内容（CALL，HRLHLHPDF902，以及 EXEC CICS 的 `LINK`）和 `environment`（ENVIRONMENT-VALUE，HRLHLHPDF80D）。`cics` 的文本见 [cics.md](../../execution/cics.md#值与字符)。
- 编码中没有代码（한）或有多个代码（∪ 在 Shift_JIS 中是 X'81BE' 和 X'879B'）的字符，在程序得到它之前被拒绝并指出该字符：`not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。`parm` 和 `parameters` 在程序开始前被拒绝。
- `{ hex = "..." }` 保持原样。ASCII 在任何源码编码中字节都相同。
- 编译后的程序也一样。Java 对 `parm` 和 `parameters` 的值也一样（`CobolSql.textBytes`，相同的拒绝和消息，见 [java.md](../../translation/java.md)）；它拒绝 `accept` 和 `calls`。
- `arguments`（ACCEPT FROM ARGUMENT-VALUE 和 COMMAND-LINE）也一样放入；不能放入的在程序开始前被拒绝。`cobaltite run` 自身命令行的参数保持系统给出的样子。
- `communication` 的消息（`text` 和 `segments`）在建立消息控制系统时也一样放入：`日本語ソ表` 在 Shift_JIS 中是 10 字节。
- `ims` 的文本也一样：`records` 的段（DL/I 把它们交给 I/O 区域，并把其键与程序给出的键按字节比较）以及 `messages`。它们的长度按这些字节计数：`"表01日本語"` 在 Shift_JIS 中是 10 字节的段，在 UTF-8 中是 14 字节。依据与这些文本相同，是关于 `PIC X` 数据编码的 GUID-12D27CD2，I/O 区域就是这样的数据；它没有谈及 DL/I 本身，`reference/` 中也没有 IMS 的手册。
- 在屏幕上为 `ACCEPT` 输入的按键也一样（`keys`，以及在终端上输入的内容）：`'日本{Enter}'` 填满 `PIC X(4)`。Left、Right、Backspace 和 Delete 按该编码的完整字符移动，也包括 Shift_JIS 中第二个字节是 ASCII 反斜杠的 表（X'955C'）。不留下字符的一部分：改写时的 Backspace 恢复被改写的全部内容，插入时被挤出末尾的字符整个丢弃。描述中的按键若含该编码没有代码或有多个代码的字符，则被拒绝并指出该字符（`` not supported: "∪" for value 1 of `keys` has '∪', ... ``）；在终端上输入的这种字符会响铃且不被接受。
- 源码以 ISO-2022-JP 读入的程序，在屏幕上 ACCEPT 字段时会在输入任何内容之前被拒绝，在每一级都是如此：其中的汉字是 ESC $ B 之后的 ASCII 字节（WHATWG Encoding Standard 12.2.1），因此转义序列是数据项的字节，而没有页面说明光标如何经过转义序列，也没有说明在其上输入会怎样（BKCICIADISS008 只说数据项占的位置数与字节数相同，EUC 等编码除外；GUID-12D27CD2）。这是点 `USC047`（`not supported: ACCEPT of fields on the screen, as the source of the program is read in ISO-2022-JP, whose escape sequences are bytes of the items: ...`）；搜索记录见 [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567)。测试 `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2`。
- 测试 `description_texts_*`（crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs），编译用例 `description-texts-shift-jis-mf`、`description-parameters-euc-jp-mf`、`description-texts-refused-mf`、`description-arguments-refused-mf`、`description-parm-long-shift-jis-mf`、`description-messages-shift-jis` 和 `cics-web-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）；`ims` 和 `keys` 的测试为 `ims_texts_*` 和 `screen_keys_*`（crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs）、`texts_in_the_encoding_of_the_source_guid_12d27cd2`（crates/cobaltite-runtime/src/screen.rs），以及编译用例 `dli-texts-shift-jis-mf`、`screens-keys-shift-jis-mf`、`screens-keys-cut-shift-jis-mf` 和 `screens-keys-refused-mf`；`communication` 另有 `description-messages-refused-shift-jis`。

## 参数

每个参数有参数的名字，以及表示全部内容的 `value` 或表示其中各数据项的 `values`。如果这些不是全部内容，`rest` 说明其余部分的内容：`"spaces"`、`"low-values"`、`"initialized"`（数字为零，其他为空格），或 `"unknown"`。没有它就是错误。使用 `"spaces"` 和 `"initialized"` 时，指针和对象引用为 NULL。末尾的参数可以省略；此时调用程序时不带这些参数，`cobaltite sql` 除外（见下文）。

`"unknown"` 的内容只能作为字符继续传送；传送到的目标此时也是未知的。只要操作的结果不取决于未知的内容，以下操作可以这样传送：

- 字符到非 JUSTIFIED 字符的 MOVE。
- 把字符 STRING 到字符中。目标中没有放入内容的地方保留其未知部分。带 `DELIMITED BY` 时，分隔符的位置必须是已知的：不看未知的内容就能找到它，例如它在未知部分之前。
- 字符的 UNSTRING。每一段在哪里结束同样必须已知，所以带 `DELIMITED BY` 时，分隔符必须在未知部分之前找到；不带时各段与字段一样长。一段把未知的内容传入字符字段；传入数字字段会结束程序。`DELIMITER IN`、`COUNT IN`、`POINTER` 和 `TALLYING` 是已知的。
- 字符的 INSPECT。BEFORE 和 AFTER 划出的区域必须已知。TALLYING 只有在无论未知内容是什么，找到的都相同时才计数：它不能需要比较未知的字符，所以在未知部分之前停下的 `FOR LEADING` 和 `FOR CHARACTERS` 可以计数，越过未知部分的 `FOR ALL` 则不行。REPLACING 在同样的情况下替换，替换进去的内容随后是已知的；如果每个短语都是 `CHARACTERS` 或单个字符的 `ALL`，每个字符按它自身替换，因此已知的字符被替换，未知的仍然未知。CONVERTING 也是这样。
- 在 MOVE 或 STRING 中，对一个字符项使用的函数 UPPER-CASE、LOWER-CASE、REVERSE 和 TRIM，且其结果没有引用修改。TRIM 要求其第一个（LEADING）或最后一个（TRAILING）或两者的非空格字符是已知的。

对它的其他任何使用都会以指出该参数的错误结束程序：比较、算术、DISPLAY、对国家字符或数字做上述操作、未知的分隔符、POINTER 或模式、其他函数、对不在本次运行中的程序的调用，或文件语句。它可以放入动态 SQL 语句的文本中，该语句此时只部分已知（见下文）。编译后的程序没有它。

针对程序之外的语句，只有在它读取的数据项含有未知部分时才结束程序：屏幕的 DISPLAY 和 ACCEPT、EXEC CICS、EXEC DLI、INVOKE，以及用于 JSON、XML 和消息的语句。它放入数据项的内容是已知的。Java 对 INVOKE、JSON 和 XML 的处理相同，其余语句它不翻译。关于 INVOKE，以及一个 CICS 任务留给下一个任务的内容，见[整个 SQLCA](sql.md#整个-sqlca)。

如果程序在 `USING` 之后有 `COMMAREA`，它也以同样方式描述。对于带 `EXEC CICS` 的程序，它改为写在 `cics.commarea` 中。

## CICS

表 `cics` 给出 `EXEC CICS` 所提供的内容：文件、队列、来自终端的内容等。见 [cics.md](../../execution/cics.md)。

程序取消自己的异常终止出口之后又执行 `HANDLE ABEND RESET` 时，下一次异常终止转到该出口，任务不会因此结束。`RESET` 重新激活被 `HANDLE ABEND CANCEL` 取消的出口，或因异常终止已转到那里而被 CICS 停用的出口（SC34-7402-00 第 315 页）。如果出口必须保持停用，就不要写 `RESET`：下面的程序显示 `exit after LATE`，去掉 `RESET` 则以 `the task ends with the abend LATE` 结束。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. RESETS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND LABEL(ABEND-EXIT) END-EXEC
    EXEC CICS HANDLE ABEND CANCEL END-EXEC
    EXEC CICS HANDLE ABEND RESET END-EXEC
    EXEC CICS ABEND ABCODE('LATE') END-EXEC
    GOBACK.
ABEND-EXIT.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'exit after ' CODE-OF-ABEND
    GOBACK.
```

`HANDLE ABEND PROGRAM` 指定的程序也是如此：它执行 `RESET` 之后，下一次异常终止会重新启动它，WORKING-STORAGE 是新的（SC34-7401-00 第 372 页）。因此这种程序只应在某个条件下执行 `RESET`，例如下面按异常终止码判断，否则会无休止地运行。下面的程序显示 `cleanup after ORD1` 和 `cleanup after CLN1`；去掉 `RESET` 则以 `the task ends with the abend CLN1` 结束。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ORDERS.
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND PROGRAM('CLEANUP') END-EXEC
    EXEC CICS ABEND ABCODE('ORD1') END-EXEC
    GOBACK.
END PROGRAM ORDERS.
IDENTIFICATION DIVISION.
PROGRAM-ID. CLEANUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'cleanup after ' CODE-OF-ABEND
    IF CODE-OF-ABEND = 'ORD1'
        EXEC CICS HANDLE ABEND RESET END-EXEC
        EXEC CICS ABEND ABCODE('CLN1') END-EXEC
    END-IF
    EXEC CICS RETURN END-EXEC.
END PROGRAM CLEANUP.
```

## IMS

表 `ims` 给出 DL/I 提供给 `EXEC DLI`、`CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'` 的内容：PCB、数据库及其段和记录，以及输入消息。见 [dli.md](../../execution/dli.md)。PCB 就是程序的参数，所以这样的描述没有 `parameters` 或 `parm`。

### 只填了一部分的 I/O 区

**DL/I 的 `CALL` 只要求它用到的字节有值，也只有 DL/I 写入的字节才得到值。** 消息段需要到其长度 LL 为止的值，数据库的段需要 DBD 规定的字节数，段搜索参数需要到它的空格或 `)` 为止。只接收数据的 I/O 区不需要任何值。这些都在调用做任何事之前检查。没有值的字节有两种：较短的 `READ` 之后记录的其余部分，以及 Micro Focus 中 `CBL_ALLOC_MEM` 新分配的内存。

下面的程序从 40 字节的记录中发送 5 个字符，`READ` 只填了其中 9 个字节。它显示 `YES`，然后是消息行 `DL/I message to PRINTER1: 'HELLO'`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TEXTS ASSIGN TO TEXTS.
       DATA DIVISION.
       FILE SECTION.
       FD TEXTS RECORDING MODE V
           RECORD VARYING FROM 5 TO 40 DEPENDING ON REC-LEN.
       01 OUT-SEG.
          05 OUT-LL PIC S9(4) COMP.
          05 OUT-ZZ PIC XX.
          05 OUT-TEXT PIC X(36).
       WORKING-STORAGE SECTION.
       01 REC-LEN PIC 9(4) COMP.
       01 GET-UNIQUE PIC X(4) VALUE 'GU'.
       01 INSERT-SEG PIC X(4) VALUE 'ISRT'.
       LINKAGE SECTION.
       01 IO-PCB PIC X(64).
       01 PRINTER-PCB PIC X(12).
       PROCEDURE DIVISION USING IO-PCB PRINTER-PCB.
           OPEN OUTPUT TEXTS
           MOVE 9 TO REC-LEN OUT-LL
           MOVE LOW-VALUES TO OUT-ZZ
           MOVE 'HELLO' TO OUT-TEXT
           WRITE OUT-SEG
           CLOSE TEXTS
           OPEN INPUT TEXTS
           READ TEXTS
           CALL 'CBLTDLI' USING INSERT-SEG PRINTER-PCB OUT-SEG
           CALL 'CBLTDLI' USING GET-UNIQUE IO-PCB OUT-SEG
           DISPLAY OUT-TEXT(1:3)
           GOBACK.
```

```toml
format = 1
now = 2024-12-31T08:30:05.25+01:00
files = { TEXTS = "texts.dat" }

[ims]
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
name = "PRINTER"
destination = "PRINTER1"
[[ims.messages]]
terminal = "LTERM1"
text = "YES"
```

下列程序的结果与旧版本不同：

| 程序中 | 旧版本 | 现在 |
| --- | --- | --- |
| 上面的例子 | 在 `ISRT` 处结束：`OUT-SEG is used, but READ left it undefined` | `YES`、`DL/I message to PRINTER1: 'HELLO'` |
| 例子中在 `GOBACK` 之前加上 `DISPLAY OUT-TEXT` | 在 `ISRT` 处结束 | 显示 `YES`，然后运行在那里结束：消息有 3 个字符，`OUT-TEXT` 的最后 31 个字符没有值。在 `GU` 之前写 `MOVE SPACES TO OUT-SEG` 就有值了 |
| `PURG` 的 I/O 区中 LL 有误，PCB 为 express | 已完成的消息先发出，然后运行结束 | 运行结束，什么也不发出 |
| `DLET` 没有 I/O 区；或写成 `OMITTED` | 程序崩溃；段被删除 | 运行结束：`DLET needs an I/O area`。请写上 Get Hold 的区 |
| I/O PCB 的 `GU` 没有 I/O 区，而还有消息，且 `mode = "single"` | 回复先发出，然后运行结束 | 运行结束，什么也不发出 |
| 程序把没有值的字节移到 PCB 中 DL/I 不设置的字段，在 `EXEC DLI` 之后查看 | 显示为 `x"00"` | 运行在查看处结束 |

Micro Focus：**实参一直延伸到其记录的末尾**，所以调用可能读到较短数据项后面的字节。如果这些字节是 `CBL_ALLOC_MEM` 的新内存，以前能运行的程序现在会在 `CALL` 处结束（[UCA072](../../unspecified-behaviour.md#已登记的点)）。`A(1:n)` 是这种内存的一部分，其中只填了这 n 个字节：

| 程序中 | 旧版本 | 现在 | 解决办法 |
| --- | --- | --- | --- |
| LL 为 9 时对 `A(1:4)` 做 `ISRT` 或 `PURG` | 后面的 5 个字节以 `x"00"` 发出 | 运行结束 | 填充内存：发出 5 个空格 |
| LL 为 9 时对只到代码为止的 `A(1:5)` 做 `LOG` | 后面的 4 个字节以 `x"00"` 写出 | 运行结束 | 填充内存：写出 4 个空格 |
| 从 `A(1:4)` 对 6 字节的段做 `ISRT` 或 `REPL` | `x"00"` 进入数据库 | 运行结束 | 填充内存：空格进入数据库 |
| `CHKP` 的 ID、`CHNG` 的目的地或 MODNAME 不足 8 个字节 | 名字末尾带有 `x"00"` | 运行结束 | 填充内存 |
| `CHKP` 或 `XRST` 的区长度只有 2 个字节 | 不检查 | 运行结束：手册规定为 4 个字节 | 使用 4 个字节的数据项 `PIC S9(9) COMP` |
| `A(1:2)` 中的功能码 `GU` | `AD` | 运行结束 | 填充内存 |
| 4 或 8 个字节的段搜索参数 `CUST` | `AC`、`AJ` | 运行结束 | 填充内存 |
| 没有 `)` 的段搜索参数 | `AJ` | 运行结束 | 写上 `)`。只填充内存时仍为 `AJ` |
| 以 `*Q` 结尾的段搜索参数 | `GL` | 运行结束 | 写上锁类别和它后面的空格，即 `*QA `。只填充内存时仍为 `GL` |

“填充内存”是指在程序放入各个值之前，先对整个记录做 `MOVE SPACES TO`。如果功能码、段名、字段名或运算符中已知的字节与任何名字都不符，仍像以前一样以相应的状态码结束；用较短的区做 `DLET` 仍像以前一样删除。

## OpenTP1

描述中有 `[opentp1]` 时，`cobaltite run` 执行日立 OpenTP1 的 `CALL` 接口的一部分：对由描述回答或由运行中的服务程序执行的服务的 RPC、SPP 的主循环、事务、锁、消息日志、用户日志、DAM 文件和 TAM 表，在 MHP 服务组中 TP1/NET/TCP/IP 上的 `CBLDCMCF` 消息调用（[MCF](#opentp1-mcf)），以及 [XATMI 和 TX](#opentp1-xatmi) 的调用。其他程序和请求码都带着页面拒绝。没有 `[opentp1]` 时，每次调用仍可以像调用不存在的程序那样回答（[调用](#调用)），把状态码写在 `sets` 里。查找记录见 [evidence.md](../../evidence/README.md#hitachi-opentp1)。

```toml
[opentp1]
atomic-update = true        # UAP 有事务属性（atomic_update），CBLDCTRN 需要它
jnl-max-datasize = 32000    # 系统日志服务的 jnl_max_datasize，没有说明时为 32000

[[opentp1.services]]        # 程序用 CBLDCRPC('CALL    ') 调用的服务
group = "SVGRP"             # 数据名 F，服务组名
name = "GREET"              # 数据名 E，服务名
answer = "HELLO"            # 它的应答，放进数据名 J，长度放进 I；或 answer-hex = "C1C2"

[[opentp1.services]]
group = "SVGRP"
name = "SLOW"
status = "00307"            # 或 OpenTP1 代之返回的 PCBL0114 的状态码
atomic-update = false       # 服务组的 atomic_update；组中没有服务给出时为 true（DEFI0133）

[[opentp1.services]]
group = "SVGRP"
name = "ORDER"
program = "ORDERPGM"        # 运行中一个服务程序的 PROGRAM-ID，会执行它（PCBL0030）

[[opentp1.requests]]        # CBLDCRSV('MAINLOOP') 依次得到的请求；没有请求时在 [opentp1] 中写 requests = []
group = "SPPGRP"            # 运行自身所是的服务组；它的服务要有 program
name = "ADDUP"              # 服务名
input = "00120034"          # 数据名 A 的输入；或 input-hex
answer-length = 32          # 客户端为应答准备的长度，数据名 D；或 no-answer = true
in-transaction = true       # 客户端在其事务中请求；需要 [opentp1] 中的 atomic-update
ends = "commit"             # 客户端之后如何结束该事务，或 "rollback"；有 dam 或 tam 时必需

[[opentp1.dam]]             # DAM 文件，即 CBLDCDAM 的逻辑文件；没有时在 [opentp1] 中写 dam = []
name = "ACCOUNT"            # 数据名 C，逻辑文件名
file = "account.dam"        # 存放其块的主机文件
block-length = 504          # 512 的 n 倍减 8，504 至 32760
recoverable = true          # damfile -n 时为 false，这时还可用 cacheless = true（-f）；或用 deferred = true（-d）
physical-name = "/dam/acct" # STAT 给出的物理文件，只有它需要

[[opentp1.tam]]             # CBLDCTAM 的 TAM 表；没有时在 [opentp1] 中写 tam = []
name = "RATES"
file = "rates.tam"          # 存放其记录的主机文件
record-length = 40          # tamcre 的 -r：文件中一条记录的长度，含键
key-length = 4              # -l
key-offset = 0              # -k：键之前的字节数
records = 1000              # -m：表的最大记录数
index = "hash"              # 或 "tree"，-t
access = "write"            # tamtable 的 -a："read"（默认）、"rewrite"、"write" 或 "reclck"
key-in-data = true          # -s 时为 false：程序收发的记录不含键
```

一次运行是 OpenTP1 的一个进程，例如 SUP 或 RPC 的客户端。状态码都按页面：

- **CBLDCRPC**（'OPEN    '、'CLOSE   '、'CALL    '；PCBL0124、PCBL0115、PCBL0114）。再次 OPEN 得 00302，OPEN 失败之后也是；这时仍要调用 CLOSE，得 00000。之前没有任何 OPEN 的 CALL 得 00302，数据名 C 或请求码无效得 00301。C 可以是 0（同步）、1（无应答：不设 I 和 J）或 4（链式），也都可以加 32。应答比 I 长得 00309，作为事务的一部分时得 00326；一个字节也没有或超过 1 MB 的应答得 00319。无应答时忽略 I，为 0 或超过 1 MB 也一样（PCBL0114，(1)）。某个服务组的链式 RPC（C = 4）作为事务的一部分打开着时，对该组加 32 的 CALL 得 00367；事务结束，或对该组的同步 CALL（没有操作数 `rpc_extend_function` 时），使链结束。
- **失败的 OPEN 算作已调用**：对所有程序都用这一种读法。再次 OPEN 得 00302，CLOSE 得 00000；TXOPEN 以外的其他程序都拒绝（`UTP001`），因为 CALL 的 00302、CBLDCLOG 的 01901 和 CBLDCJNL 的 01105 针对的是没有调用过 OPEN。
- **CALL 是事务的一部分**，条件是在事务中发出、没有加 32，并且服务组有事务属性（PCBL0114，3000-3-D51-A0 的 PROG0061）。这样的 CALL 得到 00311、00317、00319 或 00323 至 00326 之后，事务只能回滚：C-COMMIT 和 U-COMMIT 得 00902（PCBL0140、PCBL0144），C-ROLL 和 U-ROLL 得 00000。
- **CBLDCADM('COMPLETE')**（PCBL0034）：00000，Z 不为 0 时 01831，已经报告启动完成之后 01833。
- **CBLDCTRN**（'BEGIN   '、'C-COMMIT'、'C-ROLL  '、'U-COMMIT'、'U-ROLL  '、'INFO    '；PCBL0139 至 PCBL0145）。事务中 BEGIN、事务外提交或回滚得 00905；C-COMMIT 和 C-ROLL 开始下一个事务，U-COMMIT 和 U-ROLL 不开始；INFO 在事务中得 00001，在事务外得 00000；无效的请求码得 00908。
- **CBLDCLCK**（'GET     '、'RELALL  '、'RELNAME '；PCBL0069 至 PCBL0071）。只有事务之外的服务程序会竞争（见下文），其他时候 GET 总能加锁；带 'TEST  ' 时什么也不锁。事务外 00455，值错误 00401，没有可释放的锁 00456。事务结束时释放它的锁。
- **CBLDCLOG('PRINT   ')**（PCBL0073）：消息 ID、程序 ID 和文本（到其长度或 NUL 为止）作为一行写入运行的消息，不带消息日志文件的行头、日期和节点。之前没有任何 OPEN 时 01901，消息 ID、程序 ID、Z 或 H 错误，或长度小于 1 时 01900。
- **CBLDCJNL('UJPUT   ')**（PCBL0063）：每个 UJ 记录在调用时作为一行写入运行的消息：`OpenTP1: user journal, UJ code 1, 5 bytes: HELLO`；不是可打印 ASCII 的字节写成 `X"00FF"`。
  - 系统日志文件得到的内容，运行就放在这里。数据名 Z（0 或 1）只说明该文件何时得到它，回滚也不会撤销它，所以两者都不改变这一行。
  - Z 为其他值、UJ 码不在 0 至 255 之间或请求码无效时 01101；长度为 0 时 01102；长度超过 `jnl-max-datasize` - 8 时 01103，没有说明时为 31992（システム定義 3000-3-D52-E0，システムジャーナルサービス定義）；之前没有任何 OPEN 时 01105。

用户文件，即 DAM 文件和 TAM 表（3000-3-D55-A0，以及手引 3000-3-D51-A0）：

- **它们是什么。**DAM 文件是一个主机文件，块一个接一个；TAM 表是一个主机文件，记录一条接一条，中间没有别的内容。表 `[[opentp1.dam]]` 和 `[[opentp1.tam]]` 有 `damfile`、`tamtable`（DEFI0107、DEFI0109）以及命令 `damload` 和 `tamcre`（3000-3-D53-C0 的 OPER0423、OPER0586）的操作数。文件必须在运行之前存在；那时检查它们的长度和键，有错则什么都不执行。没有这些文件的系统在 `[opentp1]` 中写 `dam = []` 或 `tam = []`。
- **何时写入。**事务的改动在提交时写入文件。回滚或失败的运行使文件保持原样。运行正常结束时仍未结束的事务会提交，与 OpenTP1 相同（PROG0060）。`recoverable = false` 的 DAM 文件的块立即写入。
  - 提交要么写入事务的所有文件，要么一个也不写。改动第一个文件之前，先以写方式打开所有文件；后面的文件失败时，把已改动的恢复原样，然后运行失败。
  - 运行没有 OpenTP1 用来恢复的日志。如果在提交期间被强行终止，可能有些块和记录是新的，有些是旧的，TAM 表旁也可能留下文件：`<名称>.<进程号>.old` 是提交之前的表的副本，`<名称>.<进程号>.new` 可能不完整。它们不妨碍以后的运行。删除了记录的表是整体替换的，所以不是旧表就是新表。
  - 如果提交失败，而已替换的表又无法恢复，旧表会留在旁边的 `<名称>.<进程号>.old` 中，消息会给出这个文件名。就地改动的块和记录没有这样的副本，消息会说明这一点。
- **分别启动的两个运行**只有在双方都只读取时，才能同时使用同一个 DAM 文件或 TAM 表。
  - 一个运行更新某个文件，或为更新而锁定它时，另一个运行对该文件数据的任何使用都在调用处被拒绝，消息中有 `which another run has: separate runs can have it together only as long as all of them read it`。更新另一个运行正在读取的文件也同样被拒绝。该调用什么都不做。被拒绝的运行失败：它尚未提交的内容不会进入文件，已写入 `recoverable = false` 的 DAM 文件的块则保留。
  - 运行从第一次使用文件起占有它，直到运行结束，提交或回滚之后也是如此。没有任何页面说明两个系统使用同一个文件的情况，所以没有对应的状态码，运行也不等待。请让这些运行依次执行，或让每个运行使用文件的副本。
  - 锁加在数据旁边的 `<名称>.cobaltite-lock` 上，与运行之间隔离 Micro Focus 程序的文件所用的锁相同：另一个运行中与之不相容的 OPEN，状态为 9/065（HRLHLHPDFA07）。无论运行怎样结束，系统都会释放它。锁按名称区分：同一文件的两个硬链接不会被看作一个文件。
  - GnuCOBOL、IBM 或 ISO 1985 的程序在另一个运行中把该文件作为相对文件或索引文件使用时，也遵守这个锁（[61、93，或运行停止](../other-results.md#另一个运行打开着的相对文件或索引文件)）。把它作为顺序文件使用的程序不检查这个锁：请不要同时运行。
  - 被终止的运行留在 `<name>.cobaltite-records` 中的 Micro Focus 相对文件或索引文件的修改，不在数据文件中。第一个使用这种 DAM 文件或 TAM 表的调用会被拒绝，消息含 `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them`。请先在 Micro Focus 的程序中以 `I-O` 打开该文件并关闭它，这样修改就写入数据文件。更高版本的 `<name>.cobaltite-records`，或不能读取的，与 `OPEN` 时一样被拒绝。
  - 如果数据旁边无法创建文件，运行会在没有锁的情况下继续，更新时给出警告。
- **CBLDCDAM**（PCBL0039 至 PCBL0048）：OPEN、CLOS、READ、REWT、WRIT、STAT，以及用于不可恢复文件的 STRT 和 END。
  - 可恢复的文件只能在事务中改动；事务之外只能不加锁地参照 READ，其他都得 01600（PROG0143）。
  - 调用顺序按表 4-1 和 4-3（PROG0143、PROG0147），以对该块的上一次调用为准：上一次不是为更新的 READ 时，REWT 得 01605；是时，对可恢复的块 WRIT 得 01605。先为更新、再为参照 READ 之后，REWT 得 01605，而 WRIT 可以执行。
  - STAT 要求 H、I、J 和 K 在调用前为空格，第二次 STAT 之前也一样；否则得 01612（PCBL0046）。
  - 在事务中打开的描述符随事务结束而失效（之后得 01603）。
- **CBLDCTAM**（PCBL0133、PCBL0134、PCBL0137）：记录的读取、更新、添加和删除，只能在事务中（否则得 01721）。树形表有按键大小的检索，哈希表有第一条和下一条记录的检索；用错得 01729。请求码 V、W、Y 和 Z 用于超过 32767 字节的记录。
- **锁**在客户端和它的服务之间竞争。DAM 的块或文件属于事务的一个分支（PROG0146），TAM 的记录或表属于整个事务（PROG0155），不可恢复的 DAM 文件属于进程（PROG0147）。不等待的调用得 01602 或 01736。会等待的调用被拒绝，与 CBLDCLCK 相同。
- **进程。**分支使用了这些文件的服务会占用其进程直到事务结束（PROG0062），除非客户端也使用了同类的文件，或者 `all-linked = true` 说明所有程序都与资源管理器链接（PROG0063）。
- **MAINLOOP。**有 `dam` 或 `tam` 时，带 `in-transaction` 的请求需要 `ends`，因为之后文件的内容由客户端决定。
- **SELECT。**把这样的文件作为 COBOL 文件 OPEN 会被拒绝：只有 OpenTP1 的调用使用它。

`[opentp1]` 中用于它们的键，都可以省略。`tam_tbl_lock_mode` 没有键，因为程序看不到它的作用；`dam_ex_refer_read` 也没有，这里是 `none`。

| 键 | 系统定义的操作数 | 取值，默认值在前 | 用途 |
| --- | --- | --- | --- |
| `dam-update-block` | `dam_update_block` (DEFI0104) | 8, 1..32768 | 一个事务（对不可恢复的文件则是一个进程）能为更新读入和写出的块数；超过得 01613 或 01648 |
| `dam-update-block-over` | `dam_update_block_over` (DEFI0104) | `"error"`, `"flush"` | `"flush"`：只计为更新读入而尚未重写的块 |
| `dam-transaction-access` | `dam_transaction_access` (DEFI0104) | `"branch"`, `"global"` | `"global"`：一个事务的各分支共用 DAM 锁；整个文件的锁得 01600 |
| `tam-cbl-level` | `tam_cbl_level` (DEFI0108) | 0, 1, 2 | 0：等待被锁的记录；1：得 01736；2：由调用的数据名 I 决定 |
| `all-linked` | (PROG0063) | `false`, `true` | 所有程序都与 DAM 和 TAM 的资源管理器链接 |

服务程序，即带 `program` 的服务的程序：

- **得到和给出的内容**（PCBL0030、PCBL0114）。调用时传入输入、输入长度、应答区和客户端给出的应答长度。它放进后两项的内容回到数据名 J 和 I。长度大于 I 得 00309（作为事务的一部分时得 00326），小于 1 或超过 1 MB 得 00319，这时 J 和 I 保持原值。不看 RETURN-CODE。
- **无应答的 RPC**（C = 1）也执行它，就在 CALL 处执行，所以它显示的内容总在同一位置。它没有应答区，也没有长度。
- **一个服务组是一个单独的进程**（PCBL0114，(9)）：其程序有自己的存储、EXTERNAL 记录和文件。存储从一次服务保留到下一次，INITIAL 程序除外（PCBL0030）。它的文件在运行结束时关闭。
- **它的主程序不执行**，也不必在源文件之中。PCBL0029 允许主程序在 CBLDCRSV('MAINLOOP') 之前初始化进程；这不会发生，进程启动时运行的消息会说明：`OpenTP1: the process of the service group SVGRP starts without its main program: …`
- **一个进程打开着的文件**又被另一个进程打开时（包括 SORT 的 USING 与 GIVING）：双方都只读时共享。否则，Micro Focus 自 Net Express 3.0 和 Server Express 1.0 起，第二个 OPEN 的状态是 9/065，与一个运行单元之内相同（见 [execution.md](../../dialects/compatibility/execution.md)）。在其他版本和方言中，运行在那里被拒绝。已关闭的文件对所有进程可用。
  - 使用 `AUTOLOCK`、`FILESHARE`、`MS`、`LOCK MODE` 或 `SHARING` 时，凡是一个运行单元之内可以同时打开的情况，各进程也可以同时打开该文件，并相互锁定记录：一个进程锁定的记录，另一个进程得 9/068（见 [execution.md](../../dialects/compatibility/execution.md)）。
  - 服务程序返回后，锁仍然保留。该进程自己对该文件的下一次 I/O（`START` 除外）会释放它；如果文件一次锁定多条记录（`LOCK ON MULTIPLE RECORDS`），则只有该进程自己的 `UNLOCK`、`COMMIT`、`ROLLBACK` 或 `CLOSE` 会释放它（HRLHLHPDF209）。其他进程的操作不释放任何锁。
  - 对另一个进程已锁定的记录执行 `READ WITH WAIT`，或在 `RETRYLOCK` 下执行 `READ`，会被拒绝：那个进程要等这个进程交还控制才能继续，所以会永远等待。不使用它们时，状态为 9/068。
  - 在这些设置下，对另一个进程以写方式打开的文件执行带 `USING` 的 `SORT` 会被拒绝。
- **失败的服务程序**使运行结束，并给出其位置。OpenTP1 则会结束该进程并继续：客户端得 00307，其 `watch_time` 为无限时得 00314，带操作数 `rpc_extend_function` 时得 00378（PCBL0114，(3) 和 (7)），C = 1 时什么也得不到。在描述中给服务写 `status`，可以让客户端得到这样的状态码。
- **事务。**作为客户端事务的一部分被调用时，它是该事务的一个分支：INFO 得 00001，BEGIN 和其他结束事务的请求得 00905，U-ROLL 得 00000，之后该事务只能回滚（PCBL0139 至 PCBL0145）。否则它在事务之外，可以有自己的事务。
- **在已经只能回滚的事务中的 CALL** 与其他 CALL 一样执行服务并得 00000。这是我们的读法：PCBL0114 没有为此给出别的状态码。
- **锁**属于整个事务（PCBL0069）。事务之外的服务与调用它的客户端竞争：带 NOWAIT 的 GET 得 00450，双方都只读时除外；会等待的 GET 被拒绝，因为运行在服务结束之后才继续执行客户端，也没有锁服务的时限。
- **每个组一个进程**，即没有设定时的 `parallel_count` = 1（DEFI0133）。需要第二个进程的 CALL 被拒绝：该组正在执行一个在等待的服务（PROG0044），链式 RPC 占着它（PROG0043），或者在无应答的调用之后、在多于一个分支中（一个链式 RPC 的所有 CALL 的分支合起来计算），它是事务的一部分（PROG0062、PROG0063）。无应答的 RPC 本可以等待该进程，但运行只在 CALL 处执行它，所以这时拒绝。

CBLDCRSV('MAINLOOP')（PCBL0129），用于自身是 SPP 的运行（PCBL0029）：

- 它在主程序的进程中依次执行 `[[opentp1.requests]]` 的服务程序，然后得 00000，如同要求 SPP 结束。所有请求都属于一个组。
- 每个请求给客户端的内容写入运行的消息：`OpenTP1: the service ADDUP of the group SPPGRP gives its client 00000, 5 bytes: HELLO`；不是可打印 ASCII 的字节写成 `X"00FF"`。
- 之前没有 OPEN 或已经调用过得 00302；数据名 C 不为 0 或请求码无效得 00301。

<a id="opentp1-mcf"></a>TP1/NET/TCP/IP 上的 MCF，即 `CBLDCMCF` 的消息调用（PCBL0074 至 PCBL0105；消息调用的形式见 TP1/NET/TCP/IP 的 TCPI0068 至 TCPI0086）。作为 MHP 服务组运行的进程，其主程序调用 `CBLDCRPC('OPEN    ')`、`CBLDCMCF('OPEN    ')`、`CBLDCMCF('MAINLOOP')`、`CBLDCMCF('CLOSE   ')` 和 `CBLDCRPC('CLOSE   ')`（PCBL0029）。`CBLDCMCF('MAINLOOP')` 按顺序取得 `[[opentp1.mcf-messages]]` 的消息；对每条消息，在运行自身的进程中执行其应用（`[[opentp1.mcf-applications]]`）的 MHP 服务程序，不带参数，并使用 `[opentp1]` 的事务属性（`atomic-update`；PROG0112 of 3000-3-D51-A0）。

- **执行的调用。**`OPEN`、`CLOSE`、`MAINLOOP`、`RECEIVE`、`SEND`、`REPLY`、`COMMIT`、带 `'RTN '` 的 `ROLLBACK`、`CONTEND`、`TEMPGET` 和 `TEMPPUT`（PCBL0077、PCBL0078、PCBL0079、PCBL0081、PCBL0082、PCBL0083、PCBL0085、PCBL0087、PCBL0088、PCBL0096、PCBL0097；TCPI0068、TCPI0069、TCPI0071、TCPI0073）。其他请求码都带着页面拒绝（PCBL0075 至 PCBL0105），TCP/IP 以外的协议在读描述时拒绝。
- **描述。**`[[opentp1.mcf-applications]]` 有 `name`（1 至 8 个 ASCII 字母和数字，即应用名；PROG0106）、`program`（其 MHP 服务程序的 PROGRAM-ID；PCBL0031）、`type`（`"noans"`、`"ans"` 或 `"cont"`，即应用类型；PROG0104），以及 `"cont"` 的 `tempsize`（临时存储的字节数，1 至 32000；未说明时为 4096；PCBL0096）。`[[opentp1.mcf-terminals]]` 有 `name`（1 至 8 个 ASCII 字符，逻辑终端；TCPI0069）、`protocol`（只执行 `"tcp/ip"`，也是默认值；TCPI0068 至 TCPI0086）和 `reply`（连接有 `replymsg` 时为 `true`，REPLY 需要它；默认 `false`；TCPI0071）。`[[opentp1.mcf-messages]]` 有 `application`、`terminal`（输入逻辑终端，数据名 P）、`data` 或 `data-hex`（一个段，最多 1 MB；TCPI0069），以及可选的 `date`（YYYYMMDD）和 `time`（HHMMSS00）；省略时，RECEIVE 的数据名 E 和 F 取描述中的 `now`。`mcf-messages = []` 表示没有消息。有这些表时，`[opentp1]` 需要 `atomic-update`。
- **不执行 MCF 事件的 MHP。**它们由 MCF 自己启动，收到的内容中有描述没有给出的值，例如连接名、服务组和事务分支的标识（3000-3-D70-60 的 5.2.4，表 5-4 和表 5-5）。
  - **何时产生事件。**`"ans"` 或 `"cont"` 的 MHP 没有 REPLY 就结束，或任何类型（包括 `"noans"`）的 MHP 的事务在其结束时回滚，都会产生 `ERREVT3`；如果还没有用 RECEIVE 收到第一个段，则是 `ERREVT2`（3000-3-D51-A0 的 3.7.1 (3) 和 3.10）。该事件的 MHP 可以发送消息，也可以让继续查询响应继续（3000-3-D70-60 的 2.3.5 (6)(a)）。
  - **系统没有任何事件的 MHP：**在 `[opentp1]` 中写 `mcf-events = []`。运行继续处理下一条消息，继续查询响应在此结束（2.3.5 (6)(b)）。这也表示系统不会重新调度该 MHP（`reschedulecnt` 为 0，即默认值；3000-3-D52-E0），并检查 `"ans"` 的 MHP 是否 REPLY（`mcfaalcap` 的 `replychk=yes`，即默认值；3000-3-D70-60）。
  - **系统有这种 MHP，或您不确定：**不要写 `mcf-events`。运行会在出现这种结束的地方停止（`… ended without REPLY, which gives the MCF event ERREVT3 …`），不执行之后发生的事。
  - **以事件命名的应用**需要 `kind`，与 `mcfaalcap` 的 `kind` 相同（3000-3-D52-E0）：`kind = "user"` 是您自己的应用，照常执行。`kind = "mcf"` 是事件的 MHP，在执行任何内容之前拒绝；要运行其他应用，请把它去掉。这些名称是 `ERREVT1` 至 `ERREVT4`、`ERREVTA`、`SERREVT`、`SCMPEVT`、`CERREVT`、`VERREVT`、`COPNEVT`、`VOPNEVT`、`CCLSEVT`、`VCLSEVT`（3000-3-D51-A0 的 3.10），以及 `RHLDEVT` 和 `MDELEVT`（3000-3-D70-60 的 5.2.1）。
  - **要求 `SCMPEVT` 的 SEND**（消息发送完成的事件）会使运行在发出消息之前停止，除非写了 `mcf-events = []`，此时该位无效。数据名 V 用一个字节的 `X"10"` 位提出要求（3000-3-D70-60 第 238 和 239 页）：在 AIX 和 HP-UX 上是格式 1 的第 8 字节和格式 2 的第 2 字节，在 Linux 和 Windows 上是第 5 字节和第 1 字节。描述不说明平台，所以两个字节都算。LOW-VALUE 和空格不提出要求。
  - **其他事件**，例如连接建立时的 `COPNEVT`，不会使运行停止：运行不显示它们的 MHP 所做的事。
- **RECEIVE**（TCPI0069）：`'FRST'` 把段放入 W，长度放入 U（格式 2 为长度加 4），终端放入 P，日期和时间放入 E 和 F。数据名 G 是段的区域长度：格式 1 的数据为 G-8 字节（W 从第 12 字节开始，在 U 和 V 之后），第三个参数需要 4+G 字节；格式 2 的数据为 G-4 字节（最多 32763），第三个参数需要 G 字节。更长的段被截断并得 72013；G 小于 9（格式 1）或 5（格式 2）得 72036；C 不是这两个值得 72025；D、N、T 或 M7 错得 72016；O 错得 72024。第二次 `'FRST'` 得 71000；单段消息之后 `'SEG '` 得 71001，其后任何调用得 72000，在 `'FRST'` 之前也一样。页面要求为空格或 0 的数据名 H 至 M3、R 以及 M4 至 M6，不是该值时作为 UTP031 拒绝。
- **SEND**（TCPI0073）和 **REPLY**（TCPI0071）：格式 1 的 U 为 9(9) COMP，V 为 X(8)，W 在第 12 字节；格式 2（`M7 = '2'`）的 U 为 9(4) COMP，V 为 X(2)，W 在第 4 字节，U 为长度加 4。段在事务提交或 MHP 正常结束时写到运行的消息：`OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO` 或 `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO`；不是可打印 ASCII 的字节写作 `X"00FF"`。SEND 需要 `mcf-terminals` 中的终端，并需要先 RECEIVE；REPLY 需要 `reply = true` 的终端、不是 `"noans"` 的应用，并需要先 RECEIVE（72000、72001）。M4 = 16 把上限提高到 1048576 字节（格式 2 时 72016，超过上限时 71002）；U 为 0 或负数（格式 2 为 0 至 4）得 72041；H 得 72026，I 得 72020，SEND 的 J、M1、M4、M7、N 或 T 得 72016，K 得 72017，M6 得 72019，SEND 的 O 得 72024。页面要求为空格或 0 的数据名 C、D、G、L、M2、M3 和 M5（以及 REPLY 的 J、M1、O、P、Q 和 SEND 的 Q、R），不是该值时作为 UTP031 拒绝。REPLY 的数据名 R 是次启动应用：不是 `"cont"` 类型的应用设置它得 72011，它指定的应用是其他类型得 72045，与第一次的名称不同得 72046，不在 `mcf-applications` 中得 72047，CONTEND 之后得 72044。
- **COMMIT**（PCBL0078）只用于 `atomic-update = true` 的 `"noans"` 应用，且在 RECEIVE 之后：提交并开始下一个事务，得 00000；事务只能回滚时得 70906，并且那时不发出 SEND 和 REPLY 已放出的段（PROG0107）；其他调用得 72000。**ROLLBACK**（PCBL0087）使用 `'RTN '` 时回滚，以新事务返回 00000；`'RTRY'` 和 `'NRTN'` 作为未执行而拒绝，因为 MHP 进程会结束或重新调度；C 错得 72027，D 错得 72016，RECEIVE 之前或没有事务属性得 72000。
- **CONTEND、TEMPGET 和 TEMPPUT**（PCBL0079、PCBL0096、PCBL0097；TCPI0068）用于 `"cont"`。临时存储在开始时是 `tempsize` 个零字节，按逻辑终端保留到继续查询响应结束：调用 CONTEND，MHP 未 REPLY 就结束，或 MHP 的事务在其结束时回滚（3000-3-D51-A0 的 3.6.6 (3) 和 (4)）。使用 `'RTN '` 的 ROLLBACK 取消该 MHP 的 TEMPPUT 和 CONTEND：响应以之前的数据继续（PCBL0087；3000-3-D70-60 的 2.3.5 (4)(d)）。其他应用类型得 72101；RECEIVE 之前得 72106；CONTEND 在 RECEIVE 之前得 72000；CONTEND 第二次以及 CONTEND 之后的这些调用得 72107；REPLY 设置了次启动应用后调用 CONTEND 得 72111；TEMPGET 之前调用 TEMPPUT 得 72105；TEMPPUT 长度小于 1（格式 2 为不超过 6）或大于 `tempsize` 得 72035；TEMPGET 截断得 72013；G 小于 9（格式 1）或 7（格式 2）得 72036；N 或 S 错得 72016。页面要求为空格或 0 的数据名 C、D、H 至 M6 和 O 至 R，TEMPGET 和 TEMPPUT 的不是 `'1'` 或 `'2'` 的 M7，以及 TEMPPUT 不为 0 的 G，不是该值时作为 UTP031 拒绝。
- **事务。**`atomic-update = true` 时，每个 MHP 服务程序是它自己的事务：`"ans"` 或 `"cont"` 服务在没有 REPLY 时结束就回滚（PROG0104）；否则除非事务只能回滚，就提交。没有事务属性时，COMMIT 和 ROLLBACK 得 72000。
- **在 SPP 的服务程序中**，RECEIVE、REPLY、COMMIT、ROLLBACK、CONTEND、TEMPGET 和 TEMPPUT 得 72000，因为那里不能调用 CBLDCMCF RECEIVE；SEND 在事务外得 72000，在事务中作为未执行而拒绝。MHP 服务函数中的 CBLDCTRN 作为 UTP007 拒绝（PROG0112 of 3000-3-D51-A0）。主程序中、MHP 服务函数之外的消息调用得 72000，与页面为非 MHP UAP 给出的状态一样（PCBL0078、PCBL0087；TCPI0068、TCPI0071、TCPI0073）。

例如 `mhp.toml`：

```toml
format = 1
[opentp1]
atomic-update = true

[[opentp1.mcf-terminals]]
name = "TERM1"
reply = true

[[opentp1.mcf-applications]]
name = "GREET"
program = "GREETPGM"
type = "ans"

[[opentp1.mcf-messages]]
application = "GREET"
terminal = "TERM1"
data = "WORLD"
date = "20261228"
time = "12345600"
```

主程序 `MHP.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MHPMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-C PIC S9(9) COMP VALUE 0.
       01 MCF-OPEN-CLOSE.
          02 OC-CODE PIC X(8).
          02 OC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 OC-C PIC S9(9) COMP VALUE 0.
          02 OC-D PIC X(12) VALUE LOW-VALUE.
       01 MCF-MAIN.
          02 MM-CODE PIC X(8) VALUE 'MAINLOOP'.
          02 MM-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MM-C PIC X(16) VALUE LOW-VALUE.
       PROCEDURE DIVISION.
           MOVE 'OPEN    ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           MOVE 'OPEN    ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           CALL 'CBLDCMCF' USING MCF-MAIN
           DISPLAY 'MCF ' MM-STATUS
           MOVE 'CLOSE   ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           MOVE 'CLOSE   ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

服务程序 `GREETPGM.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GREETPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 MCF-RECV.
          02 MF-CODE PIC X(8).
          02 MF-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MF-C PIC X(4) VALUE 'FRST'.
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(8).
          02 MF-G PIC S9(9) COMP VALUE 1024.
          02 MF-H PIC X(4) VALUE SPACES.
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 MF-M4 PIC S9(9) COMP VALUE 0.
          02 MF-M5 PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(1).
          02 MF-M7 PIC X(1) VALUE '1'.
          02 FILLER PIC X(14) VALUE LOW-VALUE.
       01 MCF-ID2.
          02 FILLER PIC X(4) VALUE SPACES.
          02 MF-TERM PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(28) VALUE LOW-VALUE.
       01 MCF-SEG.
          02 MF-U PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(8) VALUE LOW-VALUE.
          02 MF-DATA PIC X(1024) VALUE SPACES.
       PROCEDURE DIVISION.
           MOVE 'RECEIVE ' TO MF-CODE
           CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           IF MF-STATUS = '00000'
               MOVE 'REPLY   ' TO MF-CODE
               MOVE SPACES TO MF-C MF-TERM
               MOVE 0 TO MF-G
               MOVE 'EMI ' TO MF-H
               MOVE 5 TO MF-U
               MOVE 'HELLO' TO MF-DATA
               CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           END-IF
           EXIT PROGRAM.
```

命令和显示的输出：

```
cobaltite run --preprocess --dialect MF --input mhp.toml MHP.cbl GREETPGM.cbl
```

它显示 `MCF 00000`，并在消息中写出 `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO`。

<a id="opentp1-xatmi"></a>XATMI 和 TX，即 X/Open 的调用（PCBL0163 至 PCBL0188）：执行 TPCALL、TPSVCSTART、TPRETURN 和 TX 的所有调用。它们的数据区的拷贝簿已内置，还有结束服务程序的 TPRETURN。使用它们的程序，描述中需要：

- **用 TPCALL 时**，在 `[[opentp1.xatmi-services]]` 中写出每个服务，在 `[[opentp1.records]]` 中写出每种 X_COMMON 记录的长度；这两者运行都无法从程序得知。
- **用 TX 时**，写 `atomic-update`，程序调用 TXOPEN 时除外。
- **有 `xatmi-services` 而调用 TXINFORM 时**，写 `trn-expiration-time`：OpenTP1 要求使用 XATMI 时它不为 0（PROG0190）。没有 `xatmi-services` 时，没有说明则为 0。

例子，`orders.toml`：

```toml
format = 1

[opentp1]
atomic-update = true           # UAP 有事务属性，所以不必调用 TXOPEN
trn-expiration-time = 180      # trn_expiration_time：TXSETTIMEOUT 之前 TXINFORM 给出的值；用 XATMI 时不能为 0

[[opentp1.records]]            # 一种 X_COMMON 记录
subtype = "order"              # 它的 SUB-TYPE
length = 14                    # 它的字节数

[[opentp1.xatmi-services]]
name = "STOCK"                 # SERVICE-NAME，1 至 15 个字符；只能有一个服务用它
group = "STOCKGRP"             # 它的服务组，组中没有 CBLDCRPC 的服务
accepts = ["X_COMMON order"]   # 其 service 子句的类型；ALL 写 ["ALL"]，void 写 []
program = "STOCKPGM"           # 运行中一个服务程序的 PROGRAM-ID
atomic-update = true           # 服务组的，与 CBLDCRPC 相同；没有说明时为 true

[[opentp1.xatmi-services]]
name = "PRICE"
group = "PRICEGRP"
accepts = ["X_OCTET"]
answer = "000980"              # 没有程序时服务给出的内容；或 answer-hex
type = "X_OCTET"               # 它的类型，没有说明时为 X_OCTET；或 "X_COMMON order"
appl-code = 0                  # APPL-RETURN-CODE，没有说明时为 0
fail = false                   # true：TPESVCFAIL

[[opentp1.xatmi-services]]
name = "CLOSED"
group = "CLOSEDGRP"
accepts = ["ALL"]
status = "TPESYSTEM"           # 或 TPENOENT、TPEOS、TPEPROTO、TPESVCERR、TPETIME
rollback-only = true           # 只用于 TPESYSTEM，并且必须写：事务之后是否只能回滚
```

客户端，`CLIENT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-FLAGS PIC S9(9) COMP VALUE 0.
       01 TX-RETURN-STATUS.
          COPY TXSTATUS.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 ORDER-TYPE.
          COPY TPTYPE.
       01 ORDER-REC.
          02 ORDER-ITEM PIC X(10) VALUE 'APPLES'.
          02 ORDER-COUNT PIC 9(4) VALUE 12.
       01 REPLY-TYPE.
          COPY TPTYPE.
       01 REPLY-REC.
          02 REPLY-ITEM PIC X(10).
          02 REPLY-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       PROCEDURE DIVISION.
           MOVE 'OPEN' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           CALL 'TXBEGIN' USING TX-RETURN-STATUS
           INITIALIZE TPSVCDEF-REC ORDER-TYPE REPLY-TYPE TPSTATUS-REC
           MOVE 'STOCK' TO SERVICE-NAME
           MOVE 'X_COMMON' TO REC-TYPE OF ORDER-TYPE
           MOVE 'order' TO SUB-TYPE OF ORDER-TYPE
           MOVE 14 TO LEN OF ORDER-TYPE LEN OF REPLY-TYPE
           CALL 'TPCALL' USING TPSVCDEF-REC ORDER-TYPE ORDER-REC
               REPLY-TYPE REPLY-REC TPSTATUS-REC
           IF TPOK
               CALL 'TXCOMMIT' USING TX-RETURN-STATUS
               DISPLAY 'LEFT ' REPLY-COUNT
           ELSE
               CALL 'TXROLLBACK' USING TX-RETURN-STATUS
               DISPLAY 'NO STOCK'
           END-IF
           MOVE 'CLOSE' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

服务程序，`STOCKPGM.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCKPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK-LEFT PIC 9(4) VALUE 100.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 TPTYPE-REC.
          COPY TPTYPE.
       01 DATA-REC.
          02 ORDER-ITEM PIC X(10).
          02 ORDER-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       01 TPSVCRET-REC.
          COPY TPSVCRET.
       PROCEDURE DIVISION.
           MOVE 14 TO LEN
           CALL 'TPSVCSTART' USING TPSVCDEF-REC TPTYPE-REC DATA-REC
               TPSTATUS-REC
           MOVE 0 TO APPL-CODE
           IF ORDER-COUNT > STOCK-LEFT
               SET TPFAIL TO TRUE
           ELSE
               SUBTRACT ORDER-COUNT FROM STOCK-LEFT
               MOVE STOCK-LEFT TO ORDER-COUNT
               SET TPSUCCESS TO TRUE
           END-IF
           COPY TPRETURN.
```

命令：

```
cobaltite run --preprocess --dialect MF --input orders.toml CLIENT.cbl STOCKPGM.cbl
```

它显示：

```
LEFT 0088
```

各调用的作用：

- **TPCALL**（PCBL0168）给出 TP-STATUS；得 TPOK 和 TPESVCFAIL 时，还给出应答、它的类型和 LEN，以及 APPL-RETURN-CODE。比 OTPTYPE-REC 的 LEN 长的应答会被截断，并得 TPTRUNCATE。得其他状态时只有 TP-STATUS 改变。
  - 标志不是 0 或 1、没有 SERVICE-NAME、OTPTYPE-REC 的 LEN 小于 1，或输入的 LEN 为负时，得 TPEINVAL。
  - 服务不接受的类型得 TPESYSTEM；此时所在的事务只能回滚，指定 TPNOTRAN 时也一样。只有 REC-TYPE 为 SPACES 才是没有类型、不发送数据：LOW-VALUES 或前面有空格的名称是错误的类型。
  - 指定 TPNOCHANGE 而应答是别的类型时得 TPEOTYPE；在事务中以 TPTRAN 调用 `atomic-update = false` 的组时得 TPETRAN。
- **服务程序**（PCBL0176、PCBL0174）没有参数。它先调用 TPSVCSTART 得到输入，并以 TPRETURN 结束，其后只能是 EXIT PROGRAM 或 GOBACK。没有 TPRETURN 就结束时，客户端得 TPESVCERR。它的进程与[上文](#opentp1) CBLDCRPC 的相同：有自己的存储和文件，一个组一个进程，不执行主程序。
- **事务。**用 TPTRAN 时，服务是客户端事务的一个分支。它的 TPESVCFAIL、TPESVCERR 和 TPEOTYPE 使事务只能回滚：TXCOMMIT 得 TX-ROLLBACK。用 TPNOTRAN 或在事务之外时，服务可以有自己的事务。
- **TX**（PCBL0180 至 PCBL0188）。它的事务就是 CBLDCTRN 的事务，所以 CBLDCRPC、CBLDCLCK、CBLDCDAM 和 CBLDCTAM 都参加。
  - 在 CBLDCRPC('OPEN    ') 之前的 TXOPEN 得 TX-ERROR（PROG0197）。调用它的 UAP 不需要事务属性（PROG0196）；两者都没有时，以及 TXCLOSE 之后，其他调用得 TX-PROTOCOL-ERROR。
  - 事务中的 TXBEGIN 和 TXCLOSE、事务外的 TXCOMMIT 和 TXROLLBACK，以及分支中的 TXCOMMIT 得 TX-PROTOCOL-ERROR。分支中的 TXROLLBACK 使事务只能回滚。
  - 在 MHP 中，即在它的服务程序和调用 CBLDCMCF('MAINLOOP') 的主程序中，不能用 TX 控制事务，也不能调用 TPCALL（表 4-2，PCBL0163）。TXCLOSE、TXCOMMIT、TXROLLBACK、TXINFORM、TXSETCOMMITRET、TXSETTIMEOUT 和 TXSETTRANCTL 在那里得 TX-PROTOCOL-ERROR，在消息的事务中调用 TXBEGIN 也一样；TPCALL 得 TPEPROTO。它们不改变任何东西，消息的事务继续进行。请用 CBLDCMCF('COMMIT  ') 或 CBLDCMCF('ROLLBACK') 结束它。
  - TXSETTRANCTL 指定 TX-CHAINED 后，TXCOMMIT 和 TXROLLBACK 会开始下一个事务。TXSETCOMMITRET 只接受 TX-COMMIT-COMPLETED，另一个值得 TX-NOT-SUPPORTED。
  - TXINFORM 在事务中得 1，在事务外得 0。XID-DATA 是运行中事务和分支的编号，不是 OpenTP1 的标识符。
  - 调用过 TXROLLBACK 的分支中，TRANSACTION-STATE 是 TX-ROLLBACK-ONLY，在链式 RPC 的下一次 CALL 中也一样，在开始该事务的客户端中也一样。如果是别的分支使事务只能回滚，没有页面说明本分支中的值，TXINFORM 使运行停止（`UTP033`）。
- **不计时限**：TRANSACTION-TIMEOUT 和阻塞时限都不会使什么结束。`status = "TPETIME"` 可以让客户端得到阻塞超时。

使运行停止的情况：

- **开始之前**：`program` 不在运行的程序之中，或就是运行开始的那个程序；`[mq]` 与运行自身不属于的组的 `program` 同时存在；有这样的 `program`，而运行的任何程序中有 `EXEC SQL`、`EXEC CICS`、`EXEC DLI` 或通信模块，因为它的进程需要自己的一份；有 `EXEC SQL` 的运行中带 `in-transaction` 的请求；`mcf-applications` 中不在运行的程序之中或就是运行开始的那个程序的服务程序，有参数的 MHP 服务程序（`UTP008`），有 `EXEC SQL` 的运行中有事务属性的 MHP，以及用字面量 `CALL` 一个不执行（CBLDCADT、CBLDCDMB、CBLDCIST、CBLDCJUP、CBLDCPRF、CBLDCRAP、CBLDCRTS、CBLDCUTO、CBLDCXAT、TPACALL、TPGETRPLY、TPCANCEL、TPADVERTISE、TPUNADVERTISE、TPCONNECT、TPDISCON、TPSEND、TPRECV）的程序。数据为 EBCDIC 的运行单元也是，因为这些码按 ASCII 读取。运行的任何程序中有 `CHAIN` 时也被拒绝，即使执行不到它：`not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`。没有 `[opentp1]` 时会执行它（[CHAIN](../calls.md#chain-语句)）。
- **在调用处**，因为请求码到那时才知道：被拒绝的请求码（CBLDCRPC 的 POLLANYR、DISCARDF、DISCARDS、GETERDES、CLTSEND、GETCLADR、GETGWADR、GETSVPRI、SETSVPRI、GETWATCH、SETWATCH、SVRETRY；CBLDCADM 的 COMMAND、STATUS；CBLDCTRN 的 RMSELECT；CBLDCDAM 的 HOLD、RLES；CBLDCTAM 的 GST、INFO）、异步 RPC（C = 2）、带域的服务组（加 256）、超过 1 MB 的输入或应答、`services` 不回答的服务、无应答的 CALL 不会返回的 `status`（PCBL0114，(9)），以及用标识符调用上述程序。
- **在调用处**，程序违反页面的规则而页面没有给出状态码时。这些是[手册没有定论的点](../../unspecified-behaviour.md#已登记的点)，在每个级别都拒绝：之前没有成功的 CBLDCRPC('OPEN    ') 的调用（`UTP001`，PCBL0124）、CBLDCRPC('CLOSE   ') 之后的任何调用，不论请求码（`UTP002`，PCBL0115）、`atomic-update = false` 时的 CBLDCTRN（`UTP003`，PCBL0139）、参数个数不同（`UTP004`），以及比页面的数据名短的参数（`UTP005`，PCBL0027）。
- **在 TP1/NET/TCP/IP 上的 CBLDCMCF 调用处**，页面为程序规定了规则而没有给出违规状态码的情况，在每个级别都拒绝：`OPEN`、`MAINLOOP` 和 `CLOSE` 的调用顺序（`UTP030`、PCBL0077、PCBL0081、PCBL0082），`CLOSE` 和 `COMMIT` 的数据名 C 以及 `TEMPGET` 和 `TEMPPUT` 的数据名 M7（`UTP031`、PCBL0077、PCBL0078、PCBL0096、PCBL0097），以及在 MHP 的服务程序中的 `UTP006`、`UTP007` 和 `UTP008`（PCBL0031）。
- **在 XATMI 或 TX 的调用处**，页面禁止或没有定论的情况，除 `UTP032` 和 `UTP034` 外，在每个级别都拒绝：
  - `UTP024`：在一个进程中既用 CBLDCTRN 又用 TX，两者不能并用（PROG0197）。这指 TX 的全部九个调用，包括 TXCLOSE 和 TXINFORM。
  - `UTP025`：事务中或 MHP 中的 TXOPEN（PCBL0163）。早期构建对 MHP 中事务外的 TXOPEN（例如主程序中 CBLDCRPC('OPEN    ') 之后）返回 `TX-OK`。请从 MHP 中去掉 TXOPEN：它的事务用 CBLDCMCF 结束。
  - `UTP026`：LEN 为 0 的 X_OCTET 记录，送往 `accepts = []` 的服务时除外（PCBL0168、PCBL0174）。
  - `UTP027`：在 CBLDCRPC 调用的服务程序中的 TPSVCSTART 或 TPRETURN（PCBL0215）。
  - `UTP028`：在服务程序所调用的程序中的 TPRETURN，以及 TPRETURN 之后除结束服务程序以外的任何处理，如 REWRITE 或 DISPLAY（PCBL0174、PROG0192）。
  - `UTP029`：指定 TPNOCHANGE，而应答是别的类型，并且没有数据或带 TPFAIL（PCBL0168）。
  - `UTP032`：MHP 中事务外的 TXBEGIN，即在它的主程序中，或没有事务属性时。表 4-2 允许它（PCBL0163），而它的页面和手引禁止它（PCBL0180、PROG0195）。`--unspecified UTP032=unguaranteed` 会像在 SPP 中一样执行它以及其事务中的 TX 调用，并给出警告。早期构建不加说明地执行它。在 MHP 中，其他 TX 调用现在返回 `TX-PROTOCOL-ERROR`（-5），TPCALL 返回 TPEPROTO；TXINFORM 以前返回 0 或 1。
  - `UTP033`：别的分支或客户端使事务只能回滚后，在分支中的 TXINFORM（PCBL0183、PCBL0185）。早期构建在那里返回 1，TRANSACTION-STATE 为 TX-ACTIVE（0）；如果回滚的分支是由本分支自己调用的，则为 TX-ROLLBACK-ONLY（2）。请改在开始该事务的客户端中调用 TXINFORM，在那里得到 TX-ROLLBACK-ONLY。
  - `UTP034`：在由 MHP 的服务程序调用的 SPP，或由这样的 SPP 调用的 SPP 的服务程序中，CBLDCTRN 的 `BEGIN` 或 `U-ROLL`、TXBEGIN 或 TXROLLBACK。手引禁止在 MHP 调用的 SPP 中使用它（PROG0059、PROG0112），而各调用的页面允许在所有 SPP 中使用（PCBL0139、PCBL0145、PCBL0180、PCBL0185）；在该 SPP 再调用的 SPP 中是否禁止，没有页面说明。在 MHP 的主程序于 CBLDCMCF('MAINLOOP') 之前或之后调用的 SPP 中，这些调用照常执行（PROG0112）。请从 MHP 调用的服务中去掉这些调用：在应答中返回错误，由 MHP 调用 CBLDCMCF('ROLLBACK')。不改程序时，`--unspecified UTP034=unguaranteed` 会像在所有 SPP 中一样执行这些调用，并给出警告。早期构建不加说明地执行它们。
- **在 XATMI 或 TX 的调用处**，描述没有说明或运行做不到的：`xatmi-services` 中没有的服务；`records` 中没有的 X_COMMON 记录，限于送往 `["ALL"]` 的服务时和 TPRETURN 中；超过 500000 字节（PROG0190）；事务中或指定 TPNOTIME 时的 `status = "TPETIME"`（PCBL0168）；以及没有 TXOPEN 的 TX，而 `atomic-update` 没有给出，或是在 `atomic-update = false` 的组的服务程序中（PROG0196）；有 `xatmi-services` 而没有 `trn-expiration-time` 时的 TXINFORM（PROG0190）。`requests` 中的 XATMI 服务在读描述时拒绝，作为尚未支持。
- **在服务程序中或针对服务程序**，PCBL0030（SPP）或 PCBL0031（MHP）禁止或没有说明的情况，也在每个级别都拒绝：
  - `UTP006`：结束运行单元的语句，如 STOP RUN。
  - `UTP007`：CBLDCRPC 的 OPEN 或 CLOSE、CBLDCADM 的 COMPLETE 或 CBLDCRSV 的 MAINLOOP。
  - `UTP008`，在运行开始之前：参数不是其页面的四个，或 XATMI 的服务程序有参数（PCBL0176）。
  - `UTP009`：使用超出长度的输入、超出客户端长度的应答区，或在无应答的 RPC 中使用应答或其长度。
  - `UTP010`：在设置之前使用应答区，也包括作为应答的一部分。
  - `UTP011`：它开始而没有结束的事务，或事务中的 CBLDCRSV('MAINLOOP')（PCBL0129）。
- **在 CBLDCDAM 或 CBLDCTAM 的调用处**，其页面没有定论的情况，即 `UTP012` 至 `UTP023` 各点。`UTP015` 是只按一种读法才计入 `dam_update_block` 的块，`dam-update-block` 大到各种读法都不超过时不会出现。只有哈希表的顺序 `UTP018` 可以接受：`--unspecified UTP018=unguaranteed` 取键的顺序。
- **在 CBLDCDAM 或 CBLDCTAM 的调用处**，描述没有说明的内容：`dam`、`tam`、`atomic-update`，或 STAT 所需的 `physical-name`；以及用 TAM 表的名称调用 DAM（PROG0158）。
- **在调用处**，描述没有给出 `atomic-update` 时的 CBLDCTRN（PCBL0139）。
- **在调用处**，运行无法确切做到的：有 `EXEC SQL` 的运行中用 CBLDCTRN 或 TX 结束事务，其数据库会是事务的资源管理器；描述中没有 `requests` 时的 CBLDCRSV('MAINLOOP')；超过 222 字节的消息日志文本，因为 OpenTP1 在 Linux 上接受 444 字节，在其他 OS 上接受 222 字节（PCBL0073）；对于 MCF，事务中的 `CBLDCMCF('MAINLOOP')`，使用 `'RTRY'` 或 `'NRTN'` 的 `ROLLBACK`，SPP 服务程序的事务中调用 `SEND`；MHP 服务函数中的 CBLDCTRN 被拒绝（`UTP007`，PROG0112 of 3000-3-D51-A0）。
- **在第一次改动处**：有 `EXEC SQL` 的运行中，对可恢复的 DAM 文件（带 'U' 的 REWT、WRIT）或 TAM 表（MFY、MFYS、STR、ERS、ERSR 及其长记录形式）的改动，因为它的事务怎样结束都无法执行。一次调用是否改动了什么，到那时才知道，运行之前不知道。运行在此之前所做的都保留：`EXEC SQL` 已提交的行、输出、文件，以及 `recoverable = false` 的 DAM 文件的块。这样的运行中可以读取、取消，也可以使用这类 DAM 文件。

编译后的程序执行 `[opentp1]` 的单进程部分：描述中没有 `requests`、RPC 或 XATMI 的服务程序、MCF 或 `[[opentp1.dam]]`/`[[opentp1.tam]]` 文件时（CBLDCRPC 的 OPEN、CLOSE 以及对描述回答的服务的 CALL，CBLDCADM 的 COMPLETE，CBLDCTRN，CBLDCLCK，CBLDCLOG 的 PRINT，CBLDCJNL 的 UJPUT，无需主机文件或 MCF 表的 CBLDCDAM、CBLDCTAM 和 CBLDCMCF 调用，描述回答的 TPCALL，以及 TX 的所有调用），输出、消息、位置和退出状态与 `cobaltite run` 相同。超出这一范围的描述在编译后的程序开始前整体拒绝，消息为 `not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed`。翻译成 Java 的程序在开始之前拒绝 `[opentp1]`，作为尚未支持。方言 HITACHI 的程序按 `HITACHI-run.toml` 的规则执行，但 `run.program-names` 和 `run.by-value` 仍没有值，所以这些调用仍要用其他方言的规则运行，例如 `--dialect MF`。

下面是手册对整个接口所说的内容，供其余部分的实现使用：

手册（日文，itpfdoc.hitachi.co.jp；页面 ID 是 HTML 页面的文件名）：

- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編，3000-3-D55-A0，2024 年 4 月（PCBL….HTM）。
- OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編，3000-3-D70-50，2024 年 4 月（TCPI….HTM），前者把消息调用的格式指向这里。

调用的形式：

- **用 `CALL`。**"OpenTP1のライブラリにある関数に対応したCOBOL-UAP作成用プログラムをCALL文で呼び出します"（PCBL0027）。
- **程序。**CBLDCADM、CBLDCADT、CBLDCDAM、CBLDCDMB、CBLDCIST、CBLDCJNL、CBLDCJUP、CBLDCLCK、CBLDCLOG、CBLDCMCF、CBLDCPRF、CBLDCRAP、CBLDCRPC、CBLDCRSV、CBLDCRTS、CBLDCTAM、CBLDCTRN、CBLDCUTO（PCBL0032 至 PCBL0147）和 CBLDCXAT（PCBL0190）。
- **请求码。**第一个参数的第一个项，`PIC X(8)`，说明请求什么，如 `'CALL    '` 或 `'BEGIN   '`（PCBL0114、PCBL0139）。
- **状态码。**下一个项，`PIC X(5)`，得到五位数字："COBOL言語のステータスコードは5けたの数字列で，USING句で指定する最初の一意名に含まれます"（PCBL0027）。`00000` 表示成功，是每个请求码的表的第一行，如"00000 正常に終了しました。"（PCBL0114；另见 PCBL0139、PCBL0043、PCBL0083）。
- **例外。**CBLDCDAM 的请求码是 `'DCDAMSVC'`，功能（如 `'READ'`）在第二个参数里（PCBL0043）；CBLDCDMB 的是 `'DCDAMINT'`，功能（如 `'OPEN'`、`'BSEK'`）同样在其后（PCBL0049、PCBL0055）。TAM 的码是四个字符，其后是状态码（PCBL0134）。

状态码，每页有自己的列表：

| 服务 | 码 | 页面 |
| --- | --- | --- |
| RPC | 003nn：00301 值错误，00302 未 `OPEN`，00307 未按时应答，… | PCBL0114、PCBL0124 |
| 事务 | 009nn | PCBL0139、PCBL0140 |
| 锁 | 004nn | PCBL0069 |
| 消息日志 | 019nn | PCBL0073 |
| 用户日志 | 011nn | PCBL0063 |
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn、72nnn | PCBL0083、TCPI0073 |

服务和程序：

- **RPC。**`CBLDCRPC('CALL    ')` 传递服务组、服务名、输入及其长度、应答区及其长度。数据名 C 是形态：0 同步，2 异步，1 无应答，4 链式，不作为事务时加 32（PCBL0114）。
- **服务程序。**它以 `PROCEDURE DIVISION USING` 的四个项得到输入、输入长度、应答和应答长度，并设置应答及其长度。它没有状态码："ステータスコードはありません。OpenTP1でもステータスコードを参照しません。"（PCBL0030）。
- **服务名。**"サービス名は，サービスプログラムのプログラムIDに対応させます"，在用户服务定义中指定（PCBL0030、PCBL0011）。在描述中由服务的 `program` 说明。
- **主程序。**SUP 调用 `CBLDCRPC('OPEN    ')`、`CBLDCADM('COMPLETE')` 和 `CBLDCRPC('CLOSE   ')`。SPP 调用 `OPEN`、`CBLDCRSV('MAINLOOP')` 和 `CLOSE`。MHP 还调用 `CBLDCMCF('OPEN    ')`、`('MAINLOOP')` 和 `('CLOSE   ')`。它们以 `STOP RUN` 结束，而不是 `EXIT PROGRAM`（PCBL0029）。
- **服务程序不能调用的。**`OPEN`、`COMPLETE`、`MAINLOOP`、`CLOSE` 以及 `CBLDCMCF('RECEIVE ')`（PCBL0030）。
- **消息。**`SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC` 和 `RESEND` 的格式在协议手册里："形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください"（PCBL0088）。TCP/IP 的是 TCPI0068 至 TCPI0086。
- **XATMI 和 TX。**X/Open 的 COBOL 调用：`TPCALL` 等使用 TPSVCDEF、TPTYPE 和 TPSTATUS（PCBL0163、PCBL0168），TX 调用使用 TX-RETURN-STATUS，其值为 TX-OK 0、TX-ROLLBACK -2 等（PCBL0179）。
- **DML。**MCF 也可以通过带 OpenTP1 子句的通信节（`FOR … STORAGE`、`JOURNAL`、`PROGRAM`、`COMMAND`、`MAP NAME`、`SYNCHRONOUS MODE` 等）和语句 `RECEIVE`、`SEND`、`DISABLE`、`COMMIT`、`ROLLBACK [WITH STOPPING]` 使用，仅限 TP1/Server Base（PCBL0149）。说它不是标准的通信模块是我们的推断，因为 PCBL0149 没有把两者比较：ANSI X3.23-1985 的 CD 项（XIV-2 至 XIV-4，Communication Description Entry，格式 1 至 3）没有这些子句，该模块也没有 `COMMIT` 和 `ROLLBACK`。

## 另一个运行打开着的文件（Micro Focus）

GnuCOBOL、IBM 和 ISO 1985 的相对文件和索引文件见[另一个运行打开着的相对文件或索引文件](../other-results.md#另一个运行打开着的相对文件或索引文件)。

Micro Focus 的程序打开另一个运行正打开着的文件时，`OPEN` 得到文件状态 9/065，或者运行在那里结束。规则见[两个运行使用同一个 Micro Focus 相对文件或索引文件](../../dialects/compatibility/execution.md#两个运行使用同一个-micro-focus-相对文件或索引文件)。状态 9/065 是字符 `9` 加一个值为 65 的字节，即 `X"3941"`。

顺序文件的哪些程序受影响。“共享”指文件带 `LOCK MODE IS MANUAL` 或 `AUTOMATIC`，或者没有任何子句而程序使用 `AUTOLOCK`、`FILESHARE` 或 `RM"ANSI"`。`SELECT` 或 `OPEN` 中的 `SHARING WITH ALL OTHER` 也共享记录顺序文件，但要写入时，文件还必须带上述两种 `LOCK MODE` 子句之一；`SHARING WITH READ ONLY` 只允许读取的运行同时打开。**两个运行打开同一个顺序文件，没有共享，并且其中一个要写入时，不能同时进行**：什么都没有设置的程序也是如此。

| 本运行 | 另一个运行 | 结果 |
| --- | --- | --- |
| `EXTEND`，共享，例如共用的日志 | `EXTEND` 或 `INPUT`，共享 | 双方都是 00 |
| `I-O`，共享，不是 `LINE SEQUENTIAL` | `OUTPUT` 以外的任何方式，共享 | 双方都是 00，并对记录加锁：对另一个运行已锁定的记录执行 `READ`、`REWRITE` 或 `DELETE`，得到 9/068 |
| 相对文件或索引文件，`I-O`，共享 | `I-O` 或 `INPUT`，共享 | 双方都是 00，并对记录加锁：与顺序文件一样得到 9/068 |
| `I-O`、`EXTEND` 或 `OUTPUT`，不共享 | 任何 | 后打开的得到 9/065 |
| `INPUT`，不共享 | `INPUT` | 双方都是 00 |
| `INPUT`，不共享 | `I-O`、`EXTEND` 或 `OUTPUT` | 后打开的得到 9/065 |
| `LOCK MODE IS EXCLUSIVE`、`OPEN ... WITH LOCK`，或 `MS` 下的 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING` | 任何 | 后打开的得到 9/065 |

`LOCK MODE` 和 `RM` 对 `LINE SEQUENTIAL` 文件不起作用：只有 `AUTOLOCK` 和 `FILESHARE` 能让它共享，`I-O` 也可以，因为它的记录从不锁定。不带 `"ANSI"` 的指令 `RM` 会把所有顺序文件变成行顺序文件，写了 `ORGANIZATION SEQUENTIAL` 的也一样。`OPEN ... WITH LOCK` 对这些文件同样有效。

得到 9/068（即 `X"3944"`）时什么都不写入，下一个 `READ` 仍读到同一条记录。什么会锁定记录、什么会释放锁，与[一个运行两次打开的文件](#一个运行两次打开的文件micro-focus)相同，只是这里 `READ` 可以等待：使用 `WITH WAIT`，或使用 `RETRYLOCK`（`RM` 也会设置它）时，另一个运行释放记录后它才继续。**互相等待的两个运行永远不会结束**：请让每个程序按同样的次序读取记录，或者去掉等待的设置，检查 9/068。这对以 `LOCK MODE IS MANUAL` 或 `AUTOMATIC`（或 `AUTOLOCK`、`FILESHARE`、`MS`、`RM`）共享的 `I-O` 记录顺序文件、相对文件和索引文件都适用。

如果某个运行在这种文件的 `READ` 或 `REWRITE` 中途被停住，例如被 Ctrl+Z 或调试器停住，其他打开着该文件的运行会一直等待，没有时限。让它继续或结束它，其他运行就会继续。

记录锁在数据旁边的文件 `<name>.cobaltite-records` 中。对相对文件和索引文件，它还保存以 `I-O` 打开该文件的各运行的修改：一个文件头，以及每条 `WRITE`、`REWRITE` 和 `DELETE` 一个条目，使读取方完整地看到每次修改，并且多个运行同时打开时不会丢失修改。有修改时其文件头以 `cobrec2` 开头。任何运行打开着该文件时都不改动数据文件；最后能写入的运行在 `CLOSE` 时把修改写入数据文件并删除这个旁文件。被终止的运行会在那里保留修改：末尾不完整的条目会被截去，下一个运行读取它们；其他方言的程序或不能应用这些修改的程序在 `OPEN` 时被拒绝，消息含 `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them`。如果数据文件的长度和校验和与写入修改时不同，`OPEN` 被拒绝，消息含 `does not have the length and checksum`。如果磁盘已满使 `CLOSE` 不能写入数据文件，修改留在旁文件中，由下一个运行写入。只读取的运行从不写数据文件：如果它最后关闭文件，修改留在旁文件中，数据文件保持原样，直到下一个以 `I-O` 打开该文件的运行关闭它。如果因为磁盘已满，或该名称已被其他东西占用，而不能使用它：

- 使用 `I-O` 时，该运行独占文件，并给出警告：`warning: no other run can have the file F (data) open until it is closed: no locks for records can be had at ...`。如果另一个运行打开着该文件，`OPEN` 被拒绝，消息中有 `and no locks for records can be had at`。
- 使用 `INPUT` 和 `EXTEND`，以及对 `LINE SEQUENTIAL` 文件使用 `I-O` 时，该运行与其他运行一起继续，并给出警告：`warning: the file F (data) is open without the locks between runs`。这时 `READ` 可能给出另一个运行正在写入的记录的一部分，或旧的记录。
- 如果消息中有 `is of a later version of Cobaltite and can have changes which are not in the file yet`（任何文件、任何方言都可能出现），请用那个版本打开文件。不要删除 `<name>.cobaltite-records`，否则其中的修改会丢失。
- 如果消息中有 `cannot be read, and it can have changes which are not in the file yet`（任何文件、任何方言都可能出现），说明运行程序的用户无权读取 `<name>.cobaltite-records`。没有它，程序会读到旧记录，所以任何 `OPEN` 都不打开该文件。请给该用户读写它的权限，或以创建它的用户运行程序。不要删除它。
- 运行独占的相对文件或索引文件不需要记录锁，所以即使该名称被其他东西占用，也照常打开。那个文件既不会被修改，也不会被删除。Micro Focus 的程序会警告：`warning: ...data.cobaltite-records, beside the file F (data), ` 和 `is not a file of changes of Cobaltite, and stays as it is`。给它换个名称，警告就不再出现。

另一个运行以 `LOCK MODE IS MANUAL` 或 `AUTOMATIC`（或 `AUTOLOCK`、`FILESHARE`、`MS`、`RM`）用 `I-O` 打开着的相对文件或索引文件，也能与它一起打开，并对记录加锁。两个运行对记录的描述不同时，后打开的以退出码 3 结束，消息以 `not supported: OPEN I-O of the file F (data), which another run has open, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed` 开头。[带有键记录](../indexed-files.md)的索引文件则对键不同的运行给出 39。以 `I-O` 打开的文件在另一个运行旁边只有 `SHARING` 而没有 `LOCK MODE` 子句时，是点 `UFI033`：默认拒绝，`unguaranteed` 使它不锁定任何记录。运行留下的旁文件如果描述记录的方式不同，会被拒绝，消息含 `describes the records in another way, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed`。另一个运行以 `I-O` 打开着顺序文件，而 `SORT` 通过 `USING` 读取它时，仍以退出码 3 结束，消息为 `not supported: OPEN I-O of the file F (data), which another run has open: with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it open`。

应当怎样设置：

- **多个运行都要添加记录的共用日志**。让它共享，并用 `EXTEND` 打开：在它的 `SELECT` 中写 `LOCK MODE IS AUTOMATIC`，如第一个例子；对 `LINE SEQUENTIAL` 文件，则用 `AUTOLOCK` 编译程序。打开该文件的每个程序都要这样做。每条记录都完整写入，几个运行的记录会混在一起，没有确定的次序。
- **每个运行写入时都要独占的文件**。每个运行都用 `WITH LOCK` 打开，状态是 9/065 时重试，如第二个例子。无论是记录顺序文件还是行顺序文件，无论用 `RM`、`RM"ANSI"` 还是都不用，这样都是安全的。只是不要写 `SHARING` 子句，因为它优先于 `WITH LOCK`。100 次尝试很快就会用完：如果另一个运行占用文件的时间更长，请按时间而不是按次数结束循环。
- **必须在另一个运行添加记录时读取的程序**。像共用日志那样在两个程序中都让文件共享，分别用 `INPUT` 和 `EXTEND` 打开。到达文件末尾后，关闭再打开文件才能读到新的记录。
- **可以等写入方结束的读取程序**。用 `WITH LOCK` 打开，以同样的方法重试。
- **几个运行都用 `REWRITE` 修改的记录顺序文件、相对文件或索引文件**。在每个程序的 `SELECT` 中写 `LOCK MODE IS AUTOMATIC`，用 `I-O` 打开，并在 `REWRITE` 之前用 `WITH WAIT` 读取每条记录，如第三个例子。`READ` 锁定记录，`REWRITE` 释放它。使用 `LOCK MODE IS MANUAL` 时，不带 `WITH LOCK` 或 `WITH WAIT` 的 `READ` 什么都不锁定，另一个运行就可能在 `REWRITE` 之前修改该记录，而它的修改会丢失。几个运行以 `I-O` 打开着的相对文件或索引文件由最后一个运行在 `CLOSE` 时写入。

`OPTIONAL` 让第一个运行创建文件（状态 05）；用 `RM` 或 `RM"ANSI"` 时，没有它 `OPEN EXTEND` 会被拒绝。级别 19（`MF:LEVEL-19`）以下，同时用 `RM` 或 `RM"ANSI"` 和 `FILE STATUS` 的程序在运行前就被拒绝。

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN EXTEND LOG-FILE
           WRITE LOG-RECORD
           IF LOG-STATUS NOT = "00"
               DISPLAY "app.log was not written"
           END-IF
```

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
       01 TRIES PIC 9(3).
      *> PROCEDURE DIVISION 中：
           PERFORM WITH TEST AFTER VARYING TRIES FROM 1 BY 1
               UNTIL LOG-STATUS NOT = X"3941" OR TRIES = 100
               OPEN EXTEND LOG-FILE WITH LOCK
           END-PERFORM
           IF LOG-STATUS = X"3941"
               DISPLAY "app.log is in use"
```

```cobol
       SELECT COUNTER-FILE ASSIGN TO "counter.dat"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS COUNTER-STATUS.
      *> ...
       01 COUNTER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN I-O COUNTER-FILE
           READ COUNTER-FILE WITH WAIT
           IF COUNTER-STATUS = "00"
               ADD 1 TO COUNTER
               REWRITE COUNTER-RECORD
           END-IF
           CLOSE COUNTER-FILE
```

## 一个运行两次打开的文件（Micro Focus）

一个运行可以通过两个 `SELECT` 打开同一个文件，它们可以在一个程序中，也可以在两个程序中。第二个 `OPEN` 能否成功，由与锁有关的子句和指令决定。如果成功，其中一个文件锁定的记录会让另一个文件得到文件状态 9/068：字符 `9` 加一个值为 68 的字节，即 `X"3944"`。规则见 [Micro Focus 的记录锁](../../dialects/compatibility/execution.md#micro-focus-的记录锁)。

程序怎样运行，取决于为它的文件设置了什么。两个文件都必须允许对方，所以两边都要设置；`OUTPUT`，以及相对文件或索引文件的 `EXTEND`，始终独占文件。以 `EXTEND` 打开的顺序文件不锁定任何记录，`LINE SEQUENTIAL` 文件也不锁定，对后者只有 `AUTOLOCK` 和 `FILESHARE` 有效：

| 设置 | 第二个 `OPEN` | 锁定的记录 |
| --- | --- | --- |
| 什么都不设置 | 9/065，双方都是 `INPUT` 时除外 | 无 |
| `LOCK MODE IS EXCLUSIVE`，或 `MS` 下的 [`LOCKING IS EXCLUSIVE` 或 `NO LOCKING`](../directive-results.md#ms-下的-locking-is-exclusive) | 9/065，`INPUT` 也一样 | 无 |
| `AUTOLOCK` 或 `FILESHARE` | 00 | 以 `I-O` 打开的文件最后读取的一条，直到该文件的下一条语句 |
| `LOCK MODE IS AUTOMATIC` | 00 | 相同。带 `LOCK ON MULTIPLE RECORDS` 时为读取过的所有记录，直到 `UNLOCK`、`COMMIT`、`ROLLBACK` 或 `CLOSE` |
| `LOCK MODE IS MANUAL` | 00 | 只有用 `WITH LOCK` 或 `WITH KEPT LOCK` 读取的记录 |
| `WRITELOCK`，`FILESHARE` 也会设定它 | 与没有它时相同 | 写入的记录也锁定，但只在有 `LOCK ON MULTIPLE RECORDS` 时 |
| `RETRYLOCK`，`RM` 也会设定它 | 与没有它时相同 | 相同；其后的 `READ` 会等待已锁定的记录，这会结束运行，见下文 |

另一个文件遇到已锁定的记录时，`READ`、`REWRITE` 和 `DELETE` 的状态为 9/068，不写入任何内容。没有 `FILE STATUS` 的程序以 `failed with the status 9/068` 结束。**只判断 `AT END` 的 `READ NEXT` 循环永远不会结束**：9/068 不是文件结尾，下一个 `READ NEXT` 又到达同一条记录。

应当怎样设置：

- **只读取的文件**。用 `INPUT` 打开，用 `WITH IGNORE LOCK` 读取：这样也能读取已锁定的记录。它适用于索引文件，以及按顺序读取的相对文件。如果不想改动语句，请用 `NODETECTLOCK` 编译程序：这时每个不锁定记录的 `READ` 都能读取已锁定的记录。
- **要修改记录的文件**。设置 `LOCK MODE IS MANUAL`，用 `WITH LOCK` 读取，并判断 `X"3944"`，如下例。在一个运行之内重试没有用：锁会一直保留到另一个文件执行它的下一条语句。`REWRITE` 会释放记录。
- **要独占文件**。设置 `LOCK MODE IS EXCLUSIVE`，或去掉子句和指令（`NOAUTOLOCK`、`NOFILESHARE`）。这时第二个 `OPEN` 为 9/065，不会有 `READ` 得到 9/068。
- **使用 `RETRYLOCK` 或 `RM` 时**。在它后面加上 `NORETRYLOCK`。如果程序有 `FILE STATUS`，并且有指名该文件的 `USE`，那么在两种情况下不需要这样做，因为它的 `READ` 不会等待：从 3.0（级别 19）起使用 `RM` 时，以及到 2.3 为止使用 `RETRYLOCK` 时。到级别 18 为止，`FILE STATUS` 与 `RM` 一起使用会被拒绝。每条 `READ` 按它之前的最后一个指令执行：[只对部分 `READ` 使用 `RETRYLOCK`](../directives.md#程序中间的指令)。

```cobol
       SELECT CUSTOMERS ASSIGN TO "customers.dat"
           ORGANIZATION INDEXED ACCESS DYNAMIC
           RECORD KEY CUSTOMER-ID
           LOCK MODE IS MANUAL
           FILE STATUS IS CUSTOMER-STATUS.
      *> ...
       01 CUSTOMER-STATUS PIC X(2).
      *> PROCEDURE DIVISION 中：
           READ CUSTOMERS WITH LOCK
           EVALUATE CUSTOMER-STATUS
               WHEN "00"
                   MOVE "paid" TO CUSTOMER-STATE
                   REWRITE CUSTOMER-RECORD
               WHEN X"3944"
                   DISPLAY "the customer is in use"
           END-EVALUATE
```

运行以退出码 3 结束，并显示下列消息之一时：

| 消息 | 怎样处理 |
| --- | --- |
| `so it would wait for ever` | `READ` 带有 `WITH WAIT`：去掉它，改为判断 9/068 |
| `with NORETRYLOCK its status is 9/068` | 设置 `NORETRYLOCK` |
| `as it is not known whether another file of the run unit still has it locked` | 没有手册说明在另一个文件的 `UNLOCK` 之后、在失败的语句之后，或在 `LOCK MODE IS AUTOMATIC` 的文件中使用 `WITH IGNORE LOCK` 之后，锁是否还在。请用 `COMMIT` 或 `CLOSE` 释放锁。或者加上消息中的代码，例如 `--unspecified UFI036=unguaranteed`：这时记录按未锁定处理 |
| `as it is not known whether another run still has it locked` | 两个运行之间的同样情况：没有手册说明在那个运行中同一路径的另一个文件 `UNLOCK` 之后，或在失败的语句之后，锁是否还在。请在那个运行中用 `COMMIT` 或 `CLOSE` 释放锁。或者给被拒绝的运行加上消息中的代码，例如 `--unspecified UFI035=unguaranteed`：这时记录按未锁定处理 |
| `UFI033` | 文件有 `SHARING` 而没有 `LOCK MODE`：加上 `LOCK MODE IS MANUAL` 或 `AUTOMATIC` |
| `no page tells whether its RELATIVE KEY has the number of that record` | 没有手册说明在 `READ NEXT` 得到 9/068 之后，相对文件的 `RELATIVE KEY` 是否为已锁定记录的编号，而该语句使用了这个数据项。这条语句之前的语句都已执行，包括 `READ` 和写入的内容。请先向它存入编号，或者反复读取直到记录解锁。也可以加上 `--unspecified UFI037=unguaranteed`：数据项保持原值 |
| `as its RELATIVE KEY has another number` | 同上，但在 `READ` 处拒绝，因为无法跟踪该数据项之后的使用：其他程序、指针或屏幕语句可能访问它。如果程序此后不使用该数据项，请加上 `--unspecified UFI037=unguaranteed`：它保持原值。或者对只按顺序读取的文件去掉 `RELATIVE KEY` |
| `with locks for each record, which are not done here` | 这种情况下没有记录锁：组织不同的两个文件、Server Express 5.0 或级别 13 之前的版本、带 `USING` 的 `SORT`、同一文件的两个硬链接，或在第一个文件打开期间被另一个程序改动的索引文件。请在第二个 `OPEN` 之前关闭第一个文件 |
| `the two do not describe its records in the same way` | 两个顺序文件：让两者的 `ORGANIZATION`、`RECORDING MODE` 和记录长度相同 |
| `they are gone, as something else removed the file` | 程序还打开着相对文件或索引文件时，`<name>.cobaltite-records` 被删除了：尚未写入数据文件的修改就在其中。程序运行期间不要删除或移动 `<name>.cobaltite-…` 这些文件；如果缺少修改，请恢复数据文件 |
| `which had them, and the file was opened or changed without them since` | `CLOSE` 时的警告，状态为 30：本程序和其他程序还打开着相对文件或索引文件时，`<name>.cobaltite-records` 被删除了，而这些程序的修改就在其中。之后又有别的程序在没有这些修改的情况下使用了数据文件。这些修改不在数据文件里。请重新运行程序；程序运行期间不要删除或移动 `<name>.cobaltite-…` 这些文件 |
| `the system does not tell whether these are two names, hard links, of one file` | 出现在 Windows 上文件没有索引的驱动器，例如某些网络驱动器：两个文件同时打开，并且其中一个可以被修改。请把其中一个文件复制到本地驱动器，让程序使用这个副本 |

**在 `READ NEXT` 之后使用 `RELATIVE KEY` 的循环**会在遇到已锁定的记录时停止，之前写入的内容已经写入。如果第二个订单已锁定，下面的循环已把第一个和第二个订单的行写入报表，并显示了 `0001`。它在第二次执行 `DISPLAY ORDER-NUMBER` 时停止，退出码为 3：

```cobol
       SELECT ORDERS ASSIGN TO "orders.dat"
           ORGANIZATION RELATIVE ACCESS DYNAMIC
           RELATIVE KEY ORDER-NUMBER
           LOCK MODE IS MANUAL
           FILE STATUS IS ORDER-STATUS.
      *> ...
       01 ORDER-NUMBER PIC 9(4).
       01 ORDER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               IF ORDER-STATUS NOT = "10"
                   WRITE REPORT-LINE FROM ORDER-RECORD
                   DISPLAY ORDER-NUMBER
               END-IF
           END-PERFORM
```

请先检查状态，再使用编号。下面的循环写入第一个订单，显示 `0001` 和 `the order is in use`，然后正常结束：

```cobol
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               EVALUATE ORDER-STATUS
                   WHEN "00"
                       WRITE REPORT-LINE FROM ORDER-RECORD
                       DISPLAY ORDER-NUMBER
                   WHEN X"3944"
                       DISPLAY "the order is in use"
                       MOVE "10" TO ORDER-STATUS
               END-EVALUATE
           END-PERFORM
```

## 磁盘已满（Micro Focus）

磁盘已满时，Micro Focus 的程序得到文件状态 9/007：字符 `9` 加上一个值为 7 的字节，即 `X"3907"`。它不是 34，所以检查 `"34"` 的程序发现不了它。`AT END` 和 `INVALID KEY` 也不处理它。没有 `FILE STATUS` 的程序以[退出码 255](../status.md#a-run-time-error-ends-with-255)（Windows 上为 32）结束，消息中有 `failed with the status 9/007`。规则见[磁盘已满的状态](../../dialects/compatibility/execution.md#the-status-of-a-full-disk)。

文件稍后才写入磁盘，因此 `WRITE` 的状态可能是 00，而 `CLOSE` 才是 9/007。所以对程序写入的每个文件，在 `CLOSE` 之后也要检查状态。

要让语句本身就得到这个状态：

- **针对一个文件。** 在它的 `SELECT` 之前写 `$SET WRITETHROUGH`，之后写 `$SET NOWRITETHROUGH`，如下例。
- **针对一个程序的所有文件。** 用指令 `WRITETHROUGH` 编译它。
- **针对一次运行的所有文件。** 在 `extfh.cfg` 的 `[XFH-DEFAULT]` 下设置 `WRITETHRU=ON`。`ON` 和 `OFF` 要用大写。其他任何值，包括 `on`，都会使运行在开始前停止，退出码为 3，消息是 `not supported: the line "WRITETHRU=on" of the file handler configuration file extfh.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)`。这是 Cobaltite 的规则，与 `SEARCHONCREATE` 相同：手册只给出这两个值，没有说明其他值的作用。

**`extfh.cfg` 放在哪里。** 用环境变量 `EXTFH` 指定，或者放在当前文件夹，或放在 `COBDIR` 下的 `etc` 中。如果 `COBDIR` 有多个文件夹，而其中之一有 `etc/extfh.cfg`，请用 `EXTFH` 指定文件。否则运行在开始前停止，退出码为 3，消息例如 `not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/extfh.cfg, but no page tells whether the file handler configuration file is looked for in each of them`。各文件夹中都没有该文件的 `COBDIR` 不会使任何运行停止。`etc/cobconfig`（Windows 上是 `cobopt.cfg`）也是如此，用 `COBCONFIG` 指定；Java 程序不读取该文件。

此后每个 `WRITE`、`REWRITE` 和 `DELETE` 都会等待磁盘。对相对文件或索引文件，每条这样的语句都会写出整个文件，所以逐条写入大文件的程序不要使用它，而应在 `CLOSE` 之后检查状态。

```cobol
      $SET WRITETHROUGH
           SELECT INVOICES ASSIGN TO "invoices.dat"
               FILE STATUS IS INVOICE-STATUS.
      $SET NOWRITETHROUGH
      *> ...
       01 INVOICE-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           WRITE INVOICE
           IF INVOICE-STATUS = X"3907"
               DISPLAY "no room for the invoice"
           END-IF
```

<a id="a-pipe-left-open-whose-command-fails"></a>
## 仍然打开而命令失败的管道（Micro Focus）

名称启动命令的文件（例如 `">cat >report.txt; exit 3"`）在程序结束或被 `CANCEL` 时可能仍然打开。运行结束和 `CANCEL` 像 `CLOSE` 一样关闭它，并检查命令的退出码。

受影响的是没有对这种文件执行 `CLOSE` 就结束或被 `CANCEL`，并且命令以 0 以外的退出码结束的 Micro Focus 程序。运行以退出码 3 结束，而不是程序的退出码，消息是 `not supported: closing the file REPORT-FILE, whose command cat >report.txt; exit 3, which has done its work and does it again when the program is run again, ended with the exit code 3`。命令已经得到了全部记录。下面的例子就这样结束：

```cobol
           OPEN OUTPUT REPORT-FILE
           WRITE REPORT-LINE FROM 'TOTAL'
           STOP RUN.
```

处理办法：

- 如果命令不应失败，请改正命令。
- 如果退出码无关紧要，请加上 `--unspecified UFI020=unguaranteed`。这时运行的退出码是程序的退出码，并有一条关于该命令的警告。

参见 [Micro Focus 的管道](../../dialects/compatibility/execution.md#micro-focus-的管道)。

<a id="converted-file-statuses"></a>
## 转换文件状态（Micro Focus）

Micro Focus 可以把文件状态交给一个模块（例如 `hoststat`），由它改成大型机的状态。Cobaltite 不调用这样的模块。指定了模块的运行会停止，退出码为 3：如果运行开始时就已指定模块，则在第一条语句之前停止。如果由程序自己设定该变量，则在该语句处停止。单独翻译的 Java 程序在被调用时使运行停止。规则见[指令 COBFSTATCONV](../../dialects/compatibility/option-effects.md#cobfstatconv)。

**`extfh.cfg` 中的一行。** 它会使读取该文件的每次运行停止，翻译成 Java 的程序和没有该指令的程序也一样：

```ini
[XFH-DEFAULT]
CONVERTSTATUS=hoststat
```

消息是 `not supported: the line "CONVERTSTATUS=hoststat" of the file handler configuration file extfh.cfg, as what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)`。请删去这一行，或用 `EXTFH` 指定另一个文件。

**环境变量 `COBFSTATCONV`。** 如果运行中有用指令 `COBFSTATCONV` 编译的程序，它会使该运行停止。消息例如 `not supported: the environment variable COBFSTATCONV is hoststat, and PAYROLL was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV`。有两种办法继续：

- 取消该变量，或把它设为空。
- 不用该指令编译程序。如果该指令来自源程序之外，例如 `cobol.dir`，请在源程序的第一行写：

```cobol
      $SET NOCOBFSTATCONV
```

输入描述的 `environment` 中有该变量时，它同样起作用。像下面这样写成 `false`，表示描述没有指定模块。这并不取消计算机自身的变量：只要那个变量有内容，运行仍会停止，所以也要取消它。

```toml
format = 1
other-files = "environment"
environment = { COBFSTATCONV = false }
```

此后程序得到 Micro Focus 的状态，例如文件正在使用时的 9/065。如果程序检查的是大型机的状态，请修改这些地方。

## 从后往前读取文件（Micro Focus）

`READ ... PREVIOUS` 从后往前读取相对文件和索引文件。在文件开头，它执行 `AT END`。如果程序此后用 `READ NEXT` 从前往后读，运行会以退出码 3 结束，消息是 `not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one`，因为没有手册说明它读哪条记录。有两种办法继续：

- 修改程序：在 `READ NEXT` 之前用 `START` 定位文件，如下所示。
- 不修改程序：加上 `--unspecified UFI038=unguaranteed`。这时 `READ NEXT` 读第一条记录。

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   MOVE LOW-VALUES TO CUSTOMER-ID
                   START CUSTOMERS KEY >= CUSTOMER-ID
           END-READ
           READ CUSTOMERS NEXT
```

`READ NEXT` 到达文件末尾之后，`READ PREVIOUS` 的状态为 46。请先使用带 `KEY <=` 的 `START`。参见 [Micro Focus 的 READ PREVIOUS](../../dialects/compatibility/execution.md#micro-focus-的-read-previous)。

<a id="record-areas-of-files-while-open-micro-focus"></a>
## 文件打开期间的记录区（Micro Focus）

使用 `HOSTFD` 时，文件的记录区只在文件打开期间存在（HRCDRHCDIR8S）；EXTERNAL 文件、SORT 文件和 `SAME RECORD AREA` 的文件不受影响。在 `OPEN` 之前或 `CLOSE` 之后使用记录区会以退出码 3 结束运行，消息是 `not supported: FR is used, but the file F is not open (HOSTFD, HRCDRHCDIR8S)`；使用自 `OPEN` 以来没有任何内容填入的字节会以消息 `not supported: FB is used, but nothing has filled it since the file F was opened (HOSTFD, HRCDRHCDIR8S)` 结束运行：没有页面说明 COBRT203 或 COBRT114 一定会出现，也没有说明 `OPEN` 之后记录区里有什么。`READ` 得到的记录比记录区短时，使用记录之后的内容会以消息 `not supported: FB is used, but READ left it undefined, as the record of F was shorter (HOSTFD, HRLHLHPDFB02)` 结束运行，因为 `READ` 的说明称其未定义；`READ INTO` 只移动读到的记录。有两种继续的方法：

- 编译程序时不使用该指令：在源代码第一行写 `$SET NOHOSTFD`。
- 不修改程序：加上 `--unspecified UFI039=unguaranteed --unspecified UFI040=unguaranteed --unspecified UFI041=unguaranteed`。这时这些点都会被接受并给出警告，记录区按没有 `HOSTFD` 一样使用。

```cobol
           MOVE 'XYZ' TO FR
           OPEN OUTPUT F
           DISPLAY '[' FB ']'
           CLOSE F
```

默认没有 `HOSTFD`，这时 `READ` 得到的记录比记录区短，记录之后的内容就是空格，也没有消息提示。`READ` 的说明在这种情况下同样称这些字节未定义（Enterprise Developer 2.1 的 HRLHLHPDFB02），所以程序不应依赖这些空格。

规则见 [HOSTFD 指令](../../dialects/compatibility/option-effects.md#hostfd)。

## 被本运行的另一个文件删除的记录

这适用于所有方言的相对文件，以及 Micro Focus、IBM 和 ISO 1985 的索引文件。一个运行中的两个这种文件以 `I-O` 打开同一路径时：如果另一个文件在 `READ` 之后删除了记录，对该记录进行顺序存取的 `REWRITE` 或 `DELETE` 会以退出码 3 结束运行，消息是 `not supported: REWRITE of the record of the file F which was read last, as another file deleted it meanwhile`。没有手册说明此时的状态。要继续运行，请加上 `--unspecified UFI028=unguaranteed`（23，不作改动）；GnuCOBOL 则加上 `--unspecified UFI030=measured`（00，不作改动）。

<a id="a-point-accepted-for-some-files-only"></a>
## 只对部分文件接受的点

`[[override]]` 只对它自己的文件中的语句接受一个点。`batch/` 的程序调用 `lib/` 的程序时，`lib/` 的语句遇到的点需要给 `lib/` 设置级别，与哪个程序启动运行或打开文件无关。

受影响的是由多个程序组成、而它们的源文件在 `cobaltite.toml` 中级别不同的运行：

- 级别只对第一个程序的文件接受该点：运行在另一个文件的语句处停止，退出码为 3。
- 级别只对该语句所在的文件接受该点：运行继续，并给出警告。
- 涉及的是调用的点（`UCA001`、`UCA002`、`UCA018`、`UCA040`），把二进制数据项超出其 PICTURE 的数字 `MOVE` 到字符或与字符比较（`UAR013`），`CALL` OpenTP1 的 `CBLDCTAM` 时哈希表的顺序（`UTP018`），以及多个程序共用 `EXTERNAL` 文件时的文件的点。`[unspecified]` 或 `--unspecified` 中的级别对所有文件有效，无需改动。

在这个例子中，`batch/MAIN.cbl` 打开 `EXTERNAL` 文件 `CUSTOMERS` 并调用 `lib/EDGES.cbl`，后者有这些语句：

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   DISPLAY 'NONE BEFORE'
           END-READ
           READ CUSTOMERS NEXT
```

只给 `batch/` 设置级别时，运行停止，消息是 `lib/EDGES.cbl:18:12: not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one`，其后的括号中是点 `UFI038`：

```toml
[[override]]
files = "batch/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

要继续运行，请给消息中指出的文件加上级别：

```toml
[[override]]
files = "lib/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

这时 `READ NEXT` 读取第一条记录，并给出警告。对所有文件：`--unspecified UFI038=unguaranteed`。规则见[配置](../../unspecified-behaviour.md#配置)。

## 调用

给定源程序中的程序会被执行。对其他程序的每个条目对应它的一次调用，按文件中的顺序。使用 `repeat = true` 时，它适用于从那时起的所有调用。

`sets` 包含调用方程序的数据项，或外层程序的 `GLOBAL` 数据项。它们必须在调用方 `BY REFERENCE` 传递的内容之中。不在 `sets` 中的内容保持其值。`return-code` 放入 `RETURN-CODE`；没有它时为 0，与不设置它的程序相同。如果 `CALL` 带有指定数据项的 `RETURNING`，则 `returning` 给出该数据项的值，并且没有 `return-code`，因为此时不设置 `RETURN-CODE`。使用 `missing = true` 时程序无法被调用，与 `ON EXCEPTION` 的情形相同。

`[[calls]]` 中的名称按程序的规则区分大小写（[CALL 找到哪个程序](../program-names.md)）：在 UNIX 上从级别 16 起和只写 `MF` 时 `CASE` 为默认值，大小写不同的名称不再有答复；使用 `NOCASE` 或写出相同的大小写即可恢复。

按编号调用的编译器库例程按源程序中的写法写编号，数字用大写：`program = 'X"91"'`。何时需要回答，见[编译器库的例程](../library-routines.md)。

## 消息

对于使用[通信模块](../../execution/communication.md)的程序，给出程序启动前已存在的消息：

```toml
[communication]
configuration = "mcs.toml"            # the queues, terminals and destinations
started-by-queue = ["ORDERS", "EAST"] # only for a CD with INITIAL; or started-by-terminal

[[communication.messages]]
queue = ["ORDERS", "EAST"]            # all names of the queue; or terminal = "T1" for a CD FOR I-O
source = "T1"                         # the terminal which it is from; not known without it
text = "ONE ORDER"
times = 3                             # three of them; one without it

[[communication.messages]]
queue = ["ORDERS", "EAST"]
segments = ["A MESSAGE ", "WITH TWO SEGMENTS"]
ends-group = true
```

这需要 `now`，因为消息带有到达时的日期和时间。发往已禁用的队列或来自已禁用终端的消息，在程序启用它时到达。程序结束后会报告程序未接收的内容，以及发往没有文件或队列的目的地的内容。

- [SQL](sql.md)

## 查找动态 SQL

桌面应用程序在 **Data** 下的 **Execute to find SQL…** 中做同样的事，并在其图中显示表。鼠标指针停在通往这样找到的表的连线上时，会显示输入、找到它所依据的每条语句的文本（未知的部分写作 `…`），以及它是否只是从已知部分找到的。API 中它们是 `DataTransfer` 的 `inputs`、`texts` 和 `partial`。在命令行上，`cobaltite sql --input a.toml --input b.toml PROG.cbl` 为每个描述执行一次程序，并打印程序拼出的语句及其表：

```
PROGRAM PROG
  PROG.cbl:21:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM CUST2023
          with a.toml
      DELETE FROM CUST2024
          with b.toml
  PROG.cbl:28:5: PREPARE S1 FROM :TXT
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes CUST2023, with a.toml
      CLEAR writes CUST2024, with b.toml
```

前一组表总是成立。后一组只是这些输入所导致的结果：其他输入可能导致其他 SQL，所以未知的部分仍标为未知。程序显示的内容不会列出。程序写的文件会被写出，并供下一个输入使用。

如果某个描述缺少内容，程序就在那里以错误结束。到那时为止找到的内容仍会打印，退出状态为 3。这往往正是编写描述的方法：错误会说明下一步需要什么。使用 `--all` 时，还会按执行顺序打印每个 SQL 语句，以及其宿主变量的值。

描述中没有的参数对 `cobaltite sql` 也存在，就像它对整个参数写了 `rest = "unknown"` 一样。文本部分来自这种字节的动态语句，在打印时每个未知的部分写作 `…`，其表由其余部分找出，例如 `CLEAR writes CUST2023, from part of the text, with a.toml`。其余部分不做任何猜测：语句做什么是未知的，因此它放入 SQLCA 或宿主变量中的内容也是未知的，使用这些内容（如 WHENEVER 所做的那样）会结束程序。这种语句的游标不能打开，也不能被描述。全部来自这种字节的语句是未知的 SQL。

在 Pro*COBOL 的 PL/SQL 块（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）中，`EXECUTE IMMEDIATE` 的表也属于程序本身表明的表，只要其文本是以下之一：字面量；宿主变量，带有程序可能放进去的文本，与 `EXEC SQL EXECUTE IMMEDIATE :TXT` 相同；或者块中的一个变量，它只在声明中或用 `:=` 得到字面量，且别处不出现，例如在 `INTO` 之后或作为实参。其他文本，例如用 `||` 拼成的，是未知的 SQL。

这样的块会解析其结构（PL/SQL Language Reference 23，第 13 章）。解析 PL/SQL 只为此用途：它不会被执行，其错误也不会报告。

- 解析的有：声明（带值的变量和常量、游标、过程和函数，以及原样保留的 TYPE、SUBTYPE 和 PRAGMA）、语句（`:=`、IF、CASE、LOOP、WHILE 和 FOR、EXIT 和 CONTINUE、嵌套块、调用、OPEN、FETCH 和 CLOSE、带 INTO、USING 和 RETURNING 的 `EXECUTE IMMEDIATE`、RETURN、RAISE、GOTO、NULL、标签以及 SQL 语句）和异常处理程序。
- 表达式不解析：只知道其中的宿主变量、括号以及括号里的查询。

块对其宿主变量的作用：

- 块只读取的宿主变量，例如在条件中或查询的 WHERE 中，在块之后保持不变。
- 块可能改变的宿主变量，例如 `:=` 或 `INTO` 的目标、实参（过程可以改变它）、USING 的绑定或游标变量，在块之后是未知的，直到程序再往里放别的东西；存储过程的任何宿主变量也是如此。

结构无法理解的块按以前的方式处理：只知道其中的 SQL 语句和宿主变量，每个宿主变量都可能被改变。这样的块例如：条件中有 CASE 表达式、某条语句不属于上述任何一种且含有其中的关键字，或者某条不在此列表中且自身包含语句的 PL/SQL 语句。

对于 Pro*COBOL（`--sql oracle`），其后用 `@` 指名数据库链接的表或过程，例如 `SCOTT.EMP@REMOTE.EXAMPLE.COM`，显示为 `SCOTT.EMP through the database link REMOTE.EXAMPLE.COM`。对于其他数据库，`@` 是名字的一部分。
对 Pro*COBOL，`AT` 和数据库名写在答案所对应的语句前面：`AT REMOTE DELETE FROM T1` 需要 `statement = "AT REMOTE DELETE ..."`，因为 `DELETE ...` 的答案是给默认数据库的。用 `AT :DB-NAME` 时写成 `"AT :DB-NAME DELETE ..."`，再用 `with = { DB-NAME = "ORACLE1" }` 区分不同的数据库。游标的 `OPEN` 带有其 `DECLARE` 的 `AT`；`PREPARE`、`EXECUTE` 和 `DESCRIBE` 带有其语句的 `DECLARE STATEMENT` 的 `AT`。`COMMIT` 和 `ROLLBACK` 只关闭同一数据库上的游标。表显示为 `EMP at the database REMOTE`。

对 Pro*COBOL，这在一个仿照实际做法写的批处理程序上试过：固定格式，有 ORACA 和 WHENEVER，方法 1、2、3 的语句用 STRING 由操作员输入拼成（测试 `pro_cobol_dynamic_sql_of_a_batch_program`）；也在 Guide 中这些方法的示例程序上试过（G 9-7 至 9-17），它们都有 `EXEC ORACLE OPTION (ORACA=YES)`。示例程序的结果相同；描述中给出 Oracle 的错误时，它们像测试中的程序一样显示 ORACA 中的文本、文件和行号。

## ASSIGN

对于 Micro Focus，`ASSIGN` 子句可以不只写一个文件名。

### 多个名称

有多个名称时，只有第一个有效（HRLHLHPDF209）。其余的既不打开也不创建，也不必声明。不需要任何设置。如果程序应当使用另一个，就把它写在第一位。

```cobol
           SELECT CUST ASSIGN TO "cust.dat" "backup.dat".
```

文件是 `cust.dat`。

### 限定名称与 ASSIGN"EXTERNAL"

`FNAME OF PATHS` 这样的名称是一个数据项，其中存放文件名。使用指令 `ASSIGN"EXTERNAL"` 时，子句中的名称改为给操作系统的名称，没有手册说明限定词在那里的作用。

- 受影响的程序：使用 `ASSIGN"EXTERNAL"`（写在 `$SET`、`cobaltite.toml` 或 `cobol.dir` 中），并且 `ASSIGN` 中的名称带 `OF` 或 `IN`。
- 执行任何内容之前显示的消息：

  ```
  not supported: a file assigned to FNAME OF PATHS with ASSIGN"EXTERNAL", which makes the name one for the operating system … (UFI026 unspecified.files.assign-qualified-external, unknown: … no level accepts it)
  ```

- 处理方法：没有设置可以让它通过，所以要在程序中写明是哪一种。
- 如果名称是数据项：在程序之前写 `ASSIGN"DYNAMIC"`，即默认值；或者在子句中写 `DYNAMIC`，例如 `ASSIGN TO DYNAMIC FNAME OF PATHS`。两者都优先于 `cobaltite.toml` 和 `cobol.dir` 中的指令。文件就是该数据项中的名称，这里是 `list.prt`。

  ```cobol
        $SET ASSIGN"DYNAMIC"
         IDENTIFICATION DIVISION.
        * …
             SELECT LISTING ASSIGN TO PRINTER FNAME OF PATHS.
        * …
         WORKING-STORAGE SECTION.
         01  PATHS.
             05  FNAME           PIC X(20) VALUE "list.prt".
  ```

- 如果名称是给操作系统的：写一个不带限定词的单词。使用 `ASSIGN"EXTERNAL"` 时，文件是 `PRTLIST`。

  ```cobol
             SELECT LISTING ASSIGN TO PRINTER PRTLIST.
  ```

- 运行方法如下。如果版本的存储规则未知，例如 `MF:SX-4.0-SP2`，`run` 还需要 `--rules MF`，或者在 `cobaltite.toml` 的 `[source]` 下写 `rules = ["MF"]`。

  ```
  cobaltite run --dialect MF PROG.cbl
  ```

<a id="a-device-before-the-name"></a>
### 名称之前的设备

名称之前的 `DISK`、`DISK FILE`、`KEYBOARD` 和 `DISPLAY` 被忽略（HRLHLHPDF209）：文件就是该名称的文件，不是键盘或屏幕，其组织由其他子句决定。不需要任何设置。

```cobol
           SELECT CUST ASSIGN TO DISK "cust.dat".
```

在较早的版本中，手册对 `KEYBOARD` 和 `DISPLAY` 的说法不一致：一处说文件是行顺序文件，另一处说忽略该词。

- 受影响的程序：针对 Object COBOL 4.1 或 Server Express 2.0 到 5.1（`MF:OC-4.1`、`MF:SX-2.0` 到 `MF:SX-5.0`、`MF:LEVEL-10`、`MF:LEVEL-11`），并且使用带名称的 `KEYBOARD` 或 `DISPLAY`。Visual COBOL 和 Enterprise Developer 不受影响。
- 执行任何内容之前显示的消息：

  ```
  not supported: ASSIGN TO KEYBOARD or DISPLAY with the name of a file for CUST, which the language reference of this version ignores … and its chapter on devices makes line sequential … (UFI029 unspecified.files.assign-console-with-name, unknown: …)
  ```

- `run` 还需要一个规则文件，这里是 `unix.toml`。这些版本的存储规则未知，所以采用该方言的规则。它还要写明平台，因为程序写出的行在 UNIX 上以 x"0A" 结束，在 Windows 上以 x"0D0A" 结束（BKFHFHORGSS005）；Windows 写 `platform = "windows"`。平台还会使程序名从级别 16 起和只写 `MF` 时默认采用 `CASE`（[程序名](../program-names.md#the-default-on-unix)）。

  ```toml
  format = 1
  name = "unix"
  extends = ["MF"]
  platform = "unix"
  ```

- 如果文件由行组成，每行以换行符结束，这样写：

  ```cobol
             SELECT CUST ASSIGN TO KEYBOARD "cust.dat"
                 ORGANIZATION LINE SEQUENTIAL.
  ```

  然后运行：

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml PROG.cbl
  ```

- 如果文件由没有换行符的定长记录组成：去掉该词，例如 `ASSIGN TO "cust.dat"`。
- 如果不想修改源程序，而文件由行组成，可以这样设置。它会给出警告，因为没有手册保证这一点。在 `cobaltite.toml` 中：

  ```toml
  [source]
  dialect = "MF:SX-4.0-SP2"
  rules = ["unix.toml"]

  [unspecified]
  rules = { UFI029 = "unguaranteed" }
  ```

  然后运行项目：

  ```
  cobaltite run --project . PROG.cbl
  ```

  或者在命令行中：

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml --unspecified UFI029=unguaranteed PROG.cbl
  ```

### 程序没有声明的单词

在 `SELECT CUST ASSIGN TO OUT-FILE` 中，单词 `OUT-FILE` 不是文件名。即使程序没有声明，它也是一个数据项，程序要在 `OPEN` 之前把文件名传送给它（HRLHLHPDF209、BKFHFHNAMES005）。如果程序从不这样做，文件就没有名称，而此时会怎样，各版本的手册说法不一。

- 受影响的程序：`ASSIGN TO` 之后是不带引号的单词，程序没有声明它，其他地方也没有它。使用 `ASSIGN"EXTERNAL"` 或在单词前写了 `EXTERNAL` 的程序不受影响；单词就是该 `SELECT` 自己的名称时也不受影响，例如 `SELECT CUST ASSIGN TO CUST` 打开 `CUST`（HRCDRHCDIR1E）。
- 2.3 Update 1、2.3 Update 2 和 6.0 打开以该单词为名的文件。如果程序针对其中之一，指定版本即可，不必修改程序。这时 `check` 和 `lint` 给出警告 `PRT004`，因为该程序在其他版本中的行为不同。

  ```
  cobaltite run --dialect MF:VC-2.3-U2 PROG.cbl
  ```

  或者在 `cobaltite.toml` 中：

  ```toml
  [source]
  dialect = "MF:VC-2.3-U2"
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  对于 6.0，`run` 还要求给出存储规则，因为该版本的存储规则未知。使用该方言的规则时写 `--rules MF`，或在 `[source]` 下写 `rules = ["MF"]`：

  ```
  cobaltite run --dialect MF:VC-6.0 --rules MF PROG.cbl
  ```

- 在其他所有版本中，以及只写 `MF` 时，执行任何内容之前显示的消息是：

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else, so that it never gets the name of a file: if OUT-FILE is the name, write the literal "OUT-FILE" in place of the word, else declare OUT-FILE and move the name to it before OPEN … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- 在 Micro Focus 9.0（`--dialect MF:VC-9.0`）中，消息是另一条：编译器为该单词生成 `PIC X(255)` 的数据项，程序必须在 `OPEN` 之前给它赋值；消息给出字面量、声明的数据项和 `EXTERNAL` 这三种办法。下文的办法在 9.0 和其他版本相同。

  ```
  cobaltite run --dialect MF:VC-9.0 PROG.cbl
  ```

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal "OUT-FILE" in place of the word, declare OUT-FILE and move the name to it before OPEN, or write EXTERNAL before OUT-FILE (HRLHLHPDF209) … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- 如果该单词就是文件名：把同一名称写成文字。它在所有版本中都有效，文件也相同，这里是 `OUT-FILE`。只替换这个单词：它前面的 `PRINTER` 要保留，例如 `ASSIGN TO PRINTER "OUT-FILE"`，否则文件的字节会不同。

  ```cobol
             SELECT CUST ASSIGN TO "OUT-FILE".
  ```

- 如果应当由程序选择文件：声明该数据项，并在 `OPEN` 之前把名称传送给它。

  ```cobol
             SELECT CUST ASSIGN TO OUT-FILE.
        * …
         WORKING-STORAGE SECTION.
         01  OUT-FILE            PIC X(255).
        * …
             MOVE "OUT-FILE" TO OUT-FILE
             OPEN OUTPUT CUST
  ```

- 如果不想修改源程序，可以这样设置。它打开以该单词为名的文件，并给出警告，因为没有手册保证这一点。在 `cobaltite.toml` 中：

  ```toml
  [source]
  dialect = "mf"

  [unspecified]
  rules = { UFI027 = "unguaranteed" }
  ```

  并运行该项目：

  ```
  cobaltite run --project . PROG.cbl
  ```

  或者在命令行中：

  ```
  cobaltite run --dialect MF --unspecified UFI027=unguaranteed PROG.cbl
  ```

- 在单词前写 `EXTERNAL` 也会被接受，但可能打开另一个文件：名称转为大写，并且从 Net Express 3.0 和 Server Express 1.0 起，只有最后一个连字符之后的部分有效（HRLHLHPDF209）。在 COBOL 3.2、Object COBOL 4.1 和级别 10 中，带连字符的单词如果没有环境变量给出其文件，就在 `OPEN` 时被拒绝，因为它们的手册没有说明是哪个文件。`ASSIGN"EXTERNAL"`（HRCDRHCDIR1D）对其后的每个 `SELECT` 都这样处理，包括使用已声明数据项的 `SELECT`，这时不再使用数据项的值。

  | 子句（从 Net Express 3.0 和 Server Express 1.0 起） | 文件 |
  | --- | --- |
  | `ASSIGN TO "OUT-FILE"` | `OUT-FILE` |
  | `ASSIGN TO EXTERNAL OUT-FILE` | `FILE` |
  | `ASSIGN TO "listing"` | `listing` |
  | `ASSIGN TO EXTERNAL listing` | `LISTING` |

### 级别 10 以前未声明数据项的大小

编译器为没有声明的单词生成的数据项是 `PIC X(255)`，在 COBOL 3.2 和 Object COBOL 4.1 中是 `PIC X(65)`。更长的名称会被截断。对于级别 1 到 9，没有手册说明其大小。

- 受影响的程序：使用 `--dialect MF:LEVEL-1` 到 `MF:LEVEL-9`，并且 `ASSIGN` 中有没有声明的单词，包括 `DYNAMIC` 之后的单词。
- 执行任何内容之前显示的消息：

  ```
  not supported: a file assigned to OUT-FILE, which the program does not declare, in a level before 10, as no page tells the size of the item which the compiler then makes, to which a longer name is cut: declare OUT-FILE … (UFI032 unspecified.files.assigned-item-size, unknown: …)
  ```

- 改写方法：像上面的例子那样，用所需的大小声明该数据项。
- 如果不想修改源程序，可以这样设置。它按 `PIC X(65)` 处理，并给出警告。`run` 还需要存储规则，因为这些级别的存储规则未知；这里使用该方言的规则 `MF`。在 `cobaltite.toml` 中：

  ```toml
  [source]
  dialect = "MF:LEVEL-9"
  rules = ["MF"]

  [unspecified]
  rules = { UFI032 = "unguaranteed" }
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  或者在命令行中：

  ```
  cobaltite run --dialect MF:LEVEL-9 --rules MF --unspecified UFI032=unguaranteed PROG.cbl
  ```

### 还没有名称的数据项

程序必须在 `OPEN` 之前把文件名放入 `ASSIGN` 的数据项（BKFHFHNAMES005）。否则名称只有空格，而没有手册说明此时 `OPEN` 会怎样。

- 受影响的程序：打开文件时，`ASSIGN` 的数据项从未赋值或只有空格，无论是否设置了环境变量 `COBDATA`。`FILE STATUS` 不改变这一点：程序不会得到 37 之类的状态，因此不能继续执行。
- 在 `OPEN` 处显示并结束运行的消息：

  ```
  not supported: opening CUST, as its name is only spaces, and it is not known what the compiler does then
  ```

- 改写方法：在每个可能最先执行的 `OPEN` 之前，把名称移到该数据项。没有设置可以接受没有名称的文件。

  ```cobol
             SELECT CUST ASSIGN TO CUST-NAME
                 FILE STATUS IS CUST-STATUS.
        * …
         WORKING-STORAGE SECTION.
         01  CUST-NAME           PIC X(40).
         01  CUST-STATUS         PIC XX.
        * …
             MOVE "cust.dat" TO CUST-NAME
             OPEN OUTPUT CUST
  ```

- 运行方法。设置了 `COBDATA` 时，`run` 需要知道平台，因为平台决定其中的文件夹如何分隔（HRENRHENVV01）：这里使用[名称之前的设备](#a-device-before-the-name)中的规则文件 `unix.toml`。

  ```
  cobaltite run --dialect MF --rules unix.toml PROG.cbl
  ```

## Micro Focus 的指令

不读 Micro Focus IDE 的项目文件（`.cblproj`、`.mfproj`），也不读其项目属性中的设置，例如其中的 `DIALECT`。这类设置所表达的内容，写成 Micro Focus 的指令：每条指令是 `$SET` 之后的文本，写在 `cobaltite.toml` 或命令行中。它们只用于方言 `mf`。

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives "DIALECT(OSVS) USE(proj)" PROG.cbl
```

值中有空格时，引号的写法取决于 shell：见[命令行上的引号](#quotation-marks-on-the-command-line)。

找不到副本时怎么办，以及 `FOLDCOPYNAME` 和 `COPYEXT` 写在哪里，见 [copybooks](../copybooks.md)。

`DIRECTIVES"file"`、`DIR"file"` 和 `USE"file"` 在其所在之处读入一个指令文件。文件先在项目文件夹中找（命令行时为当前文件夹），再到环境变量 `COBDIR` 的文件夹中找；名字没有扩展名时先试 `.dir`。不知道文件夹时，例如没有外部指令而把分析作为库调用时，它们会被拒绝（HRCDRHCDIR74、HRCDRHCDIR2R；cobaltite-rules 中的测试 `micro_focus_rest_of_the_list`）。

指令按 Micro Focus 手册（Visual COBOL 8.0 的 GUID-BC811861）的顺序生效，后面的覆盖前面的：

1. `cobol.dir`：先在当前文件夹中找，再到 `COBDIR` 下的 `etc` 中找，或[按版本](../directives.md#cobol-dir-and-cobopt-by-version)在 `COBDIR` 本身中找；给出 `NOCOBOLDIR` 时不读。
2. 从 9.0 起，当前文件夹及其上级文件夹中的 `directives.mf`，按源程序的名称（[directives.mf](../directives.md#directives-mf)）。
3. `$COBDIR/etc/cobopt` 中的 `-C` 选项，然后是环境变量 `COBOPT` 中的，或它指定的文件中的。手册注明这两项仅适用于 UNIX，所以只在规则的 `platform` 为 `"unix"` 时读取，与运行 Cobaltite 的机器无关；没有 `platform` 时，两者中任何一个存在都是错误。
4. `cobaltite.toml` 的指令和命令行的指令。
5. 源程序中的 `$SET`。

**`COBDIR` 含有多个文件夹时**（用 `:` 或 `;` 分隔）：如果其中之一有会起作用的 `cobol.dir`、`cobopt` 或 `USE` 的文件，命令被拒绝，消息给出该文件，因为没有页面说明是否在每个文件夹里查找。怎么办：[含有多个文件夹的 COBDIR](../directives.md#含有多个文件夹的-cobdir)。

**指令文件的读取方式。** `cobol.dir`、`$COBDIR/etc/cobopt` 以及 `USE` 和 `DIRECTIVES` 的文件按源程序的编码（`--encoding`）读取，例如 Shift_JIS 或 EUC-JP。详见 [evidence.md](../../evidence/micro-focus.md#mf-directive-files)。

- 不属于该编码字符的字节是错误，错误信息给出文件名；绝不读成 U+FFFD。
- 单引号中的文件名（如 `USE'name'`）被拒绝：查过的页面都把参数放在双引号或括号中（HRCDRHCDIR0X），没有一个接受单引号。
- 其他用单引号括起的参数（如 `OOCTRL'-W'`）也被拒绝：在 `$SET`、指令文件以及 `cob` 的 `-C` 文本内部都一样；括住整个 `-C` 文本的引号可以接受。`cobopt` 或 `COBOPT` 中的 `-C name=value` 按 `name(value)` 读取，与 `cob` 的映射相同（Server Express 4.0 SP2 cycomp 的 6.5.1）。详情：[evidence.md](../../evidence/micro-focus.md#mf-directive-quotes)。
- 所选级别的手册中没有的 `cobol.dir` 指令，在 2.3 Update 1 之前的 Enterprise Developer 2.1 到 2.3（`MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`，以及 16 和 17 级）和 Server Express 4.0 SP2（`MF:SX-4.0-SP2`）被跳过并给出提示 `PRT002`：这些编译器跳过它继续编译（HHBUCHCOMP09；cycobc 的 10.2.6.2.1）。在其他级别被拒绝；从 2.3 Update 1 起（`MF:VC-2.3-U1`、`MF:VC-2.3-U2`、`MF:LEVEL-18`）编译器会终止编译（ED23U1、VC23U2 以及 3.0 至 11.0 的 HHBUCHCOMP09）。错误的值以及 `cobol.dir` 所指定文件中的指令在所有级别都被拒绝。
- 测试：`files_in_the_encoding_of_the_sources`、`names_of_files_in_single_quotes_hrcdrhcdir0x`、`equals_in_options_of_cob_cycomp` 和 `directives_of_cobol_dir_itself_hhbuchcomp09`（`directives.rs`），`rejected_directive_of_cobol_dir_hhbuchcomp09` 和 `parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`），`rejected_directive_of_cobol_dir_hhbuchcomp09`（cobaltite-semantics），`cobol_dir_by_the_encoding_hhbuchcomp09`（cobaltite-project）。

**`$` 的位置。** Micro Focus 的 `$SET`、`$IF`、`$ELSE`、`$END` 或 `$DISPLAY` 行，在固定格式和可变格式中 `$` 位于第 7 列，在自由格式中位于第 1 列。方言为 `mf` 时，`$` 在其他位置的这类行被拒绝：含有它的程序不执行，分析时给出警告。详见 [evidence.md](../../evidence/micro-focus.md#mf-dollar-column)。

- 第 7 列：“the $ character must be in column 7”（Visual COBOL 11.0 的 HHBUCHCOMP08）；“a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source”（Conditional Compilation，Enterprise Developer 2.1 的 HRLHLHCOMP0J，Visual COBOL 11.0 的 dWJcfTu5q8~Ds0KaT3rEyw）。可变格式的各区与固定格式相同（Visual COBOL 12.0 的 OBGYGeKWSP4ZyaeXvNcpBQ）。
- 自由格式中为第 1 列，即指示区，`$` 在那里表示“special line (for example, directive, conditional compilation)”（Free Format，Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。
- 拒绝：`$` 在第 8 列或更右，包括制表符之后（`SOURCETABSTOP"8"` 时为第 9 列），以及自由格式中缩进的 `$`，无论在源程序还是副本中。没有任何页面说明编译器如何处理这样的行。
- 接受：第 7 列的 `$` 之前，第 1 到 6 列有序号。
- GnuCOBOL（`gc`）与 cobc 3.2 一样（实测），在固定格式和可变格式中也接受更靠右的 `$`；不指定方言时同样这样读。
- 自由格式中缩进的行不是指令，这与 Koopa 的测试一致，`EXEC SQL` 块中 PL/SQL 的 `$` 行也是这样。在这类块之外，所有方言都拒绝它，绝不会不声不响地丢弃：cobc 3.2 把它当作指令（实测），而 Micro Focus 没有页面说明其编译器如何处理。
- 列的规则只有一条，即 cobaltite-rules 的 `cobsql::dollar_column`，读取器、解析前查找 `PREPROCESS(cobsql)` 的步骤和语义分析都用它。测试 `mf_dollar_column`（cobaltite-parser）。
- 解析前的查找按源码编码（`--encoding` 或项目的编码）读取指令行。不是该编码字符的字节，以及被固定格式第 72 列切成两半的字符，被拒绝并指出行和列，不会读成 U+FFFD（HHBUCHCOMP08；测试 `cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08`，cobaltite-rules）。

<a id="quotation-marks-on-the-command-line"></a>
### 命令行上的引号

**值中没有空格的指令用括号来写：这种写法在所有 shell 中都相同。** 括号与引号意思相同（HRCDRHCDIR0X），但括号中的值不能有空格（HHBUCHCOMP08）。

```
cobaltite check --dialect MF --directives "FOLDCOPYNAME(LOWER)" PROG.cbl
```

值中有空格时必须用引号，而各个 shell 传递引号的方式不同。

bash、sh，以及 PowerShell 7.3 或更高版本：

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

`cmd.exe` 和批处理文件：

```
cobaltite check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

Windows PowerShell 5.1：在 `cobaltite` 之后紧接着写 `--%`，该行其余部分就会原样传递，其中 `$dir` 这样的变量不会被替换：

```
cobaltite --% check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

- 在 `cmd.exe` 和 Windows PowerShell 5.1 中使用 bash 的写法时，引号会丢失：消息中出现 `PROTOTYPEREQUIRED` 就是这种情况。
- `cobaltite.toml` 中的 `directives`、`cobol.dir` 和 `$SET` 不经过 shell。如果处理这些程序的人使用不同的 shell，请用其中之一。
- 已在 sh、bash、`cmd.exe`、Windows PowerShell 5.1 和 PowerShell 7.6 中试过。没有试过：zsh，以及 PowerShell 7.0 到 7.2。

### 级别：LANGLEVEL、MFLEVEL 和 MF

`LANGLEVEL"n"`，也写作 `MFLEVEL"n"` 或 `MF"n"`，使 Micro Focus COBOL 与级别 `n` 兼容（HRCDRHCDIR4E）。旧产品的程序把后来才保留的词用作数据名时，请设置它。2.1 之前该指令只叫 `MFLEVEL` 或 `MF`。

- `n` 是从 1 到该版本级别的数：`MF` 为 24，`MF:VC-2.3` 为 18。其他值被拒绝。
- 它选择到该级别为止的保留字。`"7"` 设置 `DBCS"2"`；更高的级别设置 `DBCS"3"` 和 `DBSPACE`。到 `"7"` 为止，默认是 `NODBSPACE`。
- 在版本级别 10 和 11（`MF:OC-4.1`、`MF:SX-2.2`），`"11"` 被拒绝，因为它需要 `EARLY-RELEASE`（cyadir），而后者不受支持。`MF:NE-3.0` 和 `MF:NE-3.1` 也拒绝它，因为没有找到其指令手册。
- 它必须位于第一行代码之前。更靠后的 `$SET` 中有它时被拒绝，不带级别的 `$SET MF`、`$SET NOMF`、`$SET NOMFLEVEL` 和 `$SET NOLANGLEVEL` 也一样。
- 低于 `"15"` 时，以及有 `NOMF`（`DIALECT"ENTCOBOL"` 等主机方言会设置它）时，`INITIALIZE` 保持指针和对象引用不变。如果要把它们设为 `NULL`，从 `MF:VC-2.1` 起请加上 `INITPTR`（GUID-71314EC2）；更早的产品没有这个指令。
- 请写出数字：不带级别的 `MF` 位于另一个级别、`DBCS` 或 `DBSPACE` 之后时被拒绝，因为没有页面说明它设置什么。只有 `MF:OC-4.1`、`MF:SX-2.0` 和 `MF:SX-2.2` 接受它，作为 `MF"10"`（cyadir）。
- 到 `"10"` 为止，数据名被截为 30 个字符，但 `MF:SX-2.2` 等级别 11 的产品除外。Cobaltite 不截断，所以拒绝含有更长数据名的程序，并且不执行任何内容：

```cobol
      $SET LANGLEVEL"10"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME-FOR-THE-INVOICE-2 PIC X(5) VALUE "SMITH".
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-NAME-FOR-THE-INVOICE-2
           STOP RUN.
```

```
cobaltite run --dialect MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, of which only so many count with MF, MFLEVEL or LANGLEVEL "10" and below (HRCDRHCDIR4E)
```

请在各处缩短该名称。如果程序不需要级别 10 的词，也可以改用 `LANGLEVEL"11"` 或更高：删去会覆盖项目设置的 `$SET` 行，并在 `cobaltite.toml` 中写：

```toml
[source]
dialect = "mf"
directives = ['LANGLEVEL"11"']
```

使用级别 10 及以下的产品（如 `MF:OC-4.1` 和 `MF:COBOL-3.2`）时，无论是否给出级别，超过 30 个字符的名称都被拒绝，因为那里一个词最多 30 个字符。上面的程序去掉 `$SET` 行后（`--rules MF` 给出存储规则，这些产品的存储规则未知）：

```
cobaltite run --dialect MF:OC-4.1 --rules MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, the most a word has in the books of the products up to level 10 (lrclan of Object COBOL 4.1)
```

请缩短该名称，或者选择现在编译该程序的产品：`MF:SX-2.2` 接受 31 个字符。

如果手册没有说明 `INITIALIZE` 是否把指针或对象引用设为 `NULL`，则拒绝它：`MF:LEVEL-13` 和 `MF:LEVEL-14`（其手册不一致），以及级别 11 及以下的产品中的对象引用（`UDI072`，其手册没有提到）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE POINTER.
       01 A PIC X.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF A
           INITIALIZE P
           STOP RUN.
```

```
cobaltite run --dialect MF:LEVEL-14 --rules MF PROG.cbl
```

```
not supported: INITIALIZE of P, which is or has a pointer or an object reference, as the books of level 14 do not agree on whether it sets it (lhpdf90b, HRLHLHPDF90B) (UDI071 unspecified.directives.initialize-pointers-level-14, unknown: …)
```

如果程序需要的正是 `NULL`，请写 `SET P TO NULL`。也可以接受该点并得到警告：`UDI071` 此时设为 `NULL`，`UDI072` 则保持对象引用不变（[手册没有确定的行为](../../unspecified-behaviour.md#已登记的点)）：

```
cobaltite run --dialect MF:LEVEL-14 --rules MF --unspecified UDI071=unguaranteed PROG.cbl
```
