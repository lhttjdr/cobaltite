# 描述程序的输入

本文是英文版 [`docs/input.md`](../input.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

为 `cobaltite run` 描述程序输入的文件（`ACCEPT`、文件、参数、日期、不存在的程序），以及 `EXEC SQL` 如何执行：Pro*COBOL 的规则、真实的 Oracle 数据库、PL/SQL 解释器、OpenESQL、查找动态 SQL 和 Micro Focus 的指令。

相关：[precompilers](precompilers.md) · [cics](cics.md) · [dli](dli.md) · [communication](communication.md) · [文档目录](README.md#文档目录)

`cobaltite run --input case.toml PROG.cbl` 按一个文件的描述执行程序：`ACCEPT` 得到什么、文件在哪里、程序以什么参数被调用、日期和时间、各开关的初始状态，以及不存在的程序会做什么。

![程序从外部得到的内容](../input-model.svg)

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

键 `format` 是格式的版本，与[规则文件](semantic-rules.md)中的相同。任何未知的键都是错误。程序结束后，会报告文件中有但未被用到的内容，因为那可能是写错了。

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

程序写的文件会被写出。除屏幕外，`DISPLAY` 不受描述影响。

## 源程序的编码

`--encoding Shift_JIS`（或项目的 `encoding`，或 `COBALTITE_ENCODING`）给出读取源程序和副本文件所用的编码，默认是 UTF-8。

- 未知的编码被拒绝，绝不当作 UTF-8 读取：`--encoding` 报 "Unknown encoding"，`COBALTITE_ENCODING` 报 "Unknown encoding in COBALTITE_ENCODING"，都在读取任何文件之前（退出码 2）。
- 在语言服务器中，不属于任何项目的文件和没有 `cobaltite.toml` 的项目因这样的 `COBALTITE_ENCODING` 拒绝其文件，只报告一次；有 `cobaltite.toml` 的项目则报告它，代替编码不同的警告（[自有编码的副本文件](#copybook-encodings)）。
- 字母数字字面量的字节就是它在源程序中的字节，在 VALUE、MOVE 和比较中也是如此；`DISPLAY` 和文件按原样输出数据项的字节，不做转换。
- N 和 G 字面量以及 Micro Focus 的 `PIC N` 不受此影响。
- Pro*COBOL 宿主变量的文本则使用 NLS_LANG 的字符集，见 [Pro*COBOL 的 SQLCA 与回答](#procobol-的-sqlca-与回答)。
- Micro Focus 的 `SOURCE-ENCODING` 和 `RUNTIME-ENCODING` 见 [compatibility.md](compatibility.md)。

对于方言 MF、IBM 和 GC，以及凡是 Pro\*COBOL 读取源程序的地方，固定格式和可变格式的列按源程序编码的字节计数，UTF-8 也一样。因此半角片假名在 Shift_JIS 中占一列，在 EUC 中占两列，Shift_JIS 的 § 占两列，UTF-8 的 é 占两列、あ 占三列（[evidence.md](evidence.md#euc-halfwidth-kana-columns)、[evidence.md](evidence.md#utf8-source-columns)）：

- Micro Focus：FLAGEUC 的消息 1092，Shift_JIS 的半角片假名在 EUC 中扩展为两个字节，使源代码移位（Visual COBOL 8.0，HRCDRHCDIRCH）；可变格式的一行有“250 single-byte or 125 double-byte characters”（HRLHLHINTR01U999）。
- IBM：列是“a byte position within a print line or within a reference format line”（Enterprise COBOL 6.4 Language Reference，SC27-8713-03，术语表，第 809 页）。
- GnuCOBOL：cobc 3.2 按字节计数，实测了 `-std=default`、`mf`、`ibm`、`cobol85`、`cobol2002`、`cobol2014`、`rm`、`mvs`、`bs2000`、`xopen`、`ibm-strict`、`mf-strict` 和 `rm-strict`，可变格式（`-fformat=variable`）也一样。
- Pro\*COBOL：按字节，这是用户于 2026-12-22 的决定（见 [COMP5 与 FORMAT](#comp5-与-format)）。
- `COPY` 的副本文件和 `EXEC SQL INCLUDE` 的成员与程序本身一样计数。可变格式也一样，它的第 1 到 6 列和第 7 列与固定格式一样是序号和指示符。
- UTF-8（自 2026-12-22 起）：MF、IBM 和 GC 也按它的字节计数，而不是按字符，也不是按 Koopa 的宽度（[evidence.md](evidence.md#utf8-source-columns)）：
  - Micro Focus，依据是间接的（◐）：没有页面给出 UTF-8 源程序中固定格式列的单位。它对 Unicode 源程序行唯一的度量是自由格式的“256 bytes of source when represented in UTF8 encoding”（Visual COBOL 12.0，`qEqyn_rdUHZxTI1S~ofKyA`；3.0 起的 `HRLHLHINTR01U008`），术语表把列定义为存放一个 USAGE DISPLAY 字符所需的存储（`UlZubuEfG3a7MzmmzMWEYg`）。
  - IBM：COBOL for Linux on x86 1.2 按区域设置（locale）的代码页编译，其中包括 UTF-8（SC28-3118-01，第 201 和 205 页），列是“a byte position”（SC28-3117-01，第 648 页）。Enterprise COBOL for z/OS 只读取 EBCDIC 源程序（SC27-8714-03，第 353 页）。
  - GnuCOBOL：cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，固定格式和可变格式都按 UTF-8 的字节计数（实测）。
  - Pro\*COBOL 从 11.1 起仍然拒绝 UTF-8 中任何非 ASCII 的字符，这样的行只给出它的消息（测试 `pro_cobol_utf8_non_ascii_still_refused_once`）。
  - 测试：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs），`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol），`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）。
- 制表符按这些字节计到它的制表位，所以制表符前一个两字节的字符占到制表位为止的两列（[evidence.md](evidence.md#mf-tab-stops-in-bytes)）：
  - Micro Focus，依据间接证据（◐）：`SOURCETABSTOP` 把制表符填充到“下一个指定的制表位”（HRCDRHCDIRCE），制表符在划分区域之前展开（GUID-66D06BD6），而列是字节（HRCDRHCDIRCH）。
  - IBM：没有页面说明制表符如何读；项目的制表符长度和制表位按它的列计，即字节。
  - GnuCOBOL：cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，把制表符停在按 UTF-8 和 Shift_JIS 字节计的 8 的倍数处（实测）。
  - 测试：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs），`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- 其他方言（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）在任何编码下都保持 Koopa 的列：半角字符一列，全角字符两列。没有找到这些方言的手册对此有说明。
- 格式化程序（`cobaltite format`）按同样的列计数（docs/formatter.md，编码与宽度）。语言服务器不需要读取器的列：它拿到的位置在行内按字符计数（测试 `definitions_after_euc_half_width_katakana_are_at_the_name` 和 `definitions_after_utf8_characters_are_at_the_name`，apps/cobaltite-lsp/tests/server.rs）。
- 测试：`fixed_format_columns_count_bytes_of_the_encoding`、`byte_columns_in_copybooks_includes_and_variable_format` 和 `pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs），`source_columns_count_bytes_of_the_encoding`（crates/cobaltite-cobol），`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

固定格式或可变格式的一行中，有文本不知道属于哪个区时，程序不执行；只读取程序的命令改为给出警告（[evidence.md](evidence.md#characters-across-the-end-of-an-area)）：

- 空格和制表符以外的字符跨过一个区的末尾：固定格式中第 6、7 或 72 列之后，可变格式中第 6、7 或 250 列之后（注释行中为第 6 或 7 列之后），TANDEM 中第 1 列之后。固定格式的 Pro\*COBOL 块中的行改用 Pro\*COBOL 的规则（[块中的区边界](#procobol-block-area-ends)）。测试 `characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`variable_format_ends_at_column_250`。
  - 列按字节计数时（MF、IBM 和 GC，以及 Pro\*COBOL），没有找到说明编译器把这样被分开的字符归入哪个区的页面。Micro Focus 从 Object COBOL 4.1 查到 Visual COBOL 12.0，只说明程序员要保证 DBCS 代码的两半不被分开（HRLHLHDBCS01S015；Server Express 4.0 SP2，`lhdbcs01.htm`），以及 B 区按字节到第 72 列为止（COBCH0570，`qfg1742953180060`）；Enterprise COBOL 不允许 DBCS 的字、字面量和注释延续到下一行（SC27-8713-03，第 12、48、58 和 117 页）；对 GC，cobc 3.2 在 `-std=default`、`mf` 和 `ibm` 下，第 6 或 7 列之后拒绝这样的行（“invalid indicator”），第 72 列之后保留该字符的前几个字节，这些字节不是字符：在字面量之外是未定义的字，在续写的字面量中被编译进去（实测，EUC-JP 和 Shift_JIS 与 UTF-8 相同）。
  - 在 MF、IBM 和 GC 中，这样被分开的 UTF-8 字符同样被拒绝（测试 `utf8_characters_across_an_area_are_refused`）。Micro Focus 对被分开的 UTF-8 字节序列没有规定；IBM COBOL for Linux on x86 不允许含多字节字符的字和字面量延续到下一行（SC28-3117-01，第 12 和 48 页）；cobc 3.2 在第 6 或 7 列之后报“invalid indicator”，在第 72 列（可变格式中为第 250 列）之后保留该字符的前几个字节，它们不再构成字符（实测）。Cobaltite 不执行这样的字节。
  - 其他情况（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）下，这种字符的列数是 Cobaltite 自己的约定，全角字符两列，这些方言的手册没有给出。拒绝依据的是这个约定，而不是上面的页面。
  - 不拒绝：注释行（第 7 列为 `*` 或 `/`）中第 72 列的末尾，因为其文本全是注释；Micro Focus 第 1 列为 `*` 或控制字符的整行注释（GUID-66D06BD6）；跨过第 72 列的全角空格（U+3000），它两边都是空白，前提是那里没有未结束的字面量：该行没有留下未闭合的字面量，也不是续行。字面量一直取到第 72 列，所以字面量中跨过该列的空格会被拒绝。调试行（`D`）在 WITH DEBUGGING MODE 下是程序文本，照常检查。
  - 在 FIXED 的 EXEC SQL 块中，Pro\*COBOL 用自己的消息拒绝这样的字符（[COMP5 与 FORMAT](#comp5-与-format)），只给出这一条消息（测试 `pro_cobol_refuses_a_character_across_an_area_once`）。
- 列按字节计数时，第 72 列末尾之前（可变格式中为第 250 列；注释行中为第 7 列）出现字节数未知的字符：表示不是该编码字符的字节的 U+FFFD（UTF-8 也一样），EUC-JP 中 JIS X 0212 的字符（三个字节，无法编码回去），或由长度不同的字节序列表示的字符。其后只有空白、且无论有几个字节都在该列之前结束时，照常接受。测试 `characters_of_unknown_bytes_in_the_areas`、`characters_of_unknown_bytes_in_variable_format`。
- 列按字节计数时，UTF-16（`--encoding UTF-16LE`、`UTF-16BE`）的固定格式和可变格式：一个字符有两个或四个字节，没有手册说明那里的列是什么。Micro Focus 可以读取这样的源程序（`SOURCE-ENCODING"UTF16"`，GUID-8D8BB85B），该页对列没有说明。它对 Unicode 源程序行唯一的度量是自由格式的 256 个 UTF-8 字节（Visual COBOL 12.0，`qEqyn_rdUHZxTI1S~ofKyA`）。自由格式可以执行。测试 `fixed_format_in_utf_16`。

可变格式的程序文本在第 250 列结束，按上述的列计数；其后的文本不是程序文本（[evidence.md](evidence.md#variable-format-column-250)）：

- GC：忽略，与 cobc 3.2 相同（用 `-fformat=variable` 和 `-std=default`、`mf`、`ibm` 实测：第 248 到 250 列的 `'B'` 被显示，第 251 到 253 列的不显示）。
- MF：拒绝。Micro Focus 把可变格式的一行限制为 "250 single-byte or 125 double-byte characters"（HRLHLHINTR01U999；Visual COBOL 12.0，`OBGYGeKWSP4ZyaeXvNcpBQ`），没有找到说明编译器如何处理其后文本的页面。
- IBM：拒绝。IBM 没有可变格式：其扩展源格式的 B 区到第 252 列结束（COBOL for Linux on x86 1.2，SC28-3117-01，第 45 页，`SRCFORMAT`），是另一种格式，Cobaltite 不支持。`PROCESS` 或 `CBL` 语句中的 `SRCFORMAT` 被拒绝：它只能交给 cob2、写在 COBOPT 或配置文件中（SC28-3118-01，第 284 页）。
- 其他方言：拒绝，因为它们的页面没有给出这种行的长度。Pro\*COBOL 改为给出自己的消息（IRECLEN，见 [COMP5 与 FORMAT](#comp5-与-format)）。
- 不拒绝：第 250 列之后的空白，以及注释行（第 7 列为 `*` 或 `/`）。制表符按其到达的列计数，副本文件与程序相同；自由格式没有这样的结尾。
- 测试 `variable_format_ends_at_column_250`（apps/cobaltite-cli/tests/input.rs）。

在 IBM 方言中，含多字节字符（在源程序编码中多于一个字节的字符）的字面量不能续写：续写这种字面量的续行被拒绝，无论该字符在换行之前还是之后。

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"（COBOL for Linux on x86 1.2，SC28-3117-01，第 48 页）。Enterprise COBOL 6.4 对 DBCS 字符说法相同（SC27-8713-03，第 58 页）。
- 十六进制表示的字面量可以续写；它们不含这样的字符。
- DBCS 字面量（`G"`）同样不能续写（第 48 页）；中间的空白行或注释行不算结束（空白行可以出现在任何位置，SC28-3117-01，第 51 页）。
- Micro Focus 续写混合字面量，即含 DBCS 字符的字母数字字面量："A mixed literal cannot be continued across lines. This restriction has been removed"（HRLHLHDBCS01S015）。它拒绝续写 N 字面量，其 "can not be split over two lines"（HRLHLHDBCS01S012），以及 DBCS 字面量（`G"`），其 "cannot be continued across lines"（HRLHLHDBCS01S013；到 Visual COBOL 11.0 的日文页面相同）。
- GC 全部续写；cobc 3.2 也是如此（实测，[evidence.md](evidence.md#utf8-source-columns)）。
- 测试 `ibm_literals_with_multibyte_characters_are_not_continued`（apps/cobaltite-cli/tests/input.rs）。

不是该编码字符的字节，在读入的地方都会报告：源程序、copybook（COPY）、`-INC` 或 `++INCLUDE` 的成员，以及 EXEC SQL INCLUDE 的成员。读入时像 Koopa 一样用一个 U+FFFD 代替它们，所以解析结果和原始语法树不变。

- 消息在其 U+FFFD 的位置（与解析器其他消息相同的行和列）给出字节和编码：`` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``。
- 解析和 `check` 给出警告。执行时（`run`、`compile` 以及其他所有执行），程序文本中的字节（A 区和 B 区、字面量、PICTURE、名字、不是注释的 copybook 文本）使程序被拒绝，什么也不执行。注释行、行内注释（`*>`）、注释项、序号区或标识区中的字节不会改变运行的内容：它们仍只是警告，其文本以 "; in a comment, which does not change what runs" 结尾。旧代码的注释常有乱码。所有方言都一样。
- `--json` 给它的 ID 是 `check.encoding.bytes`（[json.md](json.md)），并给出 `in`：`comment` 或 `program`；`analyze` 把它列在 manifest 中该单元的 `bad_bytes` 下（[graph-export.md](graph-export.md)）。每个文件不论被复制多少次只报告一次。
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
- Pro\*COBOL 语句的文本也一样，但只限于数据库原样保存其字节的情况（[与数据库相同的字符集](#与数据库相同的字符集)）。

源程序编码中有不止一种码位的字符，在字面量中保持源程序中的码位。Shift_JIS 中 ≒ 是 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 是 X'ED40'（NEC 选定 IBM 扩展）和 X'FA5C'（IBM 扩展）；解码后每对都成为同一个字符。

- 对 Micro Focus 来说两个码位是两个字符：DBCS 字符按字节比较（HRLHLHDBCS0ZU902、HRLHLHDBCS01S007），RUNTIME-ENCODING 与源程序编码相同时字面量不转换（SOURCE-ENCODING GUID-8D8BB85B、RUNTIME-ENCODING GUID-12D27CD2）。因此 X'8790' 的 `MOVE '≒'` 不等于 X'81E0' 的字面量。
- 读取器按位置记录每个这样的字符的码位，源程序和每个 copybook 都记录；字面量取自身 token 的码位，跨续行字面量、COPY 和 COPY REPLACING 都成立。一个字面量可以同时有两种码位。
- 解释器中适用于 VALUE、88 值、MOVE、比较、DISPLAY、WRITE FROM、`ALL` 和 78 常量中的字母数字字面量。编译后的程序和 Java 从 IR 取得相同的字节，显示和写出的也相同；EXEC SQL 文本尚未覆盖（T0273）。
- `analyze` 的图能区分两种码位：`Statement` 的文本中有编码回去得不到的码位时带 `bytes`，即源程序中文本的十六进制（[graph-export.md](graph-export.md#有两种码位的字符)）。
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
- 测试：`characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2`（crates/cobaltite-core）、`cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）、`class_names_in_the_encoding_of_the_source_clbase06` 检查 Java 中的编码名（crates/cobaltite-java/tests/names_in_source_encoding.rs）。调查记录：[evidence.md](evidence.md#characters-written-as-another)。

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
- 在语句执行任何操作之前拒绝：含有不是该编码字符的字节的名字，例如 Shift_JIS 中的 `CALL X"81FD"`：`not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。消息中会指出数据项（`the name of the program in N`），以及环境变量和文件。
- 编译后的程序（`cobaltite compile`）以同样方式读取，并以同样的消息拒绝同样的名字：源文件的编码写入程序中。测试用例为 `apps/cobaltite-cli/tests/compile` 中的 `names-shift-jis-mf`（以字面量和数据项对日文 PROGRAM-ID 和 ENTRY 的 CALL 与 CANCEL，ASSIGN 中的文件）和 `names-shift-jis-oo-mf`（日文 METHOD-ID 的 INVOKE，类的文件）。
- [通信模块](communication.md)中 CD 区域里的名字（SYMBOLIC QUEUE、SUB-QUEUE-1 到 3、SOURCE、TERMINAL、DESTINATION）也按该编码读取，因为它们是 12 个字符位置的项（Server Express 4.0 SP2 的 atcomm）。不是该编码字符的字节在语句询问消息控制系统之前即被拒绝：`not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。放入其中的名字（`--started-by`、`--started-by-terminal` 以及收到的消息的名字）按该编码写入；在该编码下 12 个字节容纳不下的名字，或含有该编码没有的字符的名字，会被拒绝，而不是截断。编译后的程序相同（测试用例 `mcs-names-shift-jis` 和 `mcs-names-euc-jp`）；测试文件 `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs`。
- 尚未支持：`cobaltite java`。
- 测试文件 `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs`（Shift_JIS 和 EUC-JP）。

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

## 按键

`keys` 给出屏幕上每个 `ACCEPT` 所键入的内容；`--dialect MF` [支持屏幕](compatibility.md#micro-focus-的屏幕)，`--dialect GC` [也支持](compatibility.md#gnucobol-的屏幕)：

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

字符按原样键入。`{{}` 表示一个左花括号，其他的有 `{Enter}`、`{Tab}`、`{BackTab}`、`{Left}`、`{Right}`、`{Up}`、`{Down}`、`{Home}`、`{End}`、`{Backspace}`、`{Delete}`、`{Insert}`、`{ClearField}`、`{ClearToEnd}`、`{Undo}`、`{Esc}`、`{PgUp}`、`{PgDn}` 以及 `{F1}` 到 `{F12}`。如果 `ACCEPT` 在全部键入之前就结束，或者不结束，都是错误。

此时屏幕有 25 行、每行 80 列。在每个 `ACCEPT` 处和结束时，屏幕的当前内容以文本形式写到标准输出。其中不含颜色。使用 `keys = []` 可以执行只显示内容的程序。

## 值

数据项的命名与 COBOL 中相同：`A`、`"A OF B"`、`"A(1, 2)"`。如果多于一个单词，TOML 需要引号。数字项需要数字，其他所有数据项需要文本。文本像 `MOVE` 那样在其后补空格。编辑数据项按原样得到其字符。

值必须放得下：如果会丢失字符或数字位，就是错误。`{ hex = "000C" }` 为任何数据项按原样给出字节，且字节数必须与该数据项的字节数完全相同。

使用 Micro Focus 的 `CHARSET"EBCDIC"` 时，文本和数字和所有数据一样以 EBCDIC 放入；含 ASCII 以外字符的文本在运行开始前被拒绝（[兼容性](compatibility.md)，`CHARSET"EBCDIC"`）。

<a id="texts-of-the-description"></a>
描述中的这些文本以其字符在程序源码编码（`--encoding`）中的字节放入程序数据，与其字面量相同。RUNTIME-ENCODING 是源码编码时，Micro Focus 不转换字面量（GUID-12D27CD2，SOURCE-ENCODING GUID-8D8BB85B），程序从外部得到的内容也是该编码。

- 因此在 `--encoding Shift_JIS` 或 `EUC-JP` 下，`accept = ['日本語']` 填满 `PIC X(6)`，并等于字面量 `"日本語"`；在 UTF-8 中它是 9 字节。
- 这适用于 `ACCEPT` 的值（HRLHLHPDF801）、`parm`（其长度按这些字节计算，读取描述时也一样：11000 个汉字在 Shift_JIS 中放得下，虽然在 UTF-8 中是 33000 字节）、`parameters` 的值、`calls` 设置和返回的内容（CALL，HRLHLHPDF902，以及 EXEC CICS 的 `LINK`）和 `environment`（ENVIRONMENT-VALUE，HRLHLHPDF80D）。`cics` 的文本见 [cics.md](cics.md#values-and-characters)。
- 编码中没有代码（한）或有多个代码（∪ 在 Shift_JIS 中是 X'81BE' 和 X'879B'）的字符，在程序得到它之前被拒绝并指出该字符：`not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。`parm` 和 `parameters` 在程序开始前被拒绝。
- `{ hex = "..." }` 保持原样。ASCII 在任何源码编码中字节都相同。
- 编译后的程序也一样。Java 对 `parm` 和 `parameters` 的值也一样（`CobolSql.textBytes`，相同的拒绝和消息，见 [java.md](java.md)）；它拒绝 `accept` 和 `calls`。
- `arguments`（ACCEPT FROM ARGUMENT-VALUE 和 COMMAND-LINE）也一样放入；不能放入的在程序开始前被拒绝。`cobaltite run` 自身命令行的参数保持系统给出的样子。
- `communication` 的消息（`text` 和 `segments`）在建立消息控制系统时也一样放入：`日本語ソ表` 在 Shift_JIS 中是 10 字节。
- `ims` 的文本也一样：`records` 的段（DL/I 把它们交给 I/O 区域，并把其键与程序给出的键按字节比较）以及 `messages`。它们的长度按这些字节计数：`"表01日本語"` 在 Shift_JIS 中是 10 字节的段，在 UTF-8 中是 14 字节。依据与这些文本相同，是关于 `PIC X` 数据编码的 GUID-12D27CD2，I/O 区域就是这样的数据；它没有谈及 DL/I 本身，`reference/` 中也没有 IMS 的手册。
- 在屏幕上为 `ACCEPT` 输入的按键也一样（`keys`，以及在终端上输入的内容）：`'日本{Enter}'` 填满 `PIC X(4)`。Left、Right、Backspace 和 Delete 按该编码的完整字符移动，也包括 Shift_JIS 中第二个字节是 ASCII 反斜杠的 表（X'955C'）。不留下字符的一部分：改写时的 Backspace 恢复被改写的全部内容，插入时被挤出末尾的字符整个丢弃。描述中的按键若含该编码没有代码或有多个代码的字符，则被拒绝并指出该字符（`` not supported: "∪" for value 1 of `keys` has '∪', ... ``）；在终端上输入的这种字符会响铃且不被接受。
- 测试 `description_texts_*`（crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs），编译用例 `description-texts-shift-jis-mf`、`description-parameters-euc-jp-mf`、`description-texts-refused-mf`、`description-arguments-refused-mf`、`description-parm-long-shift-jis-mf`、`description-messages-shift-jis` 和 `cics-web-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）；`ims` 和 `keys` 的测试为 `ims_texts_*` 和 `screen_keys_*`（crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs）、`texts_in_the_encoding_of_the_source_guid_12d27cd2`（crates/cobaltite-runtime/src/screen.rs），以及编译用例 `dli-texts-shift-jis-mf`、`screens-keys-shift-jis-mf`、`screens-keys-cut-shift-jis-mf` 和 `screens-keys-refused-mf`；`communication` 另有 `description-messages-refused-shift-jis`。

## 参数

每个参数有参数的名字，以及表示全部内容的 `value` 或表示其中各数据项的 `values`。如果这些不是全部内容，`rest` 说明其余部分的内容：`"spaces"`、`"low-values"`、`"initialized"`（数字为零，其他为空格），或 `"unknown"`。没有它就是错误。末尾的参数可以省略；此时调用程序时不带这些参数，`cobaltite sql` 除外（见下文）。

`"unknown"` 的内容只能作为字符继续传送；传送到的目标此时也是未知的。只要操作的结果不取决于未知的内容，以下操作可以这样传送：

- 字符到非 JUSTIFIED 字符的 MOVE。
- 把字符 STRING 到字符中。目标中没有放入内容的地方保留其未知部分。带 `DELIMITED BY` 时，分隔符的位置必须是已知的：不看未知的内容就能找到它，例如它在未知部分之前。
- 字符的 UNSTRING。每一段在哪里结束同样必须已知，所以带 `DELIMITED BY` 时，分隔符必须在未知部分之前找到；不带时各段与字段一样长。一段把未知的内容传入字符字段；传入数字字段会结束程序。`DELIMITER IN`、`COUNT IN`、`POINTER` 和 `TALLYING` 是已知的。
- 字符的 INSPECT。BEFORE 和 AFTER 划出的区域必须已知。TALLYING 只有在无论未知内容是什么，找到的都相同时才计数：它不能需要比较未知的字符，所以在未知部分之前停下的 `FOR LEADING` 和 `FOR CHARACTERS` 可以计数，越过未知部分的 `FOR ALL` 则不行。REPLACING 在同样的情况下替换，替换进去的内容随后是已知的；如果每个短语都是 `CHARACTERS` 或单个字符的 `ALL`，每个字符按它自身替换，因此已知的字符被替换，未知的仍然未知。CONVERTING 也是这样。
- 在 MOVE 或 STRING 中，对一个字符项使用的函数 UPPER-CASE、LOWER-CASE、REVERSE 和 TRIM，且其结果没有引用修改。TRIM 要求其第一个（LEADING）或最后一个（TRAILING）或两者的非空格字符是已知的。

对它的其他任何使用都会以指出该参数的错误结束程序：比较、算术、DISPLAY、对国家字符或数字做上述操作、未知的分隔符、POINTER 或模式、其他函数、对不在本次运行中的程序的调用，或文件语句。它可以放入动态 SQL 语句的文本中，该语句此时只部分已知（见下文）。编译后的程序没有它。

如果程序在 `USING` 之后有 `COMMAREA`，它也以同样方式描述。对于带 `EXEC CICS` 的程序，它改为写在 `cics.commarea` 中。

## CICS

表 `cics` 给出 `EXEC CICS` 所提供的内容：文件、队列、来自终端的内容等。见 [cics.md](cics.md)。

## IMS

表 `ims` 给出 DL/I 提供给 `EXEC DLI`、`CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'` 的内容：PCB、数据库及其段和记录，以及输入消息。见 [dli.md](dli.md)。PCB 就是程序的参数，所以这样的描述没有 `parameters` 或 `parm`。

## OpenTP1

程序用 `CALL` 调用的日立 OpenTP1 服务还不执行，目前只认识它的拷贝簿。在实现之前，每次调用可以像调用不存在的程序那样回答（[调用](#调用)），把状态码写在 `sets` 里。下面是手册所说的内容，供实现使用；查找记录见 [evidence.md](evidence.md#hitachi-opentp1)。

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
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn、72nnn | PCBL0083、TCPI0073 |

服务和程序：

- **RPC。**`CBLDCRPC('CALL    ')` 传递服务组、服务名、输入及其长度、应答区及其长度。数据名 C 是形态：0 同步，2 异步，1 无应答，4 链式，不作为事务时加 32（PCBL0114）。
- **服务程序。**它以 `PROCEDURE DIVISION USING` 的四个项得到输入、输入长度、应答和应答长度，并设置应答及其长度。它没有状态码："ステータスコードはありません。OpenTP1でもステータスコードを参照しません。"（PCBL0030）。
- **服务名。**"サービス名は，サービスプログラムのプログラムIDに対応させます"，在用户服务定义中指定（PCBL0030、PCBL0011）。所以源文件中的服务程序可以执行，描述须说明服务名对应哪个程序。
- **主程序。**SUP 调用 `CBLDCRPC('OPEN    ')`、`CBLDCADM('COMPLETE')` 和 `CBLDCRPC('CLOSE   ')`。SPP 调用 `OPEN`、`CBLDCRSV('MAINLOOP')` 和 `CLOSE`。MHP 还调用 `CBLDCMCF('OPEN    ')`、`('MAINLOOP')` 和 `('CLOSE   ')`。它们以 `STOP RUN` 结束，而不是 `EXIT PROGRAM`（PCBL0029）。
- **服务程序不能调用的。**`OPEN`、`COMPLETE`、`MAINLOOP`、`CLOSE` 以及 `CBLDCMCF('RECEIVE ')`（PCBL0030）。
- **消息。**`SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC` 和 `RESEND` 的格式在协议手册里："形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください"（PCBL0088）。TCP/IP 的是 TCPI0068 至 TCPI0086。
- **XATMI 和 TX。**X/Open 的 COBOL 调用：`TPCALL` 等使用 TPSVCDEF、TPTYPE 和 TPSTATUS（PCBL0163、PCBL0168），TX 调用使用 TX-RETURN-STATUS，其值为 TX-OK 0、TX-ROLLBACK -2 等（PCBL0179）。
- **DML。**MCF 也可以通过带 OpenTP1 子句的通信节（`FOR … STORAGE`、`JOURNAL`、`PROGRAM`、`COMMAND`、`MAP NAME`、`SYNCHRONOUS MODE` 等）和语句 `RECEIVE`、`SEND`、`DISABLE`、`COMMIT`、`ROLLBACK [WITH STOPPING]` 使用，仅限 TP1/Server Base（PCBL0149）。说它不是标准的通信模块是我们的推断，因为 PCBL0149 没有把两者比较：ANSI X3.23-1985 的 CD 项（XIV-2 至 XIV-4，Communication Description Entry，格式 1 至 3）没有这些子句，该模块也没有 `COMMIT` 和 `ROLLBACK`。

## 调用

给定源程序中的程序会被执行。对其他程序的每个条目对应它的一次调用，按文件中的顺序。使用 `repeat = true` 时，它适用于从那时起的所有调用。

`sets` 包含调用方程序的数据项，或外层程序的 `GLOBAL` 数据项。它们必须在调用方 `BY REFERENCE` 传递的内容之中。不在 `sets` 中的内容保持其值。`return-code` 放入 `RETURN-CODE`；没有它时为 0，与不设置它的程序相同。如果 `CALL` 带有指定数据项的 `RETURNING`，则 `returning` 给出该数据项的值，并且没有 `return-code`，因为此时不设置 `RETURN-CODE`。使用 `missing = true` 时程序无法被调用，与 `ON EXCEPTION` 的情形相同。

## 消息

对于使用[通信模块](communication.md)的程序，给出程序启动前已存在的消息：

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

## SQL

没有 `[database]` 时，这里没有数据库，也没有任何部分知道语句做什么：`EXEC SQL` 得到文件中为其文本给出的内容；有它时，由 Oracle Database 执行 Pro\*COBOL 的语句，见 [Pro\*COBOL 的数据库](#procobol-的数据库)。没有描述时，不执行使用 SQL 的程序。

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` 逐词比较，不区分大小写，不计空格和换行；`...` 代表任意若干词。它可以是程序中原样的语句，例如 `OPEN C1` 或 `EXECUTE S1 ...`，也可以是该语句所执行的语句：游标的查询，或交给 `PREPARE` 或 `EXECUTE IMMEDIATE` 的文本。每个条目对应一次执行，按文件中的顺序；使用 `repeat = true` 时适用于从那时起的所有执行。

| 语句 | 需要什么 |
| --- | --- |
| `SELECT ... INTO`、`VALUES ... INTO`、`SET :A = ...` | 含一行的 `rows`，或不含行表示“未找到” |
| `OPEN` | `rows`，由各 `FETCH` 语句依次取得 |
| `FETCH`、`CLOSE` | 游标已打开时无需任何内容；但也可以有自己的条目 |
| `DESCRIBE`、`PREPARE ... INTO` | `columns`，见下文 |
| 带宿主变量的 `CALL` | `sqlcode`，以及列出它所改变的变量的 `sets`：`sets = { WS-RATE = 1.08 }` |
| Pro*COBOL 的 `EXECUTE BEGIN ... END;`（PL/SQL 块） | 与 `CALL` 相同：`statement = "EXECUTE BEGIN ..."`；另有 `opens`，给出它打开的游标变量的行，见下文 |
| Pro*COBOL 的 `CALL ... INTO` | 与 `CALL` 相同，另加含一行的 `rows`，给出返回的值，或不含行 |
| Pro*COBOL 的带 `RETURNING ... INTO` 的 `INSERT`、`UPDATE`、`DELETE` | 与 `SELECT ... INTO` 相同：含一行的 `rows`，或不含行表示“未找到” |
| 其他任何语句 | `sqlcode`；没有条目时，按 `other-sql` 所述 |

有 `rows` 时，若没有 `sqlcode` 则为 0。一行为每个宿主变量给出一个值，对结构则为其中每个数据项给出一个值。表在每个出现中得到一行。`{ null = true }` 需要指示变量，并使该变量保持原值。还可以有以下内容：

- `sqlstate`：没有它时，对 0 和“未找到”分别为 `00000` 或 `02000`。对任何其他 `SQLCODE`，如果没有它而某个程序使用了 `SQLSTATE`，就是错误。
- `row-count`：用于 `SQLERRD(3)`，规则相同，在 `INSERT`、`UPDATE`、`DELETE` 和 `MERGE` 之后。
- `rowid`：Pro*COBOL 中该语句最后插入、更新或选取的行的 ROWID，由 `CALL "SQLROWIDGET"` 给出（G 10.2, 4-27）。
- `message`：用于 `SQLERRM`，没有它时为空。

一个条目可以只针对语句所用宿主变量的特定值，对 `OPEN` 还包括游标查询中的宿主变量。文本相同的其他条目针对其他值：

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

`with` 中的名字按语句中的写法书写；表中的一个写作 `"NAMES(2)"`，结构中的一个写作 `"REC.ID"`。如果语句没有使用它，就是错误。

在 `OPEN ... USING` 中，`with` 里的名字是游标查询的宿主变量的名字。`USING` 中的表为它的每个元素给出一个值，即 `NAME(1)` 到 `NAME(n)`：`n` 是 `FOR :n OPEN` 中的数目，没有它时为最小那张表的全部元素。答案写不写 `FOR :n` 都可以。标量是只有一个元素的表，起作用的是最小的那张表（G 7-10、7-7）：`USING` 中还有标量时只给出 `NAME(1)`，而 `FOR :n` 不能超过最小的表（G 7-12），所以只能是 1。没有表的 `FOR :n OPEN` 也是这样。`VALUES` 中同时有表和标量的 INSERT 也一样：Pro*COBOL 只对表的第一个元素执行，并给出警告（G 7-10），Cobaltite 也是如此。

### 多行，以及非下一行

带 `PRIOR`、`FIRST`、`LAST`、`CURRENT`、`BEFORE`、`AFTER`、`ABSOLUTE` 和 `RELATIVE` 的 `FETCH` 需要带 `SCROLL` 的游标。Pro\*COBOL 的可滚动游标，用应答时和用数据库时一样，按 OCI（见下面“Pro\*COBOL 的数据库”）。其他的越过两端的 `FETCH` 之后游标所在的位置，按 Db2 的 SQL Reference 处理。该文档对最后一行之后的 `NEXT` 和第一行之前的 `PRIOR` 给出了两种说法，所以此时与之相关的 `FETCH` 需要自己的条目。

| | Db2：`FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle 和 HiRDB：带表的 `FETCH C INTO ...` |
| --- | --- | --- |
| 行数 | 按 `FOR` 所述，否则与上一个行集相同 | 与最短的表相同，或按 `FOR :N FETCH` 所述 |
| 剩余行少于此数 | 放入表中，并且结果为“未找到” | 相同 |
| `SQLERRD(3)` | 本次 `FETCH` 的行数 | 游标到目前为止的全部行数 |

由语句的形式决定，而不是由 `--sql` 决定。行集需要游标上的 `WITH ROWSET POSITIONING`。如果之前的行数不足，`PRIOR ROWSET` 给出 `SQLCODE` 20237。

在最后一行之后以及 `FETCH LAST` 之后，Db2 在 `SQLERRD(1)` 和 `SQLERRD(2)` 中给出带 `INSENSITIVE` 或 `SENSITIVE STATIC` 的游标有多少行。这里只把 `SQLERRD(2)` 设为该数字。此时查看 `SQLERRD(1)` 的程序会被停止：SQL Reference 说它也含有该数字，而其他文档说两者合为一个双字。在不清楚 Db2 是否在那里给出该数字时，查看其中任何一个的程序也会被停止：

- 在另一个停在最后一行上的 `FETCH` 之后；
- 对于没有 `INSENSITIVE` 和 `SENSITIVE STATIC` 的游标，此时取决于 Db2；
- 在有自己条目的 `FETCH` 之后。

带表的 `SELECT ... INTO` 在行数少于出现次数时需要 `sqlcode`，因为文档没有说明这种情况。带表的 `INSERT`、`UPDATE`、`DELETE` 和 `EXECUTE` 是一次执行，行数取最短的表，或按 `FOR :N INSERT`、`FOR :N ROWS`（Db2）或 `BY :N ROWS`（HiRDB 的 `EXECUTE`）所述。对 `INSERT ... VALUES`，如果其条目没有 `row-count`，则 `row-count` 就是该数字。`statement` 可以省略语句前的 `FOR :N`。

### Pro*COBOL 的关键字用作名字

变量可以取 Pro*COBOL 关键字之一作为名字（G 附录 B，B-1 到 B-3；共 256 个词，10.1、10.2 和 11.2 相同）；这样的名字不被拒绝。

- 附录 B 说这样的名字不能「用作程序中的变量」，但 2-5 说「任何合法的 COBOL 标识符都可以用作宿主变量标识符」。
- 手册自己的程序和示例就用这些名字声明变量，并在 SQL 中使用：示例程序 ORACON（10.1、10.2、11.2 和 26 的第 12 章）中的 `CONTEXT`（`EXEC SQL CONTEXT ALLOCATE :CONTEXT`）、示例程序 10（11-33）中的 `PRECISION` 和 `SCALE`、`FILENAME` 和 `DIRECTORY`（13-6、13-19）、`DATA`（10-15），以及 `HOUR` 和 `MINUTE`（4-17）。
- 「如果用作数据库对象（如列）的名字，可能会出错」（B-1）说的是数据库，这里没有数据库。

所有版本都一样（2026-12-18 检查）：

- 这条规则在 8.1.5 到 9.2 的 Programmer's Guide 附录 C（8.1.5 和 8.1.6 为「should not be used」，从 9.0 起为「cannot」）和 10.1 到 26 的附录 B 中，这些列表都有 HOUR、PRECISION、SCALE 和 CONTEXT。
- 8.0.5 到 26 的指南在示例中都有宿主变量 HOUR、PRECISION 和 SCALE，从 8.1.6 起还有 `:CONTEXT`。
- 8.0.5 的指南只列出 Oracle8 的保留字（附录 C），针对「database objects」；Precompilers 1.8 Programmer's Guide（附录 B）列出 Oracle 的保留字（「cannot be redefined」）和它的关键字（「can be redefined」）；两者都没有这条规则。

程序的名字也不被拒绝：「Reserved Namespaces」的表 B-1（B-3）要求「avoid」以 Oracle 库的名字开头（O、S、L、NS 等）的子程序名，「because of potential name conflicts」，指链接时；它没有列出具体符号。

#### SQL 中的 PL/SQL 保留字

在 SQL 中，Pro\*COBOL 不接受作为名字的是 PL/SQL 的保留字：它「generates an error when PL/SQL reserved words are used in SQL statements」，除非放在双引号中（SQLCHECK：10.2 版 Programmer's Guide 14-28，8.1.5 到 26 相同；8.0.5 版 7-35 和 Precompilers 1.8 Programmer's Guide 第 6 章，条件是 SQLCHECK=SYNTAX 或 SEMANTICS，默认为 SYNTAX）。

- 1.8 和 8.0.5 的 SQLCHECK=NONE 写在 `precompiler-options` 中、用 `--precompiler-option` 给出，或写在 EXEC ORACLE OPTION 中（从该处起生效）时，不报告它们。
- 从 8.1.5 起 SQLCHECK 没有 NONE（10.2 版 14-28），因此会被拒绝。
- 程序中的 SQLCHECK 不能高于程序外给出的（8.0.5 版 7-35）。

用 `--sql oracle` 时，严格模式按同一发行版的 PL/SQL 列表报告它们：

- PL/SQL User's Guide and Reference 2.3（对应 1.8）、8.0、8.1.5、8.1.6（对应 8.1.6 和 8.1.7）、9.0.1 和 9.2（对应 9.2 和 10.1）的附录 E 或 F，10.2 的表 D-1；
- PL/SQL Language Reference 11.1 和 11.2 到 26 的表 D-1（85 个词，各版相同）。

9.0.1 的列表在 HTML、PDF 和 Wayback Machine 的副本中都在 TYPE 之后、"UI" 处中断；到此为止它与 9.2 的列表逐词相同，而 9.2 在 TYPE 之后的 21 个词在 8.1.6 和 9.2 的列表中都有，所以 9.0 也采用它们。2.3 的列表是图片。

报告的位置：

- 只在名字指数据库对象的位置报告：表、其模式和别名、列的别名，以及 DECLARE TABLE、INSERT 和 SET 列表中的列，以及表达式中的列。
- 不报告：作为保留字的伪列和无参数函数，即 CURRVAL、LEVEL、NEXTVAL、ROWID（也包括表名之后的）、ROWLABEL、ROWNUM、SYSDATE、UID 和 USER（Precompilers 1.8 Programmer's Guide 表 3-2 和表 3-3）；宿主变量；PL/SQL 中的名字。
- 后来版本的伪列和函数，如 ORA_ROWSCN 或 SYSTIMESTAMP，不是保留字，列可以用它们作名字。

#### Pro*COBOL 的 SQLCHECK

严格模式按该选项的页面执行 SQLCHECK：默认的 SYNTAX 下报告 PL/SQL 块；SEMANTICS（或 FULL）下按 DECLARE TABLE 检查数据操作语句中的名字。程序的运行不受 SQLCHECK 影响。

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed"（Programmer's Guide 19c，14.7.54，GUID-314BF652；10.2，14-28；8.0.5，7-35，NONE 也一样；Precompilers 1.8 Programmer's Guide 第 6 章）。"You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block"（6.1.4，GUID-10E4FE55）。CALL 不是块，不报告。
- SEMANTICS 下，SELECT、INSERT、UPDATE、DELETE 以及 DECLARE CURSOR 的查询（14.7.54 列出的语句）中的表，若没有给出 USERID，必须有 DECLARE TABLE："every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement"（D.3.1.2，GUID-5667B44F）。
- 有 USERID 时 Pro*COBOL 从数据字典读取其他表，严格模式不读；但 "A DECLARE TABLE definition overrides a data dictionary definition"，所以已声明的表的列仍然检查（D.3，GUID-A93A8256）。
- 列不在其表的 DECLARE TABLE 中时报告：用表名或别名限定的列；或者语句的所有表都声明了列时的未限定列。
- 程序中（EXEC ORACLE OPTION）降低的 SQLCHECK 从其所在位置起生效。
- 测试 `sqlcheck_semantics_of_pro_cobol`。

不检查的内容及原因：

- 带 AT 的语句，因为 "Pro*COBOL checks only the syntax of remote data manipulation statements"；数据库链接（`@`）的表。
- PL/SQL 块中的名字，它们可能是块自身的名字；MERGE 和其他语句，14.7.54 没有列出。
- 与数据字典的表、公用表表达式、派生表或 JSON_TABLE 并列时的未限定列，严格模式不知道它们的列。
- SQL Language Reference 19 第 3 章的伪列和无参数函数（CURRENT_DATE、SYSTIMESTAMP 等），以及选择列表的别名。
- 14.7.54 和 6.1.4 还要求 PL/SQL 块配合 USERID，而 D.3.1.2 说不连接数据库也能检查，"as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block"。严格模式无法区分这类调用和块自身的子程序，因此不要求 USERID。

程序中的 MAXLITERAL 只在第一条 EXEC SQL 语句之前生效一次："Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement"（14.7.31，GUID-EF5CB1FC）。严格模式报告这样的语句；它不改变程序的运行。

### Pro*COBOL 的 EXEC SQL VAR 与 ARRAYLEN

`EXEC SQL VAR` 为宿主变量指定 Pro*COBOL 的外部数据类型（G 4-34 至 4-36、E-66），改变它发送和接收时的转换。`PIC N` 或 `PIC G` 的宿主变量不能有 VAR。

- `CHARF` 保留尾随空格，`VARCHAR2` 去掉它们，`STRING` 和 `CHARZ` 以 LOW-VALUE 结尾，`RAW` 按原样收发字节。
- `VARCHAR`、`VARRAW`、`LONG VARCHAR` 和 `LONG VARRAW` 在数据前有长度字段（可由组的第一个数据项保存）。
- `DECIMAL` 和 `DISPLAY` 的 scale 对数值舍入。
- ANSI 动态 SQL 在未设置 `TYPE` 和 `LENGTH` 时取 VAR 的类型码和长度。
- `NUMBER` 和 `VARNUM` 存放 Oracle 数值的内部格式（一个指数字节和最多 20 个百进制数字，G 8.0.5 4-13，10.2 的 4-38 Table 4-13），描述中的数放入其中。只设置数值本身的字节，VARNUM 前面再加一个长度字节，其余字节保持原样。输入时 NUMBER 取宿主变量的全部字节，VARNUM 取长度字节所说的字节数。
- `DATE` 存放 4-4 Table 4-3 的 7 个字节，描述中的文本 `YYYY-MM-DD` 或 `YYYY-MM-DD HH:MI:SS` 放入其中（负的年份是公元前），输入时给出 `YYYY-MM-DD HH:MI:SS`。
- `{ hex = ... }` 把它的字节原样放入其中任何一种。
- `ROWID` 保持描述和宿主变量的字节不变：手册说对其内容“不能作任何假定”（10.2，4-7），其大小因系统而异（8.0.5，4-14）。
- 因为没有字符集之间的转换，`CONVBUFSZ` 不起作用。

`EXEC SQL ARRAYLEN` 指定保存宿主表长度的宿主变量（G 6-12、6-13）：语句使用那么多元素，表更短时则更少。

- `EXECUTE ... USING` 中有一个宿主表带 `ARRAYLEN ... EXECUTE` 时，其中每个宿主变量都必须是这样的表或标量，否则程序有错，因为 Pro*COBOL 在预编译时报错（6-13）。
- PL/SQL 块（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）中的宿主表整体传入，或按 ARRAYLEN 所说的元素个数传入，块只执行一次（6-11、6-12）：`with` 给出各元素，写作 `NAMES(1)`。
- 块或它调用的过程也可以把这样的表作为 OUT 或 IN OUT 交回，如 Sample Program 9（6-10、6-18 到 6-21）：`sets` 给出其元素，写作 `"NAMES(2)" = "X"`，没有给出的元素保持原值。`sets` 不能给出表本身，也不能给出超出传入范围的元素。

交回 NULL 的 PL/SQL 块或 `CALL`，在 `sets` 中写 `{ null = true }`，例如 `sets = { COMM = { null = true } }`。有 `[database]` 时也一样。

- 有指示变量时，宿主变量保持原样，指示变量得到 -1；交回值时则设为 0（G 6-2、6-9）。
- 没有指示变量时是 ORA-01405，SQLSTATE 22002，与 UNSAFE_NULL 无关，因为该选项“has no effect on host variables in an embedded PL/SQL block”（14-30）。该宿主变量保持原样。手册没有说明此时块的其他宿主变量得到什么，所以一个也不设置；程序在给它们赋值之前使用其中之一，解释器就结束程序（同时还交回其他宿主变量的块，编译后的程序会拒绝）。

Pro*COBOL 只在 `VARCHAR=YES` 时把两个第 49 层数据项组成的组当作 VARCHAR；默认 `VARCHAR=NO` 时它是两个宿主变量组成的组。`PIC N` 或 `PIC G` 的 VARCHAR 会被拒绝（G 4-21、14-31）。

宿主变量是组时，其指示变量可以是组（可以比数据项少，对应前面的数据项），也可以是基本指示变量表；宿主表是组时，可以是一个基本指示变量表（G 4-20、7-15）。基本宿主表的更短基本指示变量表仍会被拒绝。

`EXPLAIN PLAN`、`AUDIT`、`NOAUDIT`、`ANALYZE` 和 `COMMENT ON` 都会被解析；其中 AUDIT、NOAUDIT、ANALYZE 和 COMMENT 是数据定义语句，像其他数据定义语句一样在前后提交事务（SQL Language Reference 23，第 10 章）。

解释器和编译路径都有 `CALL "SQLGLM"` 和 `CALL "SQLGLS"` 这两个例程：

- `CALL "SQLGLM"` 给出最后一条带 `message` 的回答的消息全文（`SQLERRMC` 保存前 70 字节，`SQLERRML` 是它们的长度），按 MAX-SIZE 截断且最多 512 字节，在 MSG-TEXT 中补空格，长度放入 MSG-LENGTH。8.0.5 至 26 的 Programmer's Guide 没有给出超出 SQLERRMC 的消息格式；消息就是描述中的 `message`。
- `CALL "SQLGLS"` 给出最近解析的 SQL 语句的文本——PREPARE 后的预备语句文本，或 EXECUTE IMMEDIATE 和 EXECUTE 的动态语句文本——在 SQLSTM 中补空格，长度放入 STMLEN（没有语句或参数无效时为 0），SQLFC 放入 Table 8-8 的 SQL 功能码（CONNECT、COMMIT、FETCH、ROLLBACK 和 RELEASE 为 0）。
  - SQLSTM 得到 Pro\*COBOL 为该文本持有的字节，解释器、编译后的程序和 Java 相同（T0300）。即源程序或动态 SQL 宿主变量的字节，属于 NLS_LANG 的字符集（12.2, 4-33；GUID-50BE1BB8），在字符之前截断；STMLEN 按字节计数。
  - 编码中有两种码位的字符保持源程序的码位（GUID-372A5104）：Shift_JIS 的 ≒ 为 X'8790' 时返回 X'8790'，而不是 JA16SJIS 的码位 X'81E0'。
  - 这些字节未知时拒绝（文本中同一字符有两种码位，或文本不是从文件读入的），但只在这样的字符落在给出的字节（STMLEN）之内时；它之前的字节照常给出。预备语句的码位保持到 EXECUTE 和 OPEN。
  - 以下也拒绝：描述没有给出 NLS_LANG 而文本含有 ASCII 以外的字符，以及 NLS_LANG 的字符集没有的字符（NLS_LANG 未设置时为 US7ASCII）。静态文本只有在宿主变量名不是 ASCII 时才会遇到：名字在 Pro\*COBOL 持有的文本中，但不在发给数据库的文本中（T0301）。测试：`statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（Java 也运行）。
  - 测试：`sqlgls_gives_the_codes_of_the_source_8_16`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；tests/compile/sql-oracle-sqlgls-sjis.cbl（cobaltite-cli，编译后与 `run` 相同）。

`CALL "SQLROWIDGET" USING context rowid` 把该运行时上下文中最后插入、更新或选取的行的 ROWID 放入通用 ROWID `rowid`（G 10.2, 4-27）。解释器、编译后的程序和 Java 都支持：

- ROWID 来自该语句的应答中的 `rowid`，有 `[database]` 时来自数据库。Oracle Database Free 23 在 `INSERT`、`UPDATE` 和 `DELETE` 之后给出 ROWID（最后一行的），在查询（即使是 `FOR UPDATE`）和 PL/SQL 块之后不给，所以有 `[database]` 时在这些语句之后调用会被拒绝。测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `sqlrowidget_of_pro_cobol`、apps/cobaltite-cli/tests/compile/sql-oracle-rowid 和 tests/oracle/rowidget。
- 两个参数都必须已分配：上下文由 `CONTEXT ALLOCATE` 分配，ROWID 由 `ALLOCATE` 分配。否则拒绝，因为手册说必须分配，但没说不分配会怎样（4-27）。
- 拒绝：在没有找到行或以错误结束的语句之后调用，在应答没有 `rowid` 或数据库没有给出 ROWID 的语句之后调用，以及在该上下文中还没有这样的语句时调用。手册没说这时 SQLROWIDGET 给出什么。

<a id="sqlrowidget"></a>

`SQLROWIDGET` 的默认运行时上下文是空地址或 `BY VALUE` 的 0，在解释器和编译后的程序中可用；Java 拒绝。手册传递 `NULL`，或者 "If your compiler does not allow using the figurative constant NULL in a CALL statement" 时以 `BY VALUE` 传递 `S9(9) COMP VALUE 0` 的数据项（G 10.2，4-27；26ai，4.8.1）。

- `CALL "SQLROWIDGET" USING NULL rowid`，即手册的写法：只在允许 `NULL` 作为实参的方言中可用，即 GnuCOBOL，它为此传递空地址（[compatibility.md](compatibility.md#作为-call-实参的-null)）。Micro Focus、IBM、NetCOBOL、Hitachi、RM/COBOL、ISO 1985 和 cobc 的 `-std=cobol85` 拒绝它，各自给出页面。
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid`，其中 `01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`：在所有有 `BY VALUE` 的方言中可用。`BY VALUE` 传递其他值会被拒绝，因为手册只这样传递 0。
- `CALL "SQLROWIDGET" USING OMITTED rowid`：`OMITTED` 传递的正是 `NULL` 所代表的空地址："equivalent to passing a null address"（Micro Focus，HRLHLHPDF804）；被调用的程序看到参数的地址为 NULL（IBM，"Testing for OMITTED arguments"，Enterprise COBOL 6.4 Programming Guide，p. 567；RM/COBOL Language Reference Manual 第二版，p. 281；cobc 3.2 实测）。
- 以 `BY REFERENCE` 传递值为 0 的 `SQL-CONTEXT` 数据项（`CONTEXT FREE` 之后，E-15）仍是未分配的上下文，不是默认上下文：例程得到的是它的地址，而不是空地址。
- 没有 `VALUE` 的 `SQL-ROWID` 或其他句柄数据项，在指针初始为空的地方同样初始为空，例如 GnuCOBOL，它给没有 `VALUE` 的数据项一个初始值。T0023 之前句柄的这个初始值被拒绝，因此 GnuCOBOL 中所有带 `SQL-ROWID` 的程序都无法运行。
- Java 拒绝翻译以 `BY VALUE` 传递上下文的调用，以及任何带 `OMITTED` 或 `NULL` 的 `CALL`，因为 `CobolSql.sqllib` 还不知道实参是怎样传递的。
- 测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `sqlrowidget_in_the_default_context_of_pro_cobol`（GnuCOBOL 用 `NULL`，IBM 和 Micro Focus 用 `OMITTED` 和 `BY VALUE` 的 0）；apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc（GnuCOBOL，`NULL`）和 sql-oracle-rowid-default（Micro Focus，`BY VALUE` 的 0 和 `OMITTED`），各带一个 `.shows`；以及使用 Oracle Database Free 的 tests/oracle/rowidget-default（IBM，`BY VALUE` 的 0）。

没有 `message` 时，以“no data found”结束的语句（SQLCODE +1403，MODE=ANSI 时为 +100）在 SQLERRMC 中得到 `ORA-01403: no data found`，SQLERRML 为其长度，回答和 `[database]` 都如此：

- SQLERRMC 保存“the message text for the error code stored in SQLCODE”（Programmer's Guide 12.2，8-9、8-13；8.0.5 和 26 相同）。
- 文本出自 Oracle Database Error Messages 8.0.5（15-111）、11.2（3-39）、12.2（68-47）和 21（72-59），各版相同。

以 `BEGIN` 或 `DECLARE` 开头的动态 SQL 文本是 PL/SQL 块：在 `PREPARE` 和 `EXECUTE ... USING` 中，宿主变量都在 USING 中，回答用 `sets` 传回输出宿主变量，名字可以用 USING 的宿主变量名或块中的占位符名；块中的表由其中的语句找出（G 9-22）。

### Pro*COBOL 的伪类型

`SQL-CURSOR`、`SQL-CONTEXT`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 和 `SQL-BFILE` 是 Pro*COBOL 的伪类型，用于没有 PICTURE 的宿主变量（G Table 4-6，4-12、4-25、6-23、12-6、13-5）。预编译器把它们换成什么，手册大多没有说明：`SQL-CURSOR` 变量「在 Pro*COBOL 生成的代码中实现为一个 COBOL 组项」（6-22），但没有给出它的字段；其余的是指向 `ALLOCATE` 所分配内存的句柄（E-7、E-37）。查过 8.0.5 到 26 的 Programmer's Guide、12.1 到 23 的 Release Notes、Precompilers 1.8 Programmer's Guide 和 Pro*COBOL 1.8 Supplement：没有哪个版本说得更多。这里把它们当作不透明的句柄：`SQL-CONTEXT` 占 4 字节，与手册示例中传给子程序、在子程序里重新声明为 `SQL-CONTEXT` 的 `S9(9) COMP` 项相同（12-5、12-6），并作为 9 位的带符号二进制数；其余的与方言的地址等长，并作为指针项，所以 COBOL 语句不对它们做运算，输入的描述也不会把值放入它们。

### Pro*COBOL 的句柄与运行时上下文

`ALLOCATE :v` 和 `FREE :v` 接受 `SQL-CURSOR`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 或 `SQL-BFILE` 的宿主变量，`CONTEXT ALLOCATE :c` 和 `CONTEXT FREE :c` 接受 `SQL-CONTEXT` 的宿主变量（E-7、E-14、E-15、E-37、13-6）；其他类型的变量被拒绝。它们都不访问数据库，例外是有数据库时 `ALLOCATE` 的内部 LOB 在数据库上为空（见下）：`ALLOCATE` 把一个不为 0 的新句柄放入变量，`FREE` 把它交还。`CONTEXT FREE` 把空指针（0）放入变量（E-15）；`FREE` 不这样做，因为手册没有这样说。对没有分配或已经释放的句柄执行 `FREE` 会使运行停止，因为手册只说它必须已经分配（E-15、E-37）。定位器表的 `ALLOCATE` 和 `FREE` 作用于 `FOR :n` 所说的那么多个元素，没有 `FOR` 时作用于全部（13-6）。

`CONTEXT USE :c` 和 `CONTEXT USE DEFAULT` 像 `WHENEVER` 一样，作用于源代码中位于其后的可执行语句（12-6、E-15）。每个运行时上下文有自己的连接（12-7 的示例 1），因此这里也有自己的预编译语句、打开的游标和描述符：在一个上下文中打开的游标，在另一个上下文中不是打开的。在 `CONTEXT USE :c` 之后、而 `:c` 没有分配时执行语句，会使运行停止（12-6、E-15）。

其他 SQL 语句中的 `SQL-CONTEXT` 宿主变量会被拒绝：运行时上下文没有外部数据类型（4-12 的 Table 4-6），手册只在 `CONTEXT ALLOCATE`、`USE`、`FREE` 和 `CALL "SQLROWIDGET"` 中使用它（12-6、4-27、E-14、E-15）。测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `handles_of_pro_cobol`。

`ENABLE THREADS` 需要预编译选项 THREADS=YES，否则被拒绝（E-27）。它必须执行一次，且在所有其他可执行语句之前（12-6、E-27）；第二次执行，或在其他语句之后执行，会使运行停止，因为手册没有说是哪个错误。THREADS=YES 时，除 `ENABLE THREADS`、`CONTEXT ALLOCATE` 和 `CONTEXT FREE` 外，每个可执行语句都必须位于某个上下文（不是 `DEFAULT`）的 `CONTEXT USE` 之后，否则像预编译器一样拒绝（12-5、14-29）。线程本身不在这里启动：启动线程的是 COBOL，不是 SQL。

### Pro*COBOL 的游标变量

`SQL-CURSOR` 的游标变量由 PL/SQL 块打开，可以直接用 `OPEN :cv FOR ...`，也可以通过块调用的存储过程（6-23、6-24）。块的回答在 `opens` 中按宿主变量的名称给出查询的行，该宿主变量必须已经分配：

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

打开已经打开的游标变量会重新打开它，与 PL/SQL 的 `OPEN ... FOR` 相同。`FETCH :cv INTO ...` 像游标的 `FETCH` 一样取下一行，或把后面几行取进表中：行数不够时给出 NOT FOUND，SQLERRD(3) 计入所有已取的行（6-24、8-6）；`FETCH` 本身的回答优先。它没有其他形式，也没有描述符（6-24）。`CLOSE :cv` 关闭它（6-25），`FREE :cv` 也关闭它。对未分配或未打开的游标变量执行 `FETCH` 会使运行停止，因为手册只说不能这样做（6-25）。`COMMIT` 或 `ROLLBACK` 之后的 `FETCH` 需要回答，因为游标变量是否仍然打开取决于它的查询，而 Pro*COBOL 看不到查询。动态 SQL 的 `USING` 中的游标变量被拒绝，动态 SQL 块的回答中的 `opens` 也被拒绝：「Cursor variables are not supported in dynamic SQL」（6-27）。

### Pro*COBOL 的 LOB

`SQL-BLOB`、`SQL-CLOB` 或 `SQL-NCLOB` 的定位器由 `ALLOCATE` 得到一个空的 LOB（13-5）；`SQL-BFILE` 的定位器在 `LOB FILE SET` 或某个语句给它文件之前没有文件（13-6）。NULL 是未初始化的定位器，不需要指示变量（13-8）。

- 把 LOB 取进这种宿主变量的语句，从它的回答中取值：CLOB 或 NCLOB 是文本，BLOB 是文本或 `{ hex = "..." }`，BFILE 是 `"directory/filename"`，在第一个 `/` 处分开。
- 反过来，`VALUES` 或 `WITH` 中的定位器给数据库的是 CLOB 的文本、BLOB 的字节的十六进制（每个字节两位大写数字）或 `directory/filename`，未初始化时为 NULL。
- `SQL-ROWID` 的宿主变量同样保存回答给它的文本。
- PL/SQL 块（包括动态 SQL 的块）通过其回答的 `sets` 设置定位器，作为 OUT 或 IN OUT 参数；手册规定经 LOB Buffering Subsystem 写过且未 flush 的定位器只能作为 IN 参数，这意味着定位器可以作为 OUT 参数（13-7）。这样的定位器，以及对启用了缓冲的定位器执行 `SELECT`，会使运行停止。

BFILE 的文件写在输入的描述中，按 `LOB FILE SET` 或 `BFILENAME` 给出的 `DIRECTORY` 别名和 `FILENAME` 查找，两者必须完全相同，大小写也要相同：

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # 或文本
```

LOB 语句（13-8 到 13-19、E-42 到 E-50）不访问数据库就执行。数量和偏移量对 BLOB 和 BFILE 以字节计，对 CLOB 和 NCLOB 以字符计；偏移量从 1 开始，默认也是 1（13-7、13-8）：

- `READ` 从偏移量处读入缓冲区。缓冲区的长度是 `WITH LENGTH`，否则是宿主变量的长度、`VARCHAR` 的文本部分，或 `EXEC SQL VAR` 的长度字段之后的部分；字符按 UTF-8 放入，只放得下的那么多。数量为 0 或大于缓冲区时按轮询方式读：每个 `READ` 给出下一段，到达末尾的那一段给出 NOT FOUND（1403，或 MODE 规定的值），数量是这最后一段的长度（13-15、13-20）。一次读完时，只有偏移量在末尾之后才给出 NOT FOUND。定长缓冲区中的 CLOB 用空格补齐；BLOB 则保留缓冲区其余部分原样。BFILE 必须已由该定位器打开（13-16）。
- `WRITE` 把缓冲区写到偏移量处，带 `APPEND` 时写到末尾；如果位置在末尾之后，先填零字节或空格。`ONE`（默认）写入数量所指的部分，缓冲区必须有这么多；`FIRST`、`NEXT` 和 `LAST` 把每段接在上一段之后写入，`LAST` 把总数放进数量，总数不得少于 `FIRST` 的数量（13-17）。带偏移量的 `NEXT` 和 `LAST` 被拒绝，因为手册中那里没有偏移量。
- `COPY` 和 `LOAD FROM FILE` 到源的末尾就停止，不报错，空隙用零字节或空格填充（13-10、13-14）。`LOAD` 把文件的字节作为 AL16UTF16（大端的字节对，见下）不经转换放入 CLOB 或 NCLOB，多出的一个字节被丢弃；并像 `READ` 一样要求 BFILE 已由该定位器打开；手册没有对 `LOAD` 这样说。
- `ERASE` 用零字节或空格覆盖到末尾为止，并返回覆盖了多少（13-12）；`TRIM` 到比当前长度更长是错误（13-17）；`APPEND` 追加同一类型的 LOB（13-8）。
- `ASSIGN` 使两个定位器指向同一个 LOB 或文件（13-9）；BFILE 只对打开它的那个定位器是打开的（13-14）。
- `CREATE TEMPORARY` 给出一个空的临时 LOB，`FREE TEMPORARY` 释放它，并使定位器成为未初始化（13-10、13-13）。
- `OPEN` 以 READ ONLY（默认）或 READ WRITE 打开 LOB，`CLOSE` 关闭它；对内部 LOB 这属于 LOB 本身，对 BFILE 属于定位器（13-14）。同时最多打开 32 个 LOB 和 10 个 BFILE，后者是 `SESSION_MAX_OPEN_FILES` 的默认值。`FILE CLOSE ALL` 关闭所有 BFILE（13-12）。
- `DESCRIBE` 把各属性放入对应的宿主变量，SQLERRD(3) 给出个数（13-18、13-19）。`DIRECTORY` 和 `FILENAME` 被截断以适应宿主变量，此时其指示变量得到原来的长度。`CHUNKSIZE` 被拒绝，因为它由数据库决定。
- `ENABLE BUFFERING`、`DISABLE BUFFERING` 和 `FLUSH BUFFER` 记录是否启用了缓冲；写入立即生效，但与 LOB Buffering Subsystem 一样，对这种定位器执行 `ASSIGN`、`READ`、`WRITE` 以外的语句、写到末尾之后、在 `FLUSH` 之前 `DISABLE BUFFERING` 以及在 `FLUSH` 之前 `COMMIT` 都被拒绝（13-7、13-11）。

手册称为错误、但没有说是哪个错误的，会使运行停止：

- 未初始化的 LOB 或 BFILE；未分配的定位器；
- `APPEND`、`ASSIGN` 和 `COPY` 中类型不同；
- 只用于内部 LOB 的地方用了 BFILE，或反之；
- 写入以 READ ONLY 打开的 LOB 或写入 BFILE；
- 关闭没有打开的东西；
- LOB 打开时 `COMMIT`（13-9）；
- 一个语句中混用不同数据库的定位器（13-7）；
- 超过 4 GB 的数量或偏移量（13-7）。

手册没有说明的情况也使运行停止：

- 修改 `ALLOCATE` 给出的、不属于任何表的空 LOB；
- 修改其行没有被锁定的表中的 LOB（锁定由 `FOR UPDATE`，或由给出它的 `RETURNING` 所在的 `INSERT` 或 `UPDATE` 完成，13-5）；
- 在其事务由 `COMMIT`、`ROLLBACK` 或数据定义语句结束之后使用表中 LOB 的定位器（13-3）；
- 打开已经打开的东西。

`ROLLBACK` 丢弃打开着的 LOB（13-9）。

### Pro*COBOL 的 COMMIT

`COMMIT` 的 `COMMENT 'text'` 和 `FORCE 'text' [, integer]` 是二选一，`RELEASE` 写在 `COMMIT [WORK]` 或 `COMMENT` 之后，不在 `FORCE` 之后（G E-11）：
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`。
带 `COMMENT` 的 `COMMIT` 与普通 `COMMIT` 一样结束当前事务；`COMMIT FORCE` 只提交处于 in-doubt 状态的那个事务，不影响当前事务，所以不会关闭 FOR UPDATE 的游标（G 3-17、E-11）。

### DESCRIBE

只填写 Db2 的 `SQLDA`，并带有列名：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` 和 `length` 是 `SQLTYPE` 和 `SQLLEN`，对十进制数是精度和小数位数。不是查询的语句有 `columns = []`。带 `columns` 的条目只用于 `DESCRIBE`，所以 `OPEN` 需要另一个带 `rows` 的条目。如果 `SQLN` 小于列数，只有 `SQLD` 说明这一点；如果数据库会这样做，请加上 `sqlcode = 236`。字符或图形字符的列（`SQLTYPE` 448 到 473）需要其 `ccsid`，它放入 `SQLDATA` 的最后两个字节；对 `FOR BIT DATA` 为 65535。大对象被拒绝（报错）。带描述符的 `OPEN`、`FETCH` 和 `EXECUTE` 需要作为指针的 `SQLDATA` 和 `SQLIND`。长 8 字节、以 `X'0000'` 开头、第 5 和第 6 字节为标志 `X'0001'` 的 `SQLNAME` 描述一个宿主变量数组，第 7 和第 8 字节是其元素个数：行集的 `FETCH` 需要它们，单行的 `FETCH` 填入第一个元素，`EXECUTE ... FOR n ROWS` 从每个数组取 `n` 个。此时最后一个 `SQLVAR` 用于行数，带标志 `X'0002'`。

### Pro*COBOL 的描述符

使用 `--precompiler-option DYNAMIC=ANSI`（或 `MODE=ANSI`）时，Pro*COBOL 自行保存 ANSI 动态 SQL 的描述符（Pro\*COBOL Programmer's Guide 10.2，第 10 章）。没有该选项时它们会被拒绝。

- 接受：`ALLOCATE`、`DEALLOCATE`、`SET` 和 `GET DESCRIPTOR`，`DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`，以及 `EXECUTE` 和 `OPEN` 的 `USING [SQL] DESCRIPTOR`，以及 `FETCH` 的 `INTO [SQL] DESCRIPTOR`。
- 拒绝：`EXECUTE` 和 `OPEN` 的 `INTO DESCRIPTOR`，因为手册没有说明 `RETURNING` 的宿主变量属于哪个描述符。
- 描述符在程序运行期间一直存在；`GLOBAL` 的对所有文件可见，`LOCAL` 的（默认）只对分配它的文件可见。

`DESCRIBE OUTPUT` 需要带 `columns` 的回答，每一列写明数据库对该列的说明：

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` 是数据库给出的类型码：`TYPE_CODE=ORACLE` 时为 Oracle 类型，`TYPE_CODE=ANSI` 时为 Table 10-1 的 ANSI 码或 Oracle 码的相反数。`oracle-length` 是 `LENGTH`，NCHAR 时按字符计，其余按字节计。其余为可选项：

- `precision`、`scale`；
- `nullable`（列可以为 NULL 时为 1）；
- `octet-length`、`internal-length`、`character-set`；
- `national-character`（NCHAR 或 NVARCHAR2 为 2，字符列为 1，其余为 0）。

一列要么写 Db2 的 `type` 和 `length`，要么写这些，不能都写。`DESCRIBE INPUT` 给出 `COUNT` 和绑定变量的名字，即语句文本中的写法。

项的 DATA 按其 TYPE 转换，代码见 Table 11-2（11-12）：`TYPE_CODE=ORACLE` 时用这些代码，`TYPE_CODE=ANSI` 时用 Table 10-1（10-3）的代码或 Oracle 代码的相反数。按值语义时，TYPE 必须在 DATA 之前设置。对 `PIC X(n)` 的宿主变量，与 `EXEC SQL VAR` 给出的相同（4-6 到 4-8）：

- VARCHAR（9）和 VARRAW（15）在数据前有 2 字节的长度字段；
- LONG VARCHAR（94）和 LONG VARRAW（95）有 4 字节的；
- RAW（23）和 LONG RAW（24）则是原样的字节；
- NUMBER（2）是 Oracle 内部格式的字节（4-7），与 `EXEC SQL VAR ... IS NUMBER` 相同：Table 11-2 给它的是 `PIC X(n)`。

VARCHAR2（1）在任何 MODE 下都可用于 `PIC X(n)`。Table 11-2 说的是每个代码对应哪种 COBOL 数据类型（“PIC X(n) when MODE=ANSI”是本身就是 VARCHAR2 的那种），而不是可以设置哪些代码：“you must set the type to be the external type of your host variable”（10-12）。Sample Program 12 只用 DYNAMIC=ANSI，对 `PIC X(80)` 设置 1（10-22 到 10-25），Method 4 的示例也转换成 1（11-16）。8.1.5 到 26 的各版指南表格和示例相同；8.0.5 没有 ANSI 动态 SQL。

输出项在 `FETCH` 之前只需要 TYPE 和 LENGTH，可以设置，也可以来自 `DESCRIBE OUTPUT`。没有 DATA 时，`FETCH` 按 TYPE 和 LENGTH 把每个值保存在项中，`GET DESCRIPTOR ... DATA` 像放入任何宿主变量一样把它复制到自己的宿主变量：对 `PIC X` 数字变成字符，放不下时截断并设置 `SQLWARN1`。指南说输出要“before doing a FETCH”设置，并且“After the FETCH of the output descriptor, use GET DESCRIPTOR to access the returned data”（10-4）；ANSI 的值语义“makes a copy”，只有 `REF DATA` 不是这样（10-5）。Sample Program 12 就是这样做的（10-24、10-25），8.1.5 到 26 的各版指南都一样。

以下内容会被拒绝，因为手册没有说明：

- VARNUM（6）和 DATE（12），它们的 Oracle 内部格式没有对应的 COBOL 数据类型（Table 4-3，4-4）；以及 ANSI 类型 NUMERIC、SMALLINT、REAL、DOUBLE PRECISION、DATE 和 CHARACTER VARYING，因为手册没有说它们对应哪种 COBOL 数据类型；
- `TYPE_CODE=ANSI` 时没有值的 LENGTH（手册中没有默认长度）；VARCHAR2（1）和 LONG（8）以外的 RETURNED_LENGTH，因为它「对定长字符类型未定义」（10-12、10-19）；`PIC S9(9) COMP` 的 RETURNED_LENGTH，10-4 不允许而 10-6 的示例用了它；
- 运行时错误是什么：分配已分配的描述符、释放未分配的描述符（10-10、10-11），n 大于 COUNT 的 SET VALUE n，COUNT 不等于绑定变量个数的描述符用于 OPEN 或 EXECUTE，语句有绑定变量却没有 USING 的 OPEN（10-18），以及不大于 0 的项号（10-11）。Table 8-4 有「07008 invalid descriptor count」和「07009 invalid descriptor index」，但没有说哪些语句给出它们。
  - 查过 8.1.5 到 26 各版 Programmer's Guide（第 10 章、附录 E、Table 8-4）、Release Notes 12.1 到 23、Getting Started 8.1.6 到 10.2、Pro\*COBOL Supplement 和 Pro\*C/C++ Programmer's Guide 1.8，以及 SQL Language Reference 19、23 和 26；
- EXECUTE 和 OPEN 的 INTO DESCRIPTOR，它用于 DML 的 returning 子句（10-17、10-18）：没有手册说明 RETURNING 的宿主变量属于哪个描述符，也没有示例（Programmer's Guide 8.0.5 到 26、SQL Language Reference 19、23 和 26、Pro\*C/C++ Programmer's Guide 19）。

`FETCH ... USING DESCRIPTOR` 按 `INTO DESCRIPTOR` 处理：10-7 的示例写 USING，10-19 的语法写 INTO。

#### Method 4 的 SQLDA

Oracle 动态 SQL Method 4 的 SQLDA 是程序自身声明的一个组项，名字不带冒号和引号（Pro\*COBOL Programmer's Guide 10.2，第 11 章）：

- `DESCRIBE [SELECT LIST FOR] statement INTO group` 和 `DESCRIBE BIND VARIABLES FOR statement INTO group`；
- `OPEN`、`EXECUTE` 和 `FETCH` 的 `USING DESCRIPTOR group`。

这些语句的数据从哪里来：

- `DESCRIBE BIND VARIABLES FOR` 从已准备语句的文本中取得占位符的名字，所以不需要回答。
- `DESCRIBE SELECT LIST FOR` 需要带 `columns` 的回答，与 `DESCRIBE OUTPUT` 相同；对 SQLDA 而言 `nullable` 是必需的，NUMBER 列还需要 `precision` 和 `scale`。
- `OPEN` 和 `EXECUTE ... USING DESCRIPTOR` 从 SQLDA 指向的缓冲区读取绑定变量的值，并按语句文本中的名字匹配回答。
- `FETCH ... USING DESCRIPTOR` 按 SQLDA 给出的类型和长度把各行放入这些缓冲区。

缓冲区，按外部数据类型：

- NUMBER (2)、FLOAT (4)、VARNUM (6)、VARCHAR (9)、ROWID (11)、DATE (12)、VARRAW (15)、RAW (23)、LONG RAW (24)、LONG VARCHAR (94) 和 LONG VARRAW (95) 的缓冲区，格式与 EXEC SQL VAR 给出的相同（11-12 的 Table 11-2 为此指向第 4 章），VARCHAR 等的长度字段在缓冲区之内；在小端规则下这个长度字段按机器的字节序存放，与 EXEC SQL VAR 不同（见下文）。所以未经强制转换的 NUMBER 列按 Oracle 的内部格式取出（11-14）。
- DECIMAL (7) 需要转换格式串：SELDFMT 或 BNDDFMT 中的地址处放 `PP.+SS` 或 `PP.-SS`，长度在 SELDFMTL 或 BNDDFMTL，给出精度和小数位数（11-7、11-8）。格式串只对它读取，因为手册说格式串只用于压缩十进制，负的小数位数会被拒绝。
- 被拒绝：STRING (5) 和 CHARZ (97)，因为 Table 11-2 说它们只用于 EXEC SQL VAR；UNSIGNED (68)，因为该表写明不支持；DISPLAY (91)，因为 SQLDA 中没有它的小数位数。

Method 4 在这里的其他做法：

- SQLDA 按字段名找到（11-4 至 11-10）：SQLDNUM、SQLDFND，以及一张 OCCURS 的表（SELDVAR 或 BNDDVAR），含 SELD*/BNDD* 的 V、FMT、VLN、FMTL、VTYP、I、H-VNAME、H-MAX-VNAMEL、H-CUR-VNAMEL，可选 I-VNAME、I-MAX-VNAMEL 和 I-CUR-VNAMEL。SELDFCLP/BNDDFCLP 和 SELDFCRCP/BNDDFCRCP（保留，为零，11-10）不看。`DESCRIBE statement INTO group` 即 `DESCRIBE SELECT LIST FOR`（11-17）。
- `CALL "SQLADR"` 把 BUFFER 的地址存入 ADDRESS（11-10）；`CALL "SQLPRC"` 和 `CALL "SQLPR2"` 从长度中取出精度和小数位数（11-14、11-15）；`CALL "SQLNUL"` 清除数据类型码的最高位并给出 NULL 状态（11-15）。它们与 SQLDA 一样，在解释器和编译后的程序中都可用。
- DESCRIBE BIND VARIABLES FOR 设置 SQLDFND（多于 SQLDNUM 时为负数，11-5）、占位符的名字及其长度（指示变量的名字也一样，写作 `:NAME:IND`），并把数据类型码设为零（11-11）。`?` 占位符的名字手册没有说，这里写 `?`。比 MAX-VNAMEL 长的名字会被拒绝，因为手册没有说 Oracle 此时写什么（11-9）。带 RETURNING ... INTO 的语句会被拒绝：Method 4 不支持 DML RETURNING（11-1）。
- DESCRIBE SELECT LIST FOR 设置 SQLDFND、名字、Table 11-1 的内部数据类型码（列可为 NULL 时最高位置位，11-8、11-15），以及 SELDVLN：`oracle-length`，NUMBER 时次高字节为精度、低字节为小数位数（11-7、11-14）。手册没有说负的小数位数在那里怎么写；这里低字节是二进制补码的有符号字节。Programmer's Guide 10.1 至 26、Pro*COBOL Supplement 1.8 和 Pro*C/C++ Programmer's Guide 1.8 都没有说。
- SQLPRC 对“某些 SQL 数据类型”给出零（11-15）：这里指小数位数为 -127 的类型，即 11-15 的 Table 11-4 中的 FLOAT、FLOAT(n)、REAL 和 DOUBLE PRECISION；SQLPR2 照样给出。
- FETCH 把字符左对齐、数字右对齐（11-28），指示变量在 NULL 时为 -1，否则为 0，文本被截断时为其长度（11-8）。描述的行中的 NUMBER 按描述中的写法放入字符缓冲区，因为行没有给出列的小数位数：NUMBER(7,2) 列中的 482.50 在那里是 482.5。
- SELDI/BNDDI 中地址处的指示变量按 4 字节的全字写入：Figure 11-1（11-4）声明 PIC S9(4) COMP，11-18 和 11-26 的例子用 PIC S9(9) COMP。EXECUTE 和 FETCH 带 `FOR :n` 时，第 j 项下一行的元素在前一个之后 SELDVLN(j)/BNDDVLN(j) 字节处（11-29），其指示变量在前一个之后 4 字节处，这一点手册也没有说。
- INTEGER (3) 的缓冲区和指示变量按机器的字节序读写，字节序由规则给出（`run.byte-order`）；没有这条规则时程序被拒绝。
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（10.2，11-3；26，GUID-55C667BD），Table 11-2（11-12）在这类平台上对 INTEGER 也给出 COMP5。
  - 因此在 IBM 规则（大端）下，COMP 按 Figure 11-1 工作；在 Micro Focus 规则（小端）下缓冲区用 COMP-5。那里存着 1 的 COMP 缓冲区会被读成 16777216，SQLLIB 也会这样读。
  - 类型不取自缓冲区的 USAGE：SQLADR 只给出地址。
  - COMP-5 的 SQLDA 字段和 COMP 的一样，能存放其字节容得下的任何值，所以 DESCRIBE 为允许 NULL 的列在 SELDVTYP 中设置的高位（11-8）也放得下。
  - 由 `crates/cobaltite-interp/tests/sql/cases.rs` 中的 `oracle_method_4_integer_byte_order` 固定，Java 运行时也运行它；连接数据库时由 `apps/cobaltite-cli/tests/oracle/method4mf.cbl` 固定，它是改用 COMP-5 和 Micro Focus 规则的 `method4.cbl`。
- 这类缓冲区中 VARCHAR (9)、VARRAW (15)、LONG VARCHAR (94) 和 LONG VARRAW (95) 的长度字段，同样按机器的字节序读写。
  - Table 11-2（11-12）的注 2："Include the n-byte length field"。Pro*COBOL 把它声明为 `PIC S9(4) COMP`（10.2，4-21）。
  - `COMP-5=yes` 时预编译器生成的项都是 COMP-5；`COMP-5=no` 时 "precompiled files generally do not run on Intel platforms"（Getting Started for Windows 10.2，2-2）。所以 SQLLIB 按机器的字节序读长度字段。
  - 因此在 Micro Focus 规则下长度字段必须是 COMP-5。`CALL "SQLADR"` 的缓冲区如果是以 2 或 4 字节的 COMP、BINARY 或 COMP-4 项开头的组，不论其中存着什么，都在程序运行之前被拒绝：按字节交换读取时 256 会变成 1，而手册没有说明 `COMP-5=no` 时会怎样。
  - 这里 `PIC X(n) VARYING` 的 -LEN 是 COMP，因为 COMP5 选项被拒绝（见“COMP5 与 FORMAT”），所以在这些规则下交给 `CALL "SQLADR"` 的 VARYING 项同样被拒绝。
  - EXEC SQL VAR 仍是高位字节在前：没有页面说明 `COMP-5=yes` 是否转换程序自己声明的长度字段（"potential host variables"）。
- FLOAT (4) 的缓冲区是程序的 COMP-1 或 COMP-2（Table 11-2，11-12）：IBM 规则下是十六进制浮点，Micro Focus 规则下是二进制浮点（`run.floating-point`）。
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system"（10.2，11-14）。
  - 2026-12-22 之前在所有规则下都按二进制浮点读取。
- 两者都由 `crates/cobaltite-interp/tests/sql/cases.rs` 中的 `oracle_method_4_length_fields` 和 `oracle_method_4_float` 固定，Method 4 之外的 COMP-1 和 COMP-2 宿主变量由 `comp_1_and_comp_2_host_variables` 固定。Java 运行时运行这三个测试，结果逐字节相同。
- 未决：SQLDA 自身的字段（SQLDNUM、SELDV、SELDVLN 等）按其 USAGE 读取，所以小端规则下 COMP 的 SQLDA 也能工作，尽管 11-3 的同一条注释要求那里用 COMP5。这类平台上真正的 SQLLIB 很可能会读错；没有页面说明它的行为，所以这里比 SQLLIB 宽松。
- 占位符个数不等于 SQLDNUM 时的 OPEN 或 EXECUTE 会被拒绝，因为手册没有说此时会怎样。
- 曾在一份 Method 4 字段简表中出现的 SELLN、SELTYP、SELPREC、SELSCL、SELNUL 和 SELNAM，不在 Programmer's Guide 8.0.5 至 26 的任何 Method 4 SQLDA 中：SELTYP、SELPREC、SELLEN 和 SELNAME 是 ANSI 动态 SQL 的项（10-6），SELSCL 和 SELNUL 根本没有出现。

### Pro*COBOL 的 WHENEVER

`WHENEVER` 的作用范围按位置算：一直管到源文件末尾，对它所在程序之后的程序单位中的 SQL 语句也有效，直到同一条件的另一个 `WHENEVER` 取代它（G 8-15、E-69）。它的动作放在语句处，所以其标号所指的段属于语句所在的程序；该程序中没有这个段名时，它未定义。未定义的名字在运行前被拒绝，前提是作用范围内有语句用到它：`DO PERFORM` 在作用范围内的每条语句之后放一个 PERFORM（Pro*COBOL Programmer's Guide 12.2，8-14），适用“the usual rules for PERFORMing a paragraph”（8-15），而动作指向程序单位中没有的东西时，是“at compile or run time”的错误（8-17）；指南和 Error Messages 中都没有预编译器对此的消息，所以报告它的是编译器。作用范围内没有语句时就没有 PERFORM，也不拒绝任何东西。

`DO PERFORM` 或 `GOTO` 指向程序中没有的段时，仍在运行前拒绝，消息说明原因和做法：定义该节或段。没有把拒绝推迟到动作触发时的选项，因为没有编译器接受这样的程序。

- Pro\*COBOL 在那里生成普通的 PERFORM，适用“the usual rules for PERFORMing a paragraph or section”（Programmer's Guide 26，GUID-CA276F71；19c 8.3.9.1，8-15）；`GOTO`“branches to the specified paragraph or section”（GUID-3BA38460；19c 8.3.8.9，8-14）。
- COBOL 编译器把未声明的过程名作为 COBCH0348 拒绝（Visual COBOL 12.0 Messages，ovb1742952362934；SE 4.0 SP2 emsynt 0348）。严重错误是“the compiler will not generate code unless corrected”的错误（SE 4.0 SP2 emsynt）；除非是由指令提升为严重错误的，CHANGE-MESSAGE 不能降低严重错误（Object COBOL Developer Suite 4.2 和 SE 4.0 SP2，cyadir.htm，CHANGE-MESSAGE）。
- 曾考虑为测试替身推迟拒绝，已否决（用户，2026-12-22）：这不是编译器接受的行为，也没有手册依据。
- `cobaltite check` 在运行之前就报告它：ID 为 `check.names.no-procedure` 的错误，文字相同，位置在 WHENEVER 的标号处（程序中有未能理解的文字时为警告，并附说明）。解释器、Java 和原生代码共用这一拒绝：它来自三者都用的 lowering。测试：`whenever_of_pro_cobol`、`check_a_whenever_of_pro_cobol_without_its_paragraph`。查证记录：[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)。

### Pro*COBOL 中作为表的子查询

INSERT、UPDATE 和 DELETE 的表可以是子查询（G E-23、E-40、E-64），它的行就是其基表的行，和视图一样。

按 SQL Language Reference 23（CREATE VIEW 的“Notes on Updatable Views”以及 DELETE），视图的查询有以下内容时，其行只能通过 INSTEAD OF 触发器修改，而子查询没有这种触发器：

- 集合运算符、DISTINCT、聚合或分析函数；
- GROUP BY、ORDER BY、CONNECT BY 或 START WITH 子句；
- 列列表中有子查询。

这些语句的子查询也根本不能带 ORDER BY（DELETE）。数据库会拒绝这样的语句，所以它的答案必须是错误（负的 SQLCODE），给出其他 SQLCODE 的答案是描述文件的错误。

- HAVING 和 GROUP BY 一样处理，因为它的行是分组。
- 聚合函数是该手册列表（“Aggregate Functions”）中的那些，分析函数由 `OVER` 识别。
- `FROM` 中的查询也会检查。

对以下情况，由答案说明发生什么，因为它取决于数据库：连接、其他函数（数据库中可能有用户定义的聚合函数）和表达式的行会怎样。这取决于哪些表是 key-preserved（CREATE VIEW，以及 DELETE 的 ORA-01752）、哪些函数是聚合函数、引用表达式的 UPDATE 做什么（手册只说不能“update base table rows”）。Oracle Database Administrator's Guide 19c 的 24.1.5（“DML Statements and Join Views”）给出同样的规则，UPDATE 为 ORA-01779、INSERT 为 ORA-01776；SQL Language Reference 26（“Using Subqueries”）说子查询可以在 `INSERT`、`UPDATE` 和 `DELETE` 中代替表。所以超过一张表的子查询不被拒绝，由它的答案或数据库决定。

带有 `FOR UPDATE` 或 `FOR READ ONLY` 子句的子查询，或者其中有未被解析的内容（例如 MODEL 子句或 `WITH READ ONLY`）的子查询，手册没有说明其行能否修改。没有数据库时，该语句在执行时被拒绝。

- 关于 `FOR UPDATE`，SQL Language Reference 23（SELECT）只说它“in general not supported on views”，在优化器合并视图时可能成功。
- 只有 [`[database]`](#procobol-的数据库) 的数据库能决定，答案不能代替它。
- Oracle Database Free 23 对其中的 `FOR UPDATE` 和 `FOR READ ONLY` 给出 ORA-00907，对 `WITH READ ONLY` 给出 ORA-42399，对 MODEL 给出 ORA-01732（apps/cobaltite-cli/tests/oracle/subquery.cbl）。

### Pro*COBOL 的语句和指令在这里做什么

这些语句和指令按 Pro\*COBOL 10.2 Programmer's Guide（“G”）执行。每一项都对照过 10.2 和 10.1 的 Guide，在它们说得更多的地方也对照了 Pro\*COBOL 1.8 Supplement 和 Precompilers 1.8 Programmer's Guide（2026-12-16），每一项都有测试。

| 语句或指令 | 在这里做什么 | 页码 | 测试 |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | 只说明预编译器如何工作的，忽略；改变程序行为的，在任何部中都拒绝该程序（[选项](#procobol-的选项)） | G 14-5 至 14-7 | `oracle_options`、`options_of_pro_cobol_in_strict_mode` |
| 单独成行的 `EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | 是指令。Pro\*COBOL 可能自己定义的 CMS、MVS、UNIX 和 VMS，除非由 `--define` 定义，否则拒绝该程序；其他符号视为未定义，并给出提示。除这四个以外，Pro\*COBOL 自己定义哪些符号不得而知 | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | 是 VARCHAR，作为动态语句的文本也一样 | | `varying_of_pro_cobol` |
| 没有指示变量的 NULL | SQLCODE -1405、SQLSTATE 22002，不再放入行；SQLERRMC 见[选项](#procobol-的选项) | G 14-30、7-4、7-7、8-9 | `null_without_indicator`、`defaults_of_pro_cobol` |
| `ROLLBACK TO sp`（带或不带 SAVEPOINT）；`ROLLBACK FORCE` | 不结束任何游标 | G E-56、E-57 | `defaults_of_pro_cobol`、`rollback_force_of_pro_cobol` |
| `COMMIT`、`ROLLBACK` | CLOSE_ON_COMMIT=NO 时只结束 FOR UPDATE 的游标，以及源代码中任何地方用于 CURRENT OF 的游标；为 YES 时结束所有不带 WITH HOLD 的游标。此后对这样的游标 FETCH 需要答案。从 11.2 起，除非 CWH_SQL99=NO，ROLLBACK 也结束 WITH HOLD 的游标 | G 3-11、3-12、5-11、14-11；11.2，What's New xxvii；26，E.14 | `defaults_of_pro_cobol`、`cursors_after_commit`、`cwh_sql99_rollback_closes_held_cursor` |
| ALTER、ANALYZE、AUDIT、COMMENT、CREATE、DROP、GRANT、NOAUDIT、RENAME、REVOKE、TRUNCATE | 像 COMMIT 一样结束游标，失败时也一样。Table 2-1 不是数据定义语句的完整列表，也没有区分 ALTER SESSION | G 3-11、E-57、Table 2-1；SQL Language Reference 23 第 10 章 | `defaults_of_pro_cobol` |
| 对已打开的游标 `OPEN` | 重新打开，MODE=ANSI 时除外 | G 14-22、5-11 | `defaults_of_pro_cobol` |
| 行的结束 | `--sql oracle` 时 SQLCODE 为 +1403，或按 END_OF_FETCH；描述写了 `not-found` 时以描述为准 | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | SELECT INTO 后为 1 或 0；FETCH 后为累计数 | G 8-6 | `defaults_of_pro_cobol` |
| `MINUS`、`START WITH`、`CONNECT BY`；一个或多个表的 `LOCK TABLE` | 解析并执行 | G E-60、3-17 | `start_with`、`sql_of_oracle`、`oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | 文本可以不带引号，也可以是不带冒号的宿主变量 | G E-32、10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`、`DO CALL ... USING`、`STOP`、`NOTFOUND` | 按 Guide 所说（[WHENEVER](#procobol-的-whenever)） | G E-68、8-11 至 8-13 | `whenever_of_pro_cobol` |
| INSERT、UPDATE 和 DELETE 的 `RETURNING ... INTO` | 像 `SELECT ... INTO` 一样返回一行，没有行时为 NOT FOUND | G 5-7、E-23、E-40、E-64、8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | 指定处理 `USING` 中的表的多少个元素（[SQL](#sql)） | G 7-12、E-51、9-21 | `for_of_open`、`open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | 接收函数返回的值及其指示变量 | G E-9、6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`、`COMMIT ... FORCE` | COMMENT 像 `COMMIT` 一样结束当前事务；FORCE 只提交有疑问的事务，保留当前事务（[COMMIT](#procobol-的-commit)） | G E-11、3-17 | `commit_of_pro_cobol` |
| INSERT、UPDATE 和 DELETE 的表的 `PARTITION (p)` | 修改表的该分区中的行 | G E-23、E-40、E-64 | `partition_of_pro_cobol` |
| 作为 INSERT、UPDATE 和 DELETE 的表的子查询 | 像视图一样修改其基表的行（[子查询](#procobol-中作为表的子查询)） | G E-23、E-40、E-64 | `subquery_as_the_table` |
| 表或过程之后的数据库链接 | 与名字区分开（[查找动态 SQL](#查找动态-sql)） | | `database_links` |

### 被拒绝的 Pro*COBOL 语句

以下语句会被拒绝并给出理由，因为手册没有说明它们做什么。“G” 指 Pro\*COBOL 10.2 Programmer's Guide。

- 名字不带引号的 `WHENEVER ... DO CALL`。手册只说这个名字“may have to be in double quotes”（G 8-13），其示例带有引号。8.1.5 到 26 的 Programmer's Guide 都是同一句话和同一示例（8.0.5 没有 DO CALL），11.1 和 26 的日文版也一样（“二重引用符で囲むことが必要な場合があります”）；12.1 到 23 的 Release Notes、Getting Started 指南和 Pro\*COBOL 1.8 Supplement 没有提到它，Precompilers 1.8 Programmer's Guide 中的 DO CALL 是针对 FORTRAN 的。2026-12-21 又在 docs.oracle.com 上查了：26ai、21c、19c、12c、11.2 和 9.2 的 Pro\*COBOL Programmer's Guide 有同一句话（Error Handling and Diagnostics；26ai 的 Embedded SQL Statements and Precompiler Directives：“The subprogram to be executed. It may have to be inside quotes”）；21c 的 Pro\*FORTRAN Supplement 有 `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`，名字是 FORTRAN 的子程序；Pro\*C/C++ 没有 DO CALL。没有一处说明 COBOL 中不带引号的名字是什么。
- `RETURNING ... INTO` 中的宿主变量表。手册没有说明如何使用它们（G 5-7、E-23、E-40、E-64），8.1.5 到 26 的各版本（8.0.5 没有 RETURNING）、FOR 子句和宿主表一章（G 7-12，26 的日文版也是），以及 EXECUTE 的 `INTO DESCRIPTOR` 用来实现 RETURNING 的 ANSI 动态 SQL 的表（26 的“Using Tables for Bulk Operations”）也都没有。19、23 和 26 的 SQL Language Reference 只说多行时值放入“bind arrays”。2026-12-21 又在 docs.oracle.com 上查了：26ai 的 Pro\*COBOL Programmer's Guide 在 DML Returning Clause（Embedded SQL）中仍是同样的话，其 Host Tables 一章只把宿主表列为“input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements”，并说不能与标量混用于“in the VALUES, SET, INTO, or WHERE clause”，没有提到 RETURNING；26ai 的 Pro\*C/C++ Programmer's Guide 对 Host Arrays 说同样的话，对 DML Returning Clause 说“Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL”；26ai 的 SQL Language Reference 对 INSERT、UPDATE 和 DELETE 仍是“in bind arrays”。DML RETURNING 的数组接口是 OCI 的（Oracle Call Interface Programmer's Guide，“Array Interface for DML RETURNING Statements in OCI”），不是 Pro\*COBOL 的。没有一处说明 `RETURNING ... INTO` 中如何使用宿主表。
- 含有 `q'...'` 或 `nq'...'`（Oracle 自带引号的字面量）的语句，无论是否使用 `--strict`。Pro\*COBOL 的指南都没有说明预编译器如何读它们，而 COBOL 的记号在这种字面量中的每个引号处断开，所以其后直到 `END-EXEC` 的内容都不可靠。PL/SQL 从 10.1 起有它们（PL/SQL User's Guide and Reference 10.1 的 2-6）。查找过、没有找到：
  - Pro\*COBOL 1.8 和 8.0.5 到 26 的 Programmer's Guide（PDF 和 HTML，英文和日文），及其 Release Notes 和 Getting Started；
  - Pro\*C/C++ Programmer's Guide 19；
  - 查找的是 `q'[`、`q'{`、`q'(`、`q'<`、`q'!`、`nq'`、"quoting mechanism" 和 "alternative quoting"。

  只看紧接在单引号字符串前的 Q 或 NQ；其他方言和其他预编译器的记号不变（解释器的测试 `q_quotes_of_pro_cobol`）。

### Pro*COBOL 的 REQUEST BEGIN、REQUEST END 和 BOOLEAN

23.6 的 `REQUEST BEGIN` 和 `REQUEST END`（带不带 `AT` 都可以）与其他语句一样，由输入描述给出回答（26 版指南 5.10）。`REQUEST END` 回滚未提交的事务；如果收到了计划维护的通知，或者连接没有响应，`REQUEST BEGIN` 会用新连接替换它。这些是否发生只有数据库知道：所以 `REQUEST END` 之后，`ROLLBACK` 可能关闭的游标可能已关闭，`REQUEST BEGIN` 之后所有游标都是如此，对它们的 `FETCH` 需要自己的回答；表的 LOB 的定位符也不再能确定指向它。有 LOB 打开时它们会停止，因为 `ROLLBACK` 会丢弃它（13-9）。ORACA 不保存它们的文本。

23 的 BOOLEAN 列在回答中写作 `true` 或 `false`。`PIC 9` 得到 1 或 0，`PIC X` 得到“a true or false value”（23 版指南 5.4；表 4-3 列出 `PIC 9(1)` 和 `PIC X(5)`），即 `TRUE` 或 `FALSE` 后补空格，与 BOOLEAN 到 CHAR(n) 的 CAST 一样；`PIC X` 太短时会停止，因为此时 CAST 是错误（SQL Language Reference 23，Boolean Data Type）。`VAR` 的其他外部数据类型对它会被拒绝，描述符也是，因为指南只讲了 C 的描述符的 BOOLEAN（9.18）。`EXEC SQL VAR ... IS BOOLEAN` 的宿主变量把 "TRUE"、"true" 和非 0 整数给作 TRUE，把 "FALSE"、"false" 和 0 给作 FALSE；其他值会停止（4.1.2.24）。表 4-2 没有给 BOOLEAN 长度和代码，所以 `BOOLEAN(n)` 和方法 4 中的 BOOLEAN 会被拒绝。回答的 `with` 中，`true` 和 `false` 按数据库的接受方式匹配文本：SQL Language Reference 23 表 2-6 的字面量（`true`、`yes`、`on`、`1`、`t`、`y` 及其对应值），不分大小写，以及数字。

### Pro*COBOL 的 SQL 中的 SQL99

Pro\*COBOL 某个版本的 SQL 就是同一发行版的 SQL Reference 中的 SQL。在 SQL Reference 8.0 至 26（`reference/oracle`）中检查了 SQL Language Reference 11.1 附录“Oracle and Standard SQL”（表 B-1 至 B-6：Core SQL:2003 和 SQL/Foundation:2003 的可选特性）中语法位于 `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` 或游标查询中的 41 个特性。用 `--strict` 和 `--sql oracle:V` 时，在最早有某个形式的发行版之前的 V 中报告该形式。从 11.1 起，如果它是 SQL99 新增的，没有 COMMON_PARSER=YES 时也报告（11.1 版指南“SQL99 Syntax Support”，2-8 和 14-13）。SQL99 新增的是指：在 SQL Reference 9.0.1 的表 B-1 或 B-2 中（Core SQL:1999，B-3 至 B-7），不在 SQL Reference 8.0 和 8.1.5 关于 SQL92 的说明中（Entry SQL，以及 8.1.5 的表 B-1，B-2），并且有自己的语法，而不是函数调用。测试是解析器的 `forms_of_sql99_of_pro_cobol`；各形式的页码在 `crates/cobaltite-grammars/src/pro_cobol/forms.rs` 中。

| 特性 | 形式 | 最早的发行版 | SQL99 新增 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | 否：SQL92 Transitional 7 |
| E071-03、F302 | `EXCEPT`、`INTERSECT ALL`、`MINUS ALL` | 20 | 否 |
| F051 | `DATE` 和 `TIMESTAMP` 字面量；`CURRENT_DATE`、`CURRENT_TIMESTAMP`、`LOCALTIMESTAMP` | 9.0 | 是 |
| F052 | 间隔字面量 | 8.1.6 | 否：不是 Core SQL:1999 |
| F201 | 转换为内置类型的 `CAST`（8.0 只能转换为集合类型，3-84） | 8.1.5 | 是 |
| F221 | 作为 `INSERT` 和 `UPDATE` 的值的 `DEFAULT` | 9.0 | 是 |
| F261 | 搜索型 `CASE` 8.1.6；简单 `CASE` 9.0；`NULLIF` 和 `COALESCE` 9.0 | 8.1.6、9.0 | 是；`NULLIF` 和 `COALESCE` 否，因为是函数调用 |
| F312 | `MERGE`；只有 `WHEN MATCHED` 和 `WHEN NOT MATCHED` 之一，或带 `DELETE`，10.1 | 9.0、10.1 | 否 |
| F411 | `AT TIME ZONE`、`AT LOCAL` | 9.0 | 否 |
| F421 | `N'text'` | 8.0.5 | 否：SQL92 Intermediate 42 |
| F471 | `VALUES` 中的标量子查询 8.1.7，作为表达式 9.0 | 8.1.7、9.0 | 是 |
| F571 | `IS TRUE`、`IS FALSE` | 23 | 否 |
| S111 | `ONLY` | 9.0 | 否 |
| S151 | `IS OF` | 9.0 | 否 |
| S161 | `TREAT` | 9.0 | 否 |
| T121、T122 | `WITH` | 9.0 | 否 |
| T431、T432 | `ROLLUP` 和 `CUBE` 8.1.5；`GROUPING SETS` 9.0 | 8.1.5、9.0 | 是 |
| T611 | `OVER` | 8.1.6 | 是 |
| T612 | `WITHIN GROUP` 9.0；`WIDTH_BUCKET` 9.0（9.0.1 表 B-2 中的 T612.b） | 9.0 | `WITHIN GROUP` 是；`WIDTH_BUCKET` 否，是函数 |

任何发行版都没有，所以在所有版本中报告：E021-06，`SUBSTRING (... FROM ...)`（只有 `SUBSTR`），以及 E021-11，`POSITION (... IN ...)`（只有 `INSTR`）：11.1 的表 B-2，B-5，9.0.1 至 26 相同；E051-08，`FROM` 中以及 `UPDATE`、`DELETE` 和 `MERGE` 的表之后、表别名前的 `AS`（也是表 B-6 中 F312 和 F591 的例外）：8.0 至 26 的 `table_reference` 中 `t_alias` 前没有 `AS`。

E121-17，`DECLARE CURSOR` 的 `WITH HOLD`，属于预编译器，位于 `FOR` 之前，因此不属于 COMMON_PARSER 所管的游标体：它与语句一起在 8.0.5 之前报告（“Starting with Pro\*COBOL 8.0”，8.0.5 版指南 8-5；Precompilers 1.8 没有 `HOLD`；测试 `versions_of_pro_cobol`）。

连接，即 F041、F401、F402（`USING`）和 F403（10.1 的分区外连接，即连接中的 `PARTITION BY`：其 SQL Reference 的“What's New”第 xxxvi 页和 19-4），作为 SQL99 的连接报告（compatibility.md 的注 ¹⁵）：在 10.1 之后的 11.1 之前报告，从 11.1 起没有 COMMON_PARSER=YES 时报告。

不报告的，因为 Oracle8 SQL Reference 8.0 已经有了，或者没有自己的语法：

- T641，`UPDATE` 的 `SET (column, ...) = (subquery)`（语法图，4-543）。
- F591，`FROM` 中的子查询（4-532）。
- F281，模式为值的 `LIKE`，以及 `ESCAPE`（3-8）。
- T631，只有一个元素的 `IN` 列表：`expr_list`（3-91）。
- T441 和 T621：`ABS`、`CEIL`、`EXP`、`FLOOR`、`LN`、`MOD`、`POWER`、`SQRT`（3-18 至 3-24）；SQL:2003 中 T621 的 `WIDTH_BUCKET` 在 9.0.1 中是 T612.b，见上。
- F831，带 `ORDER BY` 的 `FOR UPDATE`：“FOR UPDATE Clause”（4-503）列出了它“cannot be used with”的结构，其中没有 `ORDER BY`。只是没有说明，所以不报告。
- F441、F442 和 F801，表达式的集函数、带 `DISTINCT` 的和带外部引用的；F481，`IS NULL`（8.1.5 表 B-1 中的 SQL92 Intermediate 48）；F561，完整的值表达式；F555，秒的小数部分，只在 9.0 的日期时间类型和字面量中，作为 F051 和在 `DECLARE TABLE` 中报告：都没有自己的语法。
- E021-04 和 E021-05，`CHARACTER_LENGTH` 和 `OCTET_LENGTH`，Oracle 用 `LENGTH` 和 `LENGTHB` 代替（9.0.1 和 11.1 的表 B-2）：是函数调用，可能是用户自己的函数。

### Pro*COBOL 中 Oracle 自己的 SQL

同样的语句中 Oracle 自己的 SQL 形式也以同样的方式报告：在最早有该形式的发行版之前报告，依据其 SQL Reference 的“What's New”（到 11.2 为止）或“Changes in This Release”（从 12.1 起）以及该语句的语法图（测试 `oracle_sql_of_pro_cobol` 和 `versions_of_pro_cobol`；页码在 `crates/cobaltite-grammars/src/pro_cobol/forms.rs` 和 `pro_cobol.rs` 中）。逐词比较了 SQL Reference 8.0 至 26（`reference/oracle`）：

| 形式 | 最早的发行版 |
| --- | --- |
| `SAMPLE` | 8.1.5（`sample_clause`，7-542；8.0 的 `SAMPLE` 是 `ANALYZE` 的） |
| `ORDER SIBLINGS BY`；`INSERT ALL` 和 `INSERT FIRST` | 9.0（17-10；16-56） |
| `AS OF SCN`、`AS OF TIMESTAMP` | 9.2（18-4、18-6） |
| `VERSIONS BETWEEN`；`MODEL`；`CONNECT BY NOCYCLE`；`CONNECT_BY_ROOT` | 10.1（19-6；19-10；9-3；4-6） |
| `LOG ERRORS` | 10.2（17-44） |
| `PIVOT`、`UNPIVOT`；`SKIP LOCKED` | 11.1（19-7；19-13） |
| 递归 `WITH`：查询名之后的列列表 | 11.2（19-5） |
| `WITH FUNCTION` 和 `PROCEDURE`；`LATERAL`；`CROSS APPLY`、`OUTER APPLY`；查询中的 `OFFSET` 和 `FETCH FIRST` 或 `NEXT`；`MATCH_RECOGNIZE`；`IS JSON`；`JSON_TABLE` | 12.1（19-17；19-22；19-32；19-41；19-44；6-21；7-154） |
| `WINDOW` | 20（第 xxxii 页） |
| `GRAPH_TABLE`；没有 `FROM` 的 `SELECT`；`UPDATE` 和 `DELETE` 的 `FROM` 或 `USING`；`RETURNING` 中的 `OLD` 和 `NEW`；`GROUP BY ALL` | 23 |
| `QUALIFY` | 26 |
| `ORDER BY` 的 `NULLS FIRST`、`NULLS LAST` | 8.1.6（`order_by_clause`，Oracle8i SQL Reference 8.1.6 的 7-580） |
| `FOR UPDATE` 的 `WAIT n` | 9.0（`for_update_clause`，Oracle9i SQL Reference 9.0.1 的 17-11） |
| `CREATE MATERIALIZED VIEW` | 8.1.5（`CREATE MATERIALIZED VIEW / SNAPSHOT`，Oracle8i SQL Reference 8.1.5 的 7-300） |
| `GLOBAL TEMPORARY TABLE` 及其 `ON COMMIT` | 8.1.5（`CREATE TABLE`，Oracle8i SQL Reference 8.1.5 的 7-359） |
| 虚拟列 `GENERATED ALWAYS AS (...)` | 11.1（`virtual_column_definition::=`，SQL Language Reference 11.1 的 12-9） |
| `GENERATED ... AS IDENTITY` | 12.1（`identity_clause::=`，SQL Language Reference 12.1 的 12-13） |
| `PARTITION BY HASH`；`PARTITION BY LIST` | 8.1.5（`hash_partitioning::=`，Oracle8i SQL Reference 8.1.5 的 7-365）；9.0（`list_partitioning::=`，Oracle9i SQL Reference 9.0.1 的 14-15） |
| 表达式上的索引（函数索引） | 8.1.5（`CREATE INDEX`，Oracle8i SQL Reference 8.1.5 的 7-273） |
| 作为条件的 `REGEXP_LIKE` | 10.1（第 xxxix 页，6-27） |
| `LISTAGG ... WITHIN GROUP` | 11.2（5-136） |
| `FROM` 中的 `CONTAINERS`；作为条件的 `JSON_EXISTS` 和 `JSON_TEXTCONTAINS`；带自身子句的 `JSON_VALUE` 和 `JSON_QUERY` | 12.1（19-6、19-9；6-24、6-27；7-162、7-147） |
| 分析视图的 `HIERARCHIES`；`LISTAGG` 的 `ON OVERFLOW`；带自身子句的 `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT` 和 `JSON_OBJECTAGG` | 12.2（19-43；7-191；7-153 至 7-159） |
| `FROM` 中的 `SHARDS`；`FROM` 中的 `ANALYTIC VIEW`；`OVER (HIERARCHY ...)`；作为条件的 `JSON_EQUAL` | 18（第 xxxii 页，19-47；19-41、19-43；5-4；6-26） |
| 带自身子句的 `JSON_MERGEPATCH`、`JSON_SERIALIZE` 和 `JSON_TRANSFORM` | 19（第 7 章第 151、165、177 页，E96310-34） |
| 带自身子句的 `JSON_SCALAR` | 20（7-176） |
| 作为条件的 `TRUE`、`FALSE`、名字或宿主变量（`BOOLEAN`）；带 `USING` 的 `VECTOR_EMBEDDING`；`<->`、`<=>` 和 `<#>` | 23（第 ii 页，第 2 章第 34 页；第 7 章第 490 页；第 4 章第 2 页） |
| 视图的 `WITH READ ONLY`、`WITH CHECK OPTION` | 8.0.5（CREATE VIEW，Oracle8 SQL Reference 8.0.5 的 4-364） |
| `DELETE`、`INSERT` 和 `UPDATE` 的子查询的 `WITH READ ONLY`、`WITH CHECK OPTION` | 8.1.5（DELETE，`dml_table_expression_clause::=`，Oracle8i SQL Reference 8.1.5 的 7-438） |
| `CREATE TABLE` 的 `ORGANIZATION HEAP` 和 `INDEX` | 8.0.5（CREATE TABLE，Oracle8 SQL Reference 8.0.5 的 4-308） |
| 带 `KEEP`、`NOKEEP`、`SESSION` 或 `GLOBAL` 的 `CREATE SEQUENCE`；`SHARING`；`SCALE`、`EXTEND`、`NOEXTEND` 或 `NOSCALE`；`SHARD`、`NOSHARD` 或 `IF NOT EXISTS` | 12.1（`create_sequence::=`，SQL Language Reference 12.1 的 15-97）；12.2、18（15-3）；19（第 3 页） |

`ROLLBACK ... FORCE` 和 `ALTER SESSION SET` 早于 8.0：Precompilers 1.8 指南有它们（附录 F "ROLLBACK (Executable Embedded SQL)"；第 3 章 ALTER SESSION SET），Oracle8 SQL Reference 8.0.5 也有；不带上述选项的 `CREATE SEQUENCE` 同样如此（4-281）。这些以及上表的 `WITH READ ONLY`、`ORGANIZATION` 和 `CREATE SEQUENCE` 各行属于测试 `versions_of_pro_cobol`。

最后几行由测试 `versions_of_pro_cobol` 检查；SQL Language Reference 23ai 的语法图名称所对应的常见 SQL（`SELECT`、DML 和 DDL 都必须理解）由 `common_sql_of_oracle_is_understood`（crates/cobaltite-parser/tests/sql_syntax.rs）测试。

本表中的 SQL/JSON 函数都有语法规则；它们的子句（各按自己的发行版）以及 PL/SQL 禁止在表达式中使用的内容，见 [compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions)。

预编译器的 `FETCH`（`FETCH NEXT C`、`FETCH NEXT ROWSET FROM C FOR n ROWS`）不是行限制子句，分析视图的 `QUALIFY(...)`（12.2）也不是 26 的 `QUALIFY`。语法在表之后接受闪回子句（`AS OF`、`VERSIONS BETWEEN`）和连接的分区，所以它们都不会被当作别名；`CONNECT BY` 的 `PRIOR`、`INSERT ALL` 和 `GROUP BY ALL` 的 `ALL`，以及 `UPDATE` 和 `DELETE` 连接用的 `FROM` 或 `USING` 不是名字，所以不会作为 PL/SQL 保留字报告。

这里原先列为不检查的其余各项，已于 2026-12-19 按各发行版的 SQL Reference 判定（测试 `oracle_sql_of_pro_cobol`）。

报告，因为没有哪个名字有这种语法：

- 带有自身子句的函数调用：括号中紧跟在值后面的单词，或紧挨在字符串前面的单词，如 `JSON_VALUE(D, '$.a' RETURNING NUMBER)`。用户函数的形式是 `name ( [DISTINCT | ALL] expr, ... )`，不能有这些（user_defined_function::=，SQL Reference 9.2 的 6-222）。
- 作为条件的 `REGEXP_LIKE`、`JSON_EXISTS`、`JSON_TEXTCONTAINS` 或 `JSON_EQUAL` 调用。23 之前用户函数不能作为条件："Oracle SQL does not support calling of functions with boolean parameters or returns"（9.2 的 6-222）。
- 单独作为条件的 `TRUE`、`FALSE`、名字或宿主变量，如 `WHERE TRUE` 或 `CASE WHEN :X THEN`：23 之前没有值能作为条件。
- 作为 `FROM` 中的表的 `CONTAINERS(...)` 和 `SHARDS(...)`，以及 `HIERARCHIES (...)`、`ANALYTIC VIEW (...)` 和 `OVER (HIERARCHY ...)`：在各自的发行版之前，表引用和窗口都没有这种形式。

不报告，因为它们可能是名字；预编译器接受它们，由数据库判断：

- 括号中只有表达式的调用，如 `REGEXP_SUBSTR(A, 'x')`、`JSON_VALUE(D, '$.a')` 或 `VECTOR_DISTANCE(A, B, COSINE)`。用户函数的语法相同，"anywhere SQL functions can appear"（9.2 的 6-222）。
- `CONNECT_BY_ISCYCLE` 和 `CONNECT_BY_ISLEAF`（10.1），以及作为值的 `TRUE` 和 `FALSE`（23）。它们都不在之前各发行版的保留字中（9.2 的附录 C，C-1 至 C-4），所以都可以是列或没有参数的函数（Name Precedence，9.2 的 6-224）。
- 从 23 起，作为条件的任何函数调用，因为那时函数可以返回 `BOOLEAN`。

SQL Language Reference 26 第 7 章中其他带有自身子句的函数也同样报告，按其 SQL Reference 首次带有这些子句的发行版（2026-12-19；同一测试，页码在 `forms.rs` 中）。只有表达式的调用不报告，同上。

| 函数或子句 | 首个发行版 |
| --- | --- |
| `TRANSLATE ... USING`、`CHR ... USING NCHAR_CS` | 8.0.5（Oracle8 SQL Reference 8.0 的 3-48、3-25） |
| `EXTRACT (datetime)`，如 `EXTRACT(YEAR FROM D)`；`KEEP (DENSE_RANK FIRST ...)` | 9.0（6-57；6-59） |
| `XMLAGG`、`XMLCOLATTVAL`、`XMLELEMENT` 及其 `XMLATTRIBUTES`、`XMLFOREST` | 9.2（6-210 至 6-217） |
| `FIRST_VALUE` 和 `LAST_VALUE` 括号中的 `IGNORE NULLS` | 10.1（7-79） |
| 带 `USING` 的 `PREDICTION`、`PREDICTION_COST`、`PREDICTION_DETAILS`、`PREDICTION_PROBABILITY`、`PREDICTION_SET`、`CLUSTER_ID`、`CLUSTER_PROBABILITY`、`CLUSTER_SET`、`FEATURE_ID`、`FEATURE_SET`、`FEATURE_VALUE`；`XMLPARSE`、`XMLPI`、`XMLQUERY`、`XMLROOT`、`XMLSERIALIZE`、`XMLTABLE` | 10.2（5-29 至 5-126；5-227 至 5-232） |
| `COLLECT ... ORDER BY`、`PREDICTION_BOUNDS`、`XMLCAST`；作为条件的 `XMLEXISTS` | 11.1（5-49、5-179、5-334；5-344） |
| `RESPECT NULLS`，参数之后或 `LAG`、`LEAD` 中的 `IGNORE NULLS`；`NTH_VALUE` 的 `FROM FIRST` 或 `LAST` | 11.2（5-103、5-124、5-167） |
| `CLUSTER_DETAILS`、`CLUSTER_DISTANCE`、`FEATURE_DETAILS`；带 `OVER` 的数据挖掘函数 | 12.1（7-44、7-48、7-111；p. xxxiii） |
| `DEFAULT ... ON CONVERSION ERROR` 和 `CAST` 中的格式；`VALIDATE_CONVERSION`、`APPROX_MEDIAN`、`APPROX_PERCENTILE`（`DETERMINISTIC`）、`FEATURE_COMPARE` | 12.2（p. xxxvi、7-51；7-395、7-30、7-33、7-119） |
| 带 `PARTITION BY` 和 `ORDER BY` 的 `APPROX_RANK` | 18（7-40） |
| `FROM_VECTOR`、`VECTOR_SERIALIZE`（`RETURNING`）、`VECTOR_CHUNKS`、`TIME_BUCKET`（`ON OVERFLOW`） | 23（第 7 章第 168、493、477 和 412 页） |
| 带 `PASSING` 的 `GRAPHQL` | 26（第 7 章第 194 页） |

该章的其他函数括号中只有表达式或字符串，如 `DATEADD (DAY, 1, D)` 和 `CALENDAR_YEAR (D)`（26）。这些子句中被语法当作名字的词，即 `EXTRACT` 的字段、调用中 `ORDER BY` 之后的 `ASC` 和 `DESC`、数据挖掘函数的 `INTO`，不作为 PL/SQL 保留字报告。

SQL 宏（19）由 `SQL_MACRO` 声明，它 "can appear in the following SQL statement: CREATE FUNCTION Statement"（"SQL_MACRO Clause"，PL/SQL Language Reference 19 第 13 章第 154 页，E96448-09）。程序可以嵌入 `CREATE FUNCTION`（"Creating Stored Subprograms"，Programmer's Guide 19 的 6-16，8.0.5 至 26 相同），因此在那里：

- 19 之前报告 `SQL_MACRO`；
- 21 之前报告 `SQL_MACRO (SCALAR)` 和 `SQL_MACRO (TABLE)`，带或不带 `TYPE =>`（PL/SQL Language Reference 21c 的 14-166）；
- 宏的调用不报告，因为它与任何函数的调用相同：在 `FROM` 中（表宏），或从 21 起在其他函数可以出现的地方（标量宏）。

Pro*COBOL 嵌入 `CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PACKAGE [BODY]`（Pro\*COBOL Programmer's Guide 23，"Creating Stored Subprograms"，6-16，CALL Example，6-18，SQLWARN5，8-10；PL/SQL Language Reference 23，"CREATE PACKAGE Statement"，15-35 到 15-39，和 "CREATE PACKAGE BODY Statement"，15-39 到 15-41）。语法按 PL/SQL 的规则解析包，因此 `:=` 是赋值而不是宿主变量，宿主变量与 PL/SQL 块中一样按名字绑定。数据库收到在最后一个 `END` 之后带分号的文本；与块一样，语法把该分号留在语句之外。测试：`create_package_and_body_of_pro_cobol`（语法）、`create_package_body_of_pro_cobol`（解释器和 Java）、tests/oracle/packagebody。

以下也按决定不报告：

- 按别名或位置的 `GROUP BY`（23）。其语法（名字或常量）与旧发行版相同；23 之前由数据库判断名字，常量作为值；从 23 起，位置只在参数 `group_by_position_enabled` 为 true 时才算，默认为 false（SQL Language Reference 23ai 的 "Changes in This Release" p. ii，以及第 19 章 SELECT 的 "Restrictions on the GROUP BY Clause"）。

### 同一源文件的程序

游标和已准备的语句可以由同一源文件中的所有程序使用，并且一个游标在其中只能声明一次。三种预编译器的文档都这样说明。如果查询带有宿主变量，在 `DECLARE` 所在程序以外的程序中执行 `OPEN` 会被拒绝（报错），因为没有说明此时指的是哪些宿主变量，除非 `OPEN` 带有 `USING`。`USING` 的宿主变量按一一对应给出查询中宿主变量的值，与 Db2 SQL Reference 中的 `DECLARE CURSOR` 相同；在条目中它们仍使用查询中的名字。

### COMMIT 之后，以及 SQLCA

在 `COMMIT` 之后，不带 `WITH HOLD` 的游标，以及在 `ROLLBACK` 之后的任何游标，可能关闭也可能不关闭，取决于数据库。所以此时 `FETCH` 需要自己的条目。出于同样的原因，打开已打开的游标是错误。

`SQLCA` 的拷贝簿必须能被找到，需要 `--preprocess`，内置的则需要 `--sql`。使用 `--sql hirdb` 时，不需要拷贝簿它也存在，因为 HiRDB 的预处理器会加入它；所有程序中是同一个。对于地址为 64 位的方言，它被拒绝（报错），因为其中的数字取决于操作系统。

### Pro*COBOL 的 SQLCA 与回答

MODE=ORACLE 和 ANSI13 时，状态在 SQLCA 中，SQLCA 必须在 SQL 语句的作用范围内（G 2-7、2-20，8.0.5 到 26 各版 Programmer's Guide 都如此）；只有自己的 `SQLCODE` 而没有 SQLCA 的程序会被拒绝。只有 8-9 暗示另一种情况（「if you have explicitly declared SQLCODE and not included SQLCA」），而那是关于 SQLGLM 的。

- NESTED=YES（默认）时，`EXEC SQL INCLUDE` 给出的 SQLCA、ORACA 和 SQLDA 是 GLOBAL，所以没有自己 SQLCA 的嵌套程序也有它们（2-17、14-23）。
- 程序自己声明的按写法处理，NESTED=NO 时都不是 GLOBAL。
- `EXEC SQL INCLUDE SQLCA.ANX` 给出 EXTERNAL 的 SQLCA（2-20）；这个名字的文件先于 `SQLCA.cpy` 被找到。

#### ORACA

ORACA=YES 时，每条语句之后填写 ORACA（8-17 至 8-21）；这时 ORACA 必须在语句的作用范围内，来自 `EXEC SQL INCLUDE ORACA`（14-24），否则程序被拒绝。ORACA=YES 和 NO 可以像下面其他选项那样给出，也可以写在源代码的 `EXEC ORACLE OPTION` 中，从该处起作用到文件末尾（14-6）。

- ORASTXTF 决定何时保存语句文本：0 从不，1 在 SQLERROR 时，2 在 SQLERROR 或 SQLWARNING 时，3 总是（8-19）；其他值会使程序停下，因为手册没有说明。
- ORASTXTC 存放 `CALL "SQLGLS"` 给出的字节，最多 70 个，ORASTXTL 是整个文本的字节数（19, 8.4.5.8, 8-22：“At most, the first 70 characters of text are saved”，存入 Figure 8-3 的 PIC X(70)）。
  - 因此编码中有两种码位的字符保持源程序的码位，文本在字符之前截断，解释器、编译后的程序和 Java 相同（T0315）。
  - 这些字节未知，或有 NLS_LANG 字符集没有的字符时，这些字段成为未知，而不像 SQLGLS 那样拒绝：语句照常执行，读取它们的程序停下。这样的字符在 70 个字节之后时，只有 ORASTXTL 未知。包含它们的 ORASTXT 和整个 ORACA 也未知（测试 `oraca_groups_with_orastxtc_not_known_8_22`）；Java 在那里同样停下，但报出的是字段名而不是组名（Java 尚未对应）。
  - 测试：`orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` 和 `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；tests/compile/sql-oracle-orastxtc-sjis.cbl（cobaltite-cli，编译后与 `run` 相同）；`oraca_text_not_known_stops_a_compiled_program_8_22`（cobaltite-cli tests/compile.rs：编译后的程序在该语句处停下）。
- CONNECT、FETCH、COMMIT 和 ROLLBACK 由 Pro\*COBOL 解析，所以不保存其文本（8-20）。EXECUTE IMMEDIATE、PREPARE、EXECUTE、OPEN 以及其他送给 Oracle 的语句保存文本；方法 2 和 3 的示例在 EXECUTE 或 OPEN 失败后显示已准备语句的文本（9-11 至 9-17）。对 CLOSE、DESCRIBE 等，手册没有说 Oracle 是否解析它们，所以之后文本各字段为未知。
- ORASFNMC 是源文件名（不含文件夹），最多 70 字节，ORASFNML 是存入的字节数（19, 8.4.5.9, 8-23：「At most, the first 70 characters are stored」）。ORASLNR 是 `EXEC SQL` 开始的行（手册说「at (or near)」，8-20）。
  - 字节是文件名在源程序编码中的字节，与字面量相同，在字符之前截断；与 NLS_LANG 无关，因为 SQLLIB 填写 ORACA 时只有 Pro\*COBOL 生成的程序含有这个名字。手册没有说是哪些字节；解释器、编译后的程序和 Java 做法相同（T0319）。
  - 70 字节内的字符在该编码中没有码位或有多个码位（≒，Shift_JIS 的 X'81E0' 和 X'8790'）时，两个字段都无法得知：语句照常执行，读取它们的程序停止。Java 拒绝编码不是 UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII 时的非 ASCII 文件名。
  - 测试：`orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；`orasfnmc_in_the_encoding_of_the_source_compiled_8_23`（cobaltite-cli tests/compile.rs，Shift_JIS 的 顧客更新.cbl，编译后与 `run` 相同）。
- 游标缓存的统计（ORAHOC、ORAMOC、ORACOC、ORANOR、ORANPR、ORANEX）是 SQLLIB 与数据库交互的结果，而这里没有数据库：设置它们的 COMMIT 或 ROLLBACK 之后（8-20），它们为未知。
- ORACCHF、ORADBGF 和 ORAHCHF 只让 SQLLIB 自检，这里不起作用。
- ORACAID 和 ORACABC 保持程序中的值，因为手册没有说 SQLLIB 何时设置它们。

编译后的程序无法把字节标为未知，所以在那里读取这类字段的程序会在该字段变为未知时停下并说明原因。

#### 警告与截断的文本

回答可以设置 SQLCA 的 SQLWARN2 到 SQLWARN4 标志（8-8、8-9），此时也设置 SQLWARN0：

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # 组函数忽略了 NULL
```

- 文本被截断时设置 SQLWARN1，SQLWARN5 到 7 已不再使用。
- `WHENEVER SQLWARNING` 也针对 SQLWARN0，即使 `sqlcode = 0`（8-11）。
- 比宿主变量长的文本会被截断，其长度放入指示变量；对 `PIC N` 和 `PIC G`，两者都按字符计（4-30）。

#### 数字

- 对宿主变量过大的数字是 Oracle 的错误，SQLSTATE 为 22003，ORA-01438 或 ORA-01455（4-31，Table 8-4，8-24），指南没有区分是哪一个：回答必须以 `sqlcode` 和 `sqlstate` 给出它，带有这种数字的行会被拒绝。
- `PIC N` 发送的是它的字符。
- 给字符宿主变量（`PIC X`、`VARCHAR`，以及 `EXEC SQL VAR` 的 CHAR、CHARF、LONG、LONG VARCHAR、VARCHAR 和 VARCHAR2）的数字变成它的字符，左对齐并补空格；放不下时用科学记数法，如指南的例子：123456789 放入 6 个字符为 `1.2E08`（12.2 的 4-8；从 Precompilers 1.8 指南到 26 都相同）。
- 给 `COMP`、`COMP-4`、`COMP-5`、`BINARY`、`COMP-3` 或 `PACKED-DECIMAL` 宿主变量（指南把它们声明为 INTEGER 和 DECIMAL，12.2 的 Table 4-6，4-12）的数字，如果小数位比变量多，多出的小数被去掉：“digits after the decimal point are truncated”（4-5、4-6）。
- `rows` 中和来自数据库的数字最多可有 38 位、指数从 -130 到 125，与 Oracle 的 NUMBER 相同（SQL Language Reference 23，2-12）；超出的被拒绝。

指南没有说明的会被拒绝：

- 数字转为字符时：-1 和 1 之间的数在小数点前是否有 0，在有区别时省去的数字是四舍五入还是截断，三位的指数，比例子的形式 `d.dEdd` 还短的宿主变量，以及终止符可能计入长度的 CHARZ 和 STRING；
- 对数字 `DISPLAY` 项去掉小数，指南没有说明。

#### 字符集

Pro*COBOL 按 NLS_LANG 的字符集接收宿主变量的文本，`PIC N` 的文本则按 NLS_NCHAR 的字符集，未设置 NLS_NCHAR 时按 NLS_LANG 的（12.2，4.9.7，4-33 和 4-34）。

- 描述文件在 `environment` 中给出它们，如 `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }`；`NLS_LANG = false` 表示未设置，这时它是 AMERICAN_AMERICA.US7ASCII（Database Globalization Support Guide 19 和 23，“Choosing a Locale with the NLS_LANG Environment Variable”）。
- 宿主变量的字节按该字符集读写，与源程序的编码无关；只有 ASCII 的文本两者都不需要。
- 支持的字符集为 US7ASCII、AL32UTF8、UTF8（拒绝 U+FFFF 以上的字符）、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE，以及用于 NLS_NCHAR 的 AL16UTF16。NLS_LANG 必须写明字符集，因为不使用各语言的默认字符集。
- 这里 `PIC N` 存放 UTF-16，所以其字符集必须是 AL16UTF16，其他的会被拒绝。

`PIC N` 宿主变量作为 NVARCHAR2（国家字符文本）发送给数据库，由数据库转换为其国家字符集。CHARSET_PICN=NCHAR_CHARSET 是默认值，也是唯一接受的值，它把“the PIC N bind or define buffer”按服务器端的国家字符集转换（Developer's Guide 26，14.8.5；12.2，4.9.6.2，4-34）。

- 因此它的每个字符都能到达数据库，包括 NLS_LANG 字符集没有的字符，如 JA16SJIS 下的 é 或 U+1F600。PL/SQL 块返回给它的值也完整返回。
- PL/SQL 解释器（绑定变量在那里是 NVARCHAR2，块中的 SQL 里也是，例如 `INSERT ... VALUES (:K)`）、编译后的程序和 Java（`setNString`）都相同。
- COBALTITE_DATABASE_LOG 的日志把它的值写成其 AL16UTF16 的字节 `["bytes","00E9"]`，类型为 `National`。
- 拒绝：PL/SQL 块中的 `PIC N` 宿主表，因为还不绑定国家字符文本的 PL/SQL 表；`PIC N` 数据项作为描述符中项目的 DATA，无论其 TYPE 是什么，因为 Table 11-2（10.2，11-12）没有给 `PIC N` 任何 Oracle 类型：字符类型用于 `PIC X(n)`，NUMBER（2）用于存放其字节的 `PIC X(n)`。
- 只有绑定变量接受 `PIC N` 数据项，因此它的字符不会被当作 NLS_LANG 字符集的字符使用：预编译器拒绝把 `PIC N` 用于 LOB FILE SET 的 DIRECTORY 和 FILENAME（13-7、13-15）、SET DESCRIPTOR 的 CHARACTER_SET_NAME（10-12、10-13）以及 VAR，因而也拒绝 VAR ... IS BOOLEAN（4-34）。
- 测试：`national_texts_are_al16utf16_4_32` 和 `texts_are_bytes_of_the_connection_guid_372a5104`（sql/database.rs）、`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` 和 `pic_n_is_refused_where_no_bind_takes_it_14_8_5`（cobaltite-interp tests/sql/cases.rs），以及使用 Oracle Database Free 的 `pic_n_goes_as_nvarchar2_14_8_5`（sql/oracle.rs，以 JA16SJIS 连接）、tests/oracle/picn-nvarchar2.cbl（run、编译、PL/SQL 解释器与数据库并用、Java）和 tests/oracle-refused/picn-table-block.cbl、picn-descriptor-number.cbl。

数据库放入 `PIC N` 宿主变量的值也以国家字符集传来，因为 CHARSET_PICN=NCHAR_CHARSET 按它定义 PIC N 缓冲区（26，14.8.5；12.2，4-34 的 4.9.6.2）。所以 VARCHAR2 中的 é 或 U+1F600 完整地传来，而 NLS_LANG 的字符集会换成别的字符（JA16SJIS 把 é 变成 `e`，把 U+1F600 变成 X'8148'）。

- SELECT INTO 和 FETCH：放入 `PIC N` 的每一列都定义为 NVARCHAR2，由数据库转换为国家字符集；数据库变成字符的 DATE、RAW 或 BINARY_FLOAT 也一样。对游标，OPEN 定义程序中任何 FETCH 放入 `PIC N` 的列。
- 这个 NVARCHAR2 的大小以字符计，与列的字节数相同（Java：文本绑定的大小），所以 VARCHAR2(2 CHAR) 中的 é 和 U+1F600（三个 UTF-16 代码）不会被截断。
- PL/SQL 块或存储过程打开的游标变量“as you would from a static cursor”地取出（10.2，6-25）。它的列由块定义，所以它的第一个 FETCH 在取出任何行之前重新定义它放入 `PIC N` 的列；再次打开后重新开始。
  - Rust：打过补丁的 `oracle` crate 的 `ResultSet::define`（vendor/oracle/README.cobaltite.md）。
  - Java：驱动以数据库转换好的 Unicode 字符给出 CHAR 数据，由 `getNString` 读取。驱动不会再次定义游标变量的列（“ORA-17028: Cannot do new defines until the current ResultSet is closed”，用 ojdbc11 23.26.4 实测），因此 DATE、BINARY_FLOAT 或 BINARY_DOUBLE 被原样送回数据库，由数据库用 CAST 转换为 NVARCHAR2；RAW 由 Java 写成十六进制数字（`CobolDatabase.convertedCell`，[java.md](java.md)，T0344）。
  - COBALTITE_DATABASE_LOG 的日志写 `nationals`，带游标和这些列的列表。
- RETURNING ... INTO `PIC N`：NVARCHAR2 的绑定变量。Java 注册为国家字符 form of use（`setFormOfUse`）的 VARCHAR，并用 `getNString` 读取，因为 JDBC 驱动在这里拒绝 NVARCHAR（ORA-17068，用 ojdbc11 23.26.4 实测）；所以在 JA16SJIS 数据库上 NVARCHAR2 列的 é 也保持不变，与 `run` 相同。
- PL/SQL 解释器与数据库并用、编译后的程序和 Java（使用国家字符 form of use 的 `defineColumnType`、`getNString`）都相同。不是数据库字符的字节按 Oracle 的转换传来：AL32UTF8 的 X'FF' 成为 U+FFFD（在 Oracle Database Free 23.26.4 上实测）。COBALTITE_DATABASE_LOG 的日志在有这样的列时给 `open` 加上这些列的列表，`returning` 的这种列写作 `National`。
- 在取出任何数据之前拒绝：
  - LONG、LONG RAW 或 CLOB 放入 `PIC N`，它们不按国家字符定义，会以 NLS_LANG 的字符集传来（TO_NCHAR 使其成为国家字符），Rust 和 Java 的消息相同；
  - 同一游标的另一个 FETCH 放入 `PIC N` 的列，FETCH 放入 `PIC X`，因为 OPEN 以国家字符而不是 NLS_LANG 的字节取得它；
  - 另一个 FETCH 放入 `PIC N` 的游标，FETCH 到 ANSI 描述符或 SQLDA，理由相同；
  - 游标变量的后续 FETCH 把其第一个 FETCH 放入 `PIC N` 的列放入 `PIC X`，与游标相同；
  - NLS_LANG 的字符集缺少数据库的字符（既不是 Unicode，也不是数据库的字符集）时，游标变量的后续 FETCH 把其第一个 FETCH 没有放入 `PIC N` 的列放入 `PIC N`，因为该列没有按国家字符定义，以 NLS_LANG 的字符集传来。
- 到来时拒绝：NLS_LANG 的字符集缺少数据库的字符时，GET DESCRIPTOR 把 ANSI 描述符的 CHAR 数据放入 `PIC N`。描述符按其 TYPE 以该字符集取得它（10.2，10-4），所以 Oracle 已经替换了那些字符。Java 也相同，它标记驱动以 NLS_LANG 字符集给出的 CHAR 数据文本。
- 不属于此情况：方法 4 把 SELDVTYP 指定的外部数据类型的字节写入 SELDV 的项目（11-12，表 11-2），该表中没有国家字符的代码，所以那里没有任何值作为 `PIC N` 宿主变量接收。
- 测试：`pic_n_is_fetched_in_the_national_character_set_14_8_5`（sql/oracle.rs，以 JA16SJIS 连接）、tests/oracle/picn-receive.cbl（SELECT INTO、FETCH 和 RETURNING；run、编译、PL/SQL 解释器与数据库并用、Java），tests/oracle-refused/picn-clob.cbl、picn-longraw.cbl、picn-fetch-mixed.cbl、picn-descriptor-mixed.cbl、picn-descriptor-char.cbl、picn-variable.cbl、picn-variable-mixed.cbl 和 picn-variable-clob.cbl（Java 也是），tests/oracle/picn-curvar.cbl（块和存储过程的游标变量、两次 FETCH、再次打开；run、编译和 Java）以及 picn-curvar-date.cbl、picn-curvar-raw.cbl、picn-curvar-bfloat.cbl 和 picn-curvar-bdouble.cbl（NLS 格式的 DATE、十六进制数字的 RAW、1.5E+000 的 BINARY_FLOAT 和 BINARY_DOUBLE；Java 中相同）、picn-binary.cbl（游标和 SELECT INTO 的 BINARY_FLOAT 和 BINARY_DOUBLE，以及 NULL），以及在 JA16SJIS 数据库上的 tests/oracle-sjis/picn-8790.cbl（VARCHAR2 中的 X'8790' 放入 `PIC N` 是 U+2252，用 NLS_LANG 的字节则无法与 X'81E0' 区分）、picn-variable-8790.cbl（经由游标变量的同一情况）和 picn-returning.cbl（RETURNING 带 é 的 NVARCHAR2），run、编译和 Java。
- 为宿主变量截断的文本在客户端字符集的字符之前截断，指示变量得到以该字符集字节计的长度，与真实 Oracle 相同（tests/oracle/nls.cbl）。
- SQLERRMC 存放错误消息的开头，SQLERRML 存放其长度，都以该字符集的字节计，并在字符之前截断；`CALL "SQLGLM"` 的 MSG-TEXT 和 MSG-LENGTH 也是如此（19，8.3.4.4，8-11；10.2，8-9、8-10）。消息不全是 ASCII 时，描述文件需要给出 NLS_LANG（测试 `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`）。
- 对其他预编译器，编码不是 UTF-8 时不是 ASCII 的文本会被拒绝。

Globalization Support Guide 没有给出日文字符集的对应表，只说 JA16SJISTILDE 和 JA16EUCTILDE 与 JA16SJIS 和 JA16EUC 的区别在于波浪线和波浪号（19 和 23，Table A-4，GUID-9529D1B5）；19 版指南说 Oracle "does not document individual code page layouts"（GUID-344E34CA）。因此采用 Oracle AI Database 26ai Free 23.26.4.0.0 的对应，对每个码位和 BMP 的每个字符都取得了（用 UTL_I18N，部分也用设置了 NLS_LANG 的 SQL*Plus）：

- JA16SJISTILDE 是 Windows 的 Shift_JIS，含 NEC 和 IBM 扩展字符以及用户自定义字符（X'F040' 到 X'F9FC'，即 U+E000 到 U+E757），JA16SJIS 与之相同，只是 X'8160' 为 U+301C 而非 U+FF5E。
- JA16EUC 含 JIS X 0208、半角片假名和 JIS X 0212，X'A1C1' 为 U+301C（JA16EUCTILDE 中为 U+FF5E），X'A1C2' 为 U+2016，X'A1DD' 为 U+2212，不含 NEC 和 IBM 的行。
- 字符转换为它的码位，另有一些如 Oracle 那样转换为相近字符的码位（U+FF5E 和 U+301C 都到 X'8160'，U+2016 到 X'8161'，U+00A5 到 X'5C'，U+00C0 到 X'41'），其他字符转换为替代字符 X'8148' 或 X'A1A9'；不是字符的字节为 U+FFFD。
- 以下会被拒绝：Shift_JIS 的 X'EAA5' 到 X'EAFC'，对其中一些 Oracle Free 给出的字符并不是对应关系，以及它转换成这些字节的字符（如 U+00EA）；还有 JA16EUC 中不构成一个编码的字节，这些未经实测，因为 Oracle 不公开其字符集的编码布局（GUID-344E34CA）。
- 缺少第二个字节的 JA16SJIS 首字节按 Oracle 的转换来处理：在 NLS_LANG 为 JA16SJIS、数据库为 AL32UTF8 时经 OCI 对全部 55 个首字节实测，服务器为 JDBC 转换成 UTF-8 时也一样（GUID-B53EF51C）。PL/SQL 解释器和描述文件的应答得到的就是这样的文本，Java 按字符发送的也是这样（`CobolSql.sjisLeadWithoutTrail`，T0337），它在其他字符集的数据库上也拒绝单独的首字节，而 Oracle 会把它变成 NULL（tests/oracle `sjiscut`）；数据库与 NLS_LANG 字符集相同时字节保持原样，因此在那里使用 PL/SQL 解释器时这种文本会被拒绝（GUID-372A5104）。
  - 后面跟着不能跟随它的字节（X'00' 到 X'3F'、X'7F'、X'FD' 到 X'FF'）时，两个字节合成一个 U+FFFD：X'822041' 为 U+FFFD A。
  - 在文本末尾时被丢弃：X'4182' 为 A。
  - 在 PICX=VARCHAR2 的 `PIC X`（以及 `EXEC SQL VAR` 的 VARCHAR2 和 STRING）末尾空格之前的首字节，去掉空格后就在末尾，因此被丢弃：Cobaltite 先从字节中去掉空格再读出字符，与 Pro\*COBOL 在发送前去掉空格一致（PICX=VARCHAR2，10.2，4-23，14-25）。`PIC X(4)` 的 X'82A08220' 为あ；`PIC X(2)` 的 X'8220' 成为单独的 X'82'（T0342）。
  - 拒绝：单独一个首字节，Oracle 把它变成 NULL，而 NLS_LANG 字符集的数据库会保留它；以及与空格一起读出的空格之前的首字节，例如 PICX=CHARF（默认）的 `PIC X` 和 `EXEC SQL VAR` 的 CHARF。它们会发送空格（4-23，T0352），在 AL32UTF8 的数据库中 Oracle 把首字节和第一个空格转换成 U+FFFD（tests/oracle `sjiscut`：`PIC X(2)` 的 X'8220' 存为 X'EFBFBD'），而 NLS_LANG 字符集的数据库保留这些字节，这里读出的字符无法表示它们。
  - 使用 PL/SQL 解释器时，不能后接字节之前的首字节也被拒绝：X'822041' 是 U+FFFD A，Oracle 在 AL32UTF8 的数据库中存为 X'EFBFBD41'（tests/oracle `sjiscut`），而 NLS_LANG 字符集的数据库保留 X'822041'，持有字符的解释器不知道这些字节。测试：tests/oracle-refused 的 `sjiscut-fffd-interpreter` 和 `sjiscut-fffd-block-interpreter`（T0342）。
  - 测试：`a_first_byte_without_its_second_t0335`（sql/nls.rs），`blanks_go_before_the_characters_are_read_14_25`（解释器和 Java），tests/oracle 的 `sjisend` 和 `sjispad`（也用 PL/SQL 解释器）、`sjislead` 和 `sjiscut`（PICX=CHARF 时 `PIC X(2)` 的 X'8220' 为 U+FFFD）（[证据](evidence.md#ja16sjis-first-byte)）。
- 数据库与 NLS_LANG 都是 JA16SJIS 时，Shift-JIS 各表不一致的编码（X'8160'、X'815F'、X'817C'、X'8191'、X'8192'、X'81CA'）、用户自定义字符 X'F040' 和 X'F9FC'，以及不是字符的字节，无论用 SQL 还是从宿主变量写入，取回时在 `run` 和编译后的程序中都保持原来的字节，与数据库保存的一致（GUID-372A5104）。Java 从查询的 CHAR 和 VARCHAR2 列按原样取得这些字节，由服务器给出（UTL_RAW.CAST_TO_RAW，GUID-E837A246，T0337），并在 SQL 语句中把宿主变量的字节作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送（T0350）；经由 RETURNING、块和 LONG 列仍取得字符，在那里文本末尾的首字节尚看不到，服务器为 JDBC 驱动转换成 UTF-8 时会丢掉它（GUID-B53EF51C）。测试：tests/oracle-sjis 的 `round-*`、`invalid-*` 和 `raw-*`，`jdbc_gets_what_the_server_converts_guid_b53ef51c`（[证据](evidence.md#ja16sjis-round-trip)）。

#### 会话的语言和地区

有数据库时，每个会话在 CONNECT 之后取描述文件中 NLS_LANG 的语言和地区，没有 NLS_LANG 时取实例的，Rust 和 Java 相同。OCI 读取的进程环境和 JDBC 驱动采用的 JVM locale 都不起作用。CONNECT 之后由一个块设置它们（`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`），并查询数据库的字符集。

- 它们决定数据库消息的语言、星期和月份的名称，以及日期和数字的默认格式（Database Globalization Support Guide 19，“Choosing a Locale with the NLS_LANG Environment Variable”，GUID-86A29834；“Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session”，GUID-7ADAF88C）。
- NLS_TERRITORY 也决定 NLS_DATE_FORMAT、NLS_NUMERIC_CHARACTERS 和 NLS_CURRENCY，所以 SQL 中日期的文本以及文本和数字之间的转换按描述文件的地区进行。数字的宿主变量按 NUMBER 发送，不受地区影响。
- 没有语言（`_JAPAN.JA16SJIS`）时如手册所述为 AMERICAN；只有字符集（`.JA16SJIS`）时为 AMERICAN_AMERICA（Oracle 的 NLS_LANG FAQ 第 5 项；SQL*Plus User's Guide 19，11.2）。
- NLS_LANG 未设置（`false`）或不在描述文件中：取实例的值，即 NLS_INSTANCE_PARAMETERS 的 NLS_LANGUAGE 和 NLS_TERRITORY。客户端只在“the client is OCI-based and the NLS_LANG client setting (environment variable) is defined”时覆盖它们（Database Reference 19，NLS_LANGUAGE GUID-0DD64F19，NLS_TERRITORY GUID-161ABCAF；“Overriding Language and Territory Specifications”，GUID-1344B558）。JDBC 驱动则会采用 JVM 的 locale（Installation Guide 19，GUID-78A71337）。
- 没有地区（`JAPANESE.JA16SJIS`、`JAPANESE_.JA16SJIS`）时拒绝：手册说它“is derived from the language value”，但没有手册说是哪个地区（[evidence.md](evidence.md#procobol会话的语言和地区t02492026-12-23)）。
- 手册 Table A-1 和 A-3 中的名称只含字母和空格；含引号或句点的名称被拒绝。
- 测试：`session_language_and_territory_from_nls_lang_guid_86a29834`（crates/cobaltite-description），以及用 Oracle Database Free 的 apps/cobaltite-cli/tests/oracle/nlssession.cbl。

#### 与数据库相同的字符集

Cobaltite 像 OCI 为 Pro\*COBOL 所做的那样，以 NLS_LANG 的字符集连接 Oracle Database，宿主变量的字节原样发送、原样接收。该字符集与数据库的相同时，Oracle 不做任何转换：字节原样存储，取回的也是数据库中的字节（Database Globalization Support Guide 19，“Should the NLS_LANG Setting Match the Database Character Set?”，GUID-372A5104）。字符集不同时由数据库转换。

- 以该字符集传送的有：语句文本；CHAR、VARCHAR2、LONG 和 CLOB 数据的值（绑定变量、绑定到 PL/SQL 表的宿主表元素、行、块和 RETURNING 返回的值、LOB READ 和 WRITE 的分段）；DESCRIBE 的列名（也以该字符集写入 Method 4 的 SQLDA，11-9）；错误消息（ODPI-C `dpiCommonCreateParams.encoding`；[vendor/oracle/README.cobaltite.md](../../vendor/oracle/README.cobaltite.md)）。NCHAR、NVARCHAR2 和 NCLOB 数据，以及作为 NVARCHAR2 发送的 `PIC N` 宿主变量（见[字符集](#字符集)），仍为 UTF-8。
- 从其字符转换回来后字节不同的码位，也原样到达数据库：NEC 第 13 区的 X'8790'（U+2252，X'81E0' 也是它）、X'ED40'（U+7E8A，X'FA5C' 也是它），以及不是字符的字节。宿主变量的值和 LOB WRITE 的片段以数据项的字节发送；LOB WRITE 发送 AMOUNT 个字符的字节（10.2，13-17）。测试：`lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33`（cobaltite-interp tests/sql/cases.rs）、`the_bytes_of_the_first_characters_13_17`（sql/nls.rs），以及使用 Oracle Database Free 的 tests/oracle/lobvarchar.cbl（AL32UTF8：VARCHAR 的 AMOUNT 1 存入 あ 的三个字节，LENGTH 为 1，用 DUMP 显示）。
- 数据库返回的内容也保持为字节：行和 FETCH 的 CHAR 数据、块和 RETURNING 返回的值、LOB READ 的片段、DESCRIBE 的列名，以及 SQLERRMC 和 CALL "SQLGLM" 中的错误消息（12.2，4-33；10.2，8-9）。
  - `PIC X` 或 VARCHAR 宿主变量，以及字符类的外部数据类型，原样得到这些字节，按字符集读取码位的方式在字符之前截断，不会截在字符中间（4-19）；指示变量和 SQLERRML 按字节计数。数据库为 JA16SJIS 时它保留字节，X'8790' 以 X'8790' 返回；AL32UTF8 的数据库存的是 U+2252，返回 X'81E0'（`texts_go_as_bytes_guid_372a5104`）。
  - 数值以及 EXEC SQL VAR 的 NUMBER、VARNUM 和 DATE 得到字符，严格读取：不是字符的字节，或不是其字符唯一码位的码位，予以拒绝，因为字符无法确定。
  - Cobaltite 内部不再有代表字节的字符：私用平面 15 和 16 的字符是普通字符，字符集没有它时，按 Oracle 的转换放入替换字符（JA16SJIS 的 X'8148'）。在 Oracle Database Free 23.26.4 上对 U+100041、U+F0000、U+1F600 和 U+0E01 实测，UTL_I18N.STRING_TO_RAW 和以 JA16SJIS 连接都给出该值（[证据](evidence.md#plane16-ja16sjis)）；测试 `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）。
  - CHARSET"EBCDIC" 时，数据库的文本是 ASCII 的转换为 EBCDIC，与描述文件的文本相同；其他的予以拒绝。测试：`texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t`（given.rs）。
  - 绑定到 PL/SQL 表的宿主表，块返回的元素同样是字节，与 OCI 给出的一致（10.2，6-10 至 6-13）。Oracle Database Free 测试：tests/oracle/samecharset-table.cbl（AL32UTF8，PICX=VARCHAR2：VARCHAR2 列的 X'E38182FF' 原样进入元素，作为 あい 发送的元素原样返回；`run` 和编译后相同）。此处拒绝：Java 中拒绝，因为 JDBC 驱动以字符给出元素（`tableTexts`）；在数据库旁使用 PL/SQL 解释器时拒绝，因为解释器按字符工作（tests/oracle-refused/samecharset-table-interpreter.cbl）。
  - 测试：`bytes_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33` 和 `messages_in_the_bytes_of_nls_lang_8_9`（sql.rs）、`texts_go_as_bytes_guid_372a5104`（sql/oracle.rs），以及使用 Oracle Database Free 的 tests/oracle/nchar-plane16-picx.cbl 和 nchar-plane16-picn.cbl（NVARCHAR2 的 U+100041 放入 `PIC X` 是 X'8148'，放入 `PIC N` 是其 UTF-16）。
- 没有 NLS_LANG 或其字符集不受支持时，连接为 UTF-8：CHAR 数据和错误消息以字符返回，不是 ASCII 的予以拒绝，因为 Pro\*COBOL 给出哪些字节无从得知。使用 Oracle Database Free 的测试：tests/oracle-refused/nls-not-told-char.cbl（SELECT UNISTR('\3042') INTO `PIC X`）和 nls-not-told-message.cbl（SQLERRMC）。
- EXEC SQL VAR ... IS ROWID 的宿主变量保存 ROWID 的文本，它是 ASCII（SQL Language Reference 23，"ROWID Pseudocolumn"）：其中有其他字节时予以拒绝，并指出该字节。测试：`var_rowid_of_pro_cobol_is_ascii_4_7`（cobaltite-interp tests/sql/cases.rs）。
- 静态语句的文本不从源程序编码转换。Pro\*COBOL 发送源程序的字节，Oracle 把它们当作 NLS_LANG 字符集的字节（Database Globalization Support Guide 19，GUID-50BE1BB8；Pro\*C/C++ 见 GUID-302CBDBC），而 Cobaltite 持有的是字符。因此，发往数据库的文本含有 ASCII 以外的字符时，只有 NLS_LANG 的字节就是源程序的字节时才执行（T0301）。
  - 执行：Shift_JIS 源程序配 JA16SJIS 或 JA16SJISTILDE，EUC-JP 源程序配 JA16EUC 或 JA16EUCTILDE；只有 ASCII 的文本配任何字符集。
  - UTF8 或 AL32UTF8 时拒绝，不论源程序是什么编码，UTF-8 也一样："Pro*COBOL does not support source code written with Unicode"（Programmer's Guide 19，4.9，GUID-E8EED541）。
  - 其他字符集（包括 US7ASCII）时拒绝，因为没有页面说明这时字节会变成什么（[证据](evidence.md#procobol-sql-text-not-nls)）。
  - 描述文件中没有 NLS_LANG 时拒绝，没有数据库时也一样，因为字符集未知。
  - 检查的是发往数据库的文本：去掉宿主变量和 INTO 的静态文本（包括 CALL）、OPEN 所打开游标的查询、PREPARE 和 EXECUTE IMMEDIATE 的字面量。宿主变量中的动态 SQL 文本和宿主变量的值是 NLS_LANG 字符集的字节（GUID-50BE1BB8，GUID-1AEFC772），不因源程序编码而拒绝。
  - 测试：`static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`（cobaltite-interp tests/sql/cases.rs，Java 也运行），以及使用 Oracle Database Free 的 tests/oracle-refused/twocodes.cbl（Shift_JIS，AL32UTF8）和 sqltext-other-set.cbl（Shift_JIS，JA16EUC），`run`、编译后和 Java。
- 静态语句的文本，以及 OPEN 所打开游标的查询，对于源程序编码中有多个码位的字符，按源程序所用的码位发送（`Sql::codes`）。读取器记录每个这种字符的码位（T0276），降级时保留与字符集给出的码位不同的那些：NEC 第 13 区的 X'8790' 以 X'8790' 到达数据库，X'81E0' 照原样。
  - 测试：`static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也用应答运行），以及使用 Oracle Database Free 的 `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-cli tests/oracle.rs：INSERT、SELECT 和 OPEN 的查询，日志中为 X'8790'；直接连接数据库运行，也在数据库旁使用解释器运行）。
- 数据库的字符集与 NLS_LANG 相同时拒绝：源程序中码位未知的语句。即不是从源程序编码的文件读入的文本（如编辑器给出的），以及同一语句中一个字符的两个码位（X'8790' 和 X'81E0'，或 X'ED40' 和 X'FA5C'），只有这样的数据库才会把它们区分开；其他情况下这样的字符按字符发送，与动态 SQL 的文本相同。消息中写出该字符及其码位。
  - Pro\*COBOL 以源程序的字节发送文本，这样的数据库会原样保存。Cobaltite 只有字符：在 Shift_JIS 中 ≒（U+2252）是 JIS X 0208 的 X'81E0' 或 NEC 第 13 区的 X'8790'，纊（U+7E8A）是 X'ED40' 或 X'FA5C'。
  - 数据库的字符集与 NLS_LANG 不同、而 NLS_LANG 的字节就是源程序的字节时照常执行（Shift_JIS 配 JA16SJIS 或 JA16SJISTILDE，EUC-JP 配 JA16EUC 或 JA16EUCTILDE），因为数据库把两个码位都转换成同一个字符；使用描述文件的应答时也照常执行，应答针对的是字符。NLS_LANG 的字节不是源程序的字节时，上面的规则先拒绝该文本：含 ≒ 的 Shift_JIS 源程序、NLS_LANG 为 AL32UTF8、数据库为 JA16SJIS 时拒绝。
  - 测试：`statement_text_with_two_codes_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也运行），以及使用 Oracle Database Free 的 tests/oracle-refused/twocodes2.cbl（同一语句中有 X'8790' 和 X'81E0'，两端都是 AL32UTF8；`run`、编译后和 Java）。
- 无论在哪里执行都拒绝：静态语句的文本或 OPEN 发送的查询中不是源程序编码字符的字节，与动态 SQL 的文本相同。测试：`statement_text_with_two_codes_guid_372a5104`。
- 有数据库时拒绝：源程序的码位在 NLS_LANG 的字符集中不是该字符的码位，Pro\*COBOL 会以该字符集发送这些字节（`nls::encode_coded`）。静态文本先由上面的规则拒绝：Shift_JIS 源程序而 NLS_LANG 为 AL32UTF8 时，因含 ASCII 以外的字符而拒绝（tests/oracle-refused/twocodes.cbl）。
- 宿主变量中的动态 SQL 文本（PREPARE、EXECUTE IMMEDIATE）以宿主变量的字节发往数据库。Cobaltite 把它读作字符，并对字符集中有多个码位的字符记下文本所用的码位；文本按这些码位发送。
  - NEC 第 13 区的 X'8790' 以 X'8790' 到达数据库，而不是 X'81E0'。测试用的 AL32UTF8 数据库把它转换为 U+2252，取回时是 X'81E0'。
  - 静态语句的文本同样按源程序的码位发送（见上）。准备好的语句保留其码位，直到 EXECUTE 或 OPEN 发送它。
  - 拒绝：不是该字符集字符的字节（单独的 X'85'），以及在 NLS_LANG 的字符集中不是该字符码位的码位。
  - 同一文本中一个字符的两个码位（X'8790' 和 X'81E0'）只在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会把它们区分开。其他情况下数据库把两者都转换成同一个字符，描述文件的应答也针对字符，所以发送字符。
  - 描述文件的应答针对字符。PL/SQL 解释器拿到的是字符：含有这种码位的文本，在数据库字符集不同时执行，在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会原样保存字节。
  - Java 也保留码位（T0271 S4a），静态和动态都一样，拒绝的情况也相同，但交给 JDBC 的是文本的字符。数据库字符集不同时，数据库把每个码位转换为其字符，所以 Java 与 `run` 一样执行该文本。数据库字符集与 NLS_LANG 相同时会保留码位，而 JDBC 不发送码位，所以 Java 拒绝含这种码位的文本（"not supported in Java"），因为 JDBC 驱动只以 `java.lang.String` 接收语句文本，只有绑定值才保留字节（见[证据](evidence.md#jdbc-bytes)）。
    - 测试：`dynamic_text_with_its_codes_guid_372a5104` 和 `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也用应答运行）；使用 Oracle Database Free 的 `dynamic_text_with_other_codes_in_java_guid_372a5104`（cobaltite-cli tests/oracle.rs，AL32UTF8 数据库）。
    - 在 JA16SJIS 数据库上（T0293）：tests/oracle-sjis/static-8790.cbl 和 dynamic-8790.cbl 在解释执行和编译执行中存入 X'8790'，在 Java 中被拒绝；dynamic-two.cbl（一个文本中有 X'8790' 和 X'81E0'）在三者中都被拒绝。
  - `CALL "SQLGLS"` 给出的文本也带这些码位（T0300，见上文的 SQLLIB 例程）。
  - 测试：`statement_texts_with_their_codes_guid_372a5104`（sql/nls.rs，也遍历 JA16SJIS、JA16EUC 及其 TILDE 字符集的每个码位）；`dynamic_text_with_its_codes_guid_372a5104` 和 `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）；使用 Oracle Database Free 的 `dynamic_text_with_its_codes_guid_372a5104`（cobaltite-cli tests/oracle.rs，直接连接数据库运行，也在数据库旁使用解释器运行）。
- `PIC N` 宿主变量改为得到国家字符（[字符集](#字符集)）；拒绝：不是 ASCII 的用户名或口令。
- ODPI-C 的语句缓存关闭。同一文本一次带 LOB 定位符、一次不带地准备时，会拿到另一次的语句，服务器回答 ORA-03106（在 Oracle Database Free 23.26.4 上实测）。
- 使用 PL/SQL 解释器（`plsql = "interpreter"`）时，它处理的是字符而不是字节，Cobaltite 像以前一样以 UTF-8 连接，因此数据库的字符集与 NLS_LANG 的相同时，Cobaltite 拒绝不能保持原字节的值。发送时：从其字符转换回来后字节不同的值。取回时：该字符集中有多个码位对应的字符（U+7E8A，在 X'ED40' 和 X'FA5C'），以及 U+FFFD。这只针对数据库放入宿主变量的值，不针对程序自身的文本，如 ORACA 中的文本。使用 Oracle Database Free 的测试：tests/oracle-refused/samecharset-fffd-interpreter.cbl（使用解释器时 AL32UTF8 的 U+FFFD）。
- PL/SQL 解释器像 Oracle 一样接收程序的文本：作为 NLS_LANG 字符集的字节，并严格读取。没有数据项以这种字节保存的字符，即语句文本中的字符，按 Oracle 的转换编码到该字符集（`PIC N` 的值是 NVARCHAR2，保留全部字符），该字符集不接受时拒绝。不是该字符集字符的字节被拒绝。AL32UTF8 中以自身字节（X'EFBFBD'）表示的 U+FFFD 是字符，予以通过。
  - JA16SJIS 时 é 变为 e，ā 变为 X'8148'（？），与 Oracle Database Free 23.26.4 的转换相同；US7ASCII（`NLS_LANG = false`）时拒绝 é。
  - 测试：`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、`the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104`（sql/interpreted.rs）。
- 数据库错误消息末尾的空白按 NLS_LANG 字符集的字符去掉（U+3000 是 JA16SJIS 的 X'8140'；测试 sql/nls.rs 的 `messages_without_the_white_space_at_their_end`）。
- 在这样的 AL32UTF8 数据库上，Java 也按原样发送和取得字节（JA16SJIS 不行，见下）。驱动指南说 JDBC 驱动以 UCS2 处理所有字符数据（JDBC Developer's Guide 19，4.4.3，GUID-CFA6BCB6），但驱动按原样发送数据库字符集的 `oracle.sql.CHAR` 的字节，并用 `getBytes` 给出列的字节（实测，见[证据](evidence.md#jdbc-bytes)）。
  - 发送（T0292）：宿主变量的字节，与 `run` 一样，也包括不是该字符集字符的字节，例如 AL32UTF8 中的 X'E38182FF'（T0323，tests/oracle/samecharset-bytes.cbl）；PL/SQL 块中会改变或不是字符的字节仍被拒绝。
  - 取回（T0314）：行和 FETCH 的 CHAR、VARCHAR2、LONG 列，RETURNING 的值，以及块或 CALL 在绑定变量中返回的值，放入与 `run` 相同的宿主变量，在相同的宿主变量（PIC N、数值）处被拒绝。
  - 字节未知时仍被拒绝：行中或 LOB READ 读取的 CLOB，以及块返回的宿主表元素（两者驱动都按字符给出），以及语句文本中的码位（见上）。
  - 用 Oracle Database Free 的测试，`run`、编译后和 Java：tests/oracle/samecharset-bytes.cbl（在 AL32UTF8 下以 SELECT、FETCH、RETURNING、块、VARCHAR 和截断取回 X'E38182FF'）、samecharset-paths.cbl（WHERE CURRENT OF、EXEC SQL VAR 的 CHARF 和 STRING、Method 4、字符组成的 CLOB）、samecharset-ansi.cbl（ANSI 描述符）、samecharset-fffd.cbl 和 samecharset-bytes-picn.cbl（按国家字符集放入 `PIC N`：X'FF' 按 Oracle 的转换成为 U+FFFD），以及 tests/oracle-refused/samecharset-number.cbl；samecharset-clob.cbl 和 samecharset-lobread.cbl（含 U+FFFD 的 CLOB）只在 Java 中被拒绝。
- 数据库的字符集是 NLS_DATABASE_PARAMETERS 的 NLS_CHARACTERSET，每次 CONNECT 时在设置会话的块中查询。
- 测试：`bytes_as_they_are_guid_372a5104` 和 `codes_which_do_not_come_back_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33`（sql.rs）、`the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104`（sql/database.rs）、`a_user_name_or_password_which_is_not_ascii_dpi_common_create_params`（sql/oracle.rs），以及 `oracle_method_4` 中 JA16SJIS 的名字（cobaltite-interp tests/sql/cases.rs）。使用 AL32UTF8 的 Oracle Database Free：`texts_go_as_bytes_guid_372a5104` 和 `clobs_and_the_statement_cache`（sql/oracle.rs，以 JA16SJIS 连接，由数据库转换）、tests/oracle/nls.cbl、samecharset-fffd.cbl（两侧都是 AL32UTF8，U+FFFD 以其字节取回）、lobvarchar.cbl，以及 nchar-plane16-picx.cbl 和 nchar-plane16-picn.cbl（NVARCHAR2 的 U+100041）。
- 用不做任何转换的 JA16SJIS 数据库（`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`）测试：tests/oracle-sjis（tests/oracle_sjis.rs），解释执行、编译执行和 Java（T0293）。解释执行和编译执行保持原来的字节，尽管 JA16SJIS 把 X'8790' 和 X'81E0' 读作同一个字符，X'ED40' 和 X'FA5C' 也是：
  - 来自宿主变量、宿主表、经 RETURNING 返回以及由 SQL 存入的 X'8790'、X'81E0'、X'ED40'、X'FA5C'，存入和取回时都保持原来的字节。
  - 数据库的消息（SQLERRMC、`CALL "SQLGLM"`）和 ANSI 描述符中的列名原样带有 X'8790'。
  - PL/SQL 块得到其宿主变量的字节；使用 PL/SQL 解释器时被拒绝，并指出第一个会改变的宿主变量。
  - CLOB 列是例外：X'8790' 在解释执行和编译执行中以 X'81E0' 返回，因为数据库做了转换，Java 拒绝取回它（实测；Globalization Support Guide 19 “Programming with Unicode” 说 NCLOB 以与 UCS-2 兼容的形式保存）。
  - Java 无法保留这些字节：JDBC 驱动在 JA16SJIS 数据库上会转换它们，并以 UTF-8 给出列（[证据](evidence.md#jdbc-bytes)）。因此在那里 Java 按字符发送和取得文本（有无 orai18n.jar 都一样），并拒绝会与 `run` 不同的情况（T0323）：
    - PL/SQL 块或 CALL 的宿主变量或宿主表中的 X'8790' 和 X'ED40'，它们会被存为 X'81E0' 和 X'FA5C'；在 SQL 语句中它们作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送（最多 2000 字节），与 `run` 一样保存（T0350，bind-8790，table-8790）；
    - 错误消息中 SQLERRMC 或 MSG-TEXT 存入的部分以及列名中的 ≒ 和 纊 这类有两个码位的字符；
    - 块返回的宿主表和 CALL 中的任何文本、超过 32767 字节或可滚动游标的 LONG 列或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG 列，以及有这种列的游标变量，驱动只按字符给出它们，末尾的首字节会无声无息地丢失（GUID-B53EF51C）；RETURNING 和块在宿主变量中返回的值按其字节取得（T0353，returning-4182、block-4182），其他 LONG 列和游标变量通过 DBMS_SQL 取得（T0357，longcolumn-4182、curvar-4182、dbms-4182）。
  - 在 Java 中，宿主变量中的 X'81E0' 和 X'FA5C' 与 `run` 一样存入；保存 U+2252 的 CLOB 或 NVARCHAR2 以 Oracle 给出的唯一码位 X'81E0' 取回，与 `run` 相同（held-8790）。tests/oracle-sjis 的每个程序在 Java 中与 `run` 相同或被拒绝（`<name>.java.out`）。

### Pro*COBOL 的选项

改变程序行为的 Pro*COBOL 选项，按其命令行的写法给出：`--precompiler-option MODE=ANSI`（可重复），或在 `cobaltite.toml` 的 `[source]` 或 `[[override]]` 中写 `precompiler-options = ["MODE=ANSI"]`。它们只用于 `sql = "oracle"`；那里的 `pro-cobol = "8.0.5"` 也是，它选择 `--strict` 检查其 SQL 的版本（`--sql oracle:8.0.5`，见 [compatibility.md](compatibility.md#预编译器)）。命令行上的排在项目的之后。MODE 设定其 Table 14-1 中的选项，除非这些选项在同一层或更后一层给出（Pro\*COBOL Programmer's Guide 10.2，14-3）。一个都没有时，按 MODE=ORACLE。

`cobaltite.toml` 也可以像命令行那样在 `sql` 中给出版本：`sql = "oracle:19"` 等于 `sql = "oracle"` 加 `pro-cobol = "19"`，在 `[source]` 和 `[[override]]` 中都可以。

- 版本与 `--sql oracle:V` 的相同；其他版本被拒绝，并列出可用的版本。
- 旁边的 `pro-cobol` 给出不同版本时被拒绝，因为两者矛盾。
- 描述的 `[database]` 中的 `kind = "oracle:23"` 是另一回事：它是服务器的主版本，由 CONNECT 检查（见 [Pro\*COBOL 的数据库](#procobol-的数据库)）。

| 选项 | 改变什么 |
|---|---|
| `MODE` | ORACLE、ANSI、ANSI14 或 ANSI13（也可写 ISO、ISO14、ISO13），设定其余选项（Table 14-1）。ANSI 和 ANSI14 时，状态变量是 `SQLCODE`、`SQLSTATE` 还是 SQLCA，取决于声明了哪些、声明在哪里，按 Table 8-5（8-28）；它不支持的组合会被拒绝。ANSI 时已打开的游标不会再次打开（5-11），没有指示变量时截断文本不算错误（5-5）。 |
| `CLOSE_ON_COMMIT` | YES：COMMIT 和 ROLLBACK 关闭所有没有 WITH HOLD 的游标（5-11、14-11）。 |
| `CWH_SQL99` | 从 11.2 起才有。YES 为默认值：ROLLBACK 也关闭 WITH HOLD 的游标；NO 让它们保持打开，与 11.2 之前的所有版本一样（Programmer's Guide 11.2，What's New xxvii、E-18；26，Table 14-2、E.14）。COMMIT 不受影响。对更早的版本拒绝；在 `EXEC ORACLE OPTION` 中也拒绝，因为它是 “command-line option”（11.2，E-18）。测试 `cwh_sql99_values`、`cwh_sql99_rollback_closes_held_cursor`。 |
| `DECLARE_SECTION` | YES：只有 Declare Section 中的数据项才是宿主变量（2-15、14-13）。因此 SQL 语句中的名字只在这些数据项中查找：Declare Section 之外的同名数据项既不会使它有歧义，在嵌套程序中也不会遮蔽外层程序的 GLOBAL 数据项（2-17、2-18）。几个宿主变量共有的名字会被拒绝，Pro\*COBOL 也以 PCB-00224 "Ambiguously referenced variable" 拒绝它：必须写成 `GROUP.ITEM` 加以限定（4-17、4-18；8.0.5 到 26 的各版指南都相同）。默认值 NO 时，所有数据项都算。 |
| `END_OF_FETCH` | 100 或 1403：没有行时的 `SQLCODE`（14-14）。描述中的 `not-found` 优先。 |
| `DYNAMIC`、`TYPE_CODE` | ANSI：用于 ANSI 动态 SQL 的描述符（10-9）。 |
| `UNSAFE_NULL` | YES：没有指示变量时，NULL 使宿主变量保持原样，其内容随后视为未知（5-4、14-30）。只能与 MODE=ORACLE 一起用。 |
| `VARCHAR` | YES：层号 49 的两项组成的组是 VARCHAR；默认 NO，此时它是两个宿主变量（4-21、14-31）。 |
| `ASSUME_SQLCODE` | YES：MODE=ANSI 或 ANSI14 时，`SQLCODE` 在 Declare Section 之外也是状态变量，并且必须声明（Table 8-6，8-29）。不能与 DECLARE_SECTION=NO 一起用（8-28）。 |
| `DBMS` | V7 或 V8：没有指示变量时截断文本不算错误（7-4）。没有指示变量表的宿主表会被拒绝，因为 8.0.5 版指南说这时以 ORA-01406 停止（10-6）。 |
| `PICX` | 默认的 CHARF 发送 `PIC X` 宿主变量时带着末尾空格（全是空格的也一样），经数据库时作为与数据项同样大小的 CHAR，Oracle 与 CHAR 比较时补空格比较，与 VARCHAR2 比较时不补（T0352）；宿主表的元素也一样，各自作为其大小的 CHAR 发送，PL/SQL 块以 CHAR 表收到（6-11，Table 6-1）；CONNECT 的用户名和密码不带末尾空格；PL/SQL 块以 VARCHAR2 收到带空格的标量（todo.md）。VARCHAR2 去掉末尾空格，作为 VARCHAR2 发送，因此全是空格的成为空文本，Oracle 把它当作 NULL。VARCHAR2 时，`EXEC SQL VAR ... IS CHAR` 是 VARCHAR2（1），会去掉末尾空格；ANSI 动态 SQL 中 PIC X 的类型码是 1（4-23、4-37、14-25）。ANSI 描述符的 TYPE 和 SQLDA 的 BNDDVTYP 不论 PICX 如何都决定其值的发送方式：VARCHAR2（1）去掉空格，LONG（8）和 CHARF（96）保留空格，CHARF 作为 CHAR 发送（10-3，Table 11-2 on 11-12；`descriptor_texts_1_8_96_and_their_blanks_4_23`，tests/oracle `ansicharf`）。Java 用 setFixedCHAR 绑定 CHAR；字节原样发送时（setCHAR，或在 JA16SJIS 的数据库中作为 RAW），在语句文本中把它转换为 `CHAR(n BYTE)`，使其同样补空格比较，超过 CHAR 的 2000 字节时，以及字节以单独的 JA16SJIS 首字节结尾时（Oracle Free 23.26.4 在该转换中丢弃它）拒绝（tests/oracle `samecharset-charf`，tests/oracle-sjis `charf-82a0`、`invalid-82`、`invalid-4182`）。无论哪种，回答都按去掉末尾空格的值匹配。 |
| `SELECT_ERROR` | NO：`SELECT ... INTO` 找到的行多于它能容纳的行时不算错误；有 ORDER BY 时取前面的行，没有时取哪些行未知，所以回答必须给出它实际得到的行（14-27）。 |
| `COMMON_PARSER` | YES：没有冒号的宿主变量会被拒绝（Programmer's Guide 11.2，14-33）。那里的其他限制属于连接数据库的预编译器，这里没有。 |
| `DEFINE` | `EXEC ORACLE IFDEF` 的符号（2-18、14-14），与 `--define` 相同。 |
| `NESTED` | NO：`EXEC SQL INCLUDE` 给出的 SQLCA、ORACA 和 SQLDA 不是 GLOBAL（2-17、14-23）；见上文。 |
| `ORACA` | YES：填写 ORACA（8-17）；见上文。也可写在 `EXEC ORACLE OPTION` 中。 |
| `THREADS` | YES：允许 `ENABLE THREADS`，且每个可执行语句都必须位于某个运行时上下文的 `CONTEXT USE` 之后（12-5、14-29）。它不是 MODE 的微选项；默认值为 NO。 |
| `MEMFORPREFETCH` | 与 `PREFETCH` 一样不改变结果：它是 OPEN 预先取行所用的内存，用于提高单行 FETCH 的速度，没有默认值（Programmer's Guide 12.2，14-35、14-36）。也可写在 `EXEC ORACLE OPTION` 中。从 12.1 起才有，所以更早的版本（`--sql oracle:11.2`）会拒绝；取值 0 到 4294967294（12.1 到 26 的选项表）。只有最后一个有效（26，14.3.1）。 |
| `PREFETCH` | 不改变结果：OPEN 预先取行，只是减少与服务器的往返（10.2，5-13；26，14.8.50）。也可写在 `EXEC ORACLE OPTION` 中。8.1.5 到 26 的各版指南都没有说这样一来后面某行的错误会在 OPEN 时报告。它随 8.1.3 出现（Programmer's Guide 9.2，xli；8.1.5，A-2），所以对 8.0.5 和 1.8 拒绝。取值 0 到 9999（8.1.5，5-20；10.2，5-13）。从 11.1 起，可滚动游标下的第二节写的是 0 到 65535（11.1，5-16；26，5.6.3），与第一节的 9999（11.1，5-13；26，5.5.9）不一致，而各版选项本身那一页都没有给出范围，所以 10000 到 65535 被拒绝（测试 `prefetch_ranges_by_release`）；在还不知道版本的 `PREPROCESS(cobsql)` 中也被拒绝，因为每个版本都拒绝它们。只有最后一个有效（26，14.3.1）。 |
| `FORMAT`、`IRECLEN`、`ORECLEN` | Pro\*COBOL 读取源程序各行的方式，必须与 Cobaltite 读取它们的格式一致：见 [COMP5 与 FORMAT](#comp5-与-format)。不能写在 `EXEC ORACLE OPTION` 中。FORMAT=TERMINAL 和 COMP5 被拒绝。 |

UNSAFE_NULL=NO（默认）时，没有指示变量的 NULL 使语句以 SQLCODE -1405 和 SQLSTATE 22002 结束（14-30、7-4、7-7）。此时 SQLERRMC 是 `pro-cobol` 所指版本的 Oracle Database Error Messages 中 ORA-01405 的文本：8.0.5 到 19 为 `ORA-01405: fetched column value is NULL`（8.0.5，15-112；19，72-58；10.1 到 11.2 的手册没有这一条，其前后的手册一致），26 为 `ORA-01405: The fetched column returned a NULL value.`（其 error help 页）。版本为 1.8、20、21 和 23 时，使用 SQLERRM 的程序会被拒绝：这里没有 1.8、20 和 23 的这本手册，而 21 的手册（72-59）与其 21c 的 error help 页不一致。使用 SQLERRD 的程序同样会被拒绝，因为语句失败后 SQLERRD(3) 没有定义，而对宿主表，手册没有说含 NULL 的那一行是否计入（8-9）。

只影响列表、消息、生成的代码或运行速度的选项不起作用。第 14 章的其他选项按下表逐个决定，每个拒绝都附有理由和页码；手册不允许同时出现的取值也会被拒绝。

- 不在 8.0.5 到 26 各版指南任何选项表中的名称被拒绝（26，14.7，Table 14-2）。
- 名称的缩写就是它所代表的选项；有歧义的缩写被拒绝，并列出它可能代表的名称：“You can abbreviate the names of options unless the abbreviation is ambiguous”（26，14.3；10.2，14-3）。
  - 命令行、配置、`PREPROCESS(cobsql)` 和 `EXEC ORACLE OPTION` 中都如此。
  - 缩写在 8.0.5 到 26 所有指南的选项名中解析，所以只在较早版本中才唯一的缩写（11.1 之前 PIC 表示 PICX）也作为有歧义被拒绝。
  - 测试 `option_abbreviations_by_14_3`、`cobsql_prefetch_range_and_abbreviations`、`inline_options_by_table_14_2`。
- 取 YES 或 NO 的选项也接受 TRUE 和 1 表示 YES，FALSE 和 0 表示 NO：“Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0, respectively”（26，14.3；10.2，14-2）。
  - 从 Precompilers 1.8（第 6 章“Precompiler Options”）、8.0.5 到 26 的每版指南都这样写，所以对所有版本都成立。
  - 命令行、配置、`PREPROCESS(cobsql)` 和 `EXEC ORACLE OPTION` 中都如此；消息中显示 YES 或 NO。
  - 适用于 `{YES | NO}` 的选项（Table 14-2）。还接受名称的 OUTLINE 和 PLAN_BASELINE，以及取数字的选项，保持所给的值。测试 `boolean_values_by_14_3`。
- 同一选项给出多次时只有最后一个有效，也只检查它的值（26，14.3.1），PREFETCH 和 MEMFORPREFETCH 也一样（测试 `prefetch_checked_at_the_last_one_by_14_3_1`）。DEFINE 和 INCLUDE 例外：每次出现都添加一个符号或一个文件夹（[INCLUDE](#procobol-include-option)）。
- 比 `pro-cobol` 更晚的版本才有的选项，对该版本拒绝。
- 源代码中的 `EXEC ORACLE OPTION` 可以写那些页面上没有说 “Cannot be entered inline” 的选项（26，14.8），前提是它们不起作用。ORACA 按其所在位置执行；SELECT_ERROR、DEFINE 和非空的 INCLUDE 在那里被拒绝，因为内联选项作用于源代码中位于其后的语句（26，14.6；10.2，14-7）。
- 消息中的 USERID 不显示密码。

| 选项 | 接受 | 拒绝及理由 | 26，14.8 |
|---|---|---|---|
| `ERRORS`、`HOLD_CURSOR`、`LTYPE`、`MAXLITERAL`、`MAXOPENCURSORS`、`RELEASE_CURSOR`、`SQLCHECK`、`XREF` | 各自页面上的值：YES 或 NO；LTYPE 为 LONG、SHORT 或 NONE；MAXLITERAL 和 MAXOPENCURSORS 为整数，页面没有给出范围，因此不检查范围；SQLCHECK 为 SEMANTICS、FULL、SYNTAX 或 LIMITED，1.8 和 8.0.5 还有 NONE | 其他值（19c，14.7；测试 `values_of_the_options_which_do_nothing`）；程序中第一条 EXEC SQL 语句之后或第二次出现的 MAXLITERAL 由严格模式报告（[SQLCHECK](#procobol-的-sqlcheck)） | .16、.20、.29、.31、.32、.51、.54、.60 |
| `ASACC`、`LNAME`、`ONAME`、`PAGELEN`、`USERID` | 其允许的任何值 | 内联 | .1、.27、.36、.41、.58 |
| `LRECLEN` | 不超过 132；小于 80 按 80 计 | 超过 132，因为 “an error occurs”；内联 | .28 |
| `FIPS`、`LITDELIM` | YES、NO；APOST、QUOTE：标记器只给警告，分隔符只用于生成的代码 | | .18、.26 |
| `FILE_ID`、`STMT_CACHE` | 0 到 65535 | 11.1 之前（11.1，14-18、14-34） | .17、.55 |
| `IMPLICIT_SVPT` | YES、NO：只作用于缓冲插入 | 11.1 之前 | .22 |
| `OUTLINE`、`OUTLNPREFIX` | NO、NONE；其他值在 SQLCHECK=SEMANTICS 或 FULL 时接受，因为只写出一个 SQL 文件 | 没有它时的其他值，因为 Pro\*COBOL 报错；11.1 之前；内联时 NO 和 NONE 以外的值，因为内联 SQLCHECK 的作用位置未被跟踪 | .39、.40 |
| `RUNOUTLINE` | NO | YES，因为预编译器会在数据库中执行 CREATE OUTLINE | .52 |
| `PLAN_BASELINE`、`PLAN_PREFIX`、`PLAN_FIXED`、`PLAN_ENABLED`、`PLAN_RUN` | 任何值；没有 SQLCHECK=FULL 时它们 “are ignored” | PLAN_RUN=YES 同时有 PLAN_BASELINE 和 SQLCHECK=FULL，会在数据库中执行计划；12.1 之前（12.1，14-31）；内联的 PLAN_RUN=YES，因为内联 SQLCHECK 的作用位置未被跟踪 | .44 到 .48 |
| `AUTO_CONNECT` | NO | YES，会在第一条语句时以 OPS$ 加用户名登录；内联 | .3 |
| `CHARSET_PICX` | DB_CHARSET | NCHAR_CHARSET，按国家字符集转换；10.2 之前；内联 | .4 |
| `CHARSET_PICN` | NCHAR_CHARSET | DB_CHARSET，按数据库字符集转换；10.2 之前；内联 | .5 |
| `DATE_FORMAT` | LOCAL | ISO、USA、EUR、JIS 和格式模型（Table 14-3）；内联 | .9 |
| `DB2_ARRAY` | NO | YES，即 DB2 的数组语法；11.1 之前 | .10 |
| `HOST` | COBOL | COB74，因为没有页面说明它改变什么；平台的取值；内联 | .21 |
| `MAX_ROW_INSERT` | 0 | 1 到 1000，即缓冲插入，会改变某行错误被报告的位置；11.1 之前 | .30 |
| `NLS_LOCAL` | NO | YES，此时 SQLLIB 自己填充和去除空格；内联 | .35 |
| `PICN_ENDIAN` | BIG | OS，即按机器字节序的 UCS2，而这里 PIC N 是 AL16UTF16；11.1 之前 | .42 |
| `INAME` | | 总是：源代码就是交给 Cobaltite 的那个 | .23 |
| `INCLUDE` | 任何文件夹，每次出现一个，空值不添加：`EXEC SQL INCLUDE` 的文件夹（[见下](#procobol-include-option)） | 括号中的列表，即 Pro\*C/C++ 的写法；非空的内联 | .24 |
| `CONFIG` | | 总是：该文件不会被读取；请把其中的选项作为 `precompiler-options` 给出 | .8 |

测试：`listing_and_output_options_do_nothing`、`options_which_only_check_or_speed`、`default_values_accepted_others_refused`、`outline_and_plan_options`、`options_by_release`、`unknown_option_reason_names_its_page`（crates/cobaltite-rules/src/oracle.rs）以及 `inline_options_by_table_14_2`（sql/cases.rs，因此 Java 也运行它）。

MODE=ANSI14 时，手册在 3-11 和 3-12 说 COMMIT 和 ROLLBACK 关闭所有游标，而其 Table 14-1 说 CLOSE_ON_COMMIT 为 NO：这样的游标可能已关闭，对它的 FETCH 需要描述中给出回答。

<a id="procobol-include-option"></a>

#### INCLUDE：EXEC SQL INCLUDE 的文件夹

INCLUDE= 给出 `EXEC SQL INCLUDE` 查找成员的文件夹，在当前文件夹之后、标准文件之前；`COPY` 不在那里查找，因为 COPY 属于编译器（Programmer's Guide 19c，14.7.24，GUID-FEDE115B；2.3.3.2，GUID-29FE45D4；26，14.8.24）。

- 顺序：当前文件夹（项目中是项目的文件夹，否则是 Cobaltite 运行时所在的文件夹），INCLUDE= 的文件夹按给出的顺序，拷贝簿文件夹（`-I`、项目的文件夹），最后是内置的 SQLCA、ORACA 和 SQLDA。"Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files"（GUID-FEDE115B）。
- 这一查找中的拷贝簿文件夹是 Cobaltite 的规则，不是 Pro\*COBOL 的，其页面只提到当前目录、INCLUDE 和标准文件：接受 INCLUDE= 之前就查找它们，现在仍然查找（测试 `pro_cobol_include_option_guid_fede115b_29fe45d4`）。
- 在命令行（`--precompiler-option`）、`cobaltite.toml` 及其 `[[override]]` 的 `precompiler-options`、`PREPROCESS(cobsql)` 的 END-C 与 ENDP 之间都接受；缩写（`INC=`）也可以。每次出现都添加一个文件夹，不同于其他选项只有最后一个有效。
- 空值（`include=`）不添加文件夹。相对文件夹以当前文件夹为基准，因为 "the syntax for specifying a directory path is system-specific"（GUID-FEDE115B）。
- 拒绝，各附理由：
  - INCLUDE= 出现在多个级别（配置和命令行）时，各种解读找到不同文件、或其中一种找不到的成员：文件夹相加、低级别在前；相加、高级别在前；被最高级别的文件夹取代。指南只规定了命令行中文件夹的顺序，14.3.1 说命令行覆盖配置，但没有说 INCLUDE= 是加到配置上还是取代它。三种解读找到同一个文件时接受。
  - `INCLUDE=(path1,path2)`，Pro\*C/C++ 的列表（其 Programmer's Guide 9.2，INCLUDE），因为 Pro\*COBOL 只写 `INCLUDE=path`。
  - 非空的 `EXEC ORACLE OPTION (INCLUDE=...)`：Table 14-2 允许内联，作用于其后的 `EXEC SQL INCLUDE`，但成员在读取选项之前就已被复制进来。
- 关于级别查过的内容：[evidence.md](evidence.md#procobol-include-levels)。
- 测试：`include_option_guid_fede115b_29fe45d4`（crates/cobaltite-rules/src/oracle.rs）、`pro_cobol_include_option_guid_fede115b_29fe45d4`（apps/cobaltite-cli/tests/input.rs）、`inline_options_by_table_14_2`（sql/cases.rs）。

#### COMP5 与 FORMAT

COMP5 无论取哪个值都被拒绝，无论是命令行或项目中的选项，还是 `EXEC ORACLE OPTION`：它会改变手册没有指明的那些项的 USAGE，而 NO 的效果手册没有说明。检索记录见 [evidence.md](evidence.md#procobol-comp5-format)。

- 1.8 到 26 的 Programmer's Guide 都没有把 COMP5 列入选项表，只说“on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items”，并让读者参看各平台的手册（10.2，Table 14-2 之前的注，14-7，以及 A-2；26，GUID-AFBB4EE2 和 GUID-1DC74BAF）。
- 只有 Windows 版 Getting Started 描述了它：文件 `pcbcfg.cfg` 中的 `COMP-5= yes | no`（8.1.6 为 `comp5`）（8.1.6 A73024-01，2-3；9.0.1 A90168-01，2-3；9.2 A96113-01，2-3；10.2 A96113-04，2-2；日文版 E05651-01，`build.htm#sthref64`）。
- YES：“All COMP data items (if they are potential host variables) are converted to COMP-5”，预编译器生成的项也是 COMP-5。这会改变字节顺序和这样的项能存放的取值范围，REDEFINES、组移动和文件都看得到。没有哪本手册说明哪些项是“potential host variables”。
- NO：“The precompiler ignores COMP-5 host variables”，以及“Precompiled files generally do not run on Intel platforms”。这并没有说明这样的程序会怎样运行。
- 从 26 起，COMP5“is not supported on SPARC Solaris 64 bit Computers”（GUID-AFBB4EE2），以及“The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers”（GUID-2A80FF01）。
- 尚待测试：这里的 SQLDA 是否需要这个选项。它的字段按名字查找、按各自的 USAGE 读取，所以 `sqlda5.cob`（COMP-5）和 `sqlda.cob`（COMP）应当给出相同的值；目前还没有测试固定这一点。

FORMAT，即 Pro\*COBOL 读取源程序的格式，必须与 Cobaltite 读取它的格式（`--format` 或 `[source]` 的 `format`）一致，因为 Cobaltite 只读一次源程序。Pro\*COBOL 会以另一种方式读取其中某些行的程序不会被执行。

- `run`、`compile`、`java`、`sql` 和 `ir` 拒绝它，并指出第一行这样的行以及另外还有多少行。
- `check`、`lint` 等其他命令不执行任何东西，按所给的格式读取源程序。
- 检查源程序的行和 `EXEC SQL INCLUDE` 成员的行，成员中的成员也一样：“each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement”（26，2.3.3，GUID-807D6563；10.2，2-15），而 FORMAT 和 IRECLEN 不能在程序中给出，所以对整个输入有效。拒绝时给出成员名和行号（测试 `pro_cobol_line_rules_in_include_members`）。
- COPY 副本文件的行不按 FORMAT 和 IRECLEN 检查，在成员中也一样，因为“Copy statements are not parsed by Pro\*COBOL”（26，2.2.8，GUID-0499C071；10.2，2-10）。Pro\*COBOL 需要从中读取的内容，即 EXEC SQL 块或宿主变量，则被拒绝（见下）。

<a id="procobol-exec-sql-in-copy"></a>

COPY 的副本文件中的 `EXEC SQL`（或 ORACLE、TOOLS、IAF）块被拒绝，`EXEC SQL INCLUDE` 成员中的 COPY 副本文件也一样：Pro\*COBOL 从不读取它，因此它既不被预编译也不被展开，会原样交给 COBOL 编译器。`run`、`compile`、`java`、`sql` 和 `ir` 指出副本文件和块开始的行（测试 `pro_cobol_exec_sql_in_a_copybook_of_copy`）。

- 9.0 到 26：“Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement”（26，2.2.8，GUID-0499C071；9.0 和 9.2，2-14；10.2 和 11.1，2-10；12.2 到 23，2-11）。
- 8.1.5 和 8.1.6：“Copy statements are not supported by Pro\*COBOL. Instead, use the INCLUDE precompiler statement”（8.1.6，2-14）。
- 8.0.5：“If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are precompiled”（8.0.5，INCLUDE Statements，2-12）。
- `EXEC SQL INCLUDE` 成员中的 `EXEC SQL` 照常执行；只在注释或字面量中写有 EXEC SQL 的副本文件也照常执行。不指定 `--sql oracle` 时没有变化。副本文件中不被编译的 `$IF` 分支里的块不被拒绝，因为编译器在那里丢弃它。
- 带有 Micro Focus 的 `PREPROCESS(cobsql)` 的程序作为 Pro\*COBOL 的程序运行，[COBSQL](compatibility.md#cobsql-of-micro-focus) 所列的拒绝除外。
- 条目在 COPY 副本文件中的宿主变量，在 SQL 语句使用它时被拒绝，因为同一句话禁止在那里写“definitions of Host variables”。指示变量、含有来自副本文件的项的组、成员中的副本文件同样适用，DECLARE_SECTION=YES 和 NO 都一样，因为预编译器无论如何都不读这个条目。消息指出副本文件和条目所在的行。没有被 SQL 语句使用的副本文件数据项仍归编译器处理（测试 `pro_cobol_host_variables_in_a_copybook_of_copy`）。
- 出于同样的原因，在找到名字的程序（有该名字的最内层程序）中，COPY 副本文件中的数据项不会让 Pro\*COBOL 认为宿主变量名有歧义。但它选中的条目在其生成的代码中对 COBOL 编译器也必须唯一：生成代码以 `CALL "SQLADR" USING item IN group ...` 传递宿主变量，用它解析到的组来限定（README bug 634854、693570、631374；[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)）。编译器要求一组其他条目都没有的限定（Object COBOL 4.1，2.6.5.1；Enterprise Developer 2.1，HRLHLHCLANU045F001）。测试 `host_name_in_source_group_with_copy_twins_passes`、`host_name_level01_with_copy_twins_is_refused`、`host_name_group_outside_declare_section_is_not_a_qualifier`、`pro_cobol_host_variables_in_a_copybook_of_copy`：
  - 程序或 `EXEC SQL INCLUDE` 成员中的一个条目，位于 Pro\*COBOL 读取的组之下，且这些组名使它相对所有条目（含 COPY 中的）唯一（`G-PROG.H` 与 `G-COPY.H`）：照常执行；
  - 副本文件中有同名项的 01 级数据项、其组 Pro\*COBOL 看不到的数据项（组在副本文件中，或 DECLARE_SECTION=YES 或 MODE=ANSI 时在声明节之外），或组不能使它唯一：拒绝，并指出限定规则；
  - Pro\*COBOL 读取的条目有两个：有歧义，PCB-00224（Error Messages 9.2，A96525-01，p. 43-9）；
  - 只在副本文件中：按上文拒绝。嵌套程序中，外层程序的 GLOBAL 数据项不能代替它们；DECLARE_SECTION=YES 且声明节中只有副本文件的条目时也拒绝。
  - 两点推断，没有哪一页明说：01 级数据项生成时不带限定（例子只显示组）；COPY 副本文件中的组不进入限定链（依据 GUID-0499C071，bug 634854 对声明节之外的组表明了同样的做法）。

| 取值 | 手册 | Cobaltite 的做法 |
|---|---|---|
| `ANSI`（默认） | 第 1 到 6 列为序号，第 7 列为指示区，A 区为 8 到 11 列，B 区为 12 到 72 列（26，Coding Areas，GUID-776F3ADD；10.2，2-8）。8.0.5 还写道：“You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)”（Programmer's Guide 8.0.5，3-2）；后来的指南删去了括号中的话，不再提第 73 到 80 列 | 只接受 FIXED 格式，它的程序正文同样到第 72 列为止。第 73 到 80 列按 8.0.5 所说被忽略：后来的指南没有说到时，以较早的指南为准；FIXED 格式同样略去这些列，因此不给出任何提示（显示这些列中文本的 lint 规则列在 todo.md 中，尚未实现）。没有给出 FORMAT 时也一样（用户于 2026-12-22 决定）。按 FREE、VARIABLE 或 TANDEM 格式读取的行被拒绝，Micro Focus 的 `$SET SOURCEFORMAT` 之后的行也一样 |
| `TERMINAL` | 1.8 和 8.0.5：第 1 到 6 列“are dropped”（8.0.5 为“are omitted”），“making column 7 the leftmost column”（Pro\*COBOL Supplement 1.8，A42524-1，第 1 章 Coding Area；Programmer's Guide 8.0.5，3-2）。8.1.5 到 26：“COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area”（8.1.5，2-12；26，GUID-776F3ADD） | 拒绝：各版本的描述有两种，而且 Cobaltite 不读取 TERMINAL 格式（见 [compatibility.md](compatibility.md)） |
| `VARIABLE` | 从 11.1 起才有（11.1，14-17；26，GUID-B054DAC4）。“Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options”（26，5.7 Flexible B Area Length，GUID-B871F7A4；11.1，5-16）。手册没有给出只有 VARIABLE 时的行长，所以行长就是 IRECLEN | VARIABLE 格式：没有给出格式时设为它；按其他格式读取的行被拒绝。11.1 之前的版本拒绝（`--sql oracle:10.2`）。一行有 IRECLEN 列，默认 80 列 |

没有 FORMAT 时适用 ANSI，因为手册把它作为默认值（26，GUID-B054DAC4；10.2，14-16）。用户于 2026-12-22 这样决定。

<a id="procobol-ireclen"></a>

IRECLEN，即输入行的长度，按各版指南所写的接受。ORECLEN，即输出行的长度，只用于下面的检查，因为它在这里不改变别的东西。

| | 手册 | Cobaltite 的做法 |
|---|---|---|
| 语法与默认值 | `IRECLEN=integer`，默认 80，“Specifies the record length of the input file”（8.0.5，7-25；9.2，14-25；10.2，14-19；11.1，14-20；26，14.8.25，GUID-251BA944；Programmer's Guide to the Oracle Precompilers 1.8，A42525-1，第 6 章） | 没有给出时为 80 |
| 内联 | “Cannot be entered inline”（同上各页；ORECLEN 见 10.2，14-24 和 26，GUID-0CB1B401） | IRECLEN、ORECLEN 和 FORMAT 在 `EXEC ORACLE OPTION` 中被拒绝 |
| 取值 | “The maximum value allowed is system-dependent”：没有哪一页给出最大值 | 任何正整数 |
| 与 ORECLEN | “The value you specify for IRECLEN should not exceed the value of ORECLEN”（同上各页）；ORECLEN 默认 80（26，GUID-0CB1B401） | IRECLEN 大于 ORECLEN 时拒绝（用户于 2026-12-22 决定）。FORMAT=VARIABLE 的例子给了 IRECLEN=300 而没有给 ORECLEN（26，GUID-B871F7A4），与此矛盾；在这里它需要 ORECLEN=300 或更大 |

- 第 IRECLEN 列之后的文本被拒绝，因为没有哪一页说明 Pro\*COBOL 怎样处理它。FORMAT=ANSI 且取默认值 80 时，一行的第 73 到 80 列是标识区，其后不能再有文本。
- 没有哪一页说明制表符之后的文本在哪一列，所以 EXEC SQL 块中的行含有制表符时被拒绝，Micro Focus 已把它换成空格时也一样，即使只换成一个空格。块中注释行第 7 列之后的制表符被接受，因为那里的文本全是注释（[见下](#procobol-block-area-ends)）。
- 列、IRECLEN 和 ORECLEN 按读取源程序所用编码（`--encoding`）的字节计数，这是用户于 2026-12-22 的决定。依据是间接的，没有哪一页对输入行这样说（[evidence.md](evidence.md#procobol-multibyte-columns)）：
  - bug 265143 和 606918（8.0.5 与 10.1 的 README）按字节截断生成的行：“72 *bytes* not columns”；
  - Pro\*C 把源程序按 NLS_LANG 字符集的字节读取（COMP_CHARSET，Pro\*C/C++ 9.2）；
  - 编码区“can be overridden by your compiler's rules”（26，GUID-776F3ADD）。
- 因此 Shift_JIS 或 EUC 的行在字节数放得下时可以执行：文本按字节不超过第 IRECLEN 列。Cobaltite 读取这样的源程序时也按字节计数（[源程序的编码](#源程序的编码)），所以 EUC 的半角片假名占两列，块中其后的文本可能移到第 73 到 80 列而被忽略；同一行在 Shift_JIS 中仍在 B 区（测试 `pro_cobol_columns_of_euc_and_shift_jis`；[evidence.md](evidence.md#euc-halfwidth-kana-columns)）。
- 块中一行里跨过 6/7、7/8 或 72/73 列的字符，如占第 72 和 73 列的全角字符或 Shift_JIS 的 §，被拒绝，因为没有哪本指南说明 Pro\*COBOL 把它算入哪个区（不拒绝的情形见[注释行与区边界](#procobol-block-area-ends)）。字节数不明的字符（U+FFFD，代表不成字符的字节，或编码中没有的字符，如 Shift_JIS 中的 U+FFE8 到 U+FFEE）在任何行都被拒绝，因为其后文本的列不明。
- 按 UTF-8 读取的源程序从 11.1 起只能有 ASCII，注释也一样：“Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code”（11.1，B28428-03，4-30；26，GUID-E8EED541）。没有版本的 kind 也按此规则。11.1 之前（`oracle:10.2` 及更早），UTF-8 的行和其他编码一样按字节计数。但发往数据库的 SQL 语句文本含 ASCII 以外的字符、且 NLS_LANG 为 UTF8 或 AL32UTF8 时，这些版本也拒绝：10.2 及更早的手册没有这一页，Pro\*COBOL 这时发送什么未知，而 Cobaltite 拒绝未知的行为（design.md；[与数据库相同的字符集](#与数据库相同的字符集)，测试 `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`）。Cobaltite 读取 Pro\*COBOL 的源程序时也按 UTF-8 的字节计列，所以只拒绝 IRECLEN 之后的文本和块中跨过某区末尾的字符。
- 项目没有给出 `format` 时，FORMAT=VARIABLE 按每个文件自己的 `sql` 和选项（包括 `--precompiler-option`）决定其格式；其他预编译器，或不含 FORMAT=VARIABLE 的选项，保持 `[source]` 的格式。
- VARIABLE 的 253 列只在“with the FORMAT=VARIABLE IRECLEN=300 options”时成立。Cobaltite 自己的 VARIABLE 格式到第 250 列为止（见 [compatibility.md](compatibility.md)），这一界限不以 Oracle 的任何页为依据：IRECLEN 更大时，第 250 列之后的文本按这一界限被拒绝。
- FORMAT 一页把其余的交给平台：“The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.”
- 测试：`comp5_is_refused`、`format_values`、`ireclen_values` 和 `input_line_problems_by_format_and_ireclen`、`input_line_problems_by_counting`（crates/cobaltite-rules），`oracle_options`（crates/cobaltite-interp/tests/sql），`pro_cobol_format_and_ireclen` 和 `pro_cobol_line_rules_in_include_members`（apps/cobaltite-cli/tests/input.rs），`pro_cobol_format_variable`（crates/cobaltite-project）。

<a id="procobol-block-area-ends"></a>

在 EXEC SQL 块中，只有三处区边界会改变 Pro\*COBOL 读到的内容：6/7、7/8 和 72/73。注释行第 7 列之后不检查，SQL 注释中跨过 72/73 的字符照常读取（[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)）。

- **11/12，A 区的末尾。** 不检查。EXEC SQL 应写在 B 区，“columns 12 through 72”（26，Coding Areas，GUID-776F3ADD；19c，2.2.4，2-10），但关于 A 区的唯一消息只管关键字从哪里开始：“PCB-00403 EXEC statement cannot begin in Area A”（Error Messages 9.2，A96525-01，p. 43-19；11.2，E17766-03，p. 108-15）。多字节字符绝不会是 EXEC 的 E，所以在哪个区读起来都一样。
- **注释行。** 块中第 7 列（按字节计）为 `*` 的行，不检查区边界，也不检查第 7 列之后的制表符：“COBOL comment lines start with an asterisk (*) in the indicator area”（26，Comments，GUID-EA15DD4C；19c，2.2.6，2-10），所以其文本全是注释。第 7 列之前的制表符仍会移动指示区，因而被拒绝。第 7 列为 `/` 的行按 SQL 文本检查，因为该页只提到星号。
- **SQL 注释。** SQL 注释中跨过 72/73 的字符照常读取：本行在字面量之外以 `--` 或 `*>` 开始的注释，或 `/* ... */` 之中，包括在块中前面某行开始的。无论 Pro\*COBOL 保留哪些字节，注释都没有意义，因为“columns 73 through 80 are ignored”（8.0.5，3-2）。只有第 8 到 72 列能开始或结束注释。字面量只能在续行上从其引号起延续到下一行（26，Continuation Lines，GUID-11119814；19c，2.2.7，2-10），Cobaltite 也这样读。END-EXEC 之后是 COBOL 文本（“END-EXEC.    -- illegal Comment”，GUID-EA15DD4C），那里不认注释。
- **仍然拒绝：** 任何行中跨过 6/7 或 7/8 的字符；在字面量中、单词中（`:A--B` 这样单词内的 `--` 不开始注释）或 END-EXEC 之后跨过 72/73 的字符。
- **COBOL 一侧。** Pro\*COBOL 在编译器读取源程序之前把块中的行变成注释，所以为编译器做的列检查（[源程序的编码](#源程序的编码)）把固定格式块中各行跨过区边界的字符交给上面的规则。这类行只有一条规则，两个检查不会不一致。
- 测试：`pro_cobol_comment_lines_of_a_block_have_no_area_check`、`pro_cobol_multibyte_across_72_in_an_sql_comment_is_read` 和 `pro_cobol_sql_comments_over_lines_of_a_block`（crates/cobaltite-rules），`pro_cobol_comment_lines_of_a_block_are_read`（apps/cobaltite-cli/tests/input.rs，经由 `run`）。

### Pro\*COBOL 的数据库

`[database]` 指定 Pro\*COBOL（`--sql oracle`）的语句交给哪个 Oracle Database，以及由谁执行 PL/SQL 块：

```toml
[database]
kind = "oracle:23"                    # "oracle"，或带上服务器的主版本
connect = "//localhost:1521/FREEPDB1" # CONNECT 没有 USING 时连接到这里
plsql = "database"                    # "database"、"interpreter" 或 "mock"
```

- `kind` 为 `"oracle"`，或 `"oracle:"` 加主版本，如 `"oracle:23"`。Oracle AI Database 26ai 的发行号是 23.26，主版本为 23。
  - 带版本时，`CONNECT` 核对服务器的主版本，不符则拒绝，消息中给出两个版本。
- 写了 `connect` 时，语句由数据库执行。
  - 程序的 `CONNECT ... USING` 优先于 `connect`。
  - 旧名 `default` 报错，消息提示改用 `connect`。
- 没写 `connect` 时，文件中的答案（`[[sql]]`、`other-sql`）代替数据库，没有答案的语句被拒绝。
- `plsql` 指定由谁执行 PL/SQL 块：
  - `"database"`，有 `connect` 时的默认值：数据库。没有 `connect` 时拒绝。
  - `"interpreter"`：Cobaltite 自己的解释器，见 [PL/SQL 解释器](#plsql-解释器)。
  - `"mock"`，没有 `connect` 时的默认值：文件中的答案。
- 有 `connect` 时文件中不能有 `[[sql]]` 和 `other-sql`；`plsql = "mock"` 例外，此时它们回答 PL/SQL 块。
- `[database.session]` 在没有数据库时给解释器提供 USER、UID 和 SYS_CONTEXT('USERENV', ...) 的值；它需要 `plsql = "interpreter"`，与 `connect` 同时出现是错误，见 [PL/SQL 解释器](#plsql-解释器)。
- 测试：`a_description_with_a_database`（crates/cobaltite-description）、`a_database_for_pro_cobol`（crates/cobaltite-interp/tests/sql），以及在 Oracle Database Free 上运行的 `the_version_of_kind_is_that_of_the_server`。

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`，或以 `user/password` 形式的 `CONNECT :USR-PWD`，按程序所写连接。数据库得到每条语句的文本，其中宿主变量作为绑定变量：数值项作为 `NUMBER`，其他作为文本，指示符为负时为 NULL。它给出的结果与答案一样放入宿主变量、SQLCA 和 `SQLSTATE`；错误 `ORA-n` 为 `SQLCODE` `-n`，带其消息，`SQLSTATE` 按 Programmer's Guide 的表 8-4。

可以记录发送给数据库的内容：环境变量 `COBALTITE_DATABASE_LOG` 指定一个文件时，`run` 和编译后的程序对每次调用往其中写一行 JSON，如 `["execute","UPDATE T SET N = :1",[["5","Number"]]]`：文本、每个绑定变量的值（NULL 为 null），以及发送的类型：`Text`（VARCHAR2）、`Number`、`Date`、`Boolean` 或 `Raw`（RAW，为其字节的十六进制字符）；LOB 定位符为 `Blob`、`Clob`、`Nclob` 或 `Bfile`。通过 JDBC 的 Java 翻译用系统属性 `cobaltite.database.log` 写同样的行（[java.md](java.md#通过-jdbc-的数据库)）。

日志记录的是数据库收到的字节。ASCII 文本写成 JSON 字符串；其他文本（语句、值、主机表的元素、CLOB 的片段）写成 `["bytes","<hex>"]`，即它在连接所用的 NLS_LANG 字符集（没有时为 UTF-8）中的字节，例如 JA16SJIS 的 X'8790' 写成 `["bytes","8790"]`（Pro*COBOL Programmer's Guide 12.2，4-33；Globalization Support Guide 19，GUID-372A5104）。NCLOB 的文本以 UTF-8 发送，写成 JSON 字符串。使用 `plsql = "interpreter"` 时，日志是解释器内部连接的日志，该连接以 UTF-8 建立，因此文本是 UTF-8 的字节。

- `OPEN` 执行查询但不取任何行；之后每个 `FETCH` 取自己的那一行。因此某一行的错误随该行的 `FETCH` 出现，选择列表中的 `NEXTVAL` 只对取到的行求值。`SQLERRD(3)` 计到目前为止取到的行数。
- 日期、时间、间隔、LOB、RAW 和 BOOLEAN 列进入字符宿主变量时，由数据库转换，与 Pro\*COBOL 对字符宿主变量所做的转换相同：
  - `DATE`、`TIMESTAMP`、`TIMESTAMP WITH TIME ZONE` 和间隔是会话格式的文本：`NLS_DATE_FORMAT`、`NLS_TIMESTAMP_FORMAT` 和 `NLS_TIMESTAMP_TZ_FORMAT`（Pro\*COBOL Programmer's Guide 10.2 的 4-36“Explicit Control Over DATE String Format”，23 的 4.12）。字符宿主变量写入 `DATE` 列时也由数据库用同一格式转换（10.2，4-36）。
  - `CLOB` 和 `NCLOB` 是其全部文本（SQL Language Reference 23，Table 2-9），像任何文本一样按宿主变量截断，指示变量得到其长度（G 4-19）；5000 个字符的 CLOB，Oracle Free 给出 5000。
  - `RAW` 和 `LONG RAW` 转换为十六进制字符，与 `RAWTOHEX` 相同（Pro\*COBOL Programmer's Guide 23，4.13.5）。
  - `BLOB` 不能转换为字符（Table 2-9）：数据库给出 ORA-00932。
  - Oracle 23 的 `BOOLEAN` 进入 `PIC 9` 为 1 或 0，进入 `PIC X` 为 `TRUE` 或 `FALSE`（23，5.4）。
  - 测试：apps/cobaltite-cli/tests/oracle/datetime.cbl。
- 每个连接是一个独立的会话，有自己的事务和 NLS 设置：默认连接，以及每个运行时上下文中每个 `AT` 名字的连接（G 3-3 至 3-6、12-7）。
  - `AT name CONNECT ...`、`CONNECT ... AT name USING ...` 和 `AT :host` 连接并使用该名字的连接（3-3 至 3-5、E-12）；`AT` 的宿主变量给出名字，不是绑定变量。
  - `OPEN`、`FETCH` 和 `CLOSE` 在其游标的 `DECLARE` 所在的连接上执行（3-5）。
  - `COMMIT`、`ROLLBACK` 和 `RELEASE` 结束自己连接的事务；`RELEASE` 只结束那个连接。
  - 在不存在或已结束的连接上执行的语句得到 ORA-01012 “not logged on”，与第一个 `CONNECT` 之前的语句相同。
  - `CONTEXT USE :c` 之后的语句使用该运行时上下文的连接，一个上下文的游标不是另一个上下文的游标（12-7）。
  - 测试：apps/cobaltite-cli/tests/oracle/at.cbl。
- 声明了 `SCROLL` 的游标是 OCI 的可滚动游标（Pro\*COBOL Programmer's Guide 23，5.6.1.3）。
  - `FETCH` 的 `FIRST`、`PRIOR`、`NEXT`、`LAST`、`CURRENT`、`ABSOLUTE n` 和 `RELATIVE n` 把游标移到某一行并取出该行。行号从 1 开始，`CURRENT` 就是 `RELATIVE 0`（OCI Programmer's Guide 19c 的“About Using Scrollable Cursors in OCI”、OCIStmtFetch2）。`BEFORE` 和 `AFTER` 是 Db2 的，被拒绝。
  - 没有取到行的 `FETCH` 为 NOT FOUND：+1403，MODE=ANSI、ANSI14 或 ANSI13 时为 +100。Oracle Database Free 对 `ABSOLUTE 0` 和 `ABSOLUTE -1` 也给出 NOT FOUND。
  - `SQLERRD(3)` 是 `OPEN` 以来该游标取到过的最大行号（同一运行库的 Pro\*C/C++ Programmer's Guide 19c，8.4.4）。
  - 越过行之后的 `FETCH` 之后游标的位置，用应答时和用数据库时一样被拒绝：没有手册说明。经 ODPI-C，Oracle Free 在越过 5 行的 `NEXT` 之后对 `CURRENT` 给出 NOT FOUND、对 `PRIOR` 给出第 4 行，但那是 ODPI-C 自己的计数（`dpiStmt_scroll`），不是 Oracle 的。查过而没有说明的：OCI Programmer's Guide 19c 的 `OCIStmtFetch2`；Pro\*C/C++ Programmer's Guide 19c 的 6.6.1.3、8.4.4；Pro\*COBOL Programmer's Guide 8.1.5 到 26 的 23，5.6.1.3。不依赖位置（`FIRST`、`LAST`、`ABSOLUTE`）的 `FETCH` 照常进行。
  - 测试：apps/cobaltite-cli/tests/oracle/scroll.cbl 和 oracle-refused/scroll-beyond.cbl。
- 没有处理任何行的语句：
  - `UPDATE` 和 `DELETE` 没有处理任何行时为 NOT FOUND：+1403，MODE=ANSI、ANSI14 或 ANSI13 时为 +100（G 8-7、8-15）。静态和动态 SQL 都一样。
  - `INSERT` 没有插入任何行时，MODE=ANSI、ANSI14 或 ANSI13 下为 +100（8-7），MODE=ORACLE 下正常结束。
  - `MERGE` 没有处理任何行时正常结束。手册里没有 `MERGE`。
- 带 `RETURNING` 或 `RETURN ... INTO` 的 `INSERT`、`UPDATE` 和 `DELETE` 把数据库返回的值放入 `INTO` 的宿主变量，与 `SELECT ... INTO` 取得其行相同（G 5-7、E-24、E-42、E-65）。
  - NULL 把指示变量设为 -1。
  - 没有行时宿主变量保持原值，`UPDATE` 和 `DELETE` 为 NOT FOUND。
  - 多于一行会被拒绝，用应答时和用数据库时都一样。此时不是表的宿主变量得到什么，由 Pro*COBOL 的运行库 SQLLIB 决定，而不是由服务器决定：服务器返回所有行，ODPI-C 全部取得而不报错。查过而没有说明的：
    - Programmer's Guide 8.1.5 到 26 的“DML Returning Clause”（10.2 的 5-7，23 的 5.3.3）；8.0.5 没有 RETURNING。
    - 附录 E 的 DELETE、INSERT 和 UPDATE（10.2 的 E-24、E-42、E-65）。
    - SQL Language Reference 23 的 returning_clause，多行时用绑定数组。
    - 同一运行库的 Pro*C/C++ Programmer's Guide：19c（6.4）和 23ai 的“The DML Returning Clause”，其中关于多行的话只针对 ANSI 动态 SQL；8.0、8.1.5、9.2 和 19c 的“Host Arrays”。
    - SELECT_ERROR、SQL-02112 和 ORA-01422（Pro*COBOL 和 Pro*C 的 Guide，Error Messages 8.0.5 到 21）：都只针对 `SELECT ... INTO`。
    - Programmer's Guide to the Oracle Precompilers 1.8 和 Pro*COBOL Supplement 1.8：没有 RETURNING。
    - OCI Programmer's Guide 9.2 和 19c 的“Array Interface for DML RETURNING Statements”：一行的缓冲区得到多行时返回 OCI_SUCCESS_WITH_INFO，DML 已完成。SQLLIB 是否传递它、宿主变量留下哪一行，没有任何一页说明。
- `CURRENT OF` 指游标最后取到的那一行（G 4-6、5-12）。
  - `CURRENT OF` 所指的游标如果没有 `FOR UPDATE`，就像 Pro*COBOL 那样加上（3-16）。它的查询把每一行的 ROWID 一起带回。
  - `COMMIT` 或 `ROLLBACK` 之后从 `FOR UPDATE` 游标 `FETCH`，结果由数据库给出：ORA-01002 “fetch out of sequence”（3-16）。
  - 对未打开的游标或没有当前行的游标使用 `CURRENT OF`，结果是 SQL-02118 “Invalid row for a WHERE CURRENT OF operation”，SQLSTATE 24000，不修改任何行。还没有 `FETCH`、或上一次 `FETCH` 没有取到行时，游标没有当前行。手册只说这“results in an error and processes no rows”（5-12）；错误码出自 Database Error Messages，SQLSTATE 出自 Table 8-4。
  - 对多表游标（连接、表的列表、`UNION`）使用 `CURRENT OF` 是不允许的，用应答时和用数据库时都一样：“You cannot use the CURRENT OF clause with a cursor declared with a join”（5-12）。测试：apps/cobaltite-cli/tests/oracle-refused。
- `SELECT ... INTO` 比它能接收的多取一行：没有行为"未找到"，两行为 `-2112` 和 `21000`（表 8-4 的 SQL-02112），`SELECT_ERROR=NO` 时取第一行。
- PL/SQL 块（`EXECUTE BEGIN ... END; END-EXEC`）和 `CALL` 交回它们赋给宿主变量的值；块中一个宿主变量无论出现在哪里都是同一个绑定变量。`CALL` 就是 SQL 的 CALL，原样交给数据库（G E-9），所以不存在的名字得到 ORA-06576；带 `INTO` 时，函数返回的值像查询的一行那样放进它的宿主变量，NULL 也一样（6-16）。
- `COMMIT`、`ROLLBACK` 和 `RELEASE` 结束事务和连接。`COMMIT COMMENT 'text'`（也可以带 `RELEASE`）、`ROLLBACK TO SAVEPOINT`，以及结束一个存疑分布式事务、不影响当前事务的 `COMMIT` 和 `ROLLBACK FORCE`（G E-11、E-56），原样交给数据库。SQL Language Reference 23（COMMIT 的 FORCE Clause）有 `FORCE 'text', integer`，但 Oracle Database Free 23 对它给出 ORA-00922。方法 1 到 3 的动态 SQL 也执行；`PREPARE` 只保存文本，执行时由数据库解析。

- `FETCH` 到 `EXEC SQL VAR` 的宿主变量：得到的值与回答时一样，经过外部数据类型（G 4-34 到 4-38）。游标查询中的宿主变量也是如此。
- 语句发送的 `VAR` 宿主变量是其文本或数值。
  - `NUMBER` 和 `VARNUM` 发送其字节所表示的数（4-7、4-8，4-38 的 Table 4-13）。
  - `RAW`、`LONG RAW`、`VARRAW` 和 `LONG VARRAW` 发送其字节的十六进制字符。数据库在需要 RAW 的地方把它们变成同样的 RAW，在需要字符的地方 RAW 也就是这些字符（SQL Language Reference 23，“Implicit Data Conversion”）。Oracle Free 对 `RAW`、`LONG RAW`、`VARCHAR2` 列以及带 `RAW` 列的 `WHERE` 都给出了这样的结果。
  - `ROWID` 发送语句放进去的 ROWID 文本，不带填充的空格。手册对其字节什么都没说（“you can assume nothing about its contents”，4-7），而数据库以文本给出 ROWID（4-14 的 Table 4-7，注 6）。Oracle Free 在 `WHERE ROWID =` 中接受了它。
  - 描述的应答把 `RAW`、`LONG RAW`、`VARRAW` 或 `LONG VARRAW` 作为字节比较。构成 UTF-8 文本的字节与 `with` 中的该文本相符；任何字节都与 `{ hex = "..." }` 相符，如 X'0102ABFF'，或以 Shift_JIS 读入的源码中 日 的字节（`{ hex = "93FA" }`）。它们不读成 U+FFFD（否则其他字节也会是它），不比较它们的语句照常执行（varsend.cbl）。`ROWID` 是其 ASCII 文本，其他字节被拒绝并指出字节（测试 `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`，Java 翻译也运行它）。
  - `DATE` 由其 7 个字节（4-4）作为数据库的 DATE 发送；`BOOLEAN` 作为 BOOLEAN 发送，"TRUE"、"true" 和非 0 整数为 TRUE，"FALSE"、"false" 和 0 为 FALSE（Programmer's Guide 23，4.1.2.24）。PL/SQL 块也以同样的类型还回它们。Oracle Free 在 `INSERT` 和 `WHERE` 中接受了它们，并还回了加 1 后的 DATE 和 BOOLEAN 的 `NOT`；之后 BOOLEAN 的 `PIC X(5)` 中为 `FALSE`。
  - 拒绝：PL/SQL 块中的 raw 类，因为块会还回字符；以及块中 `DATE` 或 `BOOLEAN` 的宿主表，因为它会被绑定到字符的 PL/SQL 表。
  - 测试：tests/oracle/varsend、varrowid 和 vardate（也用 PL/SQL 解释器）；crates/cobaltite-interp/tests/sql/cases.rs 的 `var_rowid_of_pro_cobol`。
- `FETCH` 到宿主表时，取得的行数等于表的元素数，或 `ARRAYLEN` 所说的数；最后一批行数较少，以 NOT FOUND 结束，`SQLERRD(3)` 计入至今的全部行（G 7-4 到 7-7）。测试：tests/oracle/fetchvar。
- 带宿主表的 `INSERT`、`UPDATE`、`DELETE` 和 `MERGE`（动态 SQL 中 `USING` 的宿主表也一样）对全部元素或 `FOR :n` 所说的元素只执行一次（G 7-9 到 7-12）。
  - `SQLERRD(3)` 是全部元素一共处理的行数。错误在其所在的行停下，此时 `SQLERRD(3)` 是它之前的行数（7-6）：第二行主键重复时，Oracle Free 给出 1。
  - 对任何元素都没有找到行的 `UPDATE` 和 `DELETE` 为 NOT FOUND，与没有宿主表时相同（8-7、8-15）。
  - 宿主表不能与 `CURRENT OF` 一起使用（7-5）。
- `SELECT INTO` 宿主表时，取得的行数等于最小的表的元素数（7-5、7-7）。
  - 没有行为 NOT FOUND，与没有宿主表时相同。多于这个数时为 SQL-02112，`SELECT_ERROR=NO` 时取前面的行（7-5、14-40）。
  - 行数比表的元素少但不为零时，用数据库会被拒绝，因为没有手册说明 Pro\*COBOL 此时给出什么；应答必须给出 `sqlcode`。`FETCH` 此时为 NOT FOUND（7-6）。查过而没有说明的：Pro\*COBOL Programmer's Guide 8.1.5 到 26 的“Selecting into Tables”（10.2，7-5）；Pro\*C/C++ Programmer's Guide 19c，8.4；OCI Programmer's Guide 19c 的 `OCIStmtExecute`。
  - SQL-02112 之后 `SQLERRD(3)` 的值未知，程序读它时运行结束并说明原因，用应答和用数据库都一样。手册说出错后它“undefined”，只有“during a table operation”的错误例外：那时它是出错那一行之前处理的行数；但手册没说 SQL-02112 是否属于这种错误，也没说在哪一行。查过：Pro\*COBOL Programmer's Guide 8.0.5、10.2 和 23（7-5 到 7-7、8-9、SELECT_ERROR 14-27）、Programmer's Guide to the Oracle Precompilers 1.8（第 8、9 章），Error Messages 8.0.5 和 19 的 SQL-02112（ORA-02112）。测试：`more_precompiler_options`。没有表时，它与其他错误之后一样保持前一条语句的值。
- 测试：tests/oracle/tables 和 oracle-refused/select-fewer。
- PL/SQL 块中的宿主表绑定到块所调用过程的 PL/SQL 表（`INDEX BY BINARY_INTEGER`），可以是 IN、IN OUT 或 OUT，块只执行一次（6-10 到 6-12）。
  - 传入全部元素，或 `ARRAYLEN` 所说的个数（6-12）。
  - 块执行后，宿主表得到 PL/SQL 表中现有的那么多元素，之后的元素保持原值。Oracle Free 对 Sample Program 9（6-18 到 6-21）就是这样：最后一批 1 行留下了前一批的 2 行。
  - 数值宿主表是 NUMBER 的表。`PIC X` 的宿主表是 CHARF，“can only be mapped to PL/SQL tables of type CHAR”，`PICX=VARCHAR2` 时是 VARCHAR2（6-11，Table 6-1）。默认设置下对 VARCHAR2 的表，Oracle Free 给出 ORA-06550 和 PLS-00418 “array bind type must match PL/SQL table row type”。
  - 动态 SQL 在有 `ARRAYLEN ... EXECUTE` 时这样绑定（6-13）。
  - 没有它时块“will be executed multiple times”，每个元素执行一次（6-13）。
    - 执行次数为最小的表的元素数，或 `ARRAYLEN` 所指定的数；每次取各自的元素。
    - 每次返回的值放入该次的元素。
    - 出错时在那一次停止。之前各次的元素保留它们返回的值，因为“processing stops at the row that caused the error”（7-6）。Oracle Free 在第二次给出 ORA-00001，第一次的行已插入。
    - 与表并列的标量被拒绝，因为“simple host variables are treated as host tables of dimension one”（7-10）。
    - 与其他块一样，不设置 `SQLERRD(3)`。
    - 测试：tests/oracle/dynblock，即 6-13 的示例。
  - 测试：tests/oracle/calldemo（按 Sample Program 9 的说明用 `PICX=VARCHAR2`）和 calldemo-charf。
- 游标变量（`SQL-CURSOR`）用数据库时与用应答时一样工作：PL/SQL 块或它所调用的过程打开它，`FETCH` 和 `CLOSE` 使用它（6-23 到 6-25）。
  - 块把它作为 REF CURSOR 绑定。块执行后它是数据库的一个游标，每次 `FETCH` 从中取自己的行，与程序的游标一样。
  - `FETCH` 取一行，或者对宿主表取表的元素数那么多行。最后一行之后为 NOT FOUND，`SQLERRD(3)` 计入至今的全部行（6-24、7-6）。`FREE` 也关闭它。
  - 拒绝：传给块的游标变量仍然打开时，因为它也会作为 IN 传入，这一点尚未实现。先关闭它，就像 Sample Program 11 那样。
  - 与没有数据库时一样拒绝：动态 SQL 中的游标变量（6-27）。
  - 测试：tests/oracle/curvar（Sample Program 11 及其 `OPEN_CUR`，然后是块中的 `OPEN :cv FOR`）和 oracle-refused/curvar-open。
- 通用 ROWID（`SQL-ROWID`）就是数据库为 ROWID 给出的文本。`SELECT ROWID INTO` 和 PL/SQL 块设置它，`WHERE ROWID = :rid` 把它送回，由数据库转换（4-25、4-26）。
  - 堆表的物理 ROWID 和索引组织表的逻辑 ROWID 都可以。
  - 它与任何文本一样绑定，最多 32767 字节，PL/SQL 把它当作 `VARCHAR2`；ROWID “requires from 18 to 4000 bytes”（4-14 的 Table 4-7，注 6）。超过 32767 字节的绑定在块的 SQL 中是 `CLOB`，Oracle Free 23 对把 ROWID 放进它给出 ORA-00932。
  - 测试：tests/oracle/rowid（静态 SQL、块，以及 `USING` 中带 ROWID 的动态 SQL 块）。
- ANSI 动态 SQL 的描述符和方法 4 的 SQLDA 用数据库时与用应答时一样工作。
  - `DESCRIBE INPUT` 和 `DESCRIBE BIND VARIABLES` 与没有数据库时一样，从语句文本取名字。
  - `DESCRIBE OUTPUT` 和 `DESCRIBE SELECT LIST` 请数据库描述查询而不执行它（OCI 的 describe only）。
  - `USING DESCRIPTOR` 按各项或缓冲区的外部数据类型发送其值（11-12 的 Table 11-2）：NUMBER、INTEGER、FLOAT、VARNUM、DECIMAL 和 DISPLAY 作为 NUMBER；字符类型以及 ROWID（11）作为文本（VARCHAR2），ROWID 的文本由数据库转换成 ROWID（4-6、4-7、4-25）；DATE（12）作为 DATE，取自它的 7 个字节（4-4 的 Table 4-3）；RAW（23）、LONG RAW（24）、VARRAW（15）和 LONG VARRAW（95）作为 RAW，即这些字节本身（VARRAW 和 LONG VARRAW 含长度字段）。主机变量是相应外部数据类型的变量：由 `EXEC SQL VAR` 指定，或是 11-12 的 Table 11-2 中对应的 COBOL 数据类型（PIC X(n)，字节按该类型的格式，4-4、4-6 至 4-8；ROWID 为其文本，4-25、4-26）。`TYPE_CODE=ANSI` 时，这些类型也由 Oracle 代码的负数给出（10-3）。
  - `FETCH ... INTO DESCRIPTOR` 和 `FETCH ... USING DESCRIPTOR` 取行，最后一行之后为 NOT FOUND（11-27）。
  - 测试：tests/oracle/ansidyn（Sample Program 12，10-21 至 10-25）、method4（Sample Program 10，加上用 `INTEGER` 绑定的 `UPDATE`）和 descvals（ROWID、DATE、RAW、VARRAW 和 LONG RAW 的值，含 NULL）。
- 带描述符或 SQLDA 的 `FOR n`，即 Oracle 的批量操作（10-7；“Using Host Tables with Method 4”，11-29 至 11-33），每个项取 n 个值，每行一个：
  - 预编译的 `INSERT`、`UPDATE`、`DELETE` 或 `MERGE` 的 `FOR n EXECUTE` 是一次执行 n 行绑定，与宿主表相同（7-9 至 7-12）。`SQLERRD(3)` 为处理的行数。
  - `FOR n FETCH ... INTO DESCRIPTOR` 和 `FOR n FETCH ... USING DESCRIPTOR` 取 n 行。行数不足的最后一批为“no data found”，`SQLERRD(3)` 为至此的行数，与宿主表相同（7-7、8-6）。
  - 指示变量为 -1 时发送 NULL，取到 NULL 时把指示变量设为 -1。
  - 测试：tests/oracle/ansifor 和 method4for（照程序 DYN4INS，11-29 至 11-31），用数据库、用应答，以及在 Java 中。
- `DESCRIBE` 为每列给出的内容，来自数据库：
  - TYPE：11-11 的 Table 11-1 的代码，10.2 至 26 版指南相同：`VARCHAR2` 1、`NUMBER` 2、`DATE` 12、`RAW` 23、`CHAR` 96。
  - LENGTH 和 OCTET_LENGTH：`VARCHAR2`、`CHAR`、`RAW` 为以字节计的最大长度（11-6、10-12）。`NUMBER` 为 22，即 OCI 描述它的长度（OCI Developer's Guide 19c，Table 8-13，`OCI_ATTR_DATA_SIZE`）。`DATE` 为 7，“fixed at 7 bytes”（4-2 的 Table 4-1）。
  - `NUMBER` 的 PRECISION 和 SCALE 照数据库所给：没有精度的，Oracle Free 给出 0 和 -127。`SELDVLN` 的低两个字节放它们（11-7），INTERNAL_LENGTH 与它的值相同（10-13）。
  - NULLABLE 和 `SELDVTYP` 的 NULL 位（11-15）照数据库所给；NATIONAL_CHARACTER 对 `VARCHAR2` 和 `CHAR` 为 1，其他为 0（10-13）。
  - ANSI 描述符的 `NCHAR` 和 `NVARCHAR2`：TYPE 为 96 和 1，LENGTH 按字符计，OCTET_LENGTH 和 INTERNAL_LENGTH 按字节计，NATIONAL_CHARACTER 为 2（10-12 的 Table 10-4、10-13、Table 10-5）。对 AL16UTF16 的 NCHAR(5) 和 NVARCHAR2(10)，Oracle Free 给出 10 和 20 字节。测试：tests/oracle/ansinat。
  - CHARACTER_SET_NAME 不设置，因为没有指南说明它是哪个名字（10-13）；对它的 GET 会被拒绝。
- 用数据库时拒绝的，各自写明查过的页：
  - `LONG`、`ROWID`、`LONG RAW` 的 `DESCRIBE`：没有指南说明其长度（10-12、11-6、11-7、4-2 的 Table 4-1），OCI 也没有（Table 8-13）。
  - `FLOAT`：SQLPRC 和 SQLPR2 给出的精度不同（11-14，Table 11-4）。
  - 放入 Method 4 的 SQLDA（`DESCRIBE SELECT LIST`）的 `NCHAR` 和 `NVARCHAR2`：NCHAR 列是 ANSI 动态 SQL 的 Oracle 扩展（10.4），而对 Method 4，指南只说明 `CHAR` 的 `SELDVLN` 按字节计（11-8）。查过：Pro\*COBOL Programmer's Guide 10.2、23、26 第 11 章。测试：tests/oracle-refused/describe-nchar-method4。
  - 不在 Table 11-1 中的类型，如 `TIMESTAMP`、`CLOB`、`BINARY_FLOAT`。
  - `TYPE_CODE=ANSI` 时的 `DESCRIBE OUTPUT`：代码“when ANSI type exists”时为 ANSI 的（10-9 的 Table 10-3），但没有指南说明 `NUMBER`、`CHAR`、`DATE` 列得到哪一个。查过：Pro\*COBOL Programmer's Guide 10.2 至 26（10-3、10-9、10-12）；Pro\*C/C++ Programmer's Guide 19c（14.2、14.4、14.5.3）。
  - n 大于 1 时带描述符或 SQLDA 的 `FOR n OPEN`：查询的每个绑定变量会得到 n 个值，而查询怎样用它们，没有指南说明。`SELECT` 中不允许 `FOR`，因为“its meaning is unclear”（7-13），对 `OPEN` 指南只说明大小（10-7）。查过：Pro\*COBOL Programmer's Guide 10.2（7-12、7-13、10-7、11-29 至 11-33）。可滚动游标的 `FETCH` 中的 `FOR` 也拒绝。
  - 带描述符或 SQLDA 的 PL/SQL 块。
  - 测试：tests/oracle-refused/describe-rowid、typecode-ansi 和 descriptor-for-open。
- 编译后的程序把 `SET DESCRIPTOR` 给出的项（`DATA`、`INDICATOR`、`RETURNED_LENGTH`）按其地址保留，供之后的语句使用（10-4、10-5）。测试：tests/compile/sql-ansi-descriptors-ibm。

尚未支持、以原因拒绝的：上述以外语句中的宿主表，以及不是由 `SELECT INTO` 或 `FETCH` 取得的 LOB 定位符（见下）。

有数据库时，LOB 定位符指向数据库的 LOB（G 10.2，13-5 至 13-19）。测试：tests/oracle/lob，用数据库和 lob.toml 的应答各运行一次。

- 由 `SELECT INTO` 和 `FETCH` 取得；多于一行时为 SQL-02112，任何定位符都不取得 LOB（Table 8-4）：没有宿主表时取进单个定位符；取进定位符的宿主表时，每个元素取得一行的 LOB（7-5、7-6、13-6；tests/oracle/lobtab）。程序的 `FETCH` 取进定位符的列，打开游标时就按定位符取得。
- 语句发送的定位符宿主表，每个元素是一个定位符，与 `INSERT` 和 `UPDATE` 的宿主表相同（7-10；tests/oracle/lobtab）。它的元素是 `ALLOCATE :table` 按 `FOR` 所述或全部给出的句柄（13-6）。
- `ALLOCATE` 给出的 BLOB、CLOB 或 NCLOB 在数据库上为空，不属于任何表（13-5），与应答模式给出的空 LOB 相同；`FREE` 将其丢弃。
- 语句发送定位符时，发送它持有的数据库 LOB；没有 LOB 时发送该定位符类型的 NULL（13-5、13-8）。`RETURNING ... INTO` 定位符取得该行的 LOB（5-7、13-5）。
- LOB 的语句在数据库上执行：`DESCRIBE`、`READ`、`WRITE`、`WRITE APPEND`、`TRIM`、`ERASE`、`APPEND`、`COPY`、`ASSIGN`、`OPEN`、`CLOSE`、`CREATE TEMPORARY` 和 `FREE TEMPORARY`。它们经由 PL/SQL 块中的 DBMS_LOB 执行，因为该 crate 以 UTF-16 单位计算 CLOB 中的位置；`ASSIGN` 是 PL/SQL 的赋值，会复制临时 LOB（13-9）。
- 数据库的错误就是 SQLCODE；应答模式则拒绝（代码见下）。
- 以原因拒绝的：
  - PL/SQL 块中定位符的宿主表，因为 Pro*COBOL Programmer's Guide 10.2 的 Table 6-1（6-11）没有 LOB 的 PL/SQL 表；以及由 PL/SQL 解释器执行时把定位符作为块绑定变量的情况，因为该 LOB 是输入描述或数据库中 Pro\*COBOL 定位符的 LOB，不是解释器持有的 LOB（Pro\*COBOL 在块中绑定 SQL-CLOB 定位符：在 Oracle Database Free 23.26.4 上实测，`DBMS_LOB.SUBSTR(:L, 10, 1)` 读到其文本，SQLCODE 0；13-5 至 13-8）；
  - LOB Buffering Subsystem（`ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER`；13-7），因为 ODPI-C 没有缓冲。
- `FILE SET` 由 tests/oracle/lobfile 测试：其中的 BFILE 定位符的 DIRECTORY 不是数据库的对象，文件也不在机器上；测试检查 `FILE SET` 与 `DESCRIBE` 给出的结果，以及语句发送、查询取得和 `RETURNING ... INTO` 给出的 BFILE。
- `LOAD FROM FILE` 和 `FILE CLOSE ALL` 由 tests/oracle/lobload 测试：BFILE 是目录对象 `CBL_LOB_DIR` 中的 `image.gif`，该目录对象和内容为 `HELLO` 的文件由 `tools/oracle-db.sh` 在容器中建立。测试把它装入 BLOB，也装入 CLOB：数据库把文件的字节当作 AL16UTF16（见下）。

Oracle Database Free 23 通过 `oracle` crate（OCI）的实测结果：

- 在末尾之后写入时，CLOB 用空格、BLOB 用零字节填补空隙，与应答相同（13-10、13-12）。
- 手册只说是错误、没给代码的情况：TRIM 超过长度为 ORA-22926，第二次 OPEN 为 ORA-22293，CLOSE 未打开的 LOB 为 ORA-22289，在末尾之后 READ 为 ORA-01403。有数据库时这些就是 SQLCODE；应答模式则拒绝。经由 DBMS_LOB 时，偏移 0 为 ORA-21560；Cobaltite 与应答模式一样拒绝偏移 0。测试：tests/oracle/loberr，它没有 toml，所以没有数据库时被拒绝。
- 不带 `FOR UPDATE` 的 `SELECT` 取得的定位符也能写入：数据库并不要求手册所说的行锁（13-5）。应答模式拒绝这种写入。测试：tests/oracle/loberr。
- 表中 CLOB 的块大小为 8060。测试：tests/oracle/loberr。
- 临时 LOB 可以绑定到 `INSERT ... VALUES`，插入的是它的值。测试：tests/oracle/loberr。
- `ALLOCATE` 给出的空 NCLOB 用 `CAST(EMPTY_CLOB() AS NCLOB)`：`TO_NCLOB(EMPTY_CLOB())` 是临时 LOB，`ISTEMPORARY` 会按临时 LOB 报告。测试：tests/oracle/lob。
- `LOAD FROM FILE` 装入 CLOB 时把文件的字节当作 AL16UTF16，即大端的字节对：`AB` 得到 U+4142，`ABCD` 得到 U+4142 U+4344，`HELLO` 得到 U+4845 U+4C4C，多出的一个字节被丢弃。手册说不做字符集转换（13-14）。测试：tests/oracle/lobload。

程序员指南 12.1（日文版，`reference/` 中的 HTML）的示例程序，由 `apps/cobaltite-cli/tests/oracle.rs` 的测试 `samples_of_the_guide` 用 `run` 对 Oracle Database Free 运行，`tools/oracle-test.sh` 会运行这个测试。测试从指南中取出程序、DEPT 和 EMP 表及其行（"DEPT表およびEMP表のサンプル"），以及 CALLDEMO.SQL 和 SAMPLE11.SQL 的包。每个程序运行前，它都为用户 SCOTT 重新建立这些对象；示例程序以 SCOTT/TIGER 登录，这个用户由 `tools/oracle-db.sh` 建立。然后输入 `<name>.in`，把每个程序显示的内容与 `tests/oracle-samples/<name>.out` 比较。没有指南时，测试打印原因并跳过。

- 运行，结果与 Oracle 对指南中的行所做的相同：1、2、3、6、7、8、9、10、11 和 14。示例程序 2 在 TURNER 处以 ORA-01405 停止：指南中 TURNER 的 COMM 为 NULL，而程序取它时没有指示变量。
- 运行到被拒绝的地方为止：
  - 4，到显示图像为止。没有指示变量、又比宿主变量长的 LONG RAW，指南 4-20 说是错误，5-5 说不是。
  - 12，在 `GET DESCRIPTOR` 取 PRECISION 时被拒绝，因为没有 `SET DESCRIPTOR` 设过它。
- 对正文的一处修正：指南把 1 和 4 开头的注释行排在没有六列序号区的位置，`*` 落在第 1 列；测试把它们放到第 7 列，与其他示例相同。
- 拒绝：ORACON，以及第 12 章的 ORATHRD2、THREAD-1 和 THREAD-2，因为它们需要 Micro Focus 线程的 `START`，而它被拒绝。它们使用的运行时上下文已经完成（单元 9；[句柄与运行时上下文](#procobol-的句柄与运行时上下文)）。
- 不运行：示例程序 5，Oracle Forms 用户出口（8.0.5 版指南 13-9，8.1.5 版 12-9；之后的指南没有示例程序 5）；示例程序 13，指南只写了 "See SAMPLE13.PCO in the demo directory"（12.2 版 2.4.1.2 "Nested Program Example"，2-20），没有正文。

解释器和编译后的程序需要 cargo 特性 `oracle`，运行时需要 Oracle Instant Client。`tools/oracle-test.sh` 在容器中启动 Oracle Database Free，用它执行 `apps/cobaltite-cli/tests/oracle` 中的程序（解释执行和编译执行），并用它们的答案代替数据库再执行一次：结果都相同。没有答案的程序属于只有数据库能决定的情况，没有数据库时被拒绝。设置 `COBALTITE_ORACLE_KEEP=1` 时，容器保留到下一次运行。它也用 Oracle 执行 PL/SQL 解释器的用例。单独运行 `tools/oracle-db.sh` 只启动数据库并保留它（容器 `cobaltite-oracle`）：用固定的镜像，即 Oracle Database Free 23.26.4，因为用例是用它实测的。合并测试也运行 `tools/oracle-test.sh`。

JA16SJIS 的数据库是第二个容器，供 `tests/oracle_sjis.rs` 使用：`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh` 在一台机器上第一次运行时从 oracle/docker-images 构建镜像（约 30 到 40 分钟；gvenzl 的镜像只有 AL32UTF8），并保留容器 `cobaltite-oracle-ja16sjis`，端口 1522，连接串在 `COBALTITE_ORACLE_JA16SJIS` 中。设置 `COBALTITE_ORACLE_JA16SJIS=start` 时 `tools/oracle-test.sh` 也启动它；没有这个数据库时这些测试被跳过。

数据库测试同时运行，而不是逐个运行。`tests/oracle` 的每个程序建立并删除自己的表（`CBL_...`），运行这些程序的测试最多用 16 个线程运行它们，共享同一个表的程序（`nothing` 和 `nothing-ansi`）依次运行。`with_the_database_and_with_the_answers` 和 `in_java_with_the_database` 运行相同的程序，都用用户 COBALTITE，因此互相等待：这个用户不能改，因为 `loop` 和 `tables` 在数据库的错误信息中打印其模式名（`COBALTITE.CBL_EMP_PK`）。

在 EC2 构建机上实测，2026-12-21：

- 改前，逐个程序运行，共 330 秒：`in_java_with_the_database` 162 秒，`with_the_database_and_with_the_answers` 131 秒，`refused_with_the_database` 21 秒，`samples_of_the_guide` 9 秒，`host_length_with_the_database` 2.5 秒，`cobaltite-description` 的用例 2 秒。
- 现在，全部同时运行：`apps/cobaltite-cli/tests/oracle` 24–30 秒，`cobaltite-description` 的用例 1 秒。

### COBOL 常用的数据库

程序访问其中哪一种，由预编译器决定，而不是由方言决定：见 [precompilers.md](precompilers.md)。

COBOL 程序常用的数据存储、访问方式和过程语言（如有）：

| 数据库 | COBOL 的访问方式 | 过程语言 |
|---|---|---|
| Oracle | Pro\*COBOL（`EXEC SQL`） | PL/SQL |
| Db2 for z/OS 与 Db2 LUW | COBOL 的 SQL 预编译器 | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL 经 OCESQL；ODBC 或 JDBC | PL/pgSQL（以及其它 PL/\*） |
| MySQL、MariaDB | OCESQL；ODBC 或 JDBC | 存储程序（SQL/PSM 风格） |
| SQL Server、Sybase | Micro Focus OpenESQL（ODBC），T-SQL 方言 | T-SQL |
| SQLite | GnuCOBOL 等经 SQL 接口或扩展 | 无自己的过程语言 |
| IMS | COBOL 调用 DL/I | 无（DL/I，不是 SQL） |
| IDMS | IDMS COBOL 方言的 DML | 无（其 DML） |
| CICS 下的 VSAM；Micro Focus、ACUCOBOL-GT Vision 和 RM/COBOL 文件 | 文件 I/O 与运行时调用 | 无 |
| Fujitsu NetCOBOL、Hitachi COBOL2002 | 经 ODBC 或 JDBC 访问上述数据库；Hitachi 另有 HiRDB | 随数据库 |

Cobaltite 的 PL/SQL 解释器只覆盖 Oracle 的 PL/SQL，即 Pro\*COBOL 的块。它不执行其他数据库的过程语言：Db2 SQL PL 以及 Informix、Teradata SPL 是各自的语言；经 OpenESQL 的 T-SQL 是 Micro Focus OpenESQL 的 SQL（见下文“OpenESQL”）；PostgreSQL 的 PL/pgSQL 与 MySQL 的存储程序不由 Cobaltite 解释；ISO/IEC 9075-4（SQL/PSM）这一标准过程语言也不是上述任何一种数据库的现成语言。

如果要做读懂、运行、测试各地 COBOL 程序的泛用工具，按 COBOL 程序的使用量，支持顺序为：

1. Oracle PL/SQL（Pro\*COBOL）：即本仓库的解释器，覆盖过程、函数、包、游标、集合和块内静态 SQL。
2. Db2 SQL PL（Db2 for z/OS 与 Db2 LUW）：大型机 COBOL 的第一大 SQL 数据库；复合语句、异常处理、游标、动态 SQL 与 PL/SQL 相近，但语义、SQLCODE 和 SQLSTATE 是 Db2 的，因此应作为独立解释器，而不是 PL/SQL 解释器的一个模式。
3. Micro Focus OpenESQL 及其选项和 SQL Server 接受的 T-SQL：这是预编译器的 SQL 与语句（见下文“OpenESQL”），不是过程语言；T-SQL 解释器只做 COBOL 会调用的存储过程（变量、IF/WHILE、TRY/CATCH、函数、临时表），并以实测需求为准逐步扩大。
4. Informix SPL（ESQL/COBOL）：Informix 的存储过程，旧金融系统仍有使用。
5. PostgreSQL 的 PL/pgSQL，然后是 MySQL/MariaDB 的存储程序：COBOL 中较少，多见于迁移到开源数据库的项目。
6. ISO/IEC 9075-4（SQL/PSM）：没有数据库原样运行它，只作为标准的参照。
7. IMS DL/I、IDMS DML，以及 VSAM 和厂商文件（Micro Focus、ACUCOBOL-GT Vision、RM/COBOL）：不是过程语言；泛用工具需要的是它们的调用、DML 方言和文件语义，CICS 与 IMS 等章节及输入说明已有描述。

Pro\*COBOL 这一层（宿主变量、SQLCA、答案、嵌入 SQL）是共用的；每种过程语言各自一个 crate，按各自数据库的手册和错误码实现。本仓库用 Oracle Database Free 23.26.4 对照；PostgreSQL 和 MySQL/MariaDB 可以作为开源数据库运行对照；Db2、SQL Server、Informix 和大型机系统按各自手册、错误码和真实程序样本实现。

### PL/SQL 解释器

PL/SQL 是 Oracle 对其过程语言（procedural SQL）的专名，不是通用术语；下文的 `plsql = "interpreter"` 只针对 Oracle 的 PL/SQL。SQL 标准的过程语言是 SQL/PSM（ISO/IEC 9075-4），其他数据库各有名称：

- PostgreSQL：PL/pgSQL（另有 PL/Python、PL/Perl、PL/Tcl 等，统称 PL/*）；
- SQL Server 与 Sybase：T-SQL，存储过程属于该语言的一部分；
- Db2：SQL PL；MySQL 与 MariaDB：存储程序（stored programs / stored routines），风格接近 SQL/PSM；
- Informix：SPL（也支持 SQL/PSM）；Teradata：SPL；SAP HANA：SQLScript；Snowflake：Snowflake Scripting；BigQuery：GoogleSQL scripting。

`plsql = "interpreter"` 时，由 Cobaltite 自己的解释器（crates/cobaltite-plsql）代替数据库执行 PL/SQL 块：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- 只有这样才用解释器：没有 `[database]`，或 `plsql` 为其他值时，块与其他语句一样处理（有 `connect` 交数据库，没有则由答案回答）。
- 有 `connect` 时，其他语句交给数据库；没有时由文件中的答案回答。
- 解释器的版本取自 `kind`，与 Pro\*COBOL 的 release 无关。支持 19、21、23 和 26：19 和 21 的文本取自各自版本的 Error Help 页面和 Database Error Messages，23 和 26 的文本在 Oracle AI Database 26ai Free（23.26.4）上实测（[evidence.md](evidence.md#plsql-versions)）。`kind` 不带版本或带其他版本时拒绝，消息中列出支持的版本。对 19，随 21c 出现的 `FOR` 扩展迭代器和限定表达式的 `OTHERS` 都拒绝。
- 块中的静态 SQL 也一样，交给数据库或答案（见下）。
- 存储过程、函数和包（Pro\*COBOL 6-16 的 CREATE [OR REPLACE] PROCEDURE、FUNCTION、PACKAGE 和
  PACKAGE BODY 以及 DROP）保存在连接的会话中：块调用它们，SQL 的 CALL 也运行它们，其中的 SQL
  语句与块一样执行；重载按实参类型选择（[evidence.md](evidence.md#plsql-stored)、
  [evidence.md](evidence.md#plsql-overloads)）。NOCOPY、AUTHID 以及 OR REPLACE 和 EDITIONABLE
  以外的 CREATE 子句予以拒绝。
- DBMS_LOB 处理块内部的 LOB，不需要数据库或答案：CLOB、BLOB 和 NCLOB 变量，临时 LOB（CREATETEMPORARY 和 FREETEMPORARY），把文本赋给 CLOB 或 NCLOB，以及 OPEN、CLOSE、ISOPEN、GETLENGTH、READ、WRITE、WRITEAPPEND、APPEND、ERASE、TRIM、SUBSTR、INSTR、COPY 和 COMPARE（[evidence.md](evidence.md#plsql-dbms-lob)）。块的绑定变量是 LOB 定位符时拒绝，因为该 LOB 属于输入描述或数据库。
- 时区：TIMESTAMP WITH TIME ZONE 和 TIMESTAMP WITH LOCAL TIME ZONE 的变量和带偏移的字面量，SESSIONTIMEZONE、DBTIMEZONE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、FROM_TZ、SYS_EXTRACT_UTC、TZ_OFFSET、AT TIME ZONE 和 AT LOCAL，以及 TIMEZONE_HOUR、TIMEZONE_MINUTE、TIMEZONE_REGION、TIMEZONE_ABBR 的 EXTRACT（[evidence.md](evidence.md#plsql-time-zones)）。块的文本含时区字样时，解释器从数据库读取会话和数据库的时区；没有数据库时二者都是 `+00:00`。需要偏移的地方拒绝时区区域名（Europe/Paris、US/Eastern），因为它需要数据库的时区文件。
- 还没做的，以及手册没写的，用 `not supported yet` 拒绝，不做猜测（[evidence.md](evidence.md#plsql-number-arithmetic)）。
- 错误消息用 `kind` 对应版本的文本：19 和 21 没有 `Help:` 行，23 和 26 有（[evidence.md](evidence.md#plsql-versions)）。
- 测试：`blocks_of_pl_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql），以及 apps/cobaltite-cli/tests/oracle/plsql（用答案加解释器，和用数据库各跑一次）。

块内的静态 SQL（SELECT INTO，也可以带 WITH 子句；INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT、LOCK TABLE、SET TRANSACTION）有 `connect` 时交给数据库执行；没有时交给输入描述的答案，没有答案的语句拒绝。

- 有数据库时，编译块时由数据库解析每条语句，与 Oracle 相同：其中不是列的 PL/SQL 名字成为绑定变量（LR 23，附录 B）；SQL 的编译错误（例如 ORA-00904、ORA-00942、ORA-00932，以及语法错误 ORA-00936、ORA-00907、ORA-00923、ORA-03047、ORA-03049）按 Oracle 的行、列和消息给出；ORA-00979 和 ORA-00937 与 Oracle 一样在执行时引发。手册没有说明的其余编译错误拒绝（[evidence.md](evidence.md#plsql-static-sql)）。
- 用答案时，按块中语句的文本（绑定变量写成宿主变量名）和 `with` 找答案。查询取 `rows`；INSERT、UPDATE、DELETE、MERGE 需要 `row-count`；带 RETURNING INTO 的 INSERT、UPDATE 和 DELETE 取 `rows`（它返回的值）和 `row-count`；错误写 `sqlcode` 和 `message`（SQLERRM 给出它）。语句中的 PL/SQL 变量是它的绑定变量，在 `with` 中按名字匹配（同名的表列写在答案的文本里）：
  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- 带 `columns` 的答案（见下文的 `DESCRIBE OUTPUT`）也告诉没有数据库时 SQL 查询的列：表（`SELECT * FROM T`）、显式游标和游标 FOR 循环隐式记录的 `%ROWTYPE` 从它取得字段。没有这样的答案时 `%ROWTYPE` 带着原因被拒绝。
- SELECT INTO 没有行时引发 NO_DATA_FOUND，多于一行时先把第一行放入目标再引发 TOO_MANY_ROWS；SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN 与 Oracle 相同。列数与目标数不同时，在目标之后的记号（FROM、WHERE 或分号）处报 ORA-00947 或 ORA-00913。
- 带 WITH 子句的 SELECT INTO 是查询，WITH 子句中的 PL/SQL 变量和其他地方一样是绑定变量。LOCK TABLE 和 SET TRANSACTION 不改变行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，用答案时也不需要 `row-count`。编译块时由数据库解析这两条语句；SET TRANSACTION 不是事务中的第一条语句时数据库报 ORA-01453（[evidence.md](evidence.md#plsql-static-sql)）。
- BULK COLLECT INTO 集合（LR 23 第 13 章“BULK COLLECT Clause”）：查询返回全部行，这些行替换每个集合的元素（关联数组失去原有的下标；null 的嵌套表或 varray 被初始化）。没有行时不引发异常：集合为空，结果为 not found。SQL%ROWCOUNT 是行数。列像赋值一样转换为元素类型（数字放入 VARCHAR2，表示数字的文本放入 NUMBER）。整个宿主表 `:T` 和任何集合一样作为目标。以 VARCHAR2 为索引的关联数组在目标处报 PLS-00657，并带 ORA-03056 和 Statement ignored；不是集合的目标被拒绝（[evidence.md](evidence.md#plsql-static-sql)）。
- INSERT、UPDATE 和 DELETE 的 RETURNING ... INTO（LR 23 第 14 章“RETURNING INTO Clause”）：值像赋值一样转换后放入变量、记录或宿主变量。没有行时目标保持原值，SQL%ROWCOUNT 为 0；多于一行时是 TOO_MANY_ROWS（ORA-01422，带“DML Returning: Too many rows”）：第一行放入目标，语句的修改像失败的 PL/SQL 语句一样被撤销，SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2（三行时也是），对 MERGE 为 0（动态 MERGE；带 RETURNING INTO 的静态 MERGE 被拒绝）。数据库收到 `RETURNING expr INTO :placeholders`，并把值返回。未声明的目标在目标处报 PLS-00201，常量报 PLS-00403，两者都带 ORA-03057；目标数与 RETURNING 表达式数相比过少或过多时，在语句后的分号处报 ORA-00947 或 ORA-00913，记录的字段数也一样。记录与其他目标一起出现时（BULK COLLECT INTO 中的记录集合也一样），在 DML 语句处报 PLS-00494，在第一个目标处带 ORA-03057，先于值的个数检查；记录之前有错误的目标时只报该目标的错误。数字、文本和日期以外类型的目标被拒绝（[evidence.md](evidence.md#plsql-static-sql)）。
- RETURNING ... BULK COLLECT INTO 集合（LR 23 第 13 章“BULK COLLECT Clause”；第 14 章“RETURNING INTO Clause”），用于静态 DML、FORALL 和 `EXECUTE IMMEDIATE ... RETURNING BULK COLLECT INTO`。规则：
  - 每个集合得到所有行的值，按元素类型转换，并整体替换。多于一行不是错误；没有行时集合为空，SQL%ROWCOUNT 为 0。
  - FORALL 中所有迭代的行一起放入；某次迭代失败时，之前各次迭代的行仍然放入。
  - 元素类型：数字、文本、DATE、RAW 和 BOOLEAN。
  - 行数超过 VARRAY 的 LIMIT 是 ORA-22165：VARRAY 保留能放下的元素，语句（FORALL 中为该次迭代）被撤销，SQL%ROWCOUNT 仍计入它的行。
  - 编译时：标量或记录目标报 PLS-00497；以 VARCHAR2 为键的关联数组报 PLS-00657；未声明的目标报 PLS-00201；常量报 PLS-00308 和 PLS-00403。静态 DML 中每一项都带 ORA-03057。
  - 目标过少或过多时，在分号处报 ORA-00947 或 ORA-00913。
  - 详见 [evidence.md](evidence.md#plsql-static-sql)。
- FORALL（LR 23 第 13 章“FORALL Statement”）：INSERT、UPDATE、DELETE 或 MERGE 对每个下标执行一次；迭代变量在 DML 语句中只能作为集合的下标 `a(i)` 使用，它以数组绑定（在其他地方，在它处报 PLS-00430，在语句处报 PLS-00435；完全没有时只报 PLS-00435）。范围是 `low .. high`、集合的 `INDICES OF` [BETWEEN]，或 PLS_INTEGER 集合的 `VALUES OF`。SQL%ROWCOUNT 是所有迭代的行数；出错时停止，保留之前迭代的行，不执行之后的迭代。SQL%BULK_ROWCOUNT(i) 给出最后一次 FORALL 中下标为 i 的迭代的行数（超出其范围是 ORA-06532，任何 FORALL 之前是 ORA-06531）。
  - `SAVE EXCEPTIONS` 保存每次迭代的错误并继续；只要有错误，迭代结束后引发 ORA-24381 "error(s) in array DML"。SQL%BULK_EXCEPTIONS.COUNT 是错误数；SQL%BULK_EXCEPTIONS(i).ERROR_INDEX 是从 1 起数的迭代序号（INDICES OF 也一样），`.ERROR_CODE` 是其正的 ORA 错误码。NULL 下标是 ORA-06502，1 到 COUNT 之外的下标是 ORA-06532，任何 FORALL 之前两者都是 ORA-06531。
  - 下界大于上界的范围什么也不做：SQL%ROWCOUNT、SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 保持原样。空集合的 `VALUES OF` 不执行迭代：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 为空。
  - INDICES OF 和 VALUES OF（LR 23 第 14 章“FORALL Statement”，14-106 和 14-107）：每个错误之后都在关键字 INDICES 或 VALUES 处报 `PL/SQL: Statement ignored`，且不检查 DML 语句。未声明的名字在它处是 PLS-00201；不是集合的变量，以及以 VARCHAR2 为下标类型的关联数组，在它处是 PLS-00668。VALUES OF 也不接受任何元素的 VARRAY：在类型的 VARRAY 处是 PLS-00707；元素不是 PLS_INTEGER、BINARY_INTEGER 或其子类型的集合：在类型的 TABLE 处是 PLS-00667。
  - 集合没有的元素（没有该键、已删除的元素、超出末尾、VARRAY 的下标 0、未初始化的集合），不论集合种类，在它的迭代处是 ORA-22160 "element at index [i] does not exist"：SQL%ROWCOUNT 是之前迭代的行数。`VALUES OF` 的 NULL 值同样在它的迭代处是 ORA-22160 "element at index [null] does not exist"；`SAVE EXCEPTIONS` 把它们和其他错误一样保存。
  - FORALL 中放入标量或记录的 RETURNING INTO：第一次迭代可以返回一行，之后的迭代不能返回行。之后的迭代返回一行时（第一次没有行也一样）是 TOO_MANY_ROWS：其修改被撤销，目标保持第一次迭代给的值。此时 SQL%ROWCOUNT 对 UPDATE 和 DELETE 加 1，对 INSERT 和 MERGE 加 0。带 SAVE EXCEPTIONS 时每个这样的迭代以代码 1422 保存。
  - 使 FORALL 停止的错误之后，该迭代及其后各迭代的 SQL%BULK_ROWCOUNT 为 0（[evidence.md](evidence.md#plsql-static-sql)）。
- UPDATE 和 DELETE 中的 WHERE CURRENT OF（LR 23 第 14 章“UPDATE Statement Extensions”、“DELETE Statement Extension”；第 7 章 7-53“SELECT FOR UPDATE and FOR UPDATE Cursors”）：游标必须是声明为 FOR UPDATE 的显式游标，语句修改它上一次 FETCH 取到的行，不再次 FETCH 以及 COMMIT 或 ROLLBACK 之后也是同一行。FETCH 之前或 FETCH 没有取到行之后是 ORA-01410；游标未打开或已关闭是 ORA-01001。没有 FOR UPDATE 的游标是 PLS-00404，未声明的是 PLS-00201，游标变量是 PLS-00413，都在名字处，并带 ORA-03058 和 SQL Statement ignored。有数据库时游标查询额外选出 ROWID 列，语句中为 `ROWID = :placeholder`；用答案时游标查询给出其列，UPDATE 或 DELETE 的答案是按原样写的语句。存储子程序走同一路径（[evidence.md](evidence.md#plsql-static-sql)）。
- 静态 SQL 接受 DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN 的变量和列（LR 23 第 4 章）：SELECT INTO、BULK COLLECT 和 RETURNING INTO 把它们放入这些类型的变量（DATE 或 TIMESTAMP 用数据库的默认格式；RAW 为十六进制字符，超过 2n 时是 ORA-06502 "raw variable length too long"；ROWID 为其字符；BOOLEAN），RAW、DATE 和 BOOLEAN 变量在 SQL 中按这些类型绑定。用答案时值的文本以同样方式放入变量，存储子程序也一样（[evidence.md](evidence.md#plsql-static-sql)）。
- 块的文本绑定变量可容纳 8191 个字符（32764 字节）：这些字符的 `LENGTH(:1)` 为 8191，SELECT INTO 列或 ROWID 写入其中，`WHERE ROWID = :1` 是 ORA-01410，`WHERE DUMMY = :1` 是 ORA-01722，以空格补到 8191 个字符的日期文本放入 DATE 变量后等于该日期（[evidence.md](evidence.md#plsql-static-sql)）。
- NCHAR 和 NVARCHAR2 变量（国家字符集 AL16UTF16，长度按字符计），以及表达式中的 SOUNDEX、COMPOSE、DECOMPOSE、NCHR 和 CAST（SQL Language Reference 23 第 7 章，表 7-1，第 61 页）。CAST 写成 `CAST(expr AS type)`，在 PL/SQL 中类型不能带长度、精度或标度；它接受的转换、结果的字符集和错误见 [evidence.md](evidence.md#plsql-national-functions)。
- NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT（BINARY 和 BINARY_CI）、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN，以及日期时间和间隔的 EXTRACT（SQL Language Reference 23 第 7 章）；Oracle 没有的 NLS_SORT 是 ORA-06502，NLSSORT 的语言排序予以拒绝（[evidence.md](evidence.md#plsql-nls-functions)）。
- 函数中 ASCII 以外的字符：UPPER、LOWER 和 INITCAP 使用 Oracle 的大小写表（按码点，分 AL32UTF8 和 AL16UTF16；数据库字符集不做使字符变长的大小写转换），ASCII 给出字节数或 UTF-16 单元数，127 以上的 CHR 给出该数在 AL32UTF8 中的字节（在字符中间结束时是 ORA-29275），切到字符中间的 SUBSTRB 为其字节补空格（NCHAR 或 NVARCHAR2 中取完整的 UTF-16 单元），NEXT_DAY 按 LOWER 的大小写读星期，日期 ROUND 或 TRUNC 的格式含 ASCII 以外的字符是 ORA-01821（[evidence.md](evidence.md#plsql-other-characters)）。
- 静态 SQL 接受 INTERVAL YEAR TO MONTH 和 DAY TO SECOND、NCHAR 和 NVARCHAR2、UROWID、CLOB 和 NCLOB 的列和变量，以及语句中的记录字段 `r.f` 和集合元素 `c(i)`（[evidence.md](evidence.md#plsql-static-sql)，`tests/cases/static_types.toml`）：
  - INTERVAL 列经 SELECT INTO、BULK COLLECT 和 FETCH 放入 INTERVAL 变量、%ROWTYPE 字段和集合元素，WHERE 中的 INTERVAL 变量按其文本绑定；INTERVAL 列放入 VARCHAR2 时用默认格式（`+01-02`、`+03 04:05:06.700000`）。%ROWTYPE 字段带有列的精度，超出时是 ORA-01873。
  - NCHAR 或 NVARCHAR2 列的 %ROWTYPE 字段是 NCHAR 或 NVARCHAR2，长度按字符计；这些字段彼此兼容，与 CHAR 或 VARCHAR2 字段不兼容（PLS-00382）。
  - SELECT INTO 文本变量可从 UROWID、CLOB 或 NCLOB 列取值，按 Oracle 的方式转换（UROWID 为其 rowid 字符，CLOB 或 NCLOB 为其文本）。文本太短放不下 UROWID、CLOB 或 NCLOB 列时是不带细节的 ORA-06502，与文本或 ROWID 列不同。
  - SQL 语句中整体记录或关联数组在其名字处是 PLS-00382，块中的嵌套表或 varray 在其名字处是 PLS-00642，都不带 SQL Statement ignored；编译继续进行。
- ROWID 是独立的类型：ROWID 和 VARCHAR2 可以互相赋值，ROWID 和 RAW 不可以（赋值时是 PLS-00382）。SELECT INTO 记录或变量时，不相容的列（ROWID 到 RAW，RAW 或 NUMBER 到 ROWID，DATE 到 NUMBER）在该列处是 ORA-00932；DATE 列放入 TIMESTAMP 字段时为当天零点（在 Oracle Free 23.26.4 上实测；[evidence.md](evidence.md#plsql-records)）。
- 仍然拒绝：数字、文本、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、INTERVAL YEAR TO MONTH、INTERVAL DAY TO SECOND、UROWID、CLOB 和 NCLOB 以外类型的列或变量；记录中数字、文本、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、NCHAR、NVARCHAR2 和 INTERVAL 以外类型的列；数字或文本放入 BOOLEAN 字段；BLOB 列（实测：放入 RAW 得到其字节，放入 VARCHAR2 得到字节对应的字符）；UROWID 变量（实测：只接受合法的 rowid，否则是 ORA-01410）；以及 ORA-00904、ORA-00932、PLS-00382、PLS-00642 和目标数以外的编译错误。

游标和动态 SQL 已在解释器中支持（LR 23 第 7 章 "PL/SQL Cursors"、第 8 章 "PL/SQL Dynamic SQL"、第 13 章 "BULK COLLECT Clause" 和第 14 章 "Explicit Cursor Declaration and Definition"、"OPEN Statement"、"OPEN FOR Statement"、"FETCH Statement"、"CLOSE Statement"、"Named Cursor Attribute"、"EXECUTE IMMEDIATE Statement"、"Cursor FOR LOOP Statement"）：

- 显式游标：带参数和默认值的 DECLARE、OPEN（位置参数和命名参数）、FETCH（也包括 `FETCH c BULK COLLECT INTO collections [LIMIT n]`）、CLOSE、`%ISOPEN`、`%FOUND`、`%NOTFOUND`、`%ROWCOUNT`，以及 `FOR r IN c` 循环。`FOR r IN (SELECT ...)` 或对游标的 FOR 循环为隐式记录描述列。
- 游标变量：弱 `REF CURSOR` 类型、`SYS_REFCURSOR` 和强 `REF CURSOR RETURN rowtype`；`OPEN cv FOR` 静态查询或动态字符串 `[USING ...]`，同样的属性、赋值（游标共享）和重新打开。对强游标，静态 `OPEN FOR` 查询的列数和可赋值性必须与 RETURN 记录的字段相符（PLS-00382），动态 `OPEN FOR` 是 PLS-00455；RETURN 类型不是记录或未声明是 PLS-00362 或 PLS-00201。弱游标变量可赋给任何游标类型，强游标只能赋给自身类型（赋值 PLS-00382、参数 PLS-00306、RETURN 中 PLS-00382）。对游标变量的 FOR 循环使用强游标的行类型，或显式的迭代类型（记录或标量）；没有类型的弱游标变量是 PLS-00859，循环结束后游标变量仍保持打开，ROWTYPE_MISMATCH（ORA-06504）不会被异常处理程序捕获（实测）。
- BULK COLLECT：`FETCH` 到集合时把各列的值放入集合并替换原有元素，支持 `LIMIT n`（大于零的数；无效 LIMIT 是 PLS-00438，没有 BULK 是 PLS-00439，0 或负数是运行时 ORA-06502，NULL 变量是 ORA-06500）；`%ROWCOUNT` 统计已取的行数，`%FOUND` 在取满 LIMIT 行时为真，在游标提前结束或没有 LIMIT 时为假。标量目标是 PLS-00497，以 VARCHAR2 为键的关联数组是 PLS-00657。`EXECUTE IMMEDIATE ... BULK COLLECT INTO` 也可用；带 BULK COLLECT 或 INTO 的静态 `OPEN FOR` 查询被拒绝，因为 Oracle 把它作为 SQL 语法拒绝（ORA-03049）。
- 动态 SQL：`EXECUTE IMMEDIATE` 的 `INTO`、`USING [IN | OUT | IN OUT]`、`RETURNING INTO`、`BULK COLLECT INTO` 和动态 PL/SQL 块；`OPEN cv FOR` 动态字符串；没有 `INTO` 的 `SELECT` 不执行。重复的占位符名在 SQL 语句中是各自独立的绑定，在 PL/SQL 块中是一个绑定。缺少或多余参数是 ORA-01008 和 ORA-01006；IN 绑定在 OUT 位置或 OUT 绑定在 IN 位置是 ORA-06536 或 ORA-06537；带 `INTO` 或用 `OPEN FOR` 字符串时使用 OUT 或 IN OUT 是 PLS-00254。返回多行的动态 DML `RETURNING INTO` 把第一行放入目标后引发 TOO_MANY_ROWS，捕获时的 SQLERRM 是 DML Returning 的消息；SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2，对 MERGE 为 0。
- 有数据库时，游标通过 `Sql::open`、`fetch`、`close`、`describe` 和 `execute_returning` 使用数据库的真实游标；没有数据库时，由描述的答案给出查询的行，动态语句按文本和占位符匹配。
- BULK COLLECT 到记录集合：`SELECT ... BULK COLLECT INTO`、`FETCH ... BULK COLLECT INTO ... [LIMIT n]` 和 `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 把每一行作为集合的一个记录，字段按位置对应。
  - 编译错误：列少于或多于字段，SELECT 是 ORA-00913 或 ORA-00947，显式游标或强游标变量的 FETCH 是 PLS-00394；记录集合与其他目标一起出现，SELECT 是 PLS-00494，FETCH 和 EXECUTE IMMEDIATE 是 PLS-00597；显式游标的列类型不相容时 FETCH 是 PLS-00386。
  - 运行时错误：对动态字符串打开的弱游标变量或 EXECUTE IMMEDIATE，列少时是 ORA-01007，列多时是 ORA-00932；行数超过 varray 的上限是 ORA-22165；值过长是 ORA-06502 “Bulk Bind: Truncated Bind”，数超出精度是 ORA-06502 “Bulk bind: Error in define”。
  - 拒绝：记录或集合类型的字段、与 BOOLEAN 之间的转换，以及无法转换的值（[evidence.md](evidence.md#plsql-cursors)，`tests/cases/bulk_records.toml`）。
- 仍然拒绝：带 `USING`、`BULK COLLECT` 或 `INTO` 的静态 `OPEN FOR` 查询（Oracle 的 SQL 解析器以 ORA-03049 拒绝）。
- 测试：`crates/cobaltite-plsql/tests/cases/cursors.toml`，对照 Oracle Database Free 23.26.4 检查；以及 `cursors_and_dynamic_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）。

记录和 %ROWTYPE（LR 23 第 5 章“Using %ROWTYPE”、第 6 章“PL/SQL Collections and Records”、第 14 章“%ROWTYPE Attribute”“Record Variable Declaration”）：RECORD 类型和集合按第 6 章支持；表或视图的 `T%ROWTYPE`、显式游标的 `c%ROWTYPE` 和强 REF CURSOR 的 `v%ROWTYPE` 是记录，字段的名字和类型来自列（NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN；NCHAR 和 NVARCHAR2，长度按字符计；INTERVAL YEAR TO MONTH 和 INTERVAL DAY TO SECOND，带年或日以及小数秒的精度）；弱 REF CURSOR 或 SYS_REFCURSOR 没有行类型（在变量处是 PLS-00320，并结束编译）。没有数据库时，`SELECT * FROM T` 和游标查询的列来自带 `columns` 的答案（见上）；没有时 %ROWTYPE 带着原因被拒绝。两个 %ROWTYPE 记录和游标 FOR 循环记录在字段种类和顺序相同时兼容，也与相同字段种类的 RECORD 类型兼容；两个 TYPE RECORD 类型不兼容。SELECT INTO、RETURNING INTO、FETCH INTO 和 EXECUTE IMMEDIATE INTO 按位置把一行放入记录字段，像赋值一样转换：列少于字段是 ORA-00913，位置在 INTO 列表之后；列多是 ORA-00947；记录与其他目标一起出现时，SELECT INTO 是 PLS-00494 和 ORA-03056，FETCH 是 PLS-00597；显式游标或强游标变量的列不同是 PLS-00394。未知表在表名处是 PLS-00201（[evidence.md](evidence.md#plsql-records)，`tests/cases/rowtype.toml`）。

块中的 RAW 值（SQL Language Reference 23，HEXTORAW 和 RAWTOHEX；PTR 23，UTL_RAW 一章）：

- 表达式中的 HEXTORAW 和 RAWTOHEX，以及 UTL_RAW（也写作 SYS.UTL_RAW）的函数和常量 BIG_ENDIAN、LITTLE_ENDIAN、MACHINE_ENDIAN：位运算、字节、比较、连接、转换、复制、覆盖和范围函数，与文本、BINARY_INTEGER、NUMBER、BINARY_FLOAT、BINARY_DOUBLE 的互转，以及 AL32UTF8、UTF8、WE8ISO8859P1、US7ASCII 之间的 CONVERT。包内的错误带有 Oracle 给出的 SYS.UTL_RAW 行号（[evidence.md](evidence.md#plsql-utl-raw)）。
- 拒绝：不是合法 UTF-8（CAST_TO_VARCHAR2）或 AL16UTF16（CAST_TO_NVARCHAR2）的字节、NaN 和无穷，以及其他字符集。
- 测试：crates/cobaltite-plsql/tests/cases/utl_raw.toml，对照 Oracle Database Free 23.26.4 检查。

块中的 BINARY_FLOAT 和 BINARY_DOUBLE（LR 23 第 3 章；SQL Language Reference 23 第 2 章和第 7 章）：

- 类型、SIMPLE_FLOAT 和 SIMPLE_DOUBLE、字面量 `1.5f` 和 `2d`，以及 BINARY_FLOAT_NAN、BINARY_DOUBLE_INFINITY 等常量。
- 带 NaN 和无穷的 IEEE 算术和比较，IS [NOT] NAN 和 IS [NOT] INFINITE。
- 与 NUMBER、PLS_INTEGER 和文本之间以 Oracle 的文本形式（`1.5E+000`）转换，TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR 和 TO_NUMBER，以及 DATE 加天数。
- 静态 SQL 中的这两种类型的变量和列。
- 拒绝：无穷或 1.0E+126 以上的值放入 NUMBER（Oracle 给出显示为 `~` 的 NUMBER）、这两种类型的其他 SQL 函数、CAST，以及其列的 BULK COLLECT（[evidence.md](evidence.md#plsql-binary-float)）。
- 测试：crates/cobaltite-plsql/tests/cases/binary_float.toml，对照 Oracle Database Free 23.26.4 检查。

会话函数 USER、UID、SYS_CONTEXT 和 SYS_GUID（SQL Language Reference 23 第 7 章）有 `connect` 时取数据库的值，没有时取 `[database.session]` 的值：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER，以及 SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID，以及 SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false 表示 NULL
```

- `user` 是文本，`uid` 是 32 位整数。`userenv` 为程序要问的每个 USERENV 参数给出文本，或用 `false` 表示 NULL；名字大小写皆可，只能出现一次。
- `userenv` 中不是 USERENV 参数的名字（SQL Language Reference 23，SYS_CONTEXT，Table 18，以 Oracle Database Free 23.26.4 接受的为准）在读文件时就是错误：那样的调用会引发 ORA-02003。
- 只有两个值由其他值推出，因为手册说它们相同：SESSION_USER 是 `user`，SESSION_USERID 是 `uid` 的数字（Table 18 的 “the session user (the user who logged on)”，即 USER 和 UID 所指的用户），除非 `userenv` 给出了它们。
- 没有数据库时，以下内容带着原因被拒绝：SYS_GUID（只有数据库能生成）、USERENV 以外的命名空间，以及文件没有给出的值。
- `[database.session]` 与 `connect` 同时出现时，读文件即报错（此时由数据库回答）；没有 `plsql = "interpreter"` 时也一样。
- 无论有无数据库，解释器自己处理：不是参数的名字引发 ORA-02003、长度的转换（ORA-01722 及 Oracle 的详情行）、NULL 实参或 1 到 4096 以外的长度得到 NULL、长度保留的字节数，以及编译错误（PLS-00306、PLS-00221、PLS-00321、PLS-00382）（[evidence.md](evidence.md#plsql-session-functions)）。
- Java 运行时以相同的键读取 `[database.session]`，以相同的消息拒绝相同的内容；它还没有 PL/SQL 解释器（todo.md 第 39 项）。
- 测试：crates/cobaltite-plsql/tests/cases/session.toml，对照 Oracle Database Free 23.26.4 检查（其中 `database = true` 的用例让解释器连着数据库运行）；`session_functions_by_the_interpreter`（crates/cobaltite-interp/tests/sql）；`session_values_of_the_description`（crates/cobaltite-description）；`database_and_its_session_read_the_same_in_rust_and_java`（crates/cobaltite-java/tests/descriptions.rs）。

块中的宿主表（Pro\*COBOL Programmer's Guide 10.2，6-10 至 6-13）是 `INDEX BY BINARY_INTEGER` 的 PL/SQL 表：宿主表的第 1 到第 n 个元素就是其 PL/SQL 表的第 1 到第 n 个元素，块返回的元素个数与执行后的 PL/SQL 表相同。

- 块以 `:T(i)` 读写元素，块中的 SQL 语句也可以（作为值，或作为 `SELECT ... INTO` 的目标）；单独的 `:T` 是整个表（Pro\*COBOL 把它绑定到子程序的表）。解释器接受块中的 `:T(i)`，块的语法（SQL.kg：`plsqlHostParameter`，以及 `comparand` 和 SELECT 的 INTO 目标）也接受。
- 元素类型与数据库绑定的一致（Pro\*COBOL Programmer's Guide 10.2，6-11，Table 6-1）：数值宿主表为 NUMBER，PIC X 宿主表（CHARF）为 CHAR(2000)，PICX=VARCHAR2 或 EXEC SQL VAR VARCHAR2 为 VARCHAR2(8000)。
  - CHAR 元素保留 OCI 给它的长度，以及从同一表的其他元素复制来的长度；其他赋值会把它补空格到 2000 个字符（实测：值为长度为 1 的 "C" 时 `LENGTH(:T(3))` 为 1；`:T(2) := 'ZZ'` 得到 2000 个字符）。
  - 读取 1 到 n 以外的下标是 NO_DATA_FOUND。写入则是块返回宿主表时的 ORA-06513，此时任何绑定变量都不返回（实测）。
  - 数据库路径（OCI）在第一个元素之后的元素被补到 2000 个字符、而第一个没有时还会报 ORA-01405，没有手册写这一点；解释器在这里按 PL/SQL 的语义（[evidence.md](evidence.md#plsql-host-tables)，todo.md 第 40 项未决）。
- 块外的宿主表语句（SELECT INTO、FETCH、INSERT、UPDATE、DELETE、MERGE）与以前一样：有 `connect` 时交给数据库，没有时交给输入描述的答案。有 `connect` 时，解释器执行块，数据库执行这些语句。
- 测试：`host_tables_in_blocks_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`host_tables_in_blocks`（crates/cobaltite-parser/tests/plsql.rs，语法），以及 apps/cobaltite-cli/tests/oracle/hosttab（用答案、用数据库、数据库旁用解释器）。

解释器的用例（Oracle Database 也跑同一批）在 `crates/cobaltite-plsql/tests/cases/*.toml`；第二份实现也可以跑。每个 `[[case]]` 有：

| 键 | 含义 |
|---|---|
| `name`、`manual` | 演示什么，以及手册的版本和页码 |
| `block` | 块的文本，绑定变量 `:1`、`:2`…… 按首次出现的顺序编号 |
| `binds` | 每个绑定变量一项，按上述顺序：`type = "number"`、`"text"`、`"date"`（`YYYY-MM-DD HH:MI:SS`）、`"boolean"`（`TRUE`、`FALSE`）或 `"raw"`（十六进制字符），`value` 为文本，NULL 省略 |
| `gives` | 块执行后各绑定变量的值：`{ value = "..." }`，NULL 为 `{}` |
| `error`、`message` | ORA 码和消息各行；以 `...` 结尾的行表示行首，最后一行 `...` 表示后面还有任意多行 |
| `refused` | `not supported yet` 消息的一部分；Oracle Database 不跑这个用例 |
| `oracle = false` | 手册有结论而 Oracle Database Free 23.26.4 做得不同的用例；Oracle Database 不跑它 |
| `database = true` | SQL 需要数据库的用例：解释器借助 Oracle Database 跑它，文件开头的 `setup` 和 `cleanup` 语句建立和删除它的表 |

### T-SQL 解释器

已调研，目前不计划实现：用户于 2026-12-22 搁置了实现，下面的设计留待以后启动时使用。它是一个 T-SQL 解释器，用于 OpenESQL 程序以 `CALL` 或 `EXECSP` 调用的 SQL Server 存储过程（iaq1742951816041、gmc1742952483983）。它将以 PL/SQL 解释器为模型，放在独立的 crate 中。调研、范围、版本、测试和拒绝项见 [evidence.md](evidence.md#tsql)。

- `[database] tsql = "database" | "interpreter" | "mock"`（提议的名称），与 Pro\*COBOL 的 `plsql` 相同。`"interpreter"` 需要 `kind = "sqlserver:2017"`、`"sqlserver:2019"`、`"sqlserver:2022"` 或 `"sqlserver:2025"`。这些是 Microsoft Learn 上 Transact-SQL 参考的版本，也是 Visual COBOL 12.0 的 OpenESQL 测试过的版本（txg1742951277566）。
- 解释器执行存储过程的主体：变量、IF 和 WHILE、RETURN、对其他存储过程的 EXECUTE、TRY...CATCH、RAISERROR、THROW 和 PRINT，以及其版本的内置函数。主体中的 SQL 语句（包括临时表）有 `connect` 时交给数据库，没有时交给答案。没有我们自己的 SQL 引擎。
- 存储过程给程序的是返回状态（`:R = CALL`）、输出参数、结果集（CALL 的游标、`GET NEXT RESULT SET`）和消息。它们遵循 SQL Server 的规则：PRINT 为 SQLSTATE 01000，严重级别 11 以上的 RAISERROR 为 42000（按 OpenESQL 的规则即 SQLCODE 1 和 -10000，fne1742952527671）。这些 SQLSTATE 来自 2017 和 2019 的 SQL Server Native Client 页面，对 2022 和 2025 是推断。
- 一开始就拒绝：RETURN NULL（没有页面给出其警告的 SQLSTATE）、游标输出参数、以游标调用的存储过程的输出宿主变量、THROW 以及解释器自己引发的错误的 SQLSTATE，以及没有数据库时除二进制排序规则外的文本比较。

### OpenESQL

设置 `sql = "openesql"`（`--sql openesql`）后，Micro Focus 的预编译器 OpenESQL 的语句也会执行。源程序中有指令 `SQL` 时也一样，因为其默认是 `DBMAN=ODBC`（Visual COBOL 11.0 的 HRDBRHSQLO0H）；内置的 `SQLCA` 仍需 `sql = "openesql"`。

#### 改变语句结果的选项

- `CHECKSINGLETON`、`NOCHECKSINGLETON` 和 `ANSI92ENTRY`（见下）。
- `CLOSE_ON_COMMIT=NO` 和 `CLOSE_ON_ROLLBACK=NO` 使游标在 `COMMIT` 和 `ROLLBACK` 之后保持打开（GUID-A6D23CA1、GUID-773F494B），但 `ANSI92ENTRY` 会关闭不是 `WITH HOLD` 的游标（HRDBRHSQLO05）。
- 对已打开的游标执行 `OPEN` 会将其关闭后再次打开，带 `CHECKDUPCURSOR` 时不查描述而给出 -19516 和 `24000`，但带 `ANSI92ENTRY` 时被拒绝，因为页面没有说明那时会怎样（HRDBRHSQLO0A）。
- `PIC X` 宿主变量发送到其第一个 NUL 为止，带 `ALLOWNULLCHAR` 时整个发送（HRDBRHSQLO04）。
- 带 `CURSORCASE` 时游标名按书写区分大小写，不带时不区分（HRDBRHSQLO0F）。
- `BEHAVIOR` 决定未声明为 `SCROLL`、`KEYSET`、`DYNAMIC`、`STATIC` 或 `FORWARD` 的游标能否滚动：在默认的 `OPTIMIZED` 和 `MAINFRAME` 下，除非是 `FOR UPDATE`，游标为只读；在 `ANSI` 下，除非是 `FOR READ ONLY`（或 `DECLARE` 中的 `READ ONLY`），游标可更新；只读游标只能向前，可更新游标是 `KEYSET` 或 `DYNAMIC`，可以滚动（HRDBRHSQLO08、GUID-F656FCDD、GUID-0B03FC41）。
- 在 `BEHAVIOR` 和 `TARGETDB` 之后，其基本指令 `DEF_CURSOR`、`RO_CURSOR` 和 `UPD_CURSOR` 改变这一点，用于预取、并发和隔离的基本指令在这里不改变任何东西；在它们之前出现的基本指令被拒绝，因为它只在它们之后起作用（RHDBRHSQLO09F008）。
- `BEHAVIOR=UNOPTIMIZED` 恢复以前产品的行为：未声明为只读的游标可以滚动和更新，游标在 `COMMIT` 和 `ROLLBACK` 之后保持打开，无论 `CLOSE_ON_COMMIT` 和 `CLOSE_ON_ROLLBACK` 怎么说。与它一起被拒绝的有：
  - 滚动 `FOR READ ONLY` 游标的 `FETCH`，因为没有页面说明它能否滚动；
  - 基本指令，因为 `BEHAVIOR` 的表中没有 `UNOPTIMIZED` 一列；
  - 在事务结束时关闭游标的 `ANSI92ENTRY`，因为没有页面说明两者谁优先；
  - `SET SCROLLOPTION`，只有这时它才在运行时决定之后声明的游标能否滚动（HRDBRHESQL0Y）；以及这时使之后的游标成为只读的 `SET CONCURRENCY READONLY`（HRDBRHESQL0V）。
  - 这些游标可以滚动，依据的是 `SET SCROLLOPTION` 的默认值 `DYNAMIC`；HRDBRHESQL0Y 还说 ODBC 驱动程序没有 `DYNAMIC` 时它为 `FORWARD`，HRDBRHESQL0V 说驱动程序没有 `LOCKCC` 时并发为 `READONLY`。使用描述时没有驱动程序，因此依赖这类驱动程序的程序不会像那样运行。
  - 页面：HRDBRHSQLO08、GUID-643BE97C 和 GUID-F83D3B45（Enterprise Developer 2.3）、GUID-A6D23CA1、GUID-773F494B、HRDBRHSQLO05。
- `AUTOCOMMIT`、`TRANSACTION=AUTO` 和 `ESQLVERSION=2.0` 在每条语句之后提交；`ESQLVERSION=2.0` 还设置 `CURSORCASE`。这一提交是否关闭已打开的游标，没有页面说明，因此那时对其执行 `FETCH` 需要自己的应答，与 `COMMIT` 之后相同。
  - `SET AUTOCOMMIT OFF` 和 `ON` 对该连接覆盖指令；`BEGIN TRANSACTION` 在自动提交模式下开始一个事务，由下一个 `COMMIT` 或 `ROLLBACK` 结束。
  - 每个连接有自己的模式：`CONNECT` 以指令的模式开始一个连接，`SET CONNECTION` 和 `AT` 选择连接，`DISCONNECT` 和 `CONNECT RESET` 结束连接。由宿主变量命名的连接不被跟踪：一旦某个连接有了自己的模式，带宿主变量的 `CONNECT`、`SET CONNECTION` 和 `DISCONNECT` 被拒绝；宿主变量选择了当前连接之后，`SET AUTOCOMMIT` 和 `BEGIN TRANSACTION` 被拒绝。
  - 在 `2.0` 之后给出其他值的 `ESQLVERSION` 被拒绝，因为页面说明了每个值设置什么，却没有说明之后的值是否撤销 `AUTOCOMMIT` 和 `CURSORCASE`。
  - 其他语句与没有它时一样执行。
  - 页面：HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K。

#### 在这里不改变任何东西的选项

- `DBMAN=ODBC`、`NOAUTOCOMMIT`、`STMTCACHE`、`PREFETCH`、`CONNECTIONPOOL`、`THREAD`（只有一个线程），以及跟踪（`CTRACE`、`HSFTRACE`、`ODBCTRACE`、`TRACELEVEL`）。
- 只用于编译的：`CHECK`、`FIPSFLAG`、`DB`、`PASS`，还有只让预编译器不把 SQLDA 当作宿主变量的 `USER-SQLDA`（GUID-80529280）。
- `PICXBINDING`，因为它只改变 `PIC X` 宿主变量所发送内容末尾的空格，或对全是空格的变量发送空文本，答案不区分这些（Oracle 把它保存为 NULL 是数据库的行为）；但带 `ALLOWNULLCHAR` 时只接受 `PICXBINDING=DEFAULT`（GUID-B62C5427）。
- `TARGETDB`，在程序得到的结果中它只保留或删除 OpenESQL 自己加上的 `FOR READ ONLY`（HRDBRHSQLO12）。它还决定接受哪些其他选项：`BEHAVIOR` 之前需要 `DB2` 或 `ORACLE`，`ORACLE` 不能与 `UPD_CURSOR=DYNAMIC` 一起用（见下面的拒绝）；`MSSQLSERVER`、`PGSQL` 和 `PGSQLAWS` 被拒绝。
- `DECDEL`，即数值传给 ODBC 的文本中的小数点，因为答案按值比较数值（HRDBRHSQLO0I）。
- `ARRAYCHECK` 和 `NOARRAYCHECK`，它们只决定预编译器是否报告 COBES0125 和 COBES0112，而对于带非表宿主变量的指示变量表，预编译器可能错误地给出这些消息（GUID-3970CF2B、GUID-5C18BD3D、HRDBRHSQLE0L）；此时组项按顺序得到各指示变量，与 BKDBDBEDB2S011 所说的相同。

#### 被拒绝的选项

- `DBMAN=JDBC`，因为它用于 JVM COBOL。
- `NIST`，因为其页面只说它遵循 NIST 对 ANSI 92 入门级的解释（HRDBRHSQLO0R；Server Express 4.0 SP2 也一样，2026-12-17 的搜索在 Visual COBOL 2.3 到 5.0 的页面中也没有找到更多内容）。
- `TARGETDB=MSSQLSERVER`，因为那时在默认的 `BEHAVIOR=OPTIMIZED` 下 `AUTOFETCH` 开启，而其页面一处说 `OPEN` 的错误推迟到下一个 `FETCH` 只适用于 UNIX，另一处却没有这个限定（HRDBRHSQLO07）。
- 之前没有 `DB2`、`ORACLE` 或 `MSSQLSERVER` 的 `TARGETDB` 的 `BEHAVIOR`，这是错误（COBES0201，GUID-34A47026）。
- `UPD_CURSOR=DYNAMIC` 与 `TARGETDB=ORACLE` 一起，不论先后顺序，这是错误（COBES0208，GUID-BE5DA735）。
- `TARGETDB=PGSQL` 和 `TARGETDB=PGSQLAWS`，Visual COBOL 12.0 增加了它们（qqt1742952490982），因为这里的规则依据没有它们的 11.0。
- `ODBCV3`，因为其页面说 SQLCODE 和 SQLSTATE 可能不同，却没说哪些不同，而 OpenESQL 自己给出 `02000`、`21000` 和 `24000`，`ANSI92ENTRY` 的页面中 `ODBCV3` 把其中一个 `24000` 改为 `07005`（HRDBRHSQLO0U、HRDBRHSQLO05）。

其他选项见下文 `ERRORMAP` 之后。

#### 答案

它们的答案与上表相同：

| 语句 | 需要的内容 |
| --- | --- |
| `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND CONNECTION`、`SET AUTOCOMMIT`、`SET SCROLLOPTION` 及其他设置 | `sqlcode`，或 `other-sql` 所说的值 |
| `SET :H = CURRENT CONNECTION`、`GET HDBC INTO :H`、`CONNECT ... RETURNING :H`、`INTO :H DELETE ... OUTPUT ...` | 只有一行的 `rows` |
| `:R = CALL P(...)` | 与 `CALL ... INTO` 相同：只有一行的 `rows`，以及其参数的 `sets` |
| `EXECSP P :A OUTPUT` | 与 `CALL` 相同：`sqlcode` 和 `sets` |
| `CALL`、`EXECSP`、`QUERY ODBC` 或 `INSERT ... OUTPUT` 的游标的 `OPEN` | `rows`，`statement` 写该语句 |
| `GET NEXT RESULT SET FOR C` | 不需要：第一个之后的结果集写在 `OPEN` 的答案的 `result-sets` 中 |
| 带表的 `FOR :N CALL P(:A, :B)` | 一个答案，与带表的 `INSERT` 相同：`with` 给出元素（`"A(1)"`），`sets` 给出它所针对的行的元素 |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

存储过程可以给出多个结果集（GUID-B5756FC8、BKDBDBESQLS017）：

- `rows` 是第一个，`result-sets = [[["C"]], []]` 是其后的各个结果集，每个都是行的列表。
- 一个结果集的最后一行之后，`FETCH` 一直给出 100，直到 `GET NEXT RESULT SET` 使下一个结果集可用并给出 0；没有下一个时它给出 100 和 `02000`。
- 其前的 `AT` 被拒绝，因为页面只说明没有它时语句在游标的数据库执行。

由多个查询组成、每个后面跟 `;` 的游标，每个查询给出一个结果集（GUID-F76DC9CA）。它的 `statement` 是全部查询的文本，如 `"SELECT A FROM T; SELECT B FROM U;"`；其 `OPEN` 的答案中，第一个结果集写在 `rows` 中，其余的写在 `result-sets` 中。

#### 日期和时间

数据库的日期、时间或时间戳写作 `{ date = "2026-12-07" }`、`{ time = "13:05:09" }` 或 `{ timestamp = "2026-12-07 13:05:09.123456" }`，按 ISO 8601 的形式，可用于行和 `with` 中；它只用于 OpenESQL，并且只有 `PIC X` 宿主变量能得到它。默认按原样得到（GUID-E8BBD698、GUID-33CA5D04、GUID-E47A78EC、GUID-CEFF4D8D、GUID-B051F24F、GUID-297498B4）：

- `DATE`（`USA` 为 mm/dd/yyyy，`EUR` 为 dd.mm.yyyy）和 `DATEDELIM` 改变日期。
- `TIME`（`ISO` 和 `EUR` 为 hh.mm.ss，`USA` 为 hh:mm AM 或 PM）和 `TIMEDELIM` 改变时间。`TIME=USA` 拒绝凌晨 1 点之前的时间，因为其页面把 00:00 AM 当作特例，却没有说明这样的时间写作 12 还是 00。
- `TSTAMPSEP` 改变时间戳中日期与时间之间的字符，`TSTAMPSEP='-'` 时为 yyyy-mm-dd-hh.mm.ss；小数部分与单元格中的相同，因为其位数取决于平台。

带 `DETECTDATE`（`CLIENT` 或 `PICX`）时，发送的 `PIC X` 宿主变量中这些形式的日期、时间或时间戳按 ISO 8601 的形式发送，`with` 针对的就是这个形式；`TIME=USA` 时分钟可以省略，AM 和 PM 大小写均可，前面要有空格（HRDBRHSQLO0J）。

- `DETECTDATE=SQLTYPE` 只用于 `SQLTYPE` 宿主变量，而它们已不再依赖于它。
- `DETECTDATE=SERVER` 被拒绝，因为它要向数据库询问哪些宿主变量对应日期和时间的列。

#### 错误映射

带 `ERRORMAP=NAME` 时，以 0 以外的 SQLCODE 或 `00000` 以外的 SQLSTATE 结束的语句，其 SQLCODE、SQLSTATE 和消息取自 `error-maps` 中的错误映射 `NAME`，其名字按书写区分大小写（GUID-E6B632EE、GUID-7736738D）。`WHENEVER` 看的是新的 SQLCODE。

- 记录与 .emap 文件中的相同，每条是一个文本：SQLCODE、SQLSTATE、消息须含有的部分、新的 SQLCODE、新的 SQLSTATE，以及可有可无的新消息。
- 0 和 `00000` 适用于任何 SQLCODE 和 SQLSTATE，消息部分为空时适用于任何消息；须含有的部分区分大小写查找，单引号或双引号中的值可以含逗号，并保留其空格。
- 取第一条适用于该语句的记录；新消息为 `~` 时消息变为空格，`SQLERRML` 为 0，没有新消息时保留原消息。
- 被拒绝：把 `~` 用作消息须含有的部分，因为页面只把 `~` 说成消息变成的样子；以及 `SET ERRORMAP`。

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

#### 其他选项

其他选项（HRDBRHSQLO03）。OpenESQL 没有的选项被拒绝。

接受的选项及其在这里的作用：

- `PICXBINARY` 让 `PIC X` 宿主变量原样得到二进制列（`{ hex = "..." }`）的字节，字节数须与其相同；不带它（默认）时这被拒绝，因为页面没有说明那时得到什么，但 `SQL TYPE IS BINARY(n)` 的项会得到它们（GUID-4C913416）。
- `TESTSQLSTATE` 让 `WHENEVER` 按 SQLSTATE 的类别判断，与其示例相同：01 为 `SQLWARNING`，00、01、02 以外的为 `SQLERROR`。此时错误的答案需要 `sqlstate`，`CONTINUE` 以外的 `WHENEVER NOT FOUND` 被拒绝，因为示例中没有它的代码（GUID-299C4668）。
- 带 `GEN-HV-FROM-GROUP` 时，`FETCH` 或单行 `SELECT` 的 `INTO` 之后含有组项的组项是其各基本项，按其顺序；不带它时以及在其他地方被拒绝，因为预编译器给出 COBES0103（GUID-244188B3）。
- `GEN-SQLCA` 让程序得到 `EXEC SQL INCLUDE SQLCA` 会给出的 SQLCA，而不必写该语句（GUID-F3AFCCF2；测试 `gen_sqlca_of_open_esql_guid_f3afccf2`）：
  - 其布局和值是 SQLCA 数据结构的（HRDBRHESQL15），其名字可以用包含它们的组项限定；
  - 程序自己声明 `SQLCA` 时被拒绝：多于一个定义是错误 COBES0003（HRDBRHSQLE01），页面说与之等价的 STDSQL(YES) 也禁止这样做（Db2 12 SQL Reference SC27-8859-02，"SQL standard language"）；
  - 程序在 01 或 77 层自己声明 `SQLCODE` 或 `SQLSTATE` 时，这些名字指程序自己的数据项，每条 `EXEC SQL` 语句之后它们得到 SQLCA 相应字段的值；SQLCA 把自己的字段放在别的名字下，并定义程序没有声明的那一个（BKDBDBESQLS015；GUID-F3AFCCF2，"equivalent to STDSQL(YES)"；Db2 12 SQL Reference SC27-8859-02，"SQL standard language"，p. 334-335；测试 `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`；[证据](evidence.md#openesql-gen-sqlca)）；
  - 该 `SQLCODE` 不是 `PIC S9(9)` 的 `BINARY`、`COMP`、`COMP-4` 或 `COMP-5`，该 `SQLSTATE` 不是 `PIC X(5)`，或其中之一有 `OCCURS`、在组项中、被声明两次、不在 WORKING-STORAGE 和 LOCAL-STORAGE SECTION 中时被拒绝：没有 Micro Focus 页面给出它们的 PICTURE，这里用的是 Db2 在 STDSQL(YES) 下的规则（Db2 12 Application Programming and SQL Guide SC27-8845-02，p. 323-324；测试 `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）；
  - 程序这时引用 SQLCA 自己的字段（如 `SQLCODE OF SQLCA`）时被拒绝：它在那里有别的名字（Db2 中为 SQLCADE），没有 Micro Focus 页面给出；
  - 程序自己声明该 SQLCA 的任何其他名字（`SQLERRD`、`SQLWARN0`、`SQLEXT` 等），或用 `EXEC SQL INCLUDE SQLCA` 引入它时被拒绝：那时名字被声明了两次，也没有页面说明它指哪一个；
  - 在嵌套程序中被拒绝，OpenESQL 不支持嵌套程序（COBES0004）；
  - Java 尚不支持，会拒绝这样的程序。

以下选项在这里不改变任何东西：

- `ACCESS` 和 `BIND`，它们把语句做成 SQL Server 的存储过程（GUID-1C2B755B、GUID-ABD2838D）；
- `ALLOWSERVERSELECT`，它把预编译器不认识的 `SELECT` 交给服务器，而答案针对的是所写的文本（GUID-800C6712）；
- 默认的 `CONCAT=33` 和 `NOT=172`；
- `DESCRIBEDTCHAR`、`DESCRIBEDTREC`、`DESCRIBEVARCHAR49` 和 `DESCRIBEVARCHARPICX`，因为 `columns` 中的 `type` 就是 `DESCRIBE` 放入的 SQLTYPE（GUID-158F8CE2、GUID-D9FDAD96、GUID-AE7E4012、GUID-56744C9F）；
- `ESQLVERSION=1.0`、`3.0`（默认）和 `3.1`，因为只有 2.0 改变 `SET CONCURRENCY` 和 `SET SCROLLOPTION` 的默认（HRDBRHESQL0V、HRDBRHESQL0Y），3.1 只给出更详细的消息（HRDBRHSQLO0K）；`ESQLVERSION=2.0` 见上文；
- 只影响预编译器所生成代码的 `GEN-CC2`、`GEN-CLASS-VAR`、`IGNORE-NESTED`、`JIT`、`PRE` 和 `OPTPER`（GUID-0891C8D3、GUID-8D21CEC7、HRDBRHSQLO0O、HRDBRHSQLO16、HRDBRHSQLO0X、GUID-5F42D98C）；
- 用于编译时 `CHECK` 的 `IGNORESCHEMAERRORS`（GUID-5F8603A6）；
- 在程序异常结束时保护数据库的 `INIT=PROT`（HRDBRHSQLO0P）；
- `MARS`、`PARAMARRAY` 和 `RESULTARRAY`，即 SQL Server 如何发送结果集以及 ODBC 如何绑定数组（HRDBRHSQLO17、HRDBRHSQLO0V、HRDBRHSQLO10）；
- 默认的 `ODBCVER=20`（GUID-0D50DB78）；
- 关于内存和锁的 `OPTIMIZECURSORS=YES`（GUID-9800783A）；
- `OPTION=`，它就是它所指的选项（GUID-B3314EA8）；
- `QUALFIX`，即数据库消息中宿主变量的名字（GUID-A06C691A）；
- `SAVE-RETURN-CODE`，因为这些语句不改变 `RETURN-CODE`（GUID-9EF40673）；
- 默认的 `TRANSACTION=LOCAL`（GUID-89019343）；
- ODBC 游标库的 `USECURLIB`（HRDBRHSQLO15）；
- `WHERECURRENT`，即 PostgreSQL 和 MySQL 对定位 `UPDATE`、`DELETE` 的需要（GUID-DC52546D）。

被拒绝的有：

- 其他代码的 `CONCAT` 和 `NOT`，因为其页面没有说明那时该字符在语句中变成什么，而 `CONCAT` 的页面对 `|` 给出 33，即 `!`（HRDBRHSQLO0C、HRDBRHSQLO0S）；
- `GEN-INIT-FLAG`，因为没有页面说明 SQL-INIT-FLAG 的图像和值（HRDBRHSQLO0N）；
- 在开始时连接的 `INIT`，因为其页面没有说明连接失败时程序得到什么；
- 只用于 `DBMAN=JDBC` 的 `JNDI` 和 `JNDIENC`（GUID-32A34C25）；
- `ODBCVER=30` 和 `38`，与 `ODBCV3` 相同；
- 做 Visual COBOL 3.0 之前所做之事的 `OPTIMIZECURSORS=NO`；
- 页面只提到名字的 `OPTION=OPTIMIZESPCURSORS`；
- `NOSAVE-RETURN-CODE`，因为其页面没有说明那时 `RETURN-CODE` 得到什么；
- `SPDISPLAY`，它写出 SQL Server 的信息消息，而答案中没有这些（GUID-542FD1FD）；
- 使用分布式事务管理器的 `TRANSACTION=GLOBAL` 和 `MIXED`（GUID-89019343）；
- `XAID`，即 Enterprise Server 区域的 XAR 的连接（GUID-61CB4D2C）。

#### OpenESQL 与 Db2 的不同

`OPEN` 的行就是各 `FETCH` 语句得到的行，对 `KEYSET` 或 `DYNAMIC` 游标也是如此，尽管这类游标会显示打开期间行中的改动。OpenESQL 与 Db2 不同之处：

- `WHENEVER SQLWARNING` 对应 SQLCODE +1；100 以外的其他正值不属于任何条件。
- 答案中有多行的 `SELECT ... INTO` 保留第一行，并给出 SQLCODE +1、`SQLSTATE` `21000` 和 `SQLWARN4`，除非答案写了 `sqlcode`；有 `NOCHECKSINGLETON` 时给出 0 和 `00000`（HRDBRHSQLO0B）。有 `CHECKSINGLETON`（-811）或 `ANSI92ENTRY`（-1）而答案没有 `sqlcode` 时被拒绝，因为页面没有说明此时宿主变量得到什么。
- `FETCH` 把它取到的行数放入 `SQLERRD(3)`，使用 `FOR :N` 和表时也是如此。
- 单独声明的 `MFSQLMESSAGETEXT`（`PIC X(n)`）在 SQLCODE 不为 0 时得到答案的整个 `message`，也包括超出 `SQLERRMC` 70 字节的部分；SQLCODE 为 0 时保持不变（BKDBDBESQLS015）。
- `SQLERRD(1)` 和 `SQLERRD(2)` 是服务器错误的编号和严重程度。查看它们的程序会被拒绝，因为描述不提供它们。
- `sqlwarn` 可以设置 `SQLWARN2` 到 `SQLWARN4`，与 Pro*COBOL 相同。

仍然拒绝的内容见 [compatibility.md](compatibility.md#预编译器)。

#### 通过 ODBC 连接数据库

OpenESQL 不固定数据库：本机程序在运行时连到它的 ODBC 数据源所指的数据库。所以 Cobaltite 需要 `[database] kind` 才知道是哪一个。这一点已经调研（2026-12-22），但尚未实现：`sql = "openesql"` 仍然只按答案运行。检索记录见 [evidence.md](evidence.md#openesql-odbc)。

OpenESQL 怎样找到数据库：

- 本机代码经由 ODBC。`DBMAN=ODBC` 是本机代码的默认值，"Uses any ODBC drivers and data providers"，"Connects to one or more ODBC data sources"（Visual COBOL 12.0 的 ivi1742952477591 和 lnp1742952472170，11.0 的 GUID-59EAB9A1）。OpenESQL "supports access to relational databases using ODBC 3.0-compliant drivers"（txg1742951277566）。
- 数据库就是 `CONNECT` 所指数据源的数据库：一个 DSN、一个 ODBC 连接字符串，或者在没有指定时"默认的 ODBC 数据源"（12.0 的 bcj1764777205979，11.0 的 HRDBRHESQL07）。
- 有 `INIT` 时，程序在开始时连接到 `DB` 所指的数据源，使用 `PASS` 的登录信息。
  - Net Express 3.0 的 OpenESQL，7.4 Database Connections：“the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option”（dbesql.htm）。
  - `DB` 是“The name of the data source to connect to”（Net Express 3.0 至 4.0，Server Express 2.0 至 5.1 的 rhsqlo0g），对 ODBC 运行时是“An ODBC DSN”（11.0 的 HRDBRHSQLO0G，12.0 的 njx1742952484881，12.0 的 Linux/UNIX 手册中也一样）。
  - `INIT` 不带名称：它的值是 `INIT`、`INIT=PROT` 和 `INIT=P`，并且“you can use it with the DB and PASS SQL compiler directive options”（12.0 的 ibk1742952485065，8.0 的 HRDBRHSQLO0P）。
  - `INIT=S` 和 `INIT=X` 被拒绝。ibk1742952485065 的 Comments 提到它们（“instead of using INIT, INIT=S or INIT=X”），但它们是 Db2 预处理器的 `INIT` 的值，`INIT[={[PROT|P] | S | X}]`：`INIT=S` 与 `INIT` 一样以共享模式连接，`INIT=X` “Generates a CONNECT statement in exclusive mode”（12.0 的 pev1742952501134）。
  - OpenESQL 的 `INIT` 的语法在任何版本中都没有这两个值：ibk1742952485065，3.0 至 11.0 的 HRDBRHSQLO0P，Server Express 4.0 SP2 dbesql.htm 和 5.1 WP2 rhsqlo0p 的 `[NO]INIT`。
  - 概述页 Database Connections 写着“INIT - to identify the data source name”和“DB - to identify the database”（8.0 和 11.0 的 GUID-CFEF4211，12.0 的 nbj1742952474252）。只有这一页这样说，而 `INIT` 没有可以用来指定名称的值，所以以选项本身的页面为准。
- 没有哪个指令选择数据库。`TARGETDB` 只是为某个数据库调优："Set this directive if you want to optimize performance for a specific data source"，默认 `NOTARGETDB`（HRDBRHSQLO12；12.0 的 qqt1742952490982 增加了 `PGSQL` 和 `PGSQLAWS`）。这两个值被拒绝，因为这里的规则依据 11.0。
- `TARGETDB` 改变的东西：只有 `DB2` 保留 `FOR READ ONLY`；`AUTOFETCH` 只在 `MSSQLSERVER` 下起作用（HRDBRHSQLO07）；`BEHAVIOR` 之前需要 `DB2`、`ORACLE` 或 `MSSQLSERVER` 的 `TARGETDB`（COBES0201，GUID-34A47026）；`UPD_CURSOR=DYNAMIC` 与 `ORACLE` 一起是错误（COBES0208，GUID-BE5DA735）。这两种错误在这里都被拒绝，后者不论先后顺序（测试 `behavior_of_open_esql`）。
- Enterprise Developer 的 `DIALECT`（HCOSS、HCOPG）把 Db2 的 SQL 改写为 T-SQL 或 PostgreSQL（Enterprise Developer 12.0 的 tko1742951800123、ogr1742952786371）。默认值 `DIALECT=NONE` “Equivalent to not specifying DIALECT”，予以接受。`MAINFRAME` 和 `MIXED` 被拒绝。
- `DIALECT` 只是 Enterprise Developer 的选项，不是 Visual COBOL 的。
  - Enterprise Developer 12.0 把它列在“SQL Compiler Directive Options - HCOSS”（rtw1742951807493）和“- HCOPG”（aod1742952786018）下，不在两个产品共用的总列表（iog1742952486558）中。
  - Visual COBOL 12.0 的目录，无论 Visual Studio 版还是 Linux/UNIX 的 Eclipse 版，既没有 `DIALECT`，也没有这两个列表。
  - “Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)”（Enterprise Developer 12.0 的 rme1742952214503）。
- 语句前缀（`EXEC SQL [prefix] ...`）是 Enterprise Developer 的语法。`[NOPLAN]` 按 Enterprise Developer 在 `DIALECT=NONE` 下的做法接受；`[MAINFRAME]` 和 `[NODIALECT]` 被拒绝，因为 `DIALECT` 是 `NONE`。
  - 前缀有 `[NOPLAN]`、`[MAINFRAME]` 和 `[NODIALECT]`（omn1742951800388，HCOSS）；HCOPG 只有 `[MAINFRAME]` 和 `[NODIALECT]`（pul1742952785439）。
  - 两页都写着：“Statement prefixes must be used in conjunction with the DIALECT compiler directive option”。`DIALECT` 只是 Enterprise Developer 的选项（见上），Visual COBOL 没有页面含 `NOPLAN` 或 `DIALECT`。
  - `NONE` “Supports only the [NOPLAN] statement prefix”（tko1742951800123）。在 `NONE` 下，`[MAINFRAME]` 和 `[NODIALECT]` “cause compilation errors”；“However, you can specify the [NOPLAN] prefix on statements of your choice”（yke1742951800539）。这两页说的正是 `NONE`，即 “Equivalent to not specifying DIALECT”，所以对 `[NOPLAN]` 而言，它们优先于依赖关系那一行。
  - Cobaltite 不区分 Visual COBOL 和 Enterprise Developer。没有页面说 Visual COBOL 如何处理前缀。
  - `[NOPLAN]`：“The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time”（omn1742951800388）。它的 Example 1 还加上 `BIND` 的绑定脚本和 `ACCESS` 的存储过程。
  - Cobaltite 不生成这些输出，每条语句都在执行时交给数据库，所以 `[NOPLAN]` 语句与其他语句一样执行。这是 Cobaltite 的决定：没有页面说“as dynamic SQL at run time”处理的语句，其结果与不带前缀的同一语句有何不同。
  - `TARGETDB` 为 PostgreSQL（`POSTGRESQL`、`PGSQL`、`PGSQLAWS`，qqt1742952490982）时 `[NOPLAN]` 也被拒绝：HCOPG 的 `DIALECT` 页面没有为 `NONE` 列出任何前缀，它的前缀页面也没有 `[NOPLAN]`（ogr1742952786371、pul1742952785439）。两个 `DIALECT` 页面在这里不同，没有哪一页说 `NONE` 适用哪一个。

`kind` 决定什么（计划）：

| `kind` | 数据源 | 它决定什么 |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | 只用真实的 SQL Server；`CONNECT` 的 `AS db_name` 同时也是数据库（bcj1764777205979） |
| `"sqlserver:V"`，如 `"sqlserver:2022"` | 同上 | 还允许 Cobaltite 的 T-SQL 解释器，按该版本的 T-SQL 参考构建 |
| `"postgresql"` | psqlODBC | 拒绝 `ALLOWNULLCHAR`，因为 PostgreSQL 的 `CHAR` 不接受 NUL（HRDBRHSQLO04）；定位 `UPDATE` 和 `DELETE` 需要伪列 `oid`（GUID-DC52546D） |
| `"mysql"` | MySQL Connector/ODBC | 定位 `UPDATE` 和 `DELETE` 需要 `_rowid`（GUID-DC52546D） |
| `"db2"` | IBM Db2 ODBC 驱动 | Db2 的 SQL |

- OpenESQL 只接受它认识的语句，语句内部的 SQL 是服务器的。除非 `TARGETDB=DB2`，它会去掉它自己加上的 `FOR READ ONLY`（HRDBRHSQLO12）；它不认识的 `SELECT` 在默认的 `NOALLOWSERVERSELECT` 下是错误，在 `ALLOWSERVERSELECT` 下原样交给服务器（GUID-800C6712）。
  - 在 `NOALLOWSERVERSELECT` 下，Cobaltite 语法不认识的 `SELECT` 被拒绝，因为没有页面列出 OpenESQL 认识哪些 `SELECT`。
- 存储过程因数据库而异："stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。
- `kind` 不改变 SQLSTATE 和 SQLCODE（见下）：它们是 OpenESQL 对所有驱动的规则。
- 通过 ODBC 连 Oracle 不在范围内，这不是缺口：页面允许这样做，但 Oracle 有 Pro\*COBOL（`sql = "oracle"`）。

`CONNECT` 的各种形式（bcj1764777205979，HRDBRHESQL07）：

| 形式 | 驱动得到什么 |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | DSN `ds`，用户 `u`，密码 `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | 同上 |
| 3 `CONNECT WITH PROMPT` | 拒绝 |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | 断开连接 |
| 5 `CONNECT DSN conn`，6 `CONNECT USING conn [AS name]` | 文本 `conn` 作为 ODBC 连接字符串 |

- 接受 `WITH NO PROMPT`，其连接方式与不带该子句的同一形式相同；两者都不提示。这是 Cobaltite 的决定：任何版本都没有页面说明 `WITH NO PROMPT`，也没有页面说不带 `WITH PROMPT` 的形式是否提示。该子句只出现在语法图中（Server Express 2.0 至 5.1，Visual COBOL 和 Enterprise Developer 3.0 至 12.0）。
  - 只有 `WITH PROMPT` 被说明会提示：“To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT”（12.0 的 bcj1764777205979，Server Express 5.1 WP2 的 rhesql07）。
  - 明确写出的 `NO` 暗示默认可能不同，因为 ODBC 本身有一种只在缺少信息时才提示的模式。没有 OpenESQL 页面说不带该子句的形式向驱动要求什么。
  - Net Express 3.0 和 3.1 的示例 connect.app（dbesql.htm）只在第五个测试中显示对话框，在此之前是“Four tests which perform connects and disconnects using a variety of syntax options”；该页没有说每个测试用哪种语法。
- 形式 1、2、6 也可以带 `WITH PROMPT`，它在所有形式中都被拒绝。手册让它的效果取决于平台：在 Windows 上是 ODBC 运行时的对话框，在 UNIX 上 Server Express 2.0 至 4.0 说“no effect”，Server Express 5.1 和 Visual COBOL 12.0 的 Linux/UNIX 手册对 UNIX 什么也没说。Cobaltite 不挑选某一个平台的规则。
  - 在 Windows 上 ODBC 运行时会提示，即对话框（上面那句）。
  - “The WITH PROMPT option has no effect in a UNIX environment”（Server Express 2.0、2.0.11 SP1、2.2 SP1 和 4.0 的 dbembe.htm）。Server Express 5.1 和 Visual COBOL 12.0 的 Linux/UNIX 手册有同样的语法，但没有这条说明。
  - 使用 Oracle OCI 时，“WITH PROMPT parameter on CONNECT statement (not available on UNIX)”属于不支持的内容（Net Express 5.0、5.0 WS3、5.1 WP1 和 6.0，以及 Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0 和 5.1 WP2 的 dbesql.htm）。Net Express 4.0 有这一项，但没有“(not available on UNIX)”。
  - “The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)”（bcj1764777205979）。
- `CONNECT RESET` 接受页面为 `name` 列出的 `CURRENT`、`DEFAULT` 或 `ALL`；其他名称被拒绝，尽管页面说"Resets (disconnects) the specified connection"。
- `RETURNING :out` 得到驱动返回的连接字符串。
- 操作系统认证（用户为单个 `/` 且密码为空格或省略，或者完全没有用户）只写明"When using Oracle, DB2 or SQL Server"。`kind = "postgresql"` 或 `"mysql"` 时被拒绝。
- 这时 `[database]` 的 `connect` 是默认数据源：用于没有数据源的 `CONNECT` 和 `INIT`。
- 有数据库时接受 `INIT`：开始时连接失败给出 SQLCODE -1，"Autoconnect failure"（hqm1742952528237，HRDBRHESQL17）。这些页面没有给出它的 SQLSTATE，所以 `INIT` 失败后读取 SQLSTATE 的程序被拒绝。
- OpenESQL 自身的错误（12.0 消息手册的 hqm1742952528237）：-19701 和 -19702，连接不存在；-19703，无法建立连接；-19707，名称重复。

SQLCODE 和 SQLSTATE 来自驱动的诊断信息：

- SQLSTATE 是驱动给出的值。类 `01` 是警告，SQLCODE 为 1；除 `IM` 外的其他类是错误，SQLCODE 为 -10000（12.0 消息手册的 fne1742952527671，11.0 的 HRDBRHESQL16，Server Express 5.1 WP2 的 rhesql16）。
- SQLCODE 页面写着"database-provided SQLCODE values"，但它对 ODBC 错误给出的唯一值是 -10000，并带有 `SQLError` 的第一条消息（hqm1742952528237；8.0 起的 HRDBRHESQL17）。所以驱动的错误是 -10000。
- 没有更多行是 100 和 `02000`，这是上述类规则的例外：`FETCH`（HRDBRHESQL0I；12.0 的 wyi1742952484157）和 `GET NEXT RESULT SET`（GUID-B5756FC8）。
- `ANSI92ENTRY`、`CHECKDUPCURSOR` 和 `CHECKSINGLETON` "can affect" SQLCODE、SQLSTATE 和 SQLWARN（hqm1742952528237）。它们的作用如 [改变语句结果的选项](#改变语句结果的选项) 和 [OpenESQL 与 Db2 的不同](#openesql-与-db2-的不同) 所述，那里被拒绝的内容在有数据库时仍然被拒绝。
- 消息与答案一样放入 `SQLERRMC`（70 字节）和 `MFSQLMESSAGETEXT`（BKDBDBESQLS015）。之后应用 `ERRORMAP`（rzl1742952189757）。
- 拒绝：类 `IM`，因为没有页面给出它的 SQLCODE；读取 `SQLERRD(1)` 或 `SQLERRD(2)`（"SQL server error number"和"SQL server severity"，12.0 的 iaf1742952518103，Server Express 5.1 WP2 的 rhesql15）的程序，因为没有页面说明它们得到 ODBC 诊断信息中的什么。

宿主变量：

- 输出按 HRDBRHESQL13（12.0 的 uie1742952528511）的表，从 ODBC 类型到 COBOL 项：
  - `SQL_CHAR(n)` 和 `SQL_VARCHAR(n)`：`PIC X(n)`；`SQL_NCHAR(n)` 和 `SQL_NVARCHAR(n)`：`PIC X(n)` 或 `PIC N(n)`。
  - `SQL_LONGVARCHAR`：`PIC X(max)` 或 `SQL TYPE LONG-VARCHAR(max)`；`SQL_NTEXT`：`PIC X(max)` 或 `PIC N(max)`。
  - `SQL_DECIMAL(p,s)` 和 `SQL_NUMERIC(p,s)`：`PIC S9(p-s)V9(s) COMP-3`。无符号压缩十进制被拒绝："OpenESQL doesn't support using unsigned packed decimal host variables"。
  - `SQL_SMALLINT`、`SQL_BIT` 和 `SQL_TINYINT`：`PIC S9(4) COMP-5`；`SQL_INTEGER`：`PIC S9(9) COMP-5`；`SQL_BIGINT`：`PIC S9(18) COMP-3`。
  - `SQL_REAL`：`COMP-1`；`SQL_FLOAT` 和 `SQL_DOUBLE`：`COMP-2`。
  - `SQL_BINARY(n)`、`SQL_VARBINARY(n)` 和 `SQL_LONGVARBINARY`：`SQL TYPE BINARY(n)`、`VARBINARY(n)` 和 `LONG-VARBINARY(max)`。
  - `SQL_DATE` 和 `SQL_TYPE_DATE`：`PIC X(10)` 或 `SQL TYPE DATE`，yyyy-mm-dd。
  - `SQL_TIME`、`SQL_TYPE_TIME` 和 `SQL_SS_TIME2`：`PIC X(8)`、`SQL TYPE TIME` 或 `SQL TYPE TIME-RECORD`，hh:mm:ss。
  - `SQL_TIMESTAMP` 和 `SQL_TYPE_TIMESTAMP`：`PIC X(29)`、`SQL TYPE TIMESTAMP` 或 `SQL TYPE TIMESTAMP-RECORD`。
  - `SQL_SS_TIMESTAMPOFFSET`：`PIC X(34)`，带偏移 +/-hh:mm。
  - [日期和时间](#日期和时间) 的选项适用于 `PIC X` 的形式。
- 输入，从 COBOL 项到 SQL 类型，按"COBOL to SQL Data Type Mapping"（12.0 的 djy1742952468182）及其提到的 SQL Data Types 各页（vup1742952488715）。

由什么执行过程，与 Pro\*COBOL 的 `plsql` 相同：

- `"database"`：数据库，通过 `CALL` 或 `EXECSP`。
- `"interpreter"`：Cobaltite 的 T-SQL 解释器，只用于带版本的 kind，如 `"sqlserver:2022"`。
- `"mock"`：文件中的答案。
- 这个键的名称还要和 T-SQL 解释器一起决定。

由哪个数据库来检验：

- PostgreSQL，配 psqlODBC 和 unixODBC：开源，可以在构建机上运行；最先做。PostgreSQL 和 MySQL 需要的 `WHERECURRENT` 在 Linux 上也成立。
  - 它的页面在 Visual COBOL 12.0 的 Linux/UNIX 手册中（`visualcoboleclux_ug_120` 的 hff1742952527287），没有关于平台的说明。
  - “本トピックは Windows 環境にのみ該当します”（本主题只适用于 Windows）这条说明在 Visual COBOL 和 Enterprise Developer 4.0 的日文页面（GUID-DC52546D）上是显示的。从 5.0 到 11.0 它在 HTML 注释里，不显示；9.0 的日文页面和 5.0 至 12.0 的英文页面都没有它。以较新的手册为准。
- SQL Server，Microsoft 的 Linux 容器及其 ODBC 驱动：用于 T-SQL 和 SQL Server 的规则。
- Db2 Community Edition：以后。
- Java 翻译与 Pro\*COBOL 一样使用各数据库的 JDBC 驱动，交叉检验测试让它与 Rust 一侧保持一致。OpenESQL 自己的 JVM 路径 `DBMAN=JDBC` 仍然被拒绝。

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

## Micro Focus 的指令

不读 Micro Focus IDE 的项目文件（`.cblproj`、`.mfproj`），也不读其项目属性中的设置，例如其中的 `DIALECT`。这类设置所表达的内容，写成 Micro Focus 的指令：每条指令是 `$SET` 之后的文本，写在 `cobaltite.toml` 或命令行中。它们只用于方言 `mf`。

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives 'DIALECT"OSVS" USE"proj"' PROG.cbl
```

`DIRECTIVES"file"`、`DIR"file"` 和 `USE"file"` 在其所在之处读入一个指令文件。文件先在项目文件夹中找（命令行时为当前文件夹），再到环境变量 `COBDIR` 的文件夹中找；名字没有扩展名时先试 `.dir`。不知道文件夹时，例如没有外部指令而把分析作为库调用时，它们会被拒绝（HRCDRHCDIR74、HRCDRHCDIR2R；cobaltite-rules 中的测试 `micro_focus_rest_of_the_list`）。

指令按 Micro Focus 手册（Visual COBOL 8.0 的 GUID-BC811861）的顺序生效，后面的覆盖前面的：

1. `cobol.dir`：先在当前文件夹中找，再到 `COBDIR` 下的 `etc` 中找；给出 `NOCOBOLDIR` 时不读。
2. `$COBDIR/etc/cobopt` 中的 `-C` 选项，然后是环境变量 `COBOPT` 中的。手册注明这两项仅适用于 UNIX，所以只在规则的 `platform` 为 `"unix"` 时读取，与运行 Cobaltite 的机器无关；没有 `platform` 时，两者中任何一个存在都是错误。
3. `cobaltite.toml` 的指令和命令行的指令。
4. 源程序中的 `$SET`。

**指令文件的读取方式。** `cobol.dir`、`$COBDIR/etc/cobopt` 以及 `USE` 和 `DIRECTIVES` 的文件按源程序的编码（`--encoding`）读取，例如 Shift_JIS 或 EUC-JP。详见 [evidence.md](evidence.md#mf-directive-files)。

- 不属于该编码字符的字节是错误，错误信息给出文件名；绝不读成 U+FFFD。
- 单引号中的文件名（如 `USE'name'`）被拒绝：查过的页面都把参数放在双引号或括号中（HRCDRHCDIR0X），没有一个接受单引号。
- 其他用单引号括起的参数（如 `OOCTRL'-W'`）也被拒绝：在 `$SET`、指令文件以及 `cob` 的 `-C` 文本内部都一样；括住整个 `-C` 文本的引号可以接受。`cobopt` 或 `COBOPT` 中的 `-C name=value` 按 `name(value)` 读取，与 `cob` 的映射相同（Server Express 4.0 SP2 cycomp 的 6.5.1）。详情：[evidence.md](evidence.md#mf-directive-quotes)。
- 所选级别的手册中没有的 `cobol.dir` 指令，在 Enterprise Developer 2.1 到 2.3（`MF:2.1` 到 `MF:2.3`，16 到 18 级）和 Server Express 4.0 SP2（`MF:SX4.0SP2`）被跳过并给出提示 `PRT002`：这些编译器跳过它继续编译（HHBUCHCOMP09；cycobc 的 10.2.6.2.1）。在其他级别被拒绝；从 3.0 起编译器会终止编译（3.0 至 11.0 的 HHBUCHCOMP09）。错误的值以及 `cobol.dir` 所指定文件中的指令在所有级别都被拒绝。
- 测试：`files_in_the_encoding_of_the_sources`、`names_of_files_in_single_quotes_hrcdrhcdir0x`、`equals_in_options_of_cob_cycomp` 和 `directives_of_cobol_dir_itself_hhbuchcomp09`（`directives.rs`），`rejected_directive_of_cobol_dir_hhbuchcomp09` 和 `parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`），`rejected_directive_of_cobol_dir_hhbuchcomp09`（cobaltite-semantics），`cobol_dir_by_the_encoding_hhbuchcomp09`（cobaltite-project）。

**`$` 的位置。** Micro Focus 的 `$SET`、`$IF`、`$ELSE`、`$END` 或 `$DISPLAY` 行，在固定格式和可变格式中 `$` 位于第 7 列，在自由格式中位于第 1 列。方言为 `mf` 时，`$` 在其他位置的这类行被拒绝：含有它的程序不执行，分析时给出警告。详见 [evidence.md](evidence.md#mf-dollar-column)。

- 第 7 列：“the $ character must be in column 7”（Visual COBOL 11.0 的 HHBUCHCOMP08）；“a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source”（Conditional Compilation，Enterprise Developer 2.1 的 HRLHLHCOMP0J，Visual COBOL 11.0 的 dWJcfTu5q8~Ds0KaT3rEyw）。可变格式的各区与固定格式相同（Visual COBOL 12.0 的 OBGYGeKWSP4ZyaeXvNcpBQ）。
- 自由格式中为第 1 列，即指示区，`$` 在那里表示“special line (for example, directive, conditional compilation)”（Free Format，Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。
- 拒绝：`$` 在第 8 列或更右，包括制表符之后（`SOURCETABSTOP"8"` 时为第 9 列），以及自由格式中缩进的 `$`，无论在源程序还是副本中。没有任何页面说明编译器如何处理这样的行。
- 接受：第 7 列的 `$` 之前，第 1 到 6 列有序号。
- GnuCOBOL（`gc`）与 cobc 3.2 一样（实测），在固定格式和可变格式中也接受更靠右的 `$`；不指定方言时同样这样读。
- 自由格式中缩进的行不是指令，这与 Koopa 的测试一致，`EXEC SQL` 块中 PL/SQL 的 `$` 行也是这样。在这类块之外，所有方言都拒绝它，绝不会不声不响地丢弃：cobc 3.2 把它当作指令（实测），而 Micro Focus 没有页面说明其编译器如何处理。
- 列的规则只有一条，即 cobaltite-rules 的 `cobsql::dollar_column`，读取器、解析前查找 `PREPROCESS(cobsql)` 的步骤和语义分析都用它。测试 `mf_dollar_column`（cobaltite-parser）。
- 解析前的查找按源码编码（`--encoding` 或项目的编码）读取指令行。不是该编码字符的字节，以及被固定格式第 72 列切成两半的字符，被拒绝并指出行和列，不会读成 U+FFFD（HHBUCHCOMP08；测试 `cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08`，cobaltite-rules）。
