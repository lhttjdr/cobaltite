# 哪些选项改变程序的行为

[English](../../../dialects/compatibility/option-effects.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/option-effects.md)

本文是英文版 [`docs/dialects/compatibility/option-effects.md`](../../../dialects/compatibility/option-effects.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

| | 改变程序行为的选项 |
| --- | --- |
| IBM | `ADV`、`APOST`、`ARITH`、`CURRENCY`、`DEFINE`、`DISPSIGN`、`DYNAM`、`INITIAL`、`INTDATE`、`LP`、`NSYMBOL`、`PGMNAME`、`QUALIFY`、`QUOTE`、`SSRANGE`、`TRUNC`、`VLR`、`ZWB` |
| Micro Focus | 表下列出的指令 ²⁷，以及它们带 `NO` 的形式 |
| GnuCOBOL | 带 `DYNAMIC` 或 `EXTERNAL` 的 `ASSIGN`、`ODOSLIDE` |

²⁷ 改变程序行为的 Micro Focus 指令：
`ACU-UNDERSCORE`、`ACUCOMMENT`、`ADV`、`ALPHA-LIT-CONT`、`ALPHASTART`、`ALTCOMMENT`、`APOST`、`AREACHECK`、`ARITHMETIC`、`ASSIGN`、`BOUND`、`BOUNDOPT`、`BYTE-MODE-MOVE`、`CASE`、`CHARSET`、`CHECK`、`CHECKDIV`、`CHECKREFMOD`、`COBOL370`、`COMMAND-LINE-LINKAGE`、`COMP`、`COMP-1`、`COMP-2`、`COMP-5`、`COPYEXT`、`CURRENCY-SIGN`、`DBCS`、`DBCSSOSI`、`DECLARE`、`DEFAULTBYTE`、`DIALECT`、`DISPLAY`、`DISPLAY-AT`、`DISPLAY-PICU`、
`DOSVS`、`DPC-IN-DATA`、`DPC-IN-SUBSCRIPT`、`DYNAM`、`EBC-COL-SEQ`、`ENTCOBOL`、`EOF-1A`、`EXITPROGRAM`、`EXTINDEX`（级别 12 及以下）、`FASTINIT`、`FCDCAT`、`FDCLEAR`、`FCDALIGN`、`FILESHARE`、`FOLD-CALL-NAME`、`FP-ROUNDING`、`GNTLITLINKSTD`、`HOST-NUMCOMPARE`、`HOST-NUMMOVE`、`HOSTCONTZERO`、`IBMCOMP`、`IDENTIFIERLEN`、`IGNOREEXEC`、`INIT-BY-TYPE`、`INITPTR`、`INTDATE`、`LANGLEVEL`、`LITVAL-SIZE`、`LOCALSOURCEFORMAT`、`MAINFRAME-FLOATING-POINT`、`MAPNAME`、`METHODDEFAULT`、
`MF`、`MFCOMMENT`、`MFSYNC`、`MS`、`MVS`、`NATIVE`、`NORM`、`NSYMBOL`、`NULL-ESCAPE`、`ODOSLIDE`、`OLDBLANKLINE`、`OLDCOPY`、`OLDINDEX`、`OLDNEXTSENTENCE`、`OOCTRL`、`OPTIONAL-FILE`、`OS390`、`OSVS`、`P64`、`PERFORM-TYPE`、`PROTOTYPE`、`QUOTE`、`RDW`、`RECMODE`、`REMAINDER`、`REPORT-LINE`、`RESTRICT-GOTO`、`RETRYLOCK`、`RM`、`RM-FILE-ERRORS`、`RTNCODE-SIZE`、`RTNCODE-TYPE`、`RUNTIME-ENCODING`、
`SAA`、`SEG`、`SEQUENTIAL`、`SIGN`、`SIGNDISCARD`、`SORTTYPE`、`SOURCE-ENCODING`、`SOURCETABSTOP`、`SSRANGE`、`STICKY-LINKAGE`、`STICKY-PERFORM`、`SYNC`、`SYSPUNCH`、`TRACE`、`TRUNC`、`TRUNCALLNAME`（级别 12 及以下）、`TRUNCCALLNAME`、`TRUNCCOPY`、`VSC2`、`WRITELOCK`、`WRITETHROUGH`、`XOPEN`、`ZEROLENGTHFALSE`、`ZWB`，以及它们带 `NO` 的形式。

- Micro Focus 的 `DIALECT"x"` 设定该方言页面列出的指令（HRCDRHCDIR2P），每条都如同单独给出。`DIALECT"MF"` 和 `DIALECT"ANS85"` 可以使用；其他方言会被拒绝，并指出其页面中第一条不受支持的指令。`DIALECT"MF"` 把各指令设为默认值，但它的页面既没有 `NOTRUNCCALLNAME` 也没有 `NODPC-IN-SUBSCRIPT`，这两条就保持原样。`COPYSEARCH`、`TRUNCINC`、`INC-FORMAT`、`PANVALET-INCLUDES-IN-COMMENTS`、`PREPROCESS` 和 `MF-OO` 也不在它的页面中，先前的设定同样保持原样（[依据](../../evidence/micro-focus.md#mf-dialect-mf-leaves)）。`DIALECT"SAA1"` 和 `"SAA2"` 在 Visual COBOL 和 Enterprise Developer 中没有页面；它们设定 Server Express 1.0、2.0 和 2.2 SP1 的 cyadir 中所列的指令（三者相同），其中有 `ODOOSVS`，因此被拒绝。
- Micro Focus 的 `SIGN`（HRCDRHCDIR61）：
  - 有 `SIGN"EBCDIC"` 或 `SIGN"IBM"` 时，不分离的区位数项的符号按 DISPLAY 格式的表（HRLHLHCLANU933）放在数字里：正数为 `{` 及 `A` 至 `I`，负数为 `}` 及 `J` 至 `R`（规则 `storage.embedded-sign`）。`NUMERIC` 测试在那个位置只接受这些字符，因为它要求有效的符号（HRLHLHPDF60H），所以此时没有符号的数字不是数字项。带 `SIGN"ASCII"` 符号的数字也能读，因为页面说运行时系统会这样做。
  - `SIGN"LEADING"`、`"TRAILING"` 或 `"INCLUDED"`、`"LEADING-SEPARATE"`、`"TRAILING-SEPARATE"` 或 `"SEPARATE"` 决定没有 `SIGN` 子句的项的符号位置，除非有 `NUMERIC SIGN`（规则 `storage.default-sign`）。
  - `CHARSET"ASCII"` 设定 `SIGN"ASCII"` 和 `DEFAULTBYTE"32"`（HRCDRHCDIR1T）。
  - 页面完整说明了 `ncr` 和 `vax`：符号与 `EBCDIC` 相同，但正的 `COMP-3` 项为 `x"B"`（`ncr`），无符号的为 `x"C"`（`vax`）。
  - 对 `acu`、`mbp` 和 `realia`，页面没有给出字符，但其措辞与 ACUCOBOL-GT 的选项 `-Dca`、`-Dcb` 和 `-Dcr` 相同，而 ACUCOBOL-GT 的 Reference Manual（8.1.3，5-69 和 5-70）给出了它们：正数为数字本身，负数为 `}` 及 `J` 至 `R`（`acu`）、数字加 `x"40"` 即 `@` 及 `A` 至 `I`（`mbp`），或数字加 `x"20"` 即空格及 `!` 至 `)`（`realia`）；`acu` 下正的 `COMP-3` 项为 `x"F"`。这里采用这些。
  - 页面还说运行时系统能读其他约定的符号，但 `mbp` 除外：除 `ASCII` 和 `mbp` 外，也读 `ASCII` 的符号；除 `ncr` 外，`x"B"` 是负的 `COMP-3` 符号，与页面对 `ASCII` 的说明一致。
  - Java 拒绝 `ASCII` 以外的所有符号约定。
- Micro Focus 的 `CHARSET"EBCDIC"`（HRCDRHCDIR1T；Server Express 2.0 的 Programmer's Guide to Writing Programs 第 8.11 节，prnals）：数据和字面量是 EBCDIC，与“用大型机编译器在 EBCDIC 环境中编译时完全相同”，只在离开程序的地方转换为 ASCII。
  - 它立即设定 `DEFAULTBYTE"0"`，所以没有 `VALUE` 的数据是低值；并在最后设定 `SIGN"EBCDIC"` 和 `NATIVE"EBCDIC"`，之后的指令不能改变它们。
  - 代码页是默认 `MFCODESET"0437"` 的：EBCDIC CCSID 37 和 PC 代码页 437（Visual COBOL 8.0 的 HHDATHCONF03）。转换表是 IBM CDRA 中这两个代码页的表：包 `002501B5`，文件 `01B50025.S-RC-D` 和 `002501B5.S-RC-D`，变体 `S-RC-D`（往返，CDRA 的默认），取自 IBM 的 `cdctables.zip`（SHA-256 见 [reference](../../../../reference/README.md) 和 [charset.rs](../../../../crates/cobaltite-runtime/src/charset.rs)）。
  - 两张表互为逆表，所以 256 个字节都能转换，并原样转换回来；0x7F 以上的“ASCII”是手册所说的代码页 437（8.11）。
  - 含 ASCII 以外字符的字面量被拒绝，因为手册把源程序当作该代码页，而 UTF-8 源程序中的这些字符对应它的哪些字符，这里无从得知。
  - 字面量、表意常量、`VALUE` 以及运行时生成的内容（如填充用的空格和数的数字）都是 EBCDIC：`"A"` 是 `X"C1"`，`SPACE` 是 `X"40"`，`ZERO` 是 `X"F0"`。十六进制字面量就是它给出的字节。
  - 区位数的数字是 `X"F0"` 至 `X"F9"`，符号像大型机一样在数字里：正数为 `X"C0"` 至 `X"C9"`，负数为 `X"D0"` 至 `X"D9"`（HRLHLHCLANU933）；分离的符号是 `X"4E"` 或 `X"60"`。此时不读带 `SIGN"ASCII"` 符号的数字，因为 `SIGN` 只对 ASCII 数据这样说。
  - 字符按字节比较，即 EBCDIC 的顺序：小写字母、大写字母，然后是数字（8.11.3）。`ALPHABET … IS NATIVE` 就是这个顺序；此时 `STANDARD-1`、`STANDARD-2` 和 `ASCII` 被拒绝。
  - `DISPLAY` 和带字面量的 `STOP` 把显示的内容转换为 ASCII，`ACCEPT` 把得到的内容转换为 EBCDIC，对数也是如此。项中的程序名在 `CALL`、`CANCEL` 和 `SET … TO ENTRY` 时转换；字面量就是名字本身。
  - 输入描述给程序的内容和所有数据一样是 EBCDIC，`run` 和编译后的程序相同：
    - `parm`、`parameters` 以及不存在的程序通过 `calls` 设置的内容：文本会转换，放进组项和编辑项时也一样，`rest = "spaces"` 是 `X"40"`；
    - 数按 `MOVE` 的方式放入：区位数字是 `X"F0"` 到 `X"F9"`，符号用 IBM 的方式，压缩数和二进制数保持原样；`{ hex = … }` 给出字节本身；
    - 含 ASCII 以外字符的文本在第一个程序开始之前就被拒绝，和字面量一样。
  - 行顺序文件、用 `ADVANCING` 写的文件和打印机的记录在磁盘上是 ASCII：`READ` 之后转换，`WRITE`、`REWRITE` 和报表的行在写之前转换（8.11.1）。所以末尾空格的省略、制表符变为空格、控制字符前加 NUL 都和 ASCII 记录一样：`X"05"` 写成 NUL 和制表符。`FILE STATUS` 和所有数据一样是 EBCDIC；文件名不论是字面量还是在项中，都转换为 ASCII。
  - “Both the called and the calling programs must be compiled with the same setting for the CHARSET directive”（8.11.1）。所以一次运行只有一种字符集，`run` 和编译后的程序拒绝两种都有的程序。
  - DISPLAY 格式的表（HRLHLHACHA01）中，`X"C0"` 和 `X"D0"` 在 Net Express 3.1、Visual COBOL 8.0 和 11.0、Enterprise Developer 11.0 的手册里是 `(` 和 `)`，在 Object COBOL 4.1 和 Server Express 2.0 的手册（lracha）里是 `{` 和 `}`。我们采用 `{` 和 `}`：符号表（HRLHLHCLANU933）对这两个字节给出的是它们，CDRA 也是如此，而 `(` 和 `)` 在 CCSID 37 中是 `X"4D"` 和 `X"5D"`。
  - 索引文件：8.11.3 把 “writing data to indexed files” 列为 EBCDIC 顺序会影响的地方，而 `NATIVE` 页面（Visual COBOL 11.0 的 HRCDRHCDIR4I）说 “索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています”（索引文件的键总是按 ASCII 顺序排列）。我们的理解是：`NATIVE` 页面说的是 ASCII 数据加 `NATIVE"EBCDIC"`，8.11.3 说的是 EBCDIC 数据；两种情况下键都按其存储的字节排序，而在 `CHARSET"EBCDIC"` 下这些字节是 EBCDIC。其他文件的记录保持原样，即 EBCDIC：“data accessible to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe”（8.11.1）。
  - `SORT` 和 `MERGE` 按字节即 EBCDIC 的顺序排列字符，按值排列数；它们填充记录用的是 EBCDIC 空格。
  - 编辑项按 ASCII 的方式生成后再转换：符号、小数点、空格、货币符号、星号和插入的字符都是 EBCDIC，从编辑项 `MOVE` 时也按此读取。
  - 内部函数处理相同的 ASCII 字符并给出 EBCDIC 字符，例如 `UPPER-CASE`、`NUMVAL` 和 `CURRENT-DATE`；`ORD`、`CHAR`、`MAX`、`MIN`、`ORD-MAX` 和 `ORD-MIN` 取字节本身，按 EBCDIC 的顺序（`ORD("A")` 是 194），`HEX-OF` 和 `BIT-OF` 以及 `HEX-TO-CHAR` 和 `BIT-TO-CHAR` 的结果也是如此。`NUMVAL-C` 的货币符号是程序的货币符号，和字面量一样是 EBCDIC。
  - 目前拒绝并给出原因的有：national 项和 DBCS 项（包括 `NATIONAL-OF` 和 `DISPLAY-OF`），程序得到命令行时的 `COMMAND-LINE-LINKAGE`（没有手册说明命令行是否转换，见[证据](../../evidence/micro-focus.md#micro-focus-command-line-linkage-with-charsetebcdic)），Micro Focus 对 `ACCEPT` 和 `DISPLAY` 的扩展（8.11.2 说对 EBCDIC 数据不支持），屏幕，通信模块，`EXEC SQL`，读取输入描述或写到输出的 `EXEC CICS` 命令，`EXEC DLI`，XML 和 JSON，对象和调试。`EXEC CICS` 的其他命令连同 EIB 以 EBCDIC 运行（[CICS](../../execution/cics.md#charsetebcdic)）。Java 拒绝 `CHARSET"EBCDIC"`。
  - 没有 `CHARSET"EBCDIC"` 的 `NATIVE"EBCDIC"` 在 `run`、编译的程序和 Java 中按 EBCDIC 的顺序比较和排序 ASCII 数据（HRCDRHCDIR4I、HRLHLHACHA01）。数据和索引文件的键仍是 ASCII。它之后的 `CHARSET"ASCII"` 立即设定 `NATIVE"ASCII"`。
    - 在这个顺序中没有位置的字节决定结果时，运行停止（`UDI084`）：[指南](../../using/directives.md#使用-nativeebcdic-时字符的顺序)。
    - 尚不支持并在运行之前拒绝的有：`STANDARD-1`、`STANDARD-2` 和 `ASCII` 以外的 `ALPHABET`，带 `THRU` 或编号的 `CLASS`，以及没有 `IN` 的 `SYMBOLIC CHARACTERS`。Java 不对表排序。
  - 设定 `CHARSET"EBCDIC"` 的方言（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` 到 `"VSC24"`、`"COBOL370"` 到 `"COBOL372"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"` 和 `"BS2000"`）设定其页面上的指令，只有其页面上的每个指令都被支持时才接受该方言（HRCDRHCDIR2P），否则以其中第一个不支持的指令为由拒绝：`DIALECT"OSVS"` 是 `NOANS85`，`DIALECT"MVS"` 是 `FLAGAS"S"`。options.rs 中的测试 `micro_focus_dialects_and_what_keeps_them_refused` 固定这些列表。`ACU`、`ANS85` 和 `MF` 被接受，[`"VSC23"`、`"VSC24"`、`"COBOL370"` 至 `"COBOL372"`、`"ENTCOBOL"` 和 `"OS390"`](#可以运行的大型机方言) 从 2.1 起被接受。其余的因以下指令被拒绝（各自的拒绝理由和搜索记录见下文）：

    - 大型机方言的页面上有 `FCDCAT`（`"ENTCOBOL"` 从 2.3 Update 1 起，其余从 3.0 起），这里的列表省略了它：它只通过 Enterprise Server 的目录起作用（GUID-9803B53C），而这里没有该目录。单独给出时它被拒绝。
    - 页面上的两处笔误按相邻版本在同一位置的指令理解：`"ENTCOBOL"`（2.2 Update 2 和 2.3）的 `NONSYMBOL"NATIONAL"` 理解为 `NSYMBOL"NATIONAL"`，`"VSC23"` 和 `"VSC24"`（2.2 Update 2 至 2.3 Update 2）的 `COPYCOMMENT"7"` 理解为 `COPYLISTCOMMENT"7"`。
    - `"VSC21"` 和 `"VSC22"`：还因 `NOANS85`。
    - `"OSVS"` 和 `"DOSVS"`：还因 `NOANS85` 和 `ODOOSVS`。
    - `"MVS"`：还因 `PERFORM-TYPE"MVS"` 以及与 `FLAG"MVS"` 同用的 `FLAGAS"S"`。
    - `"ISO2002"`：因 `NOANS85` 和 `ISO2002`。
    - `"BS2000"` 和 `"BS2000-OFFLOAD"`：因 `NOANS85`、`BS2000`、`ISO2002`、与 `FLAG"BS2000"` 同用的 `FLAGAS"S"` 以及 `SWITCH-TYPE"3"` 或 `"2"`。
    - `"SAA1"` 和 `"SAA2"`：因 `COMS85`、`FLAGCD"W"`、`NESTCALL`、`NOCOBOLDIR` 和 `ODOOSVS`（`"SAA1"` 还因 `NOANS85`）。
    - `NESTCALL`、`NOCOBOLDIR` 和 `SWITCH-TYPE"2"` 被拒绝但没有理由，也未调查，因为它们都只与有拒绝理由的指令（`ODOOSVS`、`BS2000`）一起出现。
- Micro Focus 的 `FDCLEAR`（HRCDRHCDIR35）：`FDCLEAR` 或 `FDCLEAR"1"` 在每次 `WRITE` 之后用 `DEFAULTBYTE` 的字节填满文件的记录区。它对其后的 `SELECT` 子句有效，所以在某个 `SELECT` 之前写 `$SET FDCLEAR`、之后写 `$SET NOFDCLEAR` 时只对该文件有效。`SAME RECORD AREA` 中的文件除外，页面把它们排除在外。键无效或超出顺序文件边界（状态 34）的 `WRITE` 不改变记录区（HRLHLHPDFC0E）。其他失败（例如 48 和 9/007）会清空它，这是我们的理解：没有页面提到这些情况。`FDCLEAR"2"` 还在第一次 `OPEN` 之后清空记录区，它被拒绝，因为页面没有说明那是文件的第一次 `OPEN` 还是运行中的第一次；`FDCLEAR"3"` 也被拒绝，因为页面没有说明哪些文件是打印文件。这里的副本中只有 Visual COBOL 11.0 有带数字的这一页；Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1（cyadir）的 `FDCLEAR` 没有数字，也没有别的页面说明什么是打印文件：`ASSIGN-PRINTER`（HRCDRHCDIR1E）和 `FILETYPE"11"` 的大型机打印文件（HRCDRHCDIR37，Object COBOL 4.1 的 fhexfh）都没有说就是它所指的。
- 严格模式下，Micro Focus 的指令 `COBOL370`、`ENTCOBOL`、`MVS`、`OS390`、`SAA`、`ISO2002`、`BS2000` 和 `XOPEN` 保留保留字表（HRLHLHARES01U005）中 `C370`、`ENT`、`MVS`、`OS390`、`SAA`、`I2`、`BS` 和 `XO` 各列的词，与 `OSVS`、`DOSVS` 和 `VSC2` 保留各自的词一样；不带级别的 `COBOL370` 和 `SAA` 是级别 2（HRCDRHCDIR8L、97）。
  - 无论对应的 `DIALECT` 是否被拒绝，保留字都按其页面设定（HRCDRHCDIRB0 到 BC）：`DIALECT"MF"` 的页面没有 `MVS`、`ISO2002` 和 `BS2000`，所以它们保持原样。
  - `XOPEN` 的级别是 3 和 4（HRCDRHCDIR7E），`XO` 列的级别是 1 和 2，但该列每个词都同时有这两个级别，Net Express 4.0 的该列（lrares）也没有级别，所以级别不影响保留字。`XOPEN` 无论是否在严格模式下，还会立即设置 `RTNCODE-SIZE"4"`（HRCDRHCDIR7E）；3 和 4 以外的级别被拒绝。
  - `MS` 保留 `MS` 列的词。`MS` 的级别是 1 和 2，该列也一样，其中 33 个词只属于级别 2；不带级别的 `MS` 等于 `MS"2"`，`IBM-MS` 和 `PC1` 等于 `MS"1"`（Visual COBOL 8.0 的 HRCDRHCDIR4H，这里只有它有该页面；11.0 的 3L 和 52）。
  - `DG` 没有级别（HRCDRHCDIR2O）。
  - 这两列在 Visual COBOL 和 Enterprise Developer 6.0 到 11.0 中相同；3.0 到 5.0 多出 SQL 类型名和一些屏幕用词；Net Express 3.0 到 4.0、Server Express 2.0 和 Object COBOL 4.1 把 `MS` 的词都标为 `MS2`，也没有 `DG` 列。`DIALECT` 的各页面都有 `NOMS`、`NOIBM-MS`、`NOPC1` 和 `NODG`。
  - 执行程序时 `DG` 被拒绝，因为它为 Data General Interactive COBOL 1.3 所改变的内容（如开关 A 到 Z 和文件的锁）这里没有实现（HRLHLHDDGI01）。
  - 无论是否在严格模式下，`DG` 也不保留任何词：该章在这里的所有版本中都这样说（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHDDGI01，Server Express 4.0 SP2 的 lhddgi01）。保留字表从 Visual COBOL 3.0 起有 `DG` 列，但表的图例（为其他每个代码写明对应的指令）在这里的任何版本中都没有 `DG`（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHARES01U005），Enterprise Developer 2.1 至 2.3、Net Express 3.0 至 5.0、Server Express 2.0 至 4.0 SP2 和 Object COBOL 4.1 的表也没有这一列；因此该列表示的是 Data General Interactive COBOL 的词，而不是该指令的作用，两页并不矛盾。
- `MS`、`MS"2"`、`IBM-MS` 和 `PC1` 设定 `DEFAULTBYTE"0"` 和 `ACCEPTREFRESH`（Visual COBOL 8.0 的 HRCDRHCDIR4H，Object COBOL 4.1 的 cyadir）。它们的其他改变写在语言参考的 Microsoft COBOL 一章（HRLHLHDMSO01，Visual COBOL 和 Enterprise Developer 5.0 到 11.0 中相同，以及 Net Express 5.0 的 lhdmso01），`run` 和 `java` 按以下方式实现：
  - `COMP` 等于 `DISPLAY`。最多四位且没有小数的 `COMP-0` 等于 `PIC S9(4) COMP`，否则等于 `DISPLAY`。五位的从级别 19 起以及没有级别时（`--dialect MF:LEVEL-n`）等于 `DISPLAY`，低于 19 则被拒绝，因为级别 12 的书互相矛盾（见下）。
  - 寄存器 `LIN` 和 `COL` 是 `PIC S9(4) COMP`。位置 `(LIN + 2, COL - 1)` 可以是寄存器、名字或整数，各自可以加上或减去一个整数。
  - 带屏幕短语的 `ACCEPT` 和 `DISPLAY` 把组项当作一个基本项，没有位置时从光标处开始；屏幕节中的项仍从第 1 行第 1 列开始。`ERASE` 从光标处起清除。
  - 不带 `UPDATE` 的 `ACCEPT` 开始时字段里是空格，而不是数据项的值，结束时数据项得到字段中的内容。对数值字段或编辑字段，该章没有说明这时得到什么，所以 `run` 拒绝不带 `UPDATE` 的这种 `ACCEPT`。`LENGTH-CHECK` 隐含 `EMPTY-CHECK`。
  - 有 `ACCEPTREFRESH` 时（HRCDRHCDIR10），在 `ACCEPT` 屏幕节的屏幕之前，`USING` 的每个数据项被移入其字段，只有 `TO` 的字段被设为空格或零。同时有 `FROM` 和 `TO` 的字段被 `run` 拒绝，因为该页没有说明以哪个为准。
  - `MS` 的颜色 0 到 15（8 到 15 在前景加高亮、在背景加闪烁）、`SPECIAL-NAMES` 中的 `PRINTER IS` 和 `SWITCH-n` 原本就已支持。不带字符的 `PROMPT` 与以前一样显示空格。在 `MS` 下，不带 `NAMED` 和 `CHANGED` 的 `EXHIBIT` 就是 `EXHIBIT NAMED`（HRLHLHDMSO01U911）。那里的位置、`ERASE` 和 `UPON` 尚未支持，会被拒绝。
  - `UNLOCK` 释放 `LOCKING IS MANUAL` 的锁（Server Express 4.0 SP2 的 atamso），即运行单位在该文件上持有的所有锁（Visual COBOL 11.0 的 HRLHLHPDFC0A）；没有其他文件打开同一路径时，它只把状态设为 `00`。文件必须已打开，否则运行结束，因为该页没有说更多。`UNLOCK` 的页面是 Micro Focus 本身的，所以没有 `MS` 时也是如此。
  - `MS"2"`（Microsoft COBOL V2）为 `SELECT` 和 `OPEN` 加上 `LOCKING IS EXCLUSIVE`、`MANUAL` 或 `AUTOMATIC`（`NO LOCKING` 等于 `EXCLUSIVE`）；顺序文件只能有 `EXCLUSIVE`，其他值会被报告。`START` 的 `LOCK` 和 `WAIT` 以及 `READ` 的 `WAIT` 在运行时不起作用。只有两个文件（在一个运行中或在两个运行中）打开同一路径时，锁定方式和 `READ` 的 `LOCK` 才起作用：见 [Micro Focus 的记录锁](execution.md#micro-focus-的记录锁)。使用 `EXCLUSIVE` 时，第二个 `OPEN` 为 9/065，`INPUT` 也一样，行顺序文件除外（HRLHLHPDF61F、HRLHLHPDF61FU904）。
  - 没有位置也没有屏幕短语的 `DISPLAY` 和 `ACCEPT` 仍是控制台的。在终端上输出相同。
  - Server Express 4.0 SP2 的“Language Reference – Additional Topics”第 11 章（`atamso.htm`，日文）有 HRLHLHDMSO01 的规则，但有两处不同：
    - 它把不超过 `S9(5)` 的 `COMP-0` 变成 `PIC S9(4) COMP`，它的消息 1213（`emsynt.htm`）也是如此；而同一级别的英文页面（Net Express 5.0 和 Server Express 4.0 SP2 的 lhdmso01）以及 Visual COBOL 3.0 到 11.0 的 HRLHLHDMSO01U906 写的是 `S9(4)`。因此五位的从级别 19（Visual COBOL 3.0）起以及没有级别时等于 `DISPLAY`，低于 19 则被拒绝：级别 12 两种说法都有，级别 13 到 18 以及 12 以下这里没有这样的页面。
    - 另外，在 `LOCKING IS MANUAL` 下，它说 `UNLOCK` 释放所有锁，这已经实现（见上）。
    - 它没有说明不带 `UPDATE` 的数值字段、同时有 `FROM` 和 `TO` 的字段，也没有 `BACK` 和 `FORE`。网上也搜索过这些，找到的有 Visual COBOL 2.3 到 6.0 的 HRLHLHDMSO01U909、2.3 到 4.0 的 HRCDRHCDIR10 和 3.0 到 9.0 的 HRLHLHDMSO01U906 等；结论没有改变（查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-ms-web-search)）。
- Micro Focus 不保留 `COLUMNS`（HRLHLHARES01U005），其报表编写器也只有 `COLUMN NUMBER`（HRLHLHRWRI0S）。级别号之后、后面紧跟整数的单词不被当作名称，所以报表中的 `05 COLUMNS 1 PIC X` 是 ISO 2002 的列子句，由严格模式报告，而不是解析错误；`05 COLUMNS COLUMN 1 PIC X` 和 `05 COLS COLUMN 1 PIC X` 则声明 `COLUMNS` 和 `COLS`。
- Visual COBOL 11.0 把 `MFLEVEL` 和 `MF` 改名为 `LANGLEVEL`，`MFCOMMENT` 改为 `ALTCOMMENT`，`MFSYNC` 改为 `SYNC`，并把 `ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` 的值 `"MF"` 改为 `"ROCKET"`；旧名称仍可使用，作用相同（12.0 的 Cumulative Changes 第 28 页 "What was new in 11.0"）。新名称按旧名称处理。`SIGN"MF"` 即 `SIGN"ASCII"`（HRCDRHCDIR61）。`FP-ROUNDING` 的页面（HRCDRHCDIR8R）没有值 `"MF"`，`COPYSEARCH` 不支持，所以无论用哪个名称都仍被拒绝。
- Micro Focus 的 `CHECKDIV"ACOS"`（HRCDRHCDIR1U；只有 Visual COBOL 11.0 的页面提到它，Server Express 2.0 和 ReUZE 6.0 的页面没有，网上也没有找到更多内容）：在没有 `ON SIZE ERROR` 的 `DIVIDE` 中，除数为零时商和余数都取被除数的值；没有 `GIVING` 的 `DIVIDE ... INTO` 保持其目标（即被除数）不变（规则 `run.division-by-zero = "dividend"`）。有 `ON SIZE ERROR` 时照常是尺寸错误。其他语句（如 `COMPUTE` 或条件）中没有 `ON SIZE ERROR`、除数又不是非零字面量的除法被拒绝，因为页面只说了商和余数。
- 12.0 新增的 `CHECKDIV"ILZERO"` 被拒绝：12.0 的 `CHECKDIV` 页面（Z6vC1BSsRIsd7rmAXRBZ4A）和其发行说明都只说它用于“编译为 JVM COBOL 代码时”（没有 `ON SIZE ERROR` 时除以零的结果为 0）。8.0 和 11.0 的 `CHECKDIV`（HRCDRHCDIR1U）和 `TRUNC`（HRCDRHCDIR73）页面既没有它，也没有 `TRUNC"ACU"`。
- `TRUNC"ACU"` 只出现在 `DIALECT"ACU"` 和 `ACU` 设定的指令中（8.0 的 GUID-338E190E、11.0 的 GUID-04C1CFF2），以及 12.0 的说明中：从 12.0 起，`MOVE` 到 `COMP-5` 项时按十进制截断（累积变更第 23 页）。
  - 它设定 `run.comp-5-moves = "picture"`：`MOVE`（也包括 `MOVE CORRESPONDING`、函数的 `MOVE`、`READ` 和 `RETURN` 的 `INTO`、`WRITE`、`REWRITE` 和 `RELEASE` 的 `FROM`，以及 `CHAIN USING`）把数截断到 `COMP-5` 项图形的位数，在 Java 中也一样；算术运算不截断。组项按字节传送。
  - 对于 `COMP`、`BINARY` 和 `COMP-4`，Micro Focus 没有页面说明它做什么。不带截断选项的 ACUCOBOL-GT 采用“full ANSI COBOL rules”，每个数据项只容纳到其图形为止的数（extend 9.2.5、10.0.1 和 10.5.1 的 Truncation Options，BKUSUSCOMPUS2.2.10.1；Visual COBOL 3.0 和 6.0 的 GUID-FEFEB219 列出了这些选项，但没有默认值），所以它设定 `run.binary = "picture"`，与 `TRUNC"ANSI"` 相同。
  - 这两条规则都标为 open：前者在 12.0 之前并非如此，而 12.0 与 11.0 的级别相同；后者只是取自 ACUCOBOL-GT。
  - `MOVE` 到这样的数据项、同时又到同一记录中的其他数据项时会被拒绝，因为该项在其他项之后才得到它的数。
- `DIALECT"ACU"` 设定的指令中（GUID-04C1CFF2）：`COMP1"BINARY"` 使 `COMP-1` 项成为 `S9(4) COMP`，与其图形无关，即“ACUCOBOL-GT 和 RM/COBOL 的行为”（GUID-45C29E5B；规则 `storage.comp-1 = "s9(4)-comp"`）；`COMP-1` 组中带有 `PICTURE` 的数据项也是如此，两个字节并带符号，这决定其记录的布局（[要检查什么](../../using/directives.md#使用-dialectacu-时的-comp-1-组)；测试 `comp_1_group_with_dialect_acu_guid_45c29e5b`）；`COMP6"1"`、`"2"` 和 `"3"` 只改变 `COMP-6` 项（HRCDRHCDIR21），给出其格式；有 `DISPLAY"CRT"` 时，不带 `UPON` 的 `DISPLAY` 如同带 `UPON CRT`（GUID-4A9B6F3D），直到 `DISPLAY"CONSOLE"`。其页面允许 `$SET DISPLAY` 出现在任何位置：在程序之内它对其后的语句有效。有 `IDENTIFIERLEN"n"` 时，名称只有前 30 或 31 个字符（在 UTF-8 的源程序中为字节）、或前 62 或 128 个字节有效（GUID-E0DE015B；默认为 128）：更长的字会被截断并给出警告，`PROGRAM-ID`、`EXTERNAL`、`ASSIGN` 以及 XML 和 JSON 的标签也是如此（[要检查什么](../../using/directives.md#比-identifierlen-长的名称)）。字面量的内容不截断。如果 `CALL` 或 `CANCEL` 使用了被截断的程序的完整名称，会被拒绝（`UDI080`）；最后一个有效字节落在字符中间的字也会被拒绝。2.1 之前的版本没有该指令：在那里超过 128 字节的名称被拒绝。
- 名称的最大长度由规则 `names.length`（按字符计）给出，在解析之后检查，因为解析器接受任意长度的字：IBM 为 30（“The maximum size of a COBOL user-defined word is 30 bytes”，6.4）、Fujitsu（B1WD-3304-05ENZ0）和 1985 年标准（IV-5）为 30；Hitachi 为 31（拡張仕様編第 24 章，3021-3-605-60）；GnuCOBOL 为 63，用 cobc 3.2 实测，`-std=ibm`、`mf`、`acu`、`rm`、`gcos`、`mvs`、`bs2000` 和 `realia` 也是如此，`-std=cobol85` 则为 30。更长的名称是程序的错误。对于 Micro Focus，改用 `IDENTIFIERLEN`。
- 有 Micro Focus 的 `ACU-UNDERSCORE` 时（`DIALECT"ACU"` 和 `ACU` 会设定它），COBOL 字中的下划线就是连字符（GUID-EBF6F038），所以 `WS_A` 就是 `WS-A`，保留字也是如此，例如 `WORKING_STORAGE`。其页面说的是 COBOL 字，所以字面量以及 `EXEC` 与 `END-EXEC` 之间的内容保持原样，`COPY` 中的名称也一样，因为它们先被处理。它从设定之处起有效，直到 `NOACU-UNDERSCORE`。
- 有 Micro Focus 的 `ACUCOMMENT` 时（`DIALECT"ACU"` 和 `ACU` 也会设定它），指示区中有 `|` 的行是注释行，自由格式中则是第一列有 `|` 的行；`$SET` 可以在任何位置打开或关闭它。其页面（GUID-200F1867，网上有 Visual COBOL 2.3 至 7.0 的版本；这里只有 Enterprise Developer 5.0 至 11.0 和 Visual COBOL 5.0 至 11.0 的目录中有它）说的是“lines of code starting with a pipe”，没有说哪一列。ACUCOBOL-GT 只在终端格式中有 `|`，它在字面量之外的任何位置开始标识区，即直到行尾的注释（8.1.3 版 Reference Manual 的 2.2.2），而 Micro Focus 的终端格式没有它（GUID-E09B1605）。这里取指示区，因为其他注释行也在那里标记；其他位置的 `|` 不被接受，编译会失败。
- `REMAINDER"1"`（默认）按“ANSI 85 的算法”计算余数，`REMAINDER"2"` 则用带符号、位数足够的辅助商，与 IBM 的编译器相同（HRCDRHCDIR96）。按 `DIVIDE` 的规则，这个商就是 identifier-3（HRLHLHPDF80E）；ANSI X3.23-1985 规定，它是编辑项或带 `ROUNDED` 时，用与 identifier-3 位数、小数点位置和有无符号相同的字段，截断而不舍入（VI-81）。
  - 因此用 `"1"` 时，`Q PIC 9` 的 `DIVIDE -7 BY 2 GIVING Q REMAINDER R` 得到 `Q` 3、`R` -13，`DIVIDE 100 BY 3` 得到 3 和 91；用 `"2"` 时为 -1 和 1。
  - 商的图形中有 `P` 时，`"1"` 取该项能保存的内容：`Q PIC 9(3)PP` 的 `DIVIDE 1234 BY 7` 得到 534，即按 100 计算（HRLHLHPDF80E），与 `ARITHMETIC` 无关，它只涉及表达式的中间结果（HRLHLPDF603S005）。用 `"2"` 时没有页面说明：运行前拒绝（`UAR025`），在 `unguaranteed` 下为 534 并给出警告（[用户指南](../../using/other-results.md#商中有-p-时的余数)）。
  - 这就是规则 `run.remainder`（`"stored-quotient"`、`"whole-quotient"`、`REMAINDER"2"` 的 `"signed-quotient"`：完整的商，带 `P` 时为 `UAR025`，或 IBM 的 `"intermediate-field"`：完整的商，带 `P` 并有 `ROUNDED` 或编辑时为 `UAR026`），`ISO1985` 取 `"stored-quotient"`。
  - `COMP-5`、`COMP-X` 或不带 `TRUNC` 的 `COMP` 中的商可以比其图形位数多，用 `"1"` 且不带 `ROUNDED` 时这样的 `DIVIDE` 会被拒绝。
  - cobc 3.2 在 `-std=default`、`ibm`、`mf` 和 `cobol85` 下都用整个商（-7 / 2 存入 `PIC 9` 时 `R` 为 -1），与以前相同；IBM 的手册说“identifier-3, the quotient”（Enterprise COBOL 6.4 Language Reference 第 338 页 DIVIDE），由此确定最后一位的位置：`Q PIC 9(3)PP` 时为 534。`Q` 没有的符号或高位数字是否计入，在那里是 open 的；这里计入，因为 HRCDRHCDIR96 对 IBM 的编译器这样说明：-7 / 2 存入 `PIC 9(3)` 得到 3，余数为 -1。有 `P` 并带 `ROUNDED`，或 `Q` 是数字编辑项时，商在中间字段中，该页没有说明其小数点位置：运行前拒绝（`UAR026`），在 `unguaranteed` 下为 534 并给出警告。
- 在默认的 `NOIBMCOMP` 下，Micro Focus 的 `SYNCHRONIZED` 只起说明作用：“When NOIBMCOMP is specified, the SYNCHRONIZED clause is treated as documentary only”（HRLHLHPDF40N；Object COBOL 4.1、Net Express 3.0 和 Server Express 2.0 的 lrpdf4，以及 Server Express 4.0 SP2 和 Net Express 5.0 的 lhpdf40n 也这样说），在字节存储模式下它没有效果（Server Express 4.0 SP2 的 lhclan）。因此没有项会得到松弛字节。
  - Visual COBOL 和 Enterprise Developer 3.0 与 4.0 的日文版 HRLHLHPDF40N 说的正相反，日文版 HRLHLHCLANU936 则说该子句“启用”字存储模式，而英文是“if word-storage mode is enabled”才对齐：两处都是误译。
  - `IBMCOMP` 打开字存储模式：`COMP` 和 `COMP-5` 项按位数占 2、4、8 或 16 字节（lhclan 的表 5，HRLHLHCLANU935），`COMP-X` 项不变（HRLHLHCLANU943），带 `SYNC` 的项从记录开头算起放在与其大小相同的边界上（“S9(5) ... would be aligned to the next nearest 4-byte boundary”，HRLHLHCLANU936）；含这种项的表，其每次出现会被填充，如 HRLHLHCLANU938 的图所示：16 字节的出现从 2 和 18 开始，记录共 50 字节。
  - `IBMCOMP` 把 `BINARY (n)`、`COMP (n)`、`COMP-4 (n)` 和 `COMP-5 (n)` 的字节数提高到下一个字，即 2、4、8 或 16（HRLHLHPDF40Q、sjz1742952238557），`SYNC` 按 2、4 或 8 字节的字对齐。没有页面说明超过 8 字节的项（包括 19 位及以上的 `COMP` 和 `COMP-5`）放在什么边界上，所以被拒绝（[UDT051](../../unspecified-behaviour.md#已登记的点)，测试 `ibmcomp_sync_of_16_bytes_is_the_point_udt051_hrlhlhclanu935`）。使用 `NOIBMCOMP` 时仍是 n 个字节（测试 `micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q` 和 `ibmcomp_raises_given_bytes_hrlhlhpdf40q`）。
  - 在 `IBMCOMP` 下，带 `SYNC` 的 `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2` 和 `OBJECT REFERENCE` 项不确定，没有偏移：指针之前“padding bytes can be generated”（HRLHLHCLANU944、945、GUID-1DBCBAE5），但没有页面说有几个，其他几种则什么也没说。
  - `ALIGN"n"` 只把 01 级和 77 级项放在内存的边界上（HRCDRHCDIR14），所以不改变记录中的偏移。
  - `MFSYNC`（Visual COBOL 11.0 起名为 `SYNC`）把带 `SYNC` 的 2、4、8 字节 `COMP`、`COMP-X` 和 `COMP-5` 项放在与其大小相同的边界上，最多到它的值：2、4（不带值时也是 4）或 8（HRCDRHCDIR83，只有 Visual COBOL 11.0 有这一页；默认为 `NOMFSYNC`）。它没有提到其他大小，所以带 `SYNC` 而大小不同的项会被拒绝，例如 3 个字节的 `PIC 9(6) COMP`；1 个字节的项位置不变。`IBMCOMP` 也按大小对齐 `COMP` 和 `COMP-5`，与它一致的只有 `MFSYNC"8"`；`"2"` 和 `"4"` 与它同时使用时被拒绝。
  - `DIALECT"ACU"` 设定的 `ACUSYNC`“使 SYNC 与 ACU 程序一致”：组按其中对齐要求最严的带 `SYNC` 项对齐，并填充到其倍数，因此含 `DOUBLE SYNC` 项的组总在 8 字节边界上（Visual COBOL 11.0 的 GUID-363C40C7，它唯一的一页）。边界是 ACUCOBOL-GT 的边界：1 和 2 字节的二进制项位于 2 的倍数，3 和 4 字节的位于 4 的倍数，5 至 8 字节的位于 8 的倍数；其他项不移动（BKRFRFDATAS046）。使用 `NOIBMCOMP` 时也有效，因为指令 `ACU` 设定 `ACUSYNC` 而保留 `NOIBMCOMP`（GUID-338E190E）。点 `UDI081` 拒绝超过 8 字节的项、边界大于 `MFSYNC` 的值的项，同时含有 `OCCURS DEPENDING ON` 和这种项的组，以及所重定义的项不在其边界上的这种项（[指南](../../using/directives.md#使用-acusync-时的-sync)）。
  - `crates/cobaltite-semantics/tests/model.rs` 中的测试 `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_hrcdrhcdir83` 和 `micro_focus_acusync_guid_363c40c7`、`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83` 给出每种用法带 `SYNC` 时的偏移和长度，`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `synchronized_items` 运行它们。
- Micro Focus 的地址在 `NOP64` 时为 4 字节，与其 32 位环境相同；在 `P64` 时为 8 字节，有 `platform = "unix"` 时它是默认值：`POINTER`、`PROCEDURE-POINTER`（“at least 4 bytes”，HRLHLHCLANU945）以及作为过程指针的 `PROGRAM-POINTER`（HRLHLHPDF40Q）。
  - `OBJECT REFERENCE` 总是 4 字节（Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF40Q，Server Express 4.0 SP2 和 Net Express 5.0 的 lhpdf40q），`INDEX` 为 4，只有 `AMODE"64"` 时为 8（HRLHLHPDF40Q），而 `AMODE"64"` 被拒绝。
  - `P64` 保留给 COBOL 系统，为 64 位环境设定（HRCDRHCDIR92），它使 `POINTER` 为 8 字节，`PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 也是（“with a mainframe dialect or the P64 directive, 8 bytes”，Visual COBOL 和 Enterprise Developer 8.0 至 11.0 的 HRLHLHCLANU945）。`NOP64` 恢复 4 字节和 `RTNCODE-SIZE"4"`。
  - 在 64 位 UNIX 上默认的是 `P64`；没有其他设置时，Visual COBOL 和 Enterprise Developer 就是 64 位模式。32 位模式下默认的是 `NOP64`（[证据](../../../evidence/micro-focus.md#mf-p64-default)）。
    - [规则文件](../../using/copybooks.md#设置平台)中有 `platform = "unix"` 时，从级别 16 起以及没有级别时，`P64` 位于所有给出的指令之前；`NOP64`、`RTNCODE-SIZE` 和 `XOPEN` 优先于它。
    - 有 `platform = "windows"` 时，以及级别 15 及以下，默认的是 `NOP64`。
    - 没有 `platform` 时，只在地址的大小会显现的地方拒绝程序（[指南](../../using/directives.md#指针和-return-code-的大小)）。
  - `P64` 还立即设定 `RTNCODE-SIZE"8"`（HRCDRHCDIR92），即 8 字节的 `RETURN-CODE`。在 Windows 上是否如此取决于版本，所以带 `P64` 的程序这样运行：
    - 级别 16 至 19（`MF:LEVEL-16` 至 `MF:LEVEL-19`）：任何平台。Enterprise Developer 2.1 至 4.0 和 Visual COBOL 3.0、4.0 的页面（HRCDRHCDIR92、HRCDRHCDIR5S）没有提平台。
    - 从级别 20（`MF:LEVEL-20`）起以及只有 `MF` 时：规则写明 `platform = "unix"` 时运行，因为 Visual COBOL 和 Enterprise Developer 5.0 至 11.0 的 HRCDRHCDIR5S 说“只在 UNIX 上”。在 Windows 上该页面与 HRCDRHCDIR92 说法不一，没有 `platform` 时也不知道哪个成立：这样的程序有布局但不运行，消息会指出 `P64`、这两个页面以及如何设置 `platform`。
    - 级别 15 及以下：不运行，见下面的 `RTNCODE-SIZE"8"`。
    - `P64` 之后的 `RTNCODE-SIZE` 给出大小，程序就能运行。
    - `P64` 设定的其他指令中，`FCD3` 本来就是默认值；Server Express 2.0 至 5.1 和 Enterprise Developer 2.1 至 4.0 中它设定的 `INTLEVEL"5"` 在级别 11 到 17 按下述方式起作用。
    - 在级别 11 到 17，`INTLEVEL"4"` 或更高的值使 `COMP`、`COMP-5` 和 `COMP-X` 最多有 38 位数字或 16 个字符，默认的 `"2"` 则为 18 位或 8 个字符（HRCDRHCDIR3T、HRLHLHCLANU943；测试 `micro_focus_intlevel_hrcdrhcdir3t_hrlhlhclanu943`）。
      - `"5"` 等同于 `"4"`：Server Express 4.0 SP2 至 5.1 的 cyadir 要求新语法使用 `INTLEVEL"4"` “以上”，而其 `ARITHMETIC"TRUNC20"` 需要 `"2"`，因此不能使用超过 18 位的数据项。
      - 其页面不允许它出现在 `$SET` 中（“$SET: No”），也没有说明编译器那时怎么做。4 或更高的值会改变数字的最大位数，因此被拒绝，请用 `--directives` 给出；更低的值和 `NOINTLEVEL` 被接受，并给出警告 `PRT003`；在 `P64` 或外部给出的更高值之后，它们使最多 38 位又变为 18 位，更长的二进制项在其所在处被拒绝（测试 `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` 和 `intlevel_in_set_hrcdrhcdir3t`）。
      - 从级别 18 起任何值都被忽略，最多总是 38 位。到 2.3 Update 2 为止，页面仍不允许它出现在 `$SET` 中，因此那里的任何值都被接受，并给出警告 `PRT003`（测试 `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` 和 `intlevel_in_set_hrcdrhcdir3t`）。
    - 测试：`crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives`，以及下面 `RTNCODE-SIZE"8"` 的测试。
  - `COBOL370` 使 `PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 为 8 字节（“controls whether 4 or 8 bytes are allocated”，HRLHLHPDF40Q；Server Express 4.0 SP2 和 Net Express 5.0 的 lhclan，Enterprise Developer 2.1 的 HRLHLHCLANU945），`NOCOBOL370` 恢复原样。
  - 8.0 至 11.0 的 HRLHLHCLANU945 没有说它的“mainframe dialect”指哪些，而 2.1 至 7.0 写的是“the COBOL370 directive”。这里把它理解为 COBOL/370 及以后的 IBM 方言，因为 Micro Focus 对 COBOL/370 和 VS COBOL II 只区分过程指针的长度，前者为 8 字节（HRLHLHNOTN）。因此设定 `NOCOBOL370` 的 `DIALECT"ENTCOBOL"`、`"MVS"` 和 `"OS390"` 从 8.0（级别 22）起为 8 字节，之前为 4 字节；`"COBOL370"` 至 `"COBOL372"` 因其设定的 `COBOL370` 为 8 字节；`"OSVS"`、`"DOSVS"` 和 `"VSC21"` 至 `"VSC24"` 保持 4 字节。西门子大型机的 `"BS2000"` 尚未确定。`"OSVS"`、`"DOSVS"`、`"VSC21"`、`"VSC22"`、`"MVS"` 和 `"BS2000"` 因其设定的其他指令而被拒绝。
  - 这里没有手册说明 `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 和 `SEMAPHORE-POINTER` 的大小（`THREAD-POINTER` 与地址一样长，注 ⁶）（查过：Object COBOL 4.1、Server Express 2.0 和 4.0 SP2、Net Express 3.0 和 5.0、Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的语言参考；在网上用这些名称加“Micro Focus”和“bytes”、以及“P64”加“pointer”搜索过；网上较新的 HRLHLHCLANU945 说指针和过程指针在 32 位下为 4 字节、64 位下为 8 字节，对上述几种则什么也没说），所以含有这种项的程序不执行，`check` 报告 `uncertain`。
  - `crates/cobaltite-semantics/tests/model.rs` 中的测试 `micro_focus_64_bits` 和 `micro_focus_cobol370_procedure_pointers`，以及 `crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives` 固定了这些结论。
- 有 Micro Focus 的 `COMP2"DECIMAL"` 时（`DIALECT"ACU"` 和 `DIALECT"RM"` 会设定它），`COMP-2` 项每个字节存一位数字，即 ACUCOBOL-GT 的行为，带符号的项在数字之后还有一个符号字节（GUID-01D331BD，Visual COBOL 8.0；规则 `storage.comp-2 = "decimal"`）；有默认的 `COMP2"FLOAT"` 时它是 8 字节的浮点项。
  - 该页面没有说符号是哪个字节。在 ACUCOBOL-GT 中，负数为 x'0D'，正数在其默认的 `-Dca` 下为 x'0B'，在 `-Dcb`、`-Dci`、`-Dcm`、`-Dcn` 和 `-Dcr` 下为 x'0C'（8.1.3 版 Reference Manual 的 5-70；默认值见 Visual COBOL 8.0 的 GUID-B64330E4）。
  - 这些选项就是 Micro Focus 的 `SIGN` 的值：其页面（HRCDRHCDIR61）对 `acu`、`mbp`、`ncr`、`realia` 和 `vax` 的说明与 GUID-B64330E4 对这些选项的说明相同，并且在 `mbp` 处说 MBP COBOL 没有 COMP-2，所以 `SIGN` 对这些项有效。因此在 `DIALECT"ACU"` 设定的 `SIGN"ACU"` 下为 x'0B'，在其他值下为 x'0C'；在 `SIGN"VAX"` 下这些项会被拒绝，因为那张表没有 `-Dcv`。读取时只有 x'0D' 是负数。
  - 由于 ACUCOBOL-GT 只对二进制项按 `SYNC` 对齐（5.7.1.11），这些项按单字节对齐。
- 有 Micro Focus 的 `LOCALSOURCEFORMAT` 时（`ACU` 和 `DIALECT"ACU"` 会设定它，GUID-338E190E），在副本中设定的 `SOURCEFORMAT` 随副本结束，复制它的源程序的格式重新生效（GUID-7E443122，Visual COBOL 8.0，日文版；最初下载手册时漏掉了这一页）。其默认值是 `NOLOCALSOURCEFORMAT`，所以没有它时，副本中设定的格式在副本之后仍然有效。`$SET` 可以在任何位置打开或关闭它。其他方言保持标准的规则，即格式随副本结束。
- Micro Focus 的 `ACU` 由 `DIALECT"ACU"` 和 `ACUOPT` 设定，它设定 `ACUSYNC`、`ACUCOMMENT`、`ACU-UNDERSCORE`、`LOCALSOURCEFORMAT`、`MFSYNC"8"`、`ALIGN"8 OPT"`、`COMP-5"1"`、`COMP-6"3"`、`DISPLAY"CRT"`、`IDENTIFIERLEN"62"`、`NOMFCOMMENT`、`NORESEQ`、`SIGN"ACU"` 和 `TRUNC"ACU"`（Visual COBOL 8.0 的 GUID-338E190E），并允许其章节中的 ACUCOBOL-GT 扩展（GUID-E09B1605）。其中：
  - 数组中项的 `LENGTH OF` 不需要下标，不带自身下标的数组的 `LENGTH OF` 是整个数组，20 个 12 字节的元素为 240，过程部和 78 层常量中都是如此。
  - `H"..."` 与 `X"..."` 相同。
  - `B#`、`O#`、`X#` 和 `H#` 以二进制、八进制或十六进制写数，最大 4294967295，因为它成为“无符号 long 整数”，“大多数情况下”为 32 位（更大的被拒绝），`DISPLAY` 以十进制数字显示它。
  - 有它时过程部的浮点字面量被拒绝，因为它把它们保存为 `USAGE DOUBLE`（ACUCOBOL-GT 8.1.3 手册 2.1.2.1，第 2-5 页也如此），其值可能与十进制值不同，例如 `0.3E0`。
  - `ACCEPT FROM CENTURY-DATE`、`ACCEPT FROM ENVIRONMENT`、`SET ENVIRONMENT` 及该章的其他扩展被拒绝。
  - `ACU` 之后的 `NOACU` 被拒绝，因为其页面没有说明它恢复哪些指令。
- 用 `FP-ROUNDING"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"` 或 `"VSC2"` 时，算术语句只要有一个发送项是浮点数，所有接收项都舍入；除 `"OSVS"` 外，接收项是浮点数时也是如此（HRCDRHCDIR8R）。默认的 `NOFP-ROUNDING` 和 `FP-ROUNDING"ISO2002"` 只在有 `ROUNDED` 时舍入。Micro Focus 下用 `COMP-1` 和 `COMP-2` 数据项计算默认会被拒绝（点 `UAR001`），但表达式只有一个这种项的 `COMPUTE`，以及按[页面的任何解读都存入同样结果](../../unspecified-behaviour.md)的接收项除外。这样的发送项同样使接收项舍入，浮点接收项则总是舍入（HRLHLHDPF60R）。除 `"OSVS"` 外，这样的接收项也使定点接收项舍入：`F COMP-1` 时 `COMPUTE N F = 7.7 + 1` 用 `"VSC2"` 使 `N` 为 9，用 `"OSVS"` 或不指定该选项为 8，即页面的另一个例子。对于浮点文字，用这些值时 `COMPUTE N = +7.6E0` 使 `N PIC 999` 为 8，与该页的例子相同，不用时为 7。`ON SIZE ERROR` 的语句中的文字不算。该页没有说明这时 `DIVIDE` 的余数是否舍入，所以带这种文字的 `REMAINDER` 会被拒绝。
  - `"COBOL370"` 从 5.0 起接受，它以前的名称 `"COB370"` 从级别 11 到 4.0 接受；`"ISO2002"` 从 2.2 Update 2 起接受；`"ENTCOBOL"`、`"MVS"` 和 `"OS390"` 从级别 12 起接受。在其他版本中会被拒绝（[处理办法](../../using/directives.md#较晚版本才有的值)；测试 `fp_rounding_by_release_hrcdrhcdir8r`）。
- 使用 `DE-EDIT"1"` 时，数字编辑项传送到数字项或另一个数字编辑项，会按原样取其中的数字，作为无符号整数：`PIC 909V99` 中的 `30456` 是 30456，而用默认的 `"2"` 时是 34.56（HRCDRHCDIR2K）。页面只对内容全是数字的情形作了说明。`SCREEN SECTION` 的 `FROM` 和 `USING` 也是这样（HRLHLHPDF50C）；把屏幕上的编辑项用 `ACCEPT` 送入数字项会被拒绝（HRLHLHPDF501，`UDI033`），因为不知道将键入什么。
  - 其他内容（如前面的空格）使程序在该 `MOVE` 处停止；总含有其他字符的 PICTURE（如 `ZZ9.99`）在运行前被拒绝（点 `UDI033`，没有级别接受它）。超过 38 个字符的数据项，以及 `GOBACK`、`EXIT PROGRAM` 或 `STOP RUN` 的 `GIVING` 或 `RETURNING` 之后的编辑项也一样。
  - 非数字的接收项得到原样的字符，不论内容是什么。
  - 测试：`directive_cases`（`apps/cobaltite-cli/tests/directive_cases.rs`）、`de_edit_1_with_other_characters_udi033_hrcdrhcdir2k`（`crates/cobaltite-interp/tests/micro_focus_defaults.rs`）。
- `ODOOSVS` 被拒绝，设定它的方言（`OSVS`、`DOSVS`）也一样。它使含可变长度表的组的长度、以及这种表之后各项的位置，在 `OCCURS DEPENDING ON` 的对象被改变时求出，而不是在使用时（Visual COBOL 11.0 的 HRCDRHCDIR8Z；Object COBOL 4.1 和 Server Express 2.0 的 cyadir）。这些手册，以及 Net Express 3.0 到 4.0、Server Express 2.0 和 Object COBOL 4.1 的 lrpdf4，还有 Enterprise COBOL 6.4 的 Migration Guide（它说 OS/VS COBOL 总是取对象的当前值，第 76 页），都没有说明哪些改变算数（`MOVE` 到组、通过 `REDEFINES`、`READ` 或被调用的程序所做的改变），也没有说明第一次改变之前长度是多少。这里的 Enterprise Developer 3.0 到 11.0 和 Visual COBOL 3.0 到 10.0 只在 `OCCURS` 的页面（HRLHLHPDF40F）中有一行，以及 `DIALECT` 的列表。
- IBM 的方言设定的 `RTNCODE-SIZE"2"` 使 `RETURN-CODE` 为 `PIC S9(4) COMP`，`"4"`（`NOP64` 时的默认值）使它为 `PIC S9(9) COMP`（HRCDRHCDIR5S）；`"8"` 使它为 8 字节的 `PIC S9(18) COMP`（Enterprise Developer 2.1 至 11.0 和 Visual COBOL 3.0 至 11.0 的同一页面），解释器、编译后的程序和 Java 都执行它，Java 中为 `long`。用 `RTNCODE-SIZE"2"` 和 `TRUNC` 时它容纳 4 位数字，不用 `TRUNC` 时容纳 2 个字节所能容纳的值。没有 `RETURNING` 的程序把它留在系统区中的值交给调用它的程序，所以两个 `RETURN-CODE` 大小不同的程序之间的 `CALL` 会被拒绝，因为这时有些字节没有定义或者丢失。
  - 没有 `P64` 时系统区与地址一样为 4 字节（HRLHLHPDF804）：8 字节的 `RETURN-CODE` 经由它作为向 4 字节 `COMP-5` 的 `MOVE` 返回，所以高位字节被截掉。
  - 级别 15 及以下 `RTNCODE-SIZE"8"` 被拒绝：这里的指令手册把它写成 `PIC S9(16) COMP`（Server Express 2.0、2.2 SP1 和 4.0 SP2 的 cyadir），或者没有它（Object COBOL 4.1、Server Express 1.0），而级别 13 至 15 的手册这里一本也没有。
  - Java 与解释器一样，在 `RETURN-CODE` 大小不同的程序之间的 `CALL` 或 `INVOKE` 执行时才拒绝，所以从不执行的调用不会让运行停止。
  - 系统从 8 字节中得到什么：见 [semantic-rules.md](../../execution/semantic-rules.md) 中的运行状态。
  - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 和 `crates/cobaltite-java/tests/micro_focus.rs` 中的 `return_code_of_eight_bytes_hrcdrhcdir5s`，后者中的 `return_codes_of_other_sizes_hrcdrhcdir5s`，以及 `apps/cobaltite-cli/tests/compile` 中的 `return-code-8-mf` 和 `return-code-8-area-4-mf`。
- Micro Focus 的 `RTNCODE-TYPE"COMP5"`（Visual COBOL 11.0 的 GUID-A34A0AD2）使 `RETURN-CODE` 成为 `RTNCODE-SIZE` 所给大小的 `COMP-5`，因此用 `RTNCODE-SIZE"2"` 时，即使有 `TRUNC` 它也容纳 2 个字节所能容纳的值；`"COMP"` 是默认值。以 `BY REFERENCE` 得到 `RETURN-CODE` 的程序看到它的字节：`"COMP"` 时最高字节在前，`"COMP5"` 时按机器的顺序（[应该怎么做](../../using/directive-results.md#return-code-作为参数)）。页面说它只用于原生 COBOL，所以 Java 拒绝 `"COMP5"`。
- Micro Focus 的 `SORT-RETURN` 不论 `RETURN-CODE` 多大都是 `PIC S9(4) COMP`：有 `TRUNC` 时容纳 4 位数字，没有 `TRUNC` 时容纳 2 个字节所能容纳的值。解释器和编译后的程序都如此；Java 拒绝 `SORT-RETURN`。
  - 来源：Visual COBOL 3.0 至 11.0 和 Enterprise Developer 2.1 至 11.0 的 HRLHLHCLANU020，以及 Net Express 3.0 至 4.0、Mainframe Express 2.5 SP1 和 3.0、Object COBOL 4.1 的 lrclan。
  - 该页关于 `XOPEN`、`RTNCODE-SIZE` 和 `RTNCODE-TYPE` 的注 5 只针对 `RETURN-CODE`。
  - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `sort_return_is_s9_4_comp_hrlhlhclanu020`，以及 `apps/cobaltite-cli/tests/compile` 中的 `sort-return-mf`。
- `TRUNCCOPY` 把 `COPY` 中副本的名称截到它的长度，取值 8 到 255（Visual COBOL 11.0 的 HRCDRHCDIR9A，Object COBOL 4.1 的 cyadir）；IBM 的方言设定 `TRUNCCOPY"8"`，其他方言设定默认的 `NOTRUNCCOPY`。这些页面没有说明文字（它可以带文件夹和扩展名）是否也被截断，所以带更长文字的 `COPY` 会被拒绝。Object COBOL 4.1 也截断 `++INCLUDE` 的名称，这由 `TRUNCINC` 完成（见 `LIBRARIAN` 和 `PANVALET`）。
- `OLDCOPY` 用副本的第一个描述项替换 `01 name COPY member` 或 `77 name COPY member` 的整个描述项，名字仍是 `COPY` 前面的那个（HRCDRHCDIR90，Visual COBOL 12.0 的 cmh1742952254017 及其例子 zzo1742953059363；IBM GC26-3857-3，第 408 至 409 页，GC28-6394-6，第 314 至 315 页）。它可以写在任何 `$SET` 中，对其后的 `COPY` 语句有效；默认是 `NOOLDCOPY`，从级别 12 起每个 `DIALECT` 也是如此。
  - 在其他位置 `COPY` 与没有它时相同：句点之后，`SELECT`、`FD`、`SD`、`RD` 中，以及段落中。
  - 因为页面没有说明结果而被拒绝的（`UDI031`）：其他层号的描述项，带 `REDEFINES` 的，没有名字的，或者除名字外还有别的内容的，屏幕节中的，以及副本不是以这样的描述项开头的。报表组尚未实现。
  - 每条消息以及应当怎么写：[1968 年标准的 COPY](../../using/copybooks.md#1968-年标准的-copyoldcopy)。
- `COPYEXT` 给出 `COPY` 对不带扩展名的名称依次尝试的扩展名，只试这些，`""` 表示没有扩展名（Visual COBOL 11.0 的 HRCDRHCDIR27）；带扩展名的名称就是该文件的名称。
  - 它的默认值在 Windows 上是 `"cbl,CPY"`，在 UNIX 上是 `",cbl,cpy"`，所以取自规则的 `platform`（见 semantic-rules.md）；没有它时，若两者会取不同的文件，例如同一文件夹中有 `BARE` 和 `BARE.cpy`，该副本会被拒绝。
  - `DIALECT` 的每个方言都设定它：`MF` 为 `"cbl,CPY,"`（HRCDRHCDIRB7），IBM 的方言为 `"CPY,CBL"`。
  - 文件夹与以前相同：先是主程序的文件夹（副本中的副本也是如此，而不是复制它的那个副本的文件夹），再是副本的文件夹（HHBUCHCOMP0D；Server Express 4.0 SP2 编译器一章 cycomp 的 6.6.1 "检索顺序"）。先换下一个扩展名还是先换下一个文件夹，两个页面都没有说明，所以两种顺序取不同文件时，该副本会被拒绝。
  - OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 的查找方式相同，因为它"与 COBOL 的 COPY 相同"（HRDBRHESQL0J）。
  - 其他方言先取完全同名的文件，再取任何副本扩展名。
- Micro Focus 的 `SAA`（HRCDRHCDIR97）保留保留字表中给其级别的词（HRLHLHARES01U005），例如 `FORMAT` 和 `TRANSACTION`；不带级别时为 `SAA"2"`。它还设定的 `DBSPACE` 和 `DBCS"2"` 只对 DBCS 项起作用，而 DBCS 项会被拒绝。
- `NORM` 设定 `COMP-6"2"`、`SEQUENTIAL"RECORD"`、`TRUNC"ANSI"`、`NOOLDINDEX`、`OPTIONAL-FILE`、`NORETRYLOCK` 和 `ALIGN"8 OPT"`（HRCDRHCDIR5R），但在方言的页面中不这样做，因为该页面给出的是最终的设定：`ANS85` 的页面在 `NORM` 之前有 `NOOPTIONAL-FILE`。
- `NOANS85` 和 `ANS85"SYNTAX"` 被拒绝，因为它们给出 ANSI'74 的文件状态（HRCDRHCDIR18；Server Express 2.0 的 fhmisc），而对于在 ANSI'85 中有其他状态的条件，手册只给出了少数几个：文件不存在时为 9/013（fhmisc），04、05 和 07 为 00（Server Express 2.0 的 emfsta），14 和 35 至 49 则没有给出。设定 `NOANS85` 的 `DIALECT"ISO2002"` 也因此被拒绝。
  - `NOANS85` 还改变三件事，同样没有页面说明：`ALPHABETIC` 测试不把小写字母算作字母，`PERFORM` 按 ANSI'74 的顺序设定控制变量，传送到可变长度的组项时不取其最大长度（HRCDRHCDIR18；Object COBOL 4.1 和 Server Express 1.0 至 4.0 SP2 的 cyadir 相同）。
  - `DIALECT"BS2000"` 设定的指令 `ISO2002` 也被拒绝：它的页面（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR3V；Server Express 4.0 SP2 的 cyadir 只有其名称）提到 ISO2002 给文件状态增加的值，以及 `PROCEDURE DIVISION` 和 `CALL` 的 `RETURNING` 的行为，但没有说明它们，Language Reference 也只标出 ISO2002 的语法。
  - 重新查过，没有找到更多：查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-noans85-iso2002)。
- Micro Focus 的 `RM`（HRCDRHCDIR5R）设定 `COMP-6"1"`、`DISPLAY"CRT"`、`SEQUENTIAL"LINE"`、`NOTRUNC`、`OLDINDEX`、`NOOPTIONAL-FILE`、`RETRYLOCK` 和 `ALIGN"2 FIXED"`，有符号的数值项的符号在尾部且分离。
  - `RM"ANSI"` 设定的相同，但为 `SEQUENTIAL"RECORD"`，不设 `DISPLAY"CRT"`，符号在尾部且不分离。`NORM` 恢复此前的符号。
  - `SEQUENTIAL"LINE"` 使组织为顺序的文件（无论是否写明）成为行顺序文件（HRCDRHCDIR5X）。`ORGANIZATION RECORD SEQUENTIAL` 仍是记录顺序文件，因为该指令只在 "without the qualifier LINE or RECORD" 时起作用（Net Express 3.0 的 fhdfed）；使用 `SEQUENTIAL"ADVANCING"` 时也一样。
  - `ORGANIZATION BINARY SEQUENTIAL` 在使用 `RM"ANSI"` 时是行顺序文件（HRLHLHDRMF01U904），在使用 `RM` 和 `SEQUENTIAL"LINE"` 时是记录顺序文件（COBOL for UNIX 5.0 的 compatibility-guide-102）。使用 `SEQUENTIAL"ADVANCING"` 时是点 `UFI054`。
  - 有 `OLDINDEX` 时，索引和 `USAGE INDEX` 项占 2 字节，是不带符号的二进制下标，最大 65535，更长的表的索引会被拒绝（HRCDRHCDIR4P）。
  - `RETRYLOCK` 使 `READ` 等待已锁定的记录，见 [Micro Focus 的记录锁](execution.md#micro-focus-的记录锁)。
  - `RM` 为每个没有锁语法的文件假定 `LOCK MODE IS AUTOMATIC`。它在两个文件打开同一路径时起作用，见 [Micro Focus 的 LOCK MODE 和 SHARING](execution.md#micro-focus-的-lock-mode-和-sharing)。
  - RM/COBOL 一章（Net Express 5.0 的 lhdrmf01，Visual COBOL 11.0 的 HRLHLHDRMF01）还讲了 `RM` 的其他行为：把字符 `MOVE` 到 `USAGE DISPLAY` 的数值项时，右对齐放入，左边补空格（HRLHLHDRMF01U917，Visual COBOL 8.0 的 BKCGCGRMCIS002F002）；移到其他数值项会被拒绝，因为这些页面只给出了 `DISPLAY`。
  - 有 `RM`（不是 `RM"ANSI"`）时，`EXIT PROGRAM` 返回调用它的程序时关闭本程序打开的文件（HRLHLHDRMF01U912）；在有 `EXTERNAL` 文件的程序中会被拒绝，因为该页面没有说是否关闭它们。
  - 下标不检查（HRLHLHDRMF01U913），这不改变什么，因为这里下标越界无论如何都会结束程序；数据部中的非数值字面量可以有 2047 个字符，不带 `RM` 时也接受。
  - 两者下的 `FILE STATUS` 从 2.3 起保持原有的状态，到 2.2 Update 2 为止被拒绝：Net Express 5.0 和 Enterprise Developer 2.1 到 2.2 Update 2 在 `RM` 下把状态映射为 RM/COBOL 的状态（lhdrmf01、2.1 和 2.2 Update 2 的 HRLHLHDRMF01U923），但其对照表（Server Express 1.0 和 2.0 的 fhscod）是为带 `rmstat` 的 `CONVERTSTATUS` 准备的，而它需要 `NOANS85`（fhcnfg）。2.3 到 11.0 的同一页面只在 `FILETYPE"21"`（由 `DIALECT"RM"` 设定）下给出这些状态，其他方言下只能通过 `COBFSTATCONV` 或 `CONVERTSTATUS` 得到（HRLHLHDRMF01U923、BKCGCGRMSCS003），所以单独的 `RM` 不改变状态；文件不存在时为 35。使用 `FILETYPE"21"` 时，所有文件的状态都是 RM/COBOL 的状态（[rm-files.md](../../using/rm-files.md)）。
  - `RM"BEEP"` 会被拒绝，因为其页面没有说它是否也设定 `RM"ANSI"`。
  - 带 `DIALECT"RM"` 的程序不运行。Enterprise Developer 和 Visual COBOL 2.3 Update 1 之前（因此 Server Express 和 Net Express 中也一样），它不是 `DIALECT` 的值：2.1 到 2.3 的列表中没有 RM（HRCDRHCDIR2P），其页面随 2.3 Update 1 出现（GUID-FFB75D4D）。
    - 在 2.3 Update 1 中，其列表的 `COMP"UNPACKED"` 被拒绝：`COMP` 的页面在那里没有参数（HRCDRHCDIR1Z）。
    - 从 2.3 Update 2 起，包括 `FILETYPE"21"`（HRCDRHCDIR37）在内的整个列表都被接受。此后程序在运行前被拒绝，因为该方言改变的其他行为这里没有全部实现（sjz1742952238557）：约 45 项行为，例如把由数字组成的字面量与无符号的 `USAGE DISPLAY` 数值项比较、RM/COBOL 的 `ACCEPT` 和 `DISPLAY` 以及它的屏幕语句。
  - 其列表在 2.3 Update 1 和 2 中为 26 个指令，含 `ALIGN"4"`，不含 `NOFASTINIT`（GUID-FFB75D4D）；3.0 到 12.0 为 27 个，含 `ALIGN"4 FIXED"` 和 `NOFASTINIT`（GUID-FFB75D4D、byc1742952256386）。列表中的 `RM"ANSI"` 只设定它自己，不带直接给出 `RM"ANSI"` 时所设的指令（HRCDRHCDIR5R）。
  - 其页面在列表之外提到的内容中，存储方式已实现（见下一项），`CALL` 的 `GIVING` 和 `RETURNING` 之后任意类型的数据项通过列表中的调用约定 1024 实现（[execution.md](execution.md#the-call-convention-1024)）。它为所有文件设定的 `LOCK MODE IS AUTOMATIC` 与 `RM` 一样已实现，会在两个文件打开同一路径时起作用。
  - 需要 `DIALECT"RM"` 的更多行为也已实现（sjz1742952238557）；该方言仍不能运行，因为其余行为尚未完成：
    - RM/COBOL 的设备类型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE` 和 `DISC`，以及多一个字符的 `PRINTER` 设备类型（`PRINTER1`、`PRINTERA`、`PRINTER?`），后者按 `PRINTER` 处理。文件名之前的设备词与 `PRINTER` 一样被忽略；没有文件名时，文件使用其 `SELECT` 的名字（RM/COBOL Language Reference 12，第 79 页；`PRINTER?` 来自其 User's Guide 默认 `DEFINE-DEVICE` 表，第 342 页）；
    - 索引文件的 `RECORD KEY`、`ALTERNATE RECORD KEY`、`READ ... KEY` 和 `START ... KEY` 中的键名，如果文件名不是其最后一个限定词，就隐式以文件名限定；键的下标中的名字与 `START` 的 `RELATIVE KEY` 不限定（rdi1742952335634、sxw1742952255288、xha1742952401834；RM/COBOL Language Reference 12，第 86、380、416 页）；`DIALECT"ACU"` 和 RM/COBOL 本身也如此；
    - `CRT STATUS`、`CURSOR`、`RELATIVE KEY`、`FILE STATUS`、`PADDING CHARACTER`、`LINAGE`、`RECORD ... DEPENDING ON`、`OCCURS ... DEPENDING ON` 和 `VALUE OF LABEL` 中没有限定且在数据部中没有定义的数据名，按 RM/COBOL Language Reference（12，第 69、70、78、79、81、83、88、105、107、120 页）在工作存储节假设一个数据项，并给出警告 `NAM002`；`ASSIGN` 保留 Micro Focus 的数据项（`PIC X(255)`），RM/COBOL 的 `ASSIGN` 数据名也假设为 `PIC X(256)`（第 79、88 页）；
    - 过程名可以与数据名相同（HRLHLHDRMF01U920）；没有从属数据项的组长度为 0，并给出警告 `DAT011`（COBCH0217、COBCH0256；sjz1742952238557），没有该方言时以及 RM/COBOL 中则是错误，因为 RM/COBOL 没有该页面（第 105 页只讲记录）；
    - 带整数数据项或整数字面量的 `STOP RUN` 用它设置 `RETURN-CODE`（HRLHLHDRMF01U922；RM/COBOL Language Reference 12，第 424 页）；把字符 `MOVE` 到 `USAGE DISPLAY` 的数值项时右对齐放入（HRLHLHDRMF01U917）；指标数据项占 4 字节（HRLHLHDRMF01U914），而 `RM` 下为 2 字节；越界的下标无论如何都会结束程序（HRLHLHDRMF01U913）。
    - 键的隐式限定、假设的数据名（`ASSIGN` 为 `PIC X(256)`）、设备类型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE`、`DISC`、`PRINTER` 和 `PRINTER-1`（没有多一个字符的 `PRINTER`；文件访问名 `"PRINTER?"` 由默认的 `DEFINE-DEVICE` 表映射，User's Guide 第 342 页）、`ASSIGN` 的带限定数据名（第 80 页）以及带 `USAGE DISPLAY` 整数的 `STOP RUN`（第 424 页）也用于 RM/COBOL 本身（`--dialect RM`），但不给出警告。
    - 以上各项都是规则，可以由规则文件设定：`names.assign-devices`、`names.implicit-items`、`names.keys-qualified-by-file`、`storage.empty-groups`、`storage.binary.group-bytes` 和 `types.stop-run-number`。`DIALECT"RM"` 设定前五项，`DIALECT"ACU"` 设定第三项；其后的另一个 `DIALECT` 会把它们恢复原状。测试：`what_rm_has_of_its_own_sjz1742952238557_rdi1742952335634` 和 `micro_focus_dialect_rm_by_version`（options.rs），均属 cobaltite-rules。
    - 在带有 `USAGE INDEX`、`POINTER` 或 `COMP-1`（`COMP1"BINARY"` 时为两个字节）的组中，自身没有子句的数据项具有该组的用法（RM/COBOL Language Reference 12，第 141、145 页），不是空组；层号 77 的数据项也不是空组，没有 `PICTURE` 时仍是错误。测试：`dialect_rm_items_with_the_usage_of_their_group_are_no_empty_groups_sjz1742952238557_lrm_p141_p145`、`dialect_rm_level_77_is_no_empty_group_sjz1742952238557`、`comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142`（cobaltite-semantics）。
    - 测试：`dialect_rm_device_types_sjz1742952238557`、`dialect_rm_assign_device_words_are_no_data_names_sjz1742952238557`、`dialect_rm_keys_qualified_by_file_rdi1742952335634_sxw1742952255288_xha1742952401834`、`key_qualification_indexed_only_and_no_subscripts_rdi1742952335634_sxw1742952255288_xha1742952401834`、`dialect_rm_implicit_data_names_sjz1742952238557`、`rm_language_implicit_data_names_lrm_p120`、`dialect_rm_empty_group_sjz1742952238557`、`procedure_name_same_as_data_name_hrlhlhdrmf01u920`（cobaltite-semantics）、`stop_run_with_an_integer_hrlhlhdrmf01u922`（micro_focus 和 rm_cobol）、`assigned_devices_and_implicit_assign_name_lrm_p79_p80`、`subscripts_out_of_range_hrlhlhdrmf01u913`、`implicit_data_name_occurs_depending_on_lrm_p120`、`stop_run_integer_and_printer_device_hrlhlhdrmf01u922_lrm_p79`（cobaltite-java）。
  - 其 `IBMCOMP` “only the subset of flags that cause word-storage mode for binary items in the same manner as RM/COBOL”（GUID-FFB75D4D、byc1742952256386），按 RM/COBOL 的存储方式实现。因为带该方言的程序不运行，测试从规则文件取得这种存储方式，并有测试把该文件与列表所设定的内容比较。
    - 二进制数据项 1 到 4 位占 2 字节，5 到 9 位占 4 字节，10 到 18 位占 8 字节，19 到 30 位占 16 字节（Language Reference 12 第 143 页）。`BINARY (n)` 保持 n 个字节（1 到 16），而单独的 `IBMCOMP` 会提高它（sjz1742952238557）。
    - 组的 n 用于组内没有 `USAGE` 子句的项（HRLHLHDRMF01U909），在该方言之后使用 `IBMCOMP` 时也是如此；不使用该方言时则用于每个二进制项（HRLHLHPDF40Q）。测试 `dialect_rm_and_the_number_of_a_group_hrlhlhdrmf01u909`。
    - 带 `SYNCHRONIZED` 的任何用法的数据项都从偶数字节开始。长度为奇数时，其后有一个 FILLER 字节，带 `RIGHT` 时则在其前；`INDEX` 不带该子句也是如此（sjz1742952238557；第 139–140、145 页）。重定义带 `RIGHT` 的数据项时从该字节开始（第 139 页）；Java 拒绝这种重定义。
    - 被拒绝的：组上的该子句（第 139 页）；没有页面说明 FILLER 字节位置的四种布局（[UDT050](../../unspecified-behaviour.md#已登记的点)）；长度为奇数且同时带 `SYNCHRONIZED` 和 `OCCURS` 的数据项，以及重定义长度为奇数且带 `RIGHT` 的记录，页面有说明而 Cobaltite 没有实现（`check` 把这两种报告为不确定，而不是问题）。
    - 在该方言之后给出的 `IBMCOMP` 或 `NOIBMCOMP` 设定各自的存储方式；在其后给出 `MFSYNC` 时，带 `SYNC` 的数据项不确定，因为没有页面说明两者如何共存。
    - 测试：`micro_focus_dialect_rm_binary_sizes_sjz1742952238557`、`micro_focus_dialect_rm_sync_on_even_bytes_sjz1742952238557`、`dialect_rm_storage_sjz1742952238557`（run 和 Java）、`dialect_rm_sync_filler_is_the_point_udt050_sjz1742952238557`、`dialect_rm_sync_refused_sjz1742952238557`、`layout_of_dialect_rm_sjz1742952238557`（图），以及 `tests/compile` 中的 `dialect-rm-storage-mf`（原生）。
  - 测试：`micro_focus_dialect_rm_by_version`（options.rs）、`dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557`（cobaltite-interp）和 `dialect_rm_refused_guid_ffb75d4d_sjz1742952238557`（cobaltite-java，在翻译之前拒绝）。
  - `FILETYPE"21"`（HRCDRHCDIR37）从 2.2 Update 2 起接受（[execution.md](execution.md#micro-focus-的文件处理器配置)）。测试：`filetype_sets_idxformat_hrcdrhcdir37_nip1742952235334`（options.rs）、`filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13`、`filetype_21_for_the_open_of_an_indexed_file_nip1742952235334_hrcdrhcdir37`、`file_status_with_filetype_21_bkcgcgrmscs003_uxs1742952241456` 和 `filetype_in_a_program_hrcdrhcdir37`（cobaltite-interp）、`filetype_21_guid_8f9acee9_nip1742952235334_bkcgcgrmscs003`（cobaltite-java），以及 `filetype_21_when_compiling_as_run_does_nip1742952235334_bkcgcgrmscs003`、`filetype-21-mf` 和 `filetype-0-extfh-mf`（cobaltite-cli 编译测试）。
- Visual COBOL 11.0 指令字母顺序列表（HRCDRHCDIR0W）中其余的 111 个指令，此前没有理由就被拒绝，现已逐个按其页面处理（options.rs 中的测试 `micro_focus_rest_of_the_list` 固定了每一个，其默认值都接受）：
  - 已实现的有 `OLDNEXTSENTENCE`（HRCDRHCDIR4Q），使设置它的 `$SET` 之后的 `NEXT SENTENCE` 与 `CONTINUE` 相同；`ALPHASTART"0"`（HRCDRHCDIR15），使 `ALPHABET` 子句中的数字从 0 开始数字符，66 即 `B`（255 以内的任何数都接受，见 [options.md](options.md)）；`OLDBLANKLINE`（HRCDRHCDIR4O），使屏幕节的 `BLANK LINE` 像 `ERASE EOL` 一样只清除该项右边的部分。
  - 不起作用而接受的有：页面说只用于 .NET 或 JVM COBOL 的指令（`ILGEN` 及其他 `IL` 指令、`JVMGEN`、`JVMCLASSPATH`、`JVMDECIMAL`、`JVMTARGET`、`MANAGED-FNC-PARAM-BY`）的 `NO` 形式，不带 `NO` 时拒绝，因为这里的程序不编译为这种代码；用于目标代码、中间代码或供 Java 调用程序的类的 `FASTLINK`、`FIXOPT`、`INTLEVEL`（位数除外，见上文）、`LOCALCOUNT` 和 `JAVA-CALLABLE`；让多个线程写 `OUTDD` 的文件的 `SHARE-OUTDD`（HRCDRHCDIR82）：这里的程序只有一个线程，而另一个同时写该文件的运行，无论有没有它都得到状态 9/065；以及只对本来就拒绝的功能起作用的 `NLS-CURRENCY-LENGTH`（`NLS`）、`OLDSTRMIX`（国家字符项）和 `DATA`（`AMODE`）。`PROGID-INT-NAME`（HRCDRHCDIR9H）使程序没有自己的文件名，因此按源文件名 `CALL` 或 `CANCEL` 找不到它（见[程序名](../../using/program-names.md#a-program-called-by-the-name-of-its-file)）。
  - 拒绝并给出理由的有：页面不允许写在源程序中的 `WB`、`WB2`、`WB3` 和 `LNKALIGN`；从文件读取指令的 `USE`；`"EXTSM"` 以外的 `CALLSORT`；`"0"` 以外的 `DATACOMPRESS` 和 `KEYCOMPRESS`，不带值和 `"2"` 的 `IDXFORMAT`（`"0"`、`"8"` 和 `"21"` 以外的值在打开索引文件处被拒绝，见 [execution.md](execution.md#micro-focus-的文件处理器配置)），以及 `IXNLSKEY`、`IXNUMKEY`、`LOCKTYPE"1"` 和 `"2"`、`FCDREG`，因为这里文件不以这些形式或带这些块保存；`ACTUAL-PARAMS`、`NCHAR"1"` 和 `JAPANESE"1"`，因为这里不这样读源程序（`LIBRARIAN`、`PANVALET` 以及 `DIRECTIVES-IN-COMMENTS` 被接受，见上文）；不带数或大于 255 的 `SYMBSTART`（其他数被接受）；年份为四位的 `CURRENT-DATE`，因为只有 Server Express 2.0 至 5.1 有它；用于 CICS 的 `CALL-RECOVERY` 和 `DATA-CONTEXT`；以及页面说明不足或其行为这里没有实现的 `CMPR2`、`"0"` 和 `"1024"` 以外的 `DEFAULTCALLS`、`FASTCALL`、`INITCALL`、`INITIAL"2"`、`"ALL"` 以外的 `LINKALIAS`、大于 `"4"` 或地址为 8 字节时的 `LITVAL-SIZE`、`NLS`、`NUMPROC`、`OLDREADINTO`、`PROTECT-LINKAGE` 和 `SIGN-FIXUP`（`RWHARDPAGE` 被接受）。
- `HOSTARITHMETIC` 在任何位置被接受，`NATIVE-FLOATING-POINT` 在第一个程序之前被接受。
  - `HOSTARITHMETIC`（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR8C；Server Express 4.0 SP2 的 cyadir，文字相同）设定规则 `run.size-error-decimal = "host-arithmetic"`。没有 `ON SIZE ERROR` 时，对 `DISPLAY` 或 `COMP-3` 目标过大的结果丢掉高位数字；有它时目标不变。
  - 页面排除的情况（浮点源项、`**` 或函数、超过 31 位）和数字编辑目标与没有该指令时一样未定义：发生这样的长度错误时程序结束（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)）。`COMP-6` 数据项（有 `ADDRSV"COMP-6"` 时）与 `COMP-3` 相同。
  - 它的页面允许任何位置的 `$SET` 对整个程序有效：这里它对整个源文件有效，以最后一个为准。
  - `NATIVE-FLOATING-POINT`（HRCDRHCDIRBD）使 `COMP-1` 和 `COMP-2` 不论 `MAINFRAME_FLOATING_POINT` 或调节项 `mainframe_floating_point` 如何都是 IEEE（HCOMCMFLTPS002、HCOMCMFLTPS007）。这里只有 IEEE 一种格式，所以它改变的只是：运行中所有程序都带它时，即使那两者要求十六进制格式，运行也会开始（见下文的运行时配置）。
  - 它的“$SET: Initial”使它只能在第一个程序之前；之后的 `$SET` 被拒绝。
  - 它的默认值是 `NONATIVE-FLOATING-POINT`。Server Express 4.0 SP2、5.0、5.1 的日文 cyadir 写的是 `NATIVE-FLOATING-POINT`，但 5.1 WrapPack 2 的英文原文和其他所有页面都写 `NONATIVE`（[evidence.md](../../evidence/micro-focus.md#native-floating-point-default)）。
- 只有级别 12 及以下的手册才有的 72 个指令（Object COBOL 4.1 和 Server Express 1.0 至 4.0 SP2 的 cyadir；见 cobaltite-rules 的 `directives/MF.toml`），已逐个按其中的条目处理（options.rs 中的测试 `micro_focus_directives_up_to_level_12` 固定了每一个）。
  - 从级别 13 起，该级别的列表中没有的就被拒绝：16 至 19 按其产品的指令列表，这些列表中 `EDITOR`、`ENSUITE`、`HOSTSIGNS`、`KEEPINT` 和 `TRUNCALLNAME` 到 18 都有，`FAULTFIND`、`FLAGCD` 和 `GNTANLZ` 在 16 有（在那里按级别 12 及以下处理）；13 至 15 是级别 16 没有的；20 至 23 按其产品的目录；最后的级别因为 Visual COBOL 11.0 的 430 个指令页面（HRCDRHCDIR01）中都没有；`COMS85` 到 4.0 为止被接受（见 [communication.md](../../execution/communication.md)）。
  - 级别 12 及以下：已实现的有 `EXTINDEX`（Object COBOL 4.1 的 0107），使 `EXTERNAL` 记录中的表的索引名也成为 `EXTERNAL`，在所有有它们的程序中相同（Java 拒绝，因为那里索引是其程序的字段）；`TRUNCALLNAME`（Server Express 4.0 SP2 的 0172a），像后来的 `TRUNCCALLNAME` 一样截短 `CALL` 调用的名字。`FLAGCD` 见上文。
  - 不起作用而接受的有：用于列表、构建和调试用的文件、为 16 位机器生成的代码的指令（`64KPARA`、`64KSECT`、`ASMLIST`、`ASSUME`、`BROWSE`、`CHECKSTACK`、`CHIP`、`DATALIT`、`DEFFILE`、`DEFFILETYPE`、`DLL`、`FAULTFIND`、`FIXING`、`FLAG-CHIP`、`GNTANLZ`、`GNTLEVEL`、`INCLUDE-FILLER`、`KEEP-INT`、`LINKLIB`、`MASM`、`MFSCCS`、`MODEL`、`OPTSIZE`、`OPTSPEED`、`PARAS`、`PROTMODE`、`PUBLICENTRY`、`REALOVL`、`REGPARM`、`SEGCROSS`、`SEGSIZE`、`SHOWSHUFFLE`、`SMALLDD`、`SOURCE-EXT`、`TABLESEGCROSS`、`TARGET`、`TRICKLECHECK`，以及 `SIGNCOMPARE`，因为中间代码本来就像带它时那样比较）；允许这里本来就允许的东西的 `NESTCALL`、`NESTLOCALSTORAGE`、`MF-OO`（其保留字在该级别的语法中）和 `LINKCOUNT`（Object COBOL 4.1 的 0154，链接节项和 `EXTERNAL` 项的最大个数）；以及下面各指令的默认值。Personal COBOL for Windows 1.1 类库源程序中的 18 个 `$SET` 行（`MFOO`、`LINKCOUNT(n)`、`NOSMALLDD`、`LOCALCOUNT(n)`）在 `--dialect MF:OC-4.1` 或 12 及以下任一级别下照此接受，在最后的级别下除 `LOCALCOUNT` 外均拒绝（测试 `personal_cobol_class_library_directives`）。
  - 只从源程序之外接受：用于工具、条目不允许写在 `$SET` 中的 `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT` 和 `XNIM`（在 `$SET` 中拒绝）。
  - 拒绝并给出理由的有：改变 CICS 的 BLL 单元处理方式的 `CICS-CPY`、`CICSOPT` 和 `CICSOPTIMIZE`；没有说明无效符号得到什么的 `BADSIGNS` 和 `HOSTSIGNS`；没有说明如何调用其指定程序的 `CALLADIS`、`CALLMAP` 和 `CALLMCS`；把重定义 `POINTER` 的项与机器中地址的字节联系起来的 `CONVERTPTR` 和 `RDEFPTR`；只供内部使用的 `ENSUITE` 和 `OLDFILEIO`；使 `IS INITIAL` 和 `CANCEL` 不再设置初值的 `EXPANDDATA`，以及没有说明 `CANCEL` 何时不设置初值的 `OBJLITE`；没有说明改变哪些行为的 `ISO2000`（Server Express 2.2 SP1）；没有说明每个下标在语句的哪一次传送之后求值的 `OLDSTRSUB`；没有说明 `ACCEPT` 在文件末尾做什么、也没有说明没有 `DISPLAY` 结束的行会怎样的 `SYSIN`（`UDI026`；[`INDD`](#从-indd-的文件-accept) 和 [`OUTDD`](#display-写到-outdd-的文件) 除这两点之外都能运行）；以及没有说明增加哪些语法的 `EARLY-RELEASE`。
- Micro Focus 的 `ZEROLENGTHFALSE`（HRCDRHCDIR7G）：两个长度为 0 的组之间，以及长度为 0 的数据项与表意常量之间的所有比较都为假，不论是什么关系。长度为 0 的组的类条件，不论有没有该指令都拒绝（[UDT060](../../unspecified-behaviour.md#已登记的点)）。
- Micro Focus 的 `ADV` "has no effect unless FILETYPE"11" is set"（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR7J；Object
  COBOL 4.1、Server Express 1.0 和 2.0 的 cyadir），而 `FILETYPE"11"` 被拒绝，所以它按不起作用处理。
- Micro Focus 的 `AREACHECK`（HRCDRHCDIR8F；Server Express 2.0 的 cyadir）：过程部中在 A 区开始一行的词，不论前面是什么，都被当作段落或节的名称。那里的其他词被拒绝；在没有句号的句子之后的这种名称也被拒绝，因为页面只说明消息的严重程度较低。不带它时，句子也可以从 A 区开始。
- Micro Focus 的 `HOST-NUMMOVE` 和 `HOST-NUMCOMPARE`（HRCDRHCDIR8U、8T）：从 `USAGE DISPLAY` 的数字数据项进行的 `MOVE`（包括 `READ`、`RETURN` 的 `INTO` 和 `WRITE`、`REWRITE`、`RELEASE` 的 `FROM`，以及 `CHAIN USING`），以及与这种数据项的比较，在其字符不是有效数字时使程序停止。页面只说明它们对这类传送和比较的"一部分"与大型机相同，并非"100%"，并且同时说它们避免运行时错误 163，又说在大型机出现 S0C7 之处给出该错误。有效数字的传送和比较与不带它们时相同。比较中算术表达式里的数据项也算在内，函数实参中的则不算。Java 与 `run` 相同：有效数字按不带它们时传送和比较，其他字符以相同的消息使程序停止。它们的值（Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir；从 Server Express 4.0 SP2 起页面上没有值）：
  - `"2"` 按不带值的形式处理：cyadir 对它的说明与后来的页面对该形式的说明相同。
  - `"1"` 也同样处理。它只在字符不是有效数字时与 `"2"` 不同，而那时无论哪个值程序都会停止。
  - `HOST-NUMMOVE"1"`：对这样的字符不出现错误 163，结果也与大型机不同；没有手册说明结果是什么。在 Server Express 2.0、2.0.11 SP1 和 2.2 SP1 中，不带值的 `HOST-NUMMOVE` 就是 `"1"`。
  - `HOST-NUMCOMPARE"1"`：数据项按重定义为字母数字项的方式比较。两个值都针对 `USAGE DISPLAY` 的整数项与字母数字文字或表意常量的比较（带 `ZWB` 时只针对无符号项），并且 "only affects comparisons where the numeric data item contains nonnumeric data at the time of the comparison"。
- Micro Focus 的 `PERFORM-TYPE`（HRCDRHCDIR53；Object COBOL 4.1、Server Express 1.0 和 2.0 的 cyadir）：带 `"OSVS"`、`"VSC2"`、`"COBOL370"`、`"ENTCOBOL"` 和 `"OS390"`，以及带 `"RM"` 时，过程的结尾从在那里结束且尚未返回的任何 `PERFORM` 返回，最后一个优先：每个这样的结尾有一个桶，`PERFORM` 填入，结尾取出并清空（HRCDRHCDIR6T）。因此从内层 `PERFORM` 用 `GO TO` 跳到外层的结尾时，从外层返回，而默认的 `"MF"` 则继续执行。在手册没有说明会发生什么之处程序停止：在同一处结束的 `PERFORM` 多于两个（`"RM"` 为一个）时；以及 `PERFORM` 在返回之前再次执行时，例如用 `GO TO` 跳出其范围又跳回时。从 Server Express 4.0 SP2 起，节的结尾和其最后一个段落的结尾是不同处，各有自己的桶。在此之前（level 11 及以下、Net Express 4.0 和 Server Express 4.0 SP1），除 `"RM"` 外它们是同一处：在该段落的结尾，两者的 `PERFORM` 中最后一个返回（[依据](../../evidence/micro-focus.md#mf-perform-type-section-ends)）。只有 `DIALECT"MVS"` 的页面提到的 `PERFORM-TYPE"MVS"`（HRCDRHCDIRB8；Visual COBOL 11.0、Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 `PERFORM-TYPE` 页面都没有它）被拒绝。Java 也有这些值，但不用于有 `DECLARATIVES`、`ENTRY` 或带参数的节的程序；如果一个 `PERFORM` 在包含自己的 `PERFORM` 之后才返回，程序在该处停止。
- Micro Focus 的 `ODOSLIDE`：布尔数据项与可变长表在同一记录中的以下情形在运行之前被拒绝：
  - 布尔数据项在这样的表之后（2.1 到 11.0 的 GUID-653C3E8B；5.0 起的 HRCDRHCDIR4N）；
  - 任何数据项在含有布尔数据项的这样的表之后（GUID-653C3E8B）；
  - 从 5.0 起，这样的表在布尔数据项之后（HRCDRHCDIR4N，4.0 及以前的页面没有这个注释）。
  - 2.1 之前的版本没有页面谈到 `ODOSLIDE` 与布尔数据项。前两条规则在那里也按成立处理。
- Micro Focus 的 `STICKY-PERFORM`（HRCDRHCDIR6T）：带 `PERFORM-TYPE"OSVS"` 或与之类似的值，或带 `"RM"` 时，`EXIT PROGRAM` 和 `GOBACK` 不清空桶，所以程序尚未返回的内容在下一次调用中仍在；`CANCEL` 清空它们。带 `PERFORM-TYPE"MF"` 时不起作用。
- Micro Focus 的 `STICKY-LINKAGE`（HRCDRHCDIR6S）：不带它时，每次调用都解除连接节中不是参数的记录的链接，所以 `SET ADDRESS` 给它们的地址在下一次调用中消失。`STICKY-LINKAGE"1"` 只解除被调用的入口点的参数的链接，其他记录保留地址：调用不带 `USING` 的 `ENTRY` 时，首部的参数保持链接；如果前一次调用以 `BY CONTENT` 传递它们，`run` 在 `CALL` 处拒绝，编译后的程序和 Java 则在副本可能到达该程序时于运行之前拒绝。带 `USING` 的 `ENTRY` 连接它所写的参数（[ENTRY](../../execution/mfunit.md#entry)）。`STICKY-LINKAGE"2"` 下调用也不解除未传递的参数的链接，除初始状态外保留所有链接（见“运行时指令，第二批”）。
- Micro Focus 的 `BYTE-MODE-MOVE`（HRCDRHCDIR8G）：从字母数字项或组 `MOVE` 到一个在其内部、起点在其起点之后的项时，逐字节移动，所以已移动的内容会再次被移动：`MOVE X(1:5) TO X(2:5)` 使整个 `X` 都成为它的第一个字符。不带它时（默认），一次移动多个字节，个数取决于系统，所以这样的 `MOVE` 会使程序停止；移动到右对齐项的，以及在这样一个目标之后还有更多目标的，也会停止，因为不知道它们得到的是源原来的内容还是当时的内容。IBM 在目标之前的字符全都相同时这样填充目标，其他方言在移动前先取得源。Java 相同。操作数共用存储的其他语句见[共用存储的操作数](../../using/overlapping-operands.md)。
- Micro Focus 的 `NODYNAM`（HRCDRHCDIR8O）：`CANCEL` 什么也不做，无论程序是用文字还是用数据项调用的。
- Micro Focus 的 `MAPNAME`（HRCDRHCDIR8X）：最外层程序的名字和用文字的 `CALL` 的名字截为 8 个字符，开头的数字变为字母（`0` 变为 `J`，`1` 到 `9` 变为 `A` 到 `I`），每个连字符变为 `0`。包含在其他程序中的程序的名字不变，所以名字被它改变、而又是这样一个程序的名字的 `CALL` 会被拒绝；名字被它改变的 `CANCEL` 和 `SET ... TO ENTRY` 也会被拒绝（该页面没有提到它们），被它赋予相同名字的两个最外层程序也是如此。它也改变 `ENTRY` 的名字，`ENTRY` 只在最外层程序中。`cobaltite java` 拒绝它，因为该页面说它只支持本机 COBOL。
- Micro Focus 的 `HOSTCONTZERO`（HRCDRHCDIRCT）：带 `RECORD CONTAINS 0` 时，记录长度来自 Enterprise Server 的目录，所以带它时这样的文件会被拒绝。
- Micro Focus 的 `RDW`（HRCDRHCDIR95）：文件记录区之前的 4 个字节存放 `READ` 得到的记录的长度。作为数字放在前两个字节中。位于记录开头的表，其下标 0 到达它们，如页面的例子。只有记录长度可变、并且不是 `EXTERNAL` 的顺序文件才有它们；对其他文件，这样的下标被拒绝。带它时指针不能上移或下移，因为指针到达不了这些字节。Java 尚未支持。
- Micro Focus 的 `COMP-6`（HRCDRHCDIR21），由 `ADDRSV"COMP-6"` 或方言保留的词：

  | 值 | 没有 `S` 的项 | 有 `S` 的项 |
  | --- | --- | --- |
  | `"2"`，默认 | 每个字节两位数字，没有符号：`PIC 99 VALUE 87` 是 `x"87"` | 如同 `COMP-3`：`PIC S99 VALUE 87` 是 `x"087C"` |
  | `"3"`，`DIALECT"ACU"` 和 `"RM"` 也设定它 | 与 `"2"` 相同 | 拒绝，因为这种形式没有符号 |
  | `"1"`，二进制 | 与 `COMP` 相同（Enterprise Developer 2.1 的 HRLHLHDRMF01U909） | 与 `COMP` 相同 |

  使用 `"1"` 时，不超过 10 位的数据项与 RM/COBOL 一样每两位占一个字节：`PIC 9(7)` 中的 1 是 `x"00000001"`。从 11 位起 `COMP` 少一个字节，数据项之前有一个空字节，它属于所在的组，但不属于只对该数据项的重定义（HP MPE/iX 5.0 的 COBOL for UNIX，compatibility-guide-32）。所以 `C REDEFINES B PIC 9(11) COMP-6` 使用 `B` 的字节，而重定义 `B` 所在组的组也有空字节。该字节一开始就是零，在文件的记录和 `EXTERNAL` 项中也是如此。同一文件的各个记录互相重叠（HRLHLHPDF40K），所以只要其中一个有该字节，所有记录中都有。页面没有说明的被拒绝：

  - 这样的数据项带 `OCCURS` 或作为文件的记录；
  - 这样的数据项重定义另一种数据项，以及以它开头的组只重定义一个这样的数据项；
  - 超过 18 位。

- Micro Focus 的 `NOBOUND`（HRCDRHCDIR1H，`NOCHECK` 和大型机方言也设定它）和 `BOUNDOPT`（HRCDRHCDIR1I）：[表之外的下标会怎样](../../using/table-bounds.md)。`BOUND`、`CHECK` 和 `SSRANGE` 设定 `BOUND`。
- Micro Focus 的指令中，页面允许出现在任何位置的，从其 `$SET` 起有效，在程序之内也是：

  | 指令 | 对什么有效 |
  | --- | --- |
  | `APOST`、`QUOTE`（HRCDRHCDIR19、HRCDRHCDIR5E） | 其后的语句和数据描述中的 `QUOTE`；78 级常量保持其定义处的值 |
  | `FP-ROUNDING`（HRCDRHCDIR8R）、`ZEROLENGTHFALSE`（HRCDRHCDIR7G） | 其后的语句 |
  | `IGNOREEXEC`（GUID-BD48A3B0） | 其后的 `EXEC` 语句 |
  | `ASSIGN`（HRCDRHCDIR1D）、`FDCLEAR`（HRCDRHCDIR35） | 其后的 `SELECT` 子句 |
  | `FILETYPE`（HRCDRHCDIR37）、`IDXFORMAT`（HRCDRHCDIR3N） | 其后的 `SELECT` 子句。索引文件的 `OPEN` 与其 `SELECT` 的格式不同时被拒绝，`SELECT` 之后有 `FILETYPE"21"` 时的 `FILE STATUS` 也被拒绝：没有页面说明以哪一个为准 |
  | `RESTRICT-GOTO`（GUID-52D8FC04）、`EXITPROGRAM`（GUID-4C982429）、`OLDNEXTSENTENCE`（HRCDRHCDIR4Q）、`IOCONV`（HRCDRHCDIR3U）、`INTDATE`（HRCDRHCDIR3S）、`DECLARE`（GUID-7A717371）、`DISPLAY`（GUID-4A9B6F3D） | 其后的语句 |
  | `BWZSTAR`（HRCDRHCDIR1L） | 其后的 `PICTURE` |
  | `QUAL`（HRCDRHCDIR5B）、`QUALPROC`（HRCDRHCDIR5C） | 其后的语句和数据描述中的名称 |
  | `HOST-NUMMOVE`（HRCDRHCDIR8U）、`HOST-NUMCOMPARE`（HRCDRHCDIR8T） | 其后被传送或比较的数字 |
  | `DBCSSOSI`（HRCDRHCDIR8M） | 其后的字面量 |
  | `AREACHECK`（HRCDRHCDIR8F） | 其后的段落名和节 |
  | `OLDBLANKLINE`（HRCDRHCDIR4O） | 其后的语句和屏幕项 |
  | `PRESERVECASE`（HRCDRHCDIRC9） | 其后的数据名，用于 `XML GENERATE` 和 `PROPERTY` |
  | `LITVAL-SIZE`（HRCDRHCDIR47）、`PROTOTYPE`（HRCDRHCDIR7K）、`DEFAULTCALLS`（HRCDRHCDIR2M） | 其后的 `CALL`；`DEFAULTCALLS` 也对 `PROCEDURE DIVISION` 的头部有效 |
  | `RDW`（HRCDRHCDIR95） | 其后的 `FD` 条目 |
  | `KEYCHECK`（HRCDRHCDIR3Z） | 其后的 `SELECT` 子句。打开文件的语句与其 `SELECT` 的设置不同时被拒绝，因为没有页面说明以哪一个为准 |
  | `RETRYLOCK`（HRCDRHCDIR5P） | 其后的 `READ` 语句。外层程序描述的文件，以及另一个程序也描述的 `EXTERNAL` 文件，也是如此 |
  | `REMAINDER`（HRCDRHCDIR96） | 其后的 `DIVIDE` 语句。在 Server Express 中只能在第一行代码之前（cyadir） |
  | `SWITCH-TYPE`（HRCDRHCDIR6V） | 其后的语句。改成另一个值而前后都有语句使用开关的程序被拒绝：尚未支持 |

  `CASE`（HRCDRHCDIR1R）、`FLAG`（HRCDRHCDIR39）、`FLAGAS`（HRCDRHCDIR3A）、`SAA`（HRCDRHCDIR97）、`OOCTRL`（HRCDRHCDIR4U）和 `P64`（HRCDRHCDIR92）也可以在任何位置，但在程序之内被拒绝：尚未支持，因为这里它们各自对整个程序或整个源文件只有一个值。

- Micro Focus 的 `EXITPROGRAM"GOBACK"`（GUID-4C982429）：`EXIT PROGRAM` 如同 `GOBACK`，而 `GOBACK` 在被调用的程序中如同 `EXIT PROGRAM`（HRLHLHPDF908），所以只有主程序不同：在那里它结束运行（带 `RETURNING` 时也一样），而不是继续执行下一条语句；`run`、编译后的程序和 Java 都如此。带 `RM` 时被调用的程序仍像以前一样关闭它的文件。
- Micro Focus 的 `RESTRICT-GOTO`（GUID-52D8FC04）：`GO TO` 到它所在节之外的段落或节是错误。
- Micro Focus 的 `INIT-BY-TYPE`（GUID-FC6FFD2F）：工作存储节中没有 `VALUE`、不是 `EXTERNAL`、也不在 `REDEFINES` 之下的项，按类型得到值：字母、字母数字和编辑项为空格，数字编辑项在 `OSVS`（`DIALECT"OSVS"` 设置它）下为零，数字项为零，指针和对象引用为空，其表的索引名为 1，与 `DEFAULTBYTE` 的值无关。带它时拒绝没有 `VALUE` 的 `USAGE INDEX` 项，因为页面（"index items are initialized to the value 1"，Visual COBOL 2.3 和 4.0 相同）没有说是否指这些项。
- Micro Focus 的 `RM-FILE-ERRORS"1"`（GUID-E8684D0C）：文件状态的第一位大于 2 时，即使文件有 `FILE STATUS` 也结束运行，除非为它执行了声明过程；`"2"` 对无效键（状态 `2x`）也如此，除非语句有 `INVALID KEY` 短语。两者下文件结束都不是错误。`EXTERNAL` 文件必须在这一点上一致。默认的 `NORM-FILE-ERRORS` 取消它；不带数字的 `RM-FILE-ERRORS` 被拒绝，因为页面没有说那时做什么。
- Micro Focus 的 `SIGNDISCARD`（GUID-FC4EC52A，Visual COBOL 8.0 相同；网上没有更多内容）：把 `USAGE DISPLAY` 的有符号数字项 `MOVE` 到组项时，把组项当作字母数字项，因此数字不带符号、左对齐、以空格填充；带小数的数与字母数字项一样被拒绝。没有它时按字节原样移动，包括符号。
- Micro Focus 的 `COMMAND-LINE-LINKAGE`（GUID-5C6BEF2F；运行时调优参数 `command_line_linkage`，HRRTRHRTCF05，指令优先于它）：运行的第一个程序把命令行作为唯一的参数得到，与那里的示例一样。
  - 先是两字节的长度，如 `PIC 9(4) COMP`，然后是文本，即程序名之后的参数，彼此以一个空格分隔，与 `ACCEPT ... FROM COMMAND-LINE` 得到的相同。之后没有更多字节：页面没有说示例中的 `PIC X(256)` 会被填满，所以超出文本的项被拒绝，与输入描述的 `parm` 一样。
  - 没有参数的第一个程序什么也得不到；有多个参数、或该参数为 `BY VALUE` 时，运行以消息结束；描述中有 `parm` 或 `parameters`，或者是 CICS、IMS 时也一样。
  - 被其他程序调用的程序与没有该指令时相同，因为指令页面说它只对运行单元的顶层程序有效。
  - Java 不把有参数的程序作为第一个程序运行，所以翻译时拒绝。
  - 该页面只用示例展示这个参数：没有说文本中是否包含程序名，也没有说参数之间如何分隔，这些按 `ACCEPT ... FROM COMMAND-LINE` 处理。`command_line_linkage` 的页面（HRRTRHRTCF05，`reference/micro-focus/` 中 Visual COBOL 3.0 至 11.0 和 Enterprise Developer 5.0 至 11.0 的日文版）展示同样的结构，只说文本是传递的实际参数，对这两个问题同样没有回答。
- Micro Focus 用于 .NET 和 JVM 代码的指令（Visual COBOL 11.0 的 HRCDRHCDIR01）不予处理，因为 Cobaltite 不生成这类代码。其余指令在这里都有规则，或者按 [directives/MF.toml](../../../../crates/cobaltite-rules/directives/MF.toml) 中的形式被接受、拒绝或不起作用。
- Micro Focus 的 `DECLARE"1"`（GUID-7A717371；`DECLARE` 语句见 GUID-E7356F19）：`DECLARE` 的项位于局部存储节，从一次进入其节或段落到下一次都保留原来的内容，因此 `PERFORM` 不会把它们恢复为执行前的值。默认的 `DECLARE"2"` 在每次进入时重新分配这些项，没有值的项此时内容未定义。页面说带参数化节的程序不支持 `DECLARE"1"`，所以在这种程序中拒绝它；1、2 以外的值也被拒绝。
- Micro Focus 的 `EOF-1A`（GUID-F58A04C3）：字符 x"1A" 结束源文件，其后的内容（该行的行尾除外）被舍弃；在副本中则在 `COPY` 之后继续读源程序。`NOEOF-1A` 把它当作普通字符。默认是哪个，按手册所说取决于平台：Windows 上是 `EOF-1A`，UNIX 上是 `NOEOF-1A`。平台由规则给出（`platform = "windows"` 或 `"unix"`），而不是读取源程序的计算机；平台未知时，含有会结束源程序的 x"1A" 的程序不执行，因为这时不知道源程序在哪里结束。x"00" x"1A" 是字符 x"1A"（`NULL-ESCAPE`），在文件末尾也是如此（Object COBOL 4.1 fhfile 的 30.2.1.1："except when preceded by a null character"），所以 Micro Focus 的源程序读取时保留末尾的 x"1A"；其他方言的源程序读取时不含它，x"1A" 单独成行时也一样。
- Micro Focus 的 `NULL-ESCAPE`（GUID-4B78F3D5），默认开启：字符 x"00" 代表其后的控制字符，该字符按原样使用，因此即使有 `EOF-1A`，x"00" x"1A" 也是字符 x"1A"。页面只说它转义不可打印的字符，所以 x"00" 后面是可打印字符、制表符或行尾时不支持：含有它的程序不会被执行。`NONULL-ESCAPE` 时 x"00" 是普通字符，与其他方言相同。这两个指令（以及 `EOF-1A`）可以写在任何位置，也可以从源程序外部给出。
- Micro Focus 的 `SEQUENTIAL"ADVANCING"`（HRCDRHCDIR5X）使组织为顺序的文件（无论是否写明）成为行进纸文件，与 `LINE ADVANCING FILE`（HRLHLHPDF209）相同，供打印机使用。其格式是 Net Express 3.1 的 fhorgs 中打印机顺序文件的格式：`OPEN` 写一个回车；`WRITE` 写去掉尾部空格的记录，其后跟一个回车；`AFTER` 时在记录之前、`BEFORE` 时在记录之后写换行（`PAGE` 时写换页）；没有 `ADVANCING` 时为 `AFTER ADVANCING 1 LINE`（HRLHLHPDF209）。`OPEN INPUT` 和 `I-O` 被拒绝，因为这种文件 "should not be opened for INPUT or I/O"；对这种文件的 `GIVING`、`LINAGE` 和 `REPORT` 也被拒绝，因为没有页面说明它们一起时的行为。`ADV` 和 `NOADV` 没有作用（HRCDRHCDIR7J）。`SEQUENTIAL"ANSI"` 被拒绝：Object COBOL 4.1、Server Express 1.0 至 4.0 SP2 和 Visual COBOL 11.0 的指令手册只称它为 "ANSI-conforming RECORD SEQUENTIAL"，这里的文件处理手册和网络（以该短语和 `SEQUENTIAL"ANSI"` 检索）都没有更多说明。
- Micro Focus 的 `PROGID-COMMENT`（HRCDRHCDIR94）使 `PROGRAM-ID` 采用格式 1（程序名之后可有注释项），而不是格式 2（带 `AS` 和属性）（Enterprise Developer 11.0 的 HRLHLHPDFX02）。因此在严格模式下，没有它时（默认）报告注释项，有它时报告 `AS` 和属性；`FLAG` 在任何情况下都报告注释项。那里的头，如 `PROGRAM-ID. P. PROCEDURE DIVISION.`，没有它时是头，有它时是注释。`"0"` 和 `"21"` 以外的 `FILETYPE`（HRCDRHCDIR37）被拒绝，因为这里没有实现其他格式的文件；`"21"` 见 [execution.md](execution.md#micro-focus-的文件处理器配置)。
- Micro Focus 的 `ASSIGN-PRINTER` 带空值时（HRCDRHCDIR1E；12.0 的 sej1742953123279），没有文件名的 `ASSIGN TO PRINTER` 的文件以其 `SELECT` 命名，已实现。`SELECT PRTOUT ASSIGN TO PRINTER` 写入 `PRTOUT`。
  - 写法：`ASSIGN-PRINTER()` 用于所有版本，`ASSIGN-PRINTER""` 从 2.3 Update 1 起可用；在此之前 `""` 被拒绝。
  - `PRINT-EXT"ext"`（HRCDRHCDIR58）只给这个名称加上 `.ext`，大小写照原样。`NOPRINT-EXT` 是默认值。
  - 子句中的名称优先（HRLHLHPDF209）：文字，或数据项；程序没有声明时由编译器生成（见 [execution.md](execution.md)）。此时这两个指令不起作用。有多个名称时第一个有效，其余只是注释（HRLHLHPDF209 的一般规则）。没有 `PRINTER` 的子句也是如此，`EXTERNAL` 和 `DYNAMIC` 之后也一样；其余名称不必声明。
  - 数据项可以限定，例如 `N OF G`（"All data-names can be qualified"，HRLHLHPDF209）：在 `PRINTER` 之后、其他设备之后和没有设备时都可以。
  - 名称之前的 `DISK`、`DISK FILE`、`KEYBOARD` 和 `DISPLAY` 被忽略（HRLHLHPDF209；Object COBOL 4.1 的 lrpdf2），在 `EXTERNAL` 和 `DYNAMIC` 之后也一样，那里的 `PRINTER` 也是如此。文件的组织由其他子句和 `SEQUENTIAL` 决定。
    - Object COBOL 4.1 和 Server Express 2.0 到 5.1（也包括级别 10 和 11）中的 `KEYBOARD` 和 `DISPLAY`：设备一章说文件是行顺序文件（prdevc），与语言参考不一致。这是点 `UFI029`：默认拒绝，`unguaranteed` 时为行顺序文件。有 `ORGANIZATION LINE SEQUENTIAL` 或 `SEQUENTIAL"LINE"` 时两者一致，可以运行。
    - 两种页面都没有的版本，按有页面的最近版本处理：3.2 之前的版本按 3.2（其页面是 1994 年的 COBOL for UNIX），级别 15 按 14。在这些版本中该词被忽略。级别 13 和 14 有 REUZE Developer 6.0d 的页面（lhpdf209），它同样忽略该词。单独的级别 12 代表 Net Express 5.1。
    - 被拒绝的：相对或索引文件的 `KEYBOARD`、`DISPLAY` 和 `FILE`，以及排序文件的任何设备，因为它们的格式中没有这个词（HRLHLHPDF209 的图；排序文件的格式 5 没有设备）；`EXTERNAL` 之后的限定名称，那里只能是一个 COBOL 单词（BKFHFHNAMES006）。
    - `DISK FROM` 数据项：每次 `OPEN` 时，文件的名称是该数据项中的值，与 `ASSIGN` 指令无关；数据项全为空格时，是 `SELECT` 之后的名称（HRLHLHPDF209）。数据项必须已声明。运行之前被拒绝的：同时写有 `VALUE OF FILE-ID`（HRLHLHPDF40S），以及排序文件。
    - 没有名称的 `DISK` 使用 [`VALUE OF FILE-ID`](../../using/file-id.md) 中的名称（HRLHLHPDF209）；没有该子句时，文件以其 `SELECT` 的名称命名，字母为大写（Object COBOL 4.1 的 fhname）。没有名称的 `EXTERNAL DISK` 和 `DYNAMIC DISK` 与此相同。
    - `LINE ADVANCING FILE` 使文件成为行推进文件，与 `SEQUENTIAL"ADVANCING"` 相同（HRLHLHPDF209）。
    - 尚未支持：没有名称的 `DISK FILE`、`FILE`、`KEYBOARD` 和 `DISPLAY`，以及 `MULTIPLE REEL`。
  - `ASSIGN-PRINTER"filename"` 写入它所指定的文件，名称可以带路径和扩展名，适用于每个版本和每个平台。名称按原样使用，与写在 `PRINTER` 之后的文字相同，文件名映射也适用于它。这时两个没有名称的文件是同一个文件，与下文的 `LPT1` 一样。
  - 文件名映射（`dd_`、`COBDATA`）适用于这个名称（BKCGCGRMCIS002F004），包括其扩展名：带 `PRINT-EXT"PRN"` 的 `PRTOUT` 由 `dd_PRTOUT.PRN` 映射，而不是 `dd_PRTOUT`（HRCDRHCDIR58、BKFHFHNAMEU002）。
  - 两个指令都从其 `$SET` 起生效，也可以写在两个 `SELECT` 之间。
  - 无论有没有名称，`ASSIGN TO PRINTER` 都使文件成为打印机顺序文件（BKFHFHORGSS006、HHFLCHFILE0F），字节与上文的 `SEQUENTIAL"ADVANCING"` 相同。排序、索引、相对和行顺序文件，以及 `LINAGE` 和 `REPORT`，与它一起使用时被拒绝。`ADV` 和 `NOADV` 没有作用（HRCDRHCDIR7J）。
  - 没有实现按操作系统上限截断过长的名称。名称在 UTF-8 中最多 128 字节（`IDENTIFIERLEN`，GUID-E0DE015B），低于 Linux 和 Windows 的 255。只有在没有 `IDENTIFIERLEN` 的版本中，ISO-2022-JP 的源程序的名称因转义序列可能更长，这时被拒绝。
  - 默认的 `NOASSIGN-PRINTER` 下，没有名称的子句取决于规则的平台：
    - UNIX：当前目录中的文件 `LPT1`（Server Express 2.0 的 prdevc 15.2.3），由 `dd_LPT1` 和文件名映射的其他步骤映射（BKCGCGRMCIS002F004）。COBOL 3.2、Object COBOL 4.1、Server Express 2.0 和 4.0 SP2、Visual COBOL 8.0、Enterprise Developer 11.0 的页面这样说明；其他版本（包括 12.0）是由此推断的。两个没有名称的文件是同一个 `LPT1`：先后打开时，第二个的 `OPEN OUTPUT` 替换第一个写入的内容，`OPEN EXTEND` 则追加。`dd_LPT1=">lp"` 是到打印假脱机程序的管道（BKFHFHNAMES012），见 [Micro Focus 的管道](execution.md#micro-focus-的管道)。`PRINT-EXT` 和用于 `DISPLAY UPON PRINTER` 的 `COBPRINTER` 不起作用。
    - Windows：被拒绝，因为输出送到设备 `LST:`（HRCDRHCDIR1E）。
    - 平台未知：被拒绝，并说明如何指定平台。
  - `PRINTER-1` 是第二台打印机（HRLHLHPDF209），已支持：没有名称时，在 UNIX 上是文件 `LPT2`，由 `dd_LPT2` 映射（prdevc 的 15.2.3），在 Windows 上和平台未知时被拒绝；有名称时与 `PRINTER` 相同。没有页面说明 `ASSIGN-PRINTER` 是否也给它的文件命名，这是点 `UFI023`，`unguaranteed` 按 `PRINTER` 处理。`PRINTER-2` 不存在，它只是一个普通的数据项。
  - 被拒绝的：不带值或引号中只有空格的 `ASSIGN-PRINTER`，值为空的 `PRINT-EXT`（例如 `PRINT-EXT("")`），以及带 `ASSIGN"EXTERNAL"` 时 `PRINTER` 之后的第一个名称带 `OF` 或 `IN`，因为没有页面说明限定词在那里的作用：这是点 `UFI026`，每一级都拒绝。
  - 有三点没有页面说明，已作为点登记：`SELECT` 的名称含小写字母时的大小写（`UFI016`；`unguaranteed` 照原样使用），带 `ASSIGN"EXTERNAL"` 时的连字符（`UFI017`），以及 `PRINT-EXT` 含句点、分隔符、冒号或空格或使名称超过 255 字节（`UFI018`）。后两点每一级都拒绝。
  - Java 和编译后的程序行为相同。测试：`crates/cobaltite-interp/tests/mf_assign_printer.rs`，`crates/cobaltite-java/tests/micro_focus.rs` 的 `assign_printer_*`，`apps/cobaltite-cli` 的 `tests/compile/assign-printer-mf.cbl`、`assign-printer-case-mf.cbl`、`assign-printer-lpt1-mf.cbl`、`assign-printer-file-mf.cbl`、`assign-several-mf.cbl`、`assign-device-mf.cbl` 和 `assign-console-ufi029-mf.cbl`。
- Micro Focus 的 `DEFAULTBYTE"n"`（HRCDRHCDIR2L）：工作存储节中没有 `VALUE` 的每个字节（包括任何 `USAGE` 的数字、索引和 `EXTERNAL` 记录）、文件记录区开始时的每个字节（HRLHLHCPRO01U052），以及有 `FDCLEAR` 时 `WRITE` 之后记录区的每个字节，都是字节 `n`（0 到 254），原样使用，与数据的字符集无关：页面说 EBCDIC 的空格用 `DEFAULTBYTE"64"`。默认是 `DEFAULTBYTE"32"`，`"0"` 时数据为 `LOW-VALUES`。规则 `run.data-without-value` 以数字的形式接受这样的字节。
- Micro Focus 的 `DISPLAY-AT"fore back"`（GUID-3EEF8A6D）：带 `AT`（或其他指定位置的短语）、且既没有 `FOREGROUND-COLOR` 也没有 `BACKGROUND-COLOR` 的 `DISPLAY` 和 `ACCEPT` 取这两个颜色（0 到 15）。两者都指定的保持原样；不指定位置的语句和屏幕节的项不受影响。只指定其中一个时拒绝，因为页面没有说那时另一个是否取自该指令。默认的 `NODISPLAY-AT` 取消它。
- Micro Focus 的 `AUTOLOCK`、`WRITELOCK`、两者合一的 `FILESHARE`、`DETECTLOCK` 和 `RETRYLOCK`（HRCDRHCDIR1F、HRCDRHCDIR7C、HRCDRHCDIR36、HRCDRHCDIR2N、HRCDRHCDIR5P）在运行单元的两个文件打开同一路径时起作用：见 [同一路径上打开的两个 Micro Focus 文件](execution.md#同一路径上打开的两个-micro-focus-文件)和 [Micro Focus 的记录锁](execution.md#micro-focus-的记录锁)。对只打开一次的文件，它们不改变任何东西。
- Micro Focus 的 `WRITETHROUGH` 或 `WRITETHRU`（HRCDRHCDIR7D；12.0 的 deo1742953124871）：每个 `WRITE`、`REWRITE` 和 `DELETE` 在结束之前就把改动写到磁盘上，写不了时由它自己给出状态。它对其后的 `SELECT` 所述的文件起作用，写在两个 `SELECT` 之间的 `$SET` 中也可以。见[直接写入磁盘](execution.md#writing-through)。
- Micro Focus 中作为无效果接受：
  - `GNTLITLINKSTD`（32 位 x86 上 `.gnt` 文件中的调用约定 8，GUID-941DC9BB、HRCDRHCDIR0H）。
  - `FCDALIGN`（`SYSIN`、`SYSOUT`、`SYSPUNCH` 的 FCD 如何对齐，GUID-333747C2）。
  - 默认值 `EBC-COL-SEQ"1"` 和 `SORTTYPE"DFSORT"`（GUID-AFB39961、GUID-F509BF2B）。
  - `DISPLAY-PICU`（GUID-D7ABC936，8.0 起），因为 Micro Focus 从 6.0 起才有的 `PIC U` 项会被拒绝（见[那里](national-dbcs.md#utf-8-items-of-micro-focus)）。
  - 默认值 `METHODDEFAULT"reference"`、`NOCHECKREFMOD`、`NOMAINFRAME-FLOATING-POINT` 和 `NOFCDCAT`。

  - `P64` 和 `NOP64` 被接受（见上文 Micro Focus 的地址）。
- 拒绝：
  - `EBC-COL-SEQ"2"`（`MFCODESET` 所设代码集表的顺序）。
  - `SORTTYPE"SYNCSORT"`（页面只给出名字）。
  - `METHODDEFAULT"value"` 和 `MAINFRAME-FLOATING-POINT`（页面说只用于 JVM COBOL）。
  - `CHECKREFMOD`，理由按其产品的页面给出（GUID-874F9C72；测试为 options.rs 的 `micro_focus_checkrefmod_reason_by_product_guid_874f9c72`）：
    - 2.2 之前：没有这个指令，Enterprise Developer 2.1 的指令列表（HRCDRHCDIR0W）中没有它；`NOCHECKREFMOD` 也拒绝。
    - 2.2 到 2.3、`MF:LEVEL-16` 和 `MF:LEVEL-17`：2.3 的页面没有限制，但没有说明检查失败时怎样：这是 `UDI008` 点（[unspecified-behaviour.md](../../unspecified-behaviour.md)），策略的所有级别都拒绝。
    - 2.3 Update 1 到 5.0、`MF:LEVEL-18` 到 `MF:LEVEL-20`：只用于托管 COBOL（2.3 Update 1 和 2 的 GUID-874F9C72，3.0、4.0 和 5.0 的 HRCDRHCDIR0D）。
    - 6.0 及以后，以及 `MF`：只用于 JVM COBOL（6.0 到 10.0 的 HRCDRHCDIR0D，11.0 的页面）。
  - `FCDCAT`（GUID-9803B53C，使用 Enterprise Server 的目录）。
- `PROTOTYPE`（HRCDRHCDIR7K）决定如何对照[调用原型](execution.md#call-prototypes-of-micro-focus)检查 `CALL`。一个值可以含一个检查级别、`OPTIONAL` 和 `REQUIRED` 之一，以及一个严重级别；没有写的取默认值。
- Micro Focus 的 `ZWB` 只是把 `HOST-NUMCOMPARE` 适用的比较缩小到无符号项的比较（Server Express 2.0 的 cyadir；Visual COBOL 11.0 只说它不是给用户用的，HRCDRHCDIR9B），而 `HOST-NUMCOMPARE` 在它可能适用的任何比较处都会使程序停止，所以 `ZWB` 被接受且没有效果。`SYSPUNCH"n"`（HRCDRHCDIR7I）只是 `SYSPUNCH` 的记录长度，而 `DISPLAY UPON SYSPUNCH` 会被拒绝，所以它也被接受且没有效果。
- <a id="cobfstatconv"></a>Micro Focus 的 `COBFSTATCONV`（HRCDRHCDIR1W；Server Express 2.0 和 Object COBOL 4.1 的 cyadir）被接受。它只通过另行指定的模块改变文件状态，而这里不调用该模块。所以，含有用它编译的程序的运行要么保持原有的状态，要么被拒绝，在 run、编译后的程序和 Java 中都是如此（[处理办法](../../using/input/README.md#converted-file-statuses)）：

  | 由什么指定模块 | 结果 |
  | --- | --- |
  | 没有指定 | 状态与没有该指令时相同 |
  | 运行开始时的环境变量 `COBFSTATCONV`，包括由运行时配置文件的 `setenv` 设定的 | 在第一条语句之前拒绝；空值视为没有指定 |
  | 输入描述的 `environment` 中的该变量 | 在第一条语句之前拒绝；`false` 和空值视为没有指定 |
  | 由程序设定的该变量（Object COBOL 4.1 的 fhstat 4.6.1） | 在该语句处拒绝 |
  | 文件处理程序配置文件的 `CONVERTSTATUS`（HRFLRHEXFH0V、BKFHFHFSTAS007） | 在第一条语句之前拒绝，没有该指令时也一样 |

  - `setenv` 在 Java 中不起作用：由 `COBCONFIG` 指定的运行时配置文件用于本机 COBOL。JVM COBOL 使用的是 `COBCONFIGJVM`（HRRTRHRTCF01），设定了它时 Java 拒绝运行。
  - Java 只知道一起翻译的程序。单独翻译的、有该指令的程序在被调用时拒绝，在它自己的第一条语句之前；此前的程序所做的仍然保留。
  - 用默认的 `NOCOBFSTATCONV` 编译的程序无论该变量是什么都能运行，除非同一运行中的另一个程序有该指令。
  - 测试：options.rs 中的 `file_status_conversion_hrcdrhcdir1w`，cobaltite-interp 和 cobaltite-java 中的 `file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007`，cobaltite-java 中的 `file_status_conversion_without_main_hrcdrhcdir1w`，two_runs.rs 中的 `converted_statuses_of_the_guide_hrcdrhcdir1w_hrflrhexfh0v`，以及编译测试 `cobfstatconv-mf`、`cobfstatconv-variable-mf`、`cobfstatconv-described-mf`、`cobfstatconv-set-mf` 和 `extfh-convertstatus-mf`。
- <a id="hostfd"></a>Micro Focus 的 `HOSTFD`（HRCDRHCDIR8S）被接受。文件的记录区只在文件打开期间存在，EXTERNAL 文件、SORT 文件和 SAME RECORD AREA 的文件除外。没有页面说明或称其未定义的地方各是一个点，默认拒绝；`unguaranteed` 按没有 `HOSTFD` 一样使用记录区（[做法](../../using/input/README.md#record-areas-of-files-while-open-micro-focus)）：

  | 点 | 没有页面说明的地方 | 做法 |
  | --- | --- | --- |
  | `UFI039` | 在文件未打开时使用记录区中的数据项：在 `OPEN` 之前或 `CLOSE` 之后访问“可能”出现 COBRT203 或 COBRT114（HRERRHRERR2B、4D），它们只把不存在的记录区列为可能的原因之一 | 在语句处拒绝；`unguaranteed` 使用记录区。对已关闭文件的 `READ`、`WRITE` 等保持状态 47、48 或 49 |
  | `UFI040` | 使用记录区中自成功 `OPEN` 以来没有任何内容填入的字节：没有页面说明 `OPEN` 之后记录区里有什么 | 在语句处拒绝；`unguaranteed` 按字节的实际内容使用。`INITIALIZE` 不会填入 `FILLER` |
  | `UFI041` | 使用 `READ` 得到的记录比记录区短时记录之后的字节：`READ` 的说明称其未定义（Enterprise Developer 2.1 的 HRLHLHPDFB02） | 在语句处拒绝；`unguaranteed` 时那里是空格 |

  - 以不跟踪的方式访问记录区的语句在执行任何内容之前拒绝，除非三个点都是 `unguaranteed`：对其中数据项取 `ADDRESS OF`、`UNSTRING` 到其中数据项、按引用 `CALL` 其中数据项、带其中数据项的屏幕、EXEC CICS、EXEC DLI、INVOKE、XML 或 JSON 语句、包含程序中使用的外层程序的 GLOBAL 文件、SELECT 和 FD 子句在其中命名的数据项（FILE STATUS、RELATIVE KEY、RECORD DEPENDING ON、LINAGE、ASSIGN 命名的数据项），以及其中的 DECLARE CURSOR 宿主变量。
  - 因为没有可为 Micro Focus 测量的来源，`measured` 拒绝这些点。
  - 测试：options.rs 的 `record_areas_while_open_hrcdrhcdir8s`，cobaltite-interp 和 cobaltite-java 的 `area_outside_open_is_ufi039_hrcdrhcdir8s`、`area_after_open_is_ufi040_hrcdrhcdir8s`、`external_and_same_record_area_are_not_affected_hrcdrhcdir8s`、`statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`、`initialize_leaves_filler_undefined_hrcdrhcdir8s`、`rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03` 和 `hostfd_refuses_what_is_not_followed_hrcdrhcdir8s`，以及编译测试 `hostfd-ufi039-mf`、`hostfd-ufi040-mf`、`hostfd-ufi041-mf`、`hostfd-ufi041-unguaranteed-mf`、`hostfd-unguaranteed-mf` 和 `hostfd-status-mf`。
- Micro Focus 的 `INDD` 和 `OUTDD`（HRCDRHCDIR3O、4Z；Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir）使 `ACCEPT` 和 `DISPLAY` 读写一个文件。[`ACCEPT` 会读该文件](#从-indd-的文件-accept)。[`DISPLAY` 会写该文件](#display-写到-outdd-的文件)，写成文本行；`R` 的记录被拒绝（`UDI030`），因为没有哪个版本说明其排列。
- Micro Focus 的 `ARITHMETIC"VSC2"`、`"ENTCOBOL"` 和 `"OS390"`（Visual COBOL 8.0 日文版的 HRCDRHCDIR1A；Enterprise Developer 2.1 英文版的 HRLHLPDF603S005（下文引用的是这一页），以及 Visual COBOL 8.0 日文版的同一页）：大型机的中间结果。`"VSC2"` 是 Enterprise COBOL 的 `ARITH(COMPAT)`，即 “the same results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1”（其 6.4 迁移指南的表 24）；另外两个是 31 位的，同 `ARITH(EXTEND)`。中间结果在小数点前或后超过 18 位时，以及在浮点数中，Micro Focus 不再像大型机那样截断，所以带这些指令时这样的表达式会被拒绝。
- Micro Focus 的 `ARITHMETIC"OSVS"`：OS/VS COBOL 的中间结果（`run.arithmetic = "os-vs"`）。Enterprise Developer 2.1 的 HRLHLPDF603S005 说这些规则 “are documented in appendices of the IBM VS COBOL for OS/VS manual”，即 IBM VS COBOL for OS/VS 第 2.4 版，GC26-3857-3（1983）的附录 D “Intermediate Results”，第 419 至 421 页。附录没有说明的情况一律拒绝。cobaltite-interp 的 `micro_focus.rs` 中的测试 `os_vs_arithmetic` 固定了下面每一点。
  - 小数点前的位数：取中间结果可能的最大值的位数。数据项按其图像的值计（9V99 为 9.99），文字按其本身的值计，除数按其不为零的最小值计（第 420 页）。所以 `L PIC 9(18)` 时 `L * 1` 有 18 位，而 VS COBOL II 算作 19 位。
  - 小数点后的位数：`+` 和 `-` 取 d1 与 d2 中较大者，`*` 为 d1 + d2，`/` 为 dmax，以整数文字 n 为指数的 `**` 为 d1 × n（第 420 页）。VS COBOL II 的商在 d1 − d2 大于 dmax 时保留 d1 − d2 位小数。
  - 图 105（第 421 页）与 VS COBOL II 一样把它们截断到 30 位。扫描件的文字层把该图识别错了，这里按页面图像读取。
  - 最后一个运算直接存入接收项，如第 420 页例子中的 “ADD ir5 TO ir1 yielding Y”。有多个接收项或没有接收项（条件）时，它也产生中间结果。存入接收项不是中间结果，所以图 105 及其 30 位对它都不适用。
  - 只有一对操作数的语句 “when the TRUNC option is specified for COMPUTATIONAL items” 时产生中间结果（第 419 页）。测试 `os_vs_single_pair` 固定了这一点。
    - TRUNC 把存入 COMPUTATIONAL（二进制）接收字段的值截到其图像（第 67 页），Micro Focus 的默认值 `TRUNC"ANSI"` 对 `COMP` 数据项也是如此。所以存入这种数据项的一对操作数按上述规则作为中间结果计算。
    - 第 419 页没有说明存入其他接收项时 `COMP` 操作数是否也算：只有两种读法存入的值相同时才执行，否则拒绝。
    - 商为这种数据项的带 `REMAINDER` 的 `DIVIDE`，在中间结果会存入不同的值时拒绝，因为商是连同余数一起为接收项计算的。余数由截到其接收项的商算出（HRLHLHPDF80E；第 170 页），中间结果的位数更多时也是如此。
    - 一对操作数按语句计数：`B ** 3` 是一对，尽管它按乘积计算。
  - 与 `"VSC2"` 一样，小数点前或后超过 18 位以及浮点数会被拒绝（HRLHLPDF603S005）。对于存入接收项（不是中间结果），该页同样没有说明 Micro Focus 如何计算超过 18 位的情况。
  - 因附录没有说明会怎样而拒绝的有：图 105 截掉小数点前的位数；小数点前的位数不确定时图 105 截掉小数，即在减法或带符号数的加法之后（取各最大值之和，还是结果能取到的最大值），或者有 `ROUNDED` “may” 增加的一位整数时（第 419 页）；把 `ROUNDED` 的那一位小数计入 dmax 会改变某个中间结果时的 `ROUNDED`；指数不是 1 至 30 的整数文字的 `**`（第 420 页给出这种幂有 dmax 位小数，但没有说明其值如何计算）；内部函数及其经过运算的参数，因为 OS/VS COBOL 没有内部函数；能容纳比其图像更多位数的数据项，例如 `COMP-5`；以浮点数据项为接收项的表达式。
  - Enterprise COBOL 6.4 的 Migration Guide 补充说 `MULTIPLY` 和 `DIVIDE` 的 `ON SIZE ERROR` 也作用于中间结果。这里没有中间结果会过大，因为图 105 截掉小数点前位数的情况都被拒绝。
  - Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir 只说 “Truncate according to the rules of OS/VS COBOL”。
  - HRLHLPDF603S005 提到的另一本书，COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05，附录 A，第 559 至 567 页），给出的是 COBOL/370 及以后的规则，即 `"VSC2"`、`"ENTCOBOL"` 和 `"OS390"` 的规则，没有 OS/VS COBOL 的内容。
- Micro Focus 的 `NOSEG`（HRCDRHCDIR5V）：所有段号都视为 0，所以没有独立段，段中的 `ALTER` 保持其改变后的状态（`run.independent-segments = "as-left"`）。
- Micro Focus 的 `TRACE`（HRCDRHCDIR71）：带 `NOTRACE`（默认）时，`READY TRACE` 和 `RESET TRACE` 什么也不做。带 `TRACE` 时它们被拒绝，因为页面没有说明段落和节的名称如何显示。连同句点单独占一行时它们也是语句，句点会结束前面的 `IF`（HRLHLHDEBU08、HRLHLHDEBU09）；`ENTER` 是注释，它的句点也一样（HRLHLHPDF901），见[指南](../../using/directives.md#单独占一行的-ready-tracereset-trace-和-enter)。
- Micro Focus 的 `REPORT-LINE"n"`（HRCDRHCDIR5M）：报表的一行最长为 `n` 个字符，默认 256。更长的行被拒绝，因为没有手册说明它们会怎样。没有 `PAGE LIMIT` 的报表在其报表标题中有 `NEXT PAGE` 时，Micro Focus 下被拒绝，因为它用空行把一页填到这个界限。
- Micro Focus 的 `RECMODE"OSVS"`、`"VSC21"` 和 `"VSC22"`（Visual COBOL 8.0 的 HRCDRHCDIR5H）：只有所有记录都以同一长度描述时，文件的记录才是定长的；`RECORD CONTAINS n` 不会像在 `RECMODE"COBOL370"` 等之下那样使其定长（`run.files.record-contains = "by-records"`）。`RECMODE"RMCOBOL"` 也是如此，而且 `RECORD CONTAINS` 中的范围即使在所有记录都以同一长度描述时也使记录可变（`"by-records-or-range"`）。`RECMODE"V"` 时所有顺序文件的记录都是可变的，长度写在文件中，除非 `RECORDING MODE F` 使其定长（`"variable"`）。
- 因语法已具备它们所改变的内容而作为无效果接受：`OSVS`、`DOSVS`、`MVS`、`OS390`、`ENTCOBOL` 和 `COBOL370"n"` 保留这些编译器的字，它们的页面除了默认的 `DBSPACE` 和 `DBCS"3"` 外没有提到别的（HRCDRHCDIR4Y、8N、8Y、91、9D、8L），只是 `COBOL370` 还使 `PROCEDURE-POINTER` 项为 8 字节（见上文 Micro Focus 的地址）；`VSC2"n"` 保留 VS COBOL II 的字，并在 `"1"` 和 `"2"` 时去掉其 1.0 和 2.0 版所没有的语法（HRCDRHCDIR76）。`DBCS"n"` 和 `DBCSSOSI`（HRCDRHCDIR2I、8M）只说明 DBCS 字面量和数据项的写法，而它们在 Micro Focus 下被拒绝。
- Micro Focus 拒绝：`BS2000`（HRCDRHCDIR1K；Server Express 2.0 和 2.2 SP1 的 cyadir 相同），其页面只说它改变编译器的某些功能，没有说是哪些；“Siemens BS2000 COBOL Syntax Support”（Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01）列出了用它时行为不同的语法，这里不支持，其余则交给 Siemens 的手册；`SWITCH-TYPE"3"`（HRCDRHCDIR6V），用于 BS2000 COBOL 的开关 `TSW-n` 和 `USW-n`，需要 BS2000 的运行时附加组件，没有手册说明它。
- 在网上搜索了这里因手册说明不足而拒绝的 Micro Focus 指令（`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA`）；在哪里、用什么词搜索：查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-refused-directives-web)。找到的有：
  - `RTNCODE-TYPE` 和 `DPC-IN-DATA` 的页面（Visual COBOL 11.0 的 GUID-A34A0AD2、GUID-CBAA6E54），现已支持。
  - 关于 `COBFSTATCONV`，状态只由环境变量 `COBFSTATCONV` 指定的程序（16 位系统，Object COBOL 4.1 §4.6.1）或文件处理程序的选项 `CONVERTSTATUS`（Enterprise Developer 11.0 的 BKFHFHFSTAS007、HRFLRHEXFH0V；REUZE Developer 6.0d）转换，后者用 `hoststat` 给出 IBM 的状态，但哪里都没有列出这些状态，所以使用其中任何一个的运行都[被拒绝](#cobfstatconv)。
  - 关于 `HOSTFD`，COBRT114 和 COBRT203（HRERRHRERR2B、4D）只把不存在的记录区列为可能的原因之一，所以在 `OPEN` 之外访问记录区是点 `UFI039`。
  - 旧知识库中关于 `INDD` 的两篇文章（其中有 KB 3780）只说了其页面所说的内容。
  - 其他指令没有找到更多内容。
- Micro Focus 的 `TRUNCCALLNAME"n"`（HRCDRHCDIR99）：`CALL` 所调用的程序名，无论是文字还是数据项中的，都截为 `n` 个字符。手册没有说明同一源程序中的程序名是否也截断：某个这样的程序的名字与另一个名字被截断后相同，或者名字在一个能容纳截断后名字的数据项中时，该调用会被拒绝。名字超过 `n` 个字符的 `CANCEL` 和 `ENTRY` 会被拒绝，因为该页面只讲了 `CALL` 所调用的名字。
- Micro Focus 的 `DPC-IN-SUBSCRIPT`（HRCDRHCDIRCG）：使用 `DECIMAL-POINT IS COMMA` 时，下标中数字之间的逗号（如 `A(1,2)`）是小数点；这样的下标会被拒绝。逗号旁边有空格时它是分隔符，如 `A(1, 2)`。
- Micro Focus 的 `DPC-IN-DATA`（Visual COBOL 11.0 的 GUID-CBAA6E54）：使用 `DECIMAL-POINT IS COMMA` 时，用 `"XML"`（默认值）时 `XML GENERATE` 以逗号作小数点写出数字，用 `"JSON"` 时 `JSON GENERATE` 这样写，用 `"ALL"` 时两者都这样写，用 `NODPC-IN-DATA` 时两者都不这样写。对 IBM，`JSON GENERATE`“无论”有无该子句都写句点（Enterprise COBOL 6.4 的 Language Reference），而 `XML GENERATE` 中带小数的数字在 IBM 下仍然被拒绝。
- Micro Focus 的 `NOMF`（HRCDRHCDIR4E）：超过 30 个字符的名字会被拒绝，因为该页面说 `LANGLEVEL"10"` 及以下把数据名截为 30 个字符，却没说 `NOLANGLEVEL` 是哪个级别。
- Micro Focus 的 `LANGLEVEL"n"`、`MFLEVEL"n"` 和 `MF"n"`（HRCDRHCDIR4E）：接受从 1 到该版本级别的每个级别。
  - 它选择保留字；`"7"` 设置 `DBCS"2"`，更高的级别设置 `DBCS"3"` 和 `DBSPACE`。到 `"7"` 为止默认是 `NODBSPACE`（HRCDRHCDIR2J），之前或之后决定 `DBSPACE` 的指令优先。级别 8 和 9 的产品有[自己的规则](#各产品的-dbspace)。
  - 到 `"10"` 为止，超过 30 个字符的数据名被拒绝，因为该页面把它截断。级别 11 的产品除外：其页面没有这样说（cyadir），且其中的词可以有 31 个字符（lrclan）。
  - 级别 10 及以下的产品无论有什么指令，都拒绝超过 30 个字符的名称，文件名和过程名也一样：一个词 "not more than 30 characters"（Object COBOL 4.1 的 lrclan）。
  - 只有从 `"15"` 起，或有 `INITPTR` 时，`INITIALIZE` 才把指针和对象引用设为 `NULL`（[execution](execution.md)）。
  - 它不改变类别测试 `ALPHABETIC`：在默认的 `ANS85` 下小写字母属于字母（HRCDRHCDIR18、cyadir）。只有 `--dialect MF:LEVEL-1` 和 `MF:LEVEL-2` 不接受小写字母，因为 `MF"3"` 才加入（COBOL for UNIX for HP MPE/iX 的 compatibility-guide-90）。
  - 不带级别：级别 10 和 11 的产品为 `MF"10"`（cyadir），包括其保留字和 `DBSPACE`。其他产品中，若位于它可能改变的级别、`DBCS` 或 `DBSPACE` 之后，则被拒绝（[UDI070](../../unspecified-behaviour.md#已登记的点)）。
  - 列表中有 `MF` 或 `NOMF` 的 `DIALECT` 取代它之前的级别。
  - 拒绝：不是该版本级别的数；级别 10 和 11 时的 `"11"`，因为它需要 `EARLY-RELEASE`（Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir），以及 Net Express 3.0 和 3.1 的 `"11"`，因为没有找到其指令手册；第一行代码之后的该指令。
  - 测试：`micro_focus_levels_hrcdrhcdir4e_hrcdrhcdir2j`、`micro_focus_without_a_level_cyadir_hrcdrhcdir4e` 和 `micro_focus_pointers_by_level_hrlhlhpdf90b_guid_71314ec2`（cobaltite-rules）、`levels_of_micro_focus_hrcdrhcdir4e`（cobaltite-interp、cobaltite-java）。如何设置：[input](../../using/input/README.md#级别langlevelmflevel-和-mf)。
- Micro Focus 的 `FOLD-CALL-NAME"UPPER"`（HRCDRHCDIR3F）：`CALL` 和 `CANCEL` 使用的名字都是大写，反正没有 `CASE` 时就是这样。`FOLD-CALL-NAME"LOWER"` 把 `CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 的名字变为小写（规则 `run.program-names = "lower-case"`），因此带它的程序和不带它的程序按名字互相找不到，就像在文件名区分大小写的系统上一样。
- Micro Focus 的 `CASE`（HRCDRHCDIR1R）：不在其他程序中的程序的名字，以及 `ENTRY` 的名字，区分大小写（`run.program-names = "same-case-outside"`）。内含程序的名字从不区分大小写（Enterprise Developer 2.1 的 HRLHLHPDFX02）。
  - `platform = "unix"` 时，从级别 16 起和只写 `MF` 时它是默认值；其他情况下默认值是 `NOCASE`（[有什么变化](../../using/program-names.md#the-default-on-unix)）。
  - 与 `FOLD-CALL-NAME` 同时使用时，`CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 的名字与没有 `CASE` 时一样转换大小写。`SET … TO ENTRY` 中的名字保持原样（HRCDRHCDIR3F），并与转换后的名字比较（`"upper-case-but-set"`、`"lower-case-but-set"`）。
  - 名字按语句所在文件的指令处理，`ENTRY` 的名字也是如此。
- Micro Focus 的 `MFCOMMENT` 和 `NOMFCOMMENT`（HRCDRHCDIR4F）可以出现在任何位置：从那里起，第一列是 `*` 的行是注释行，或者不是。`SOURCEFORMAT"FREE"` 会设定 `NOMFCOMMENT`。第一列是小于空格的控制字符的行也是注释行（Visual COBOL 8.0 的 HRLHLHINTR01U905 和 HRLHLHCPRO01U979 中的序号，以及 Net Express 3.0 至 4.0 和 Server Express 2.0 的 `lrintr` 和 `lrcpro`）。其他方言不受影响（测试 `control_characters_by_sequence_numbers`）。
  - 第一列的制表符先由默认的 `SOURCETABSTOP`（HRCDRHCDIRCE）展开到其制表位，所以该行是程序文本，从该制表位开始；使用 `NO-SOURCETABSTOP` 时，制表符仍是一个小于空格的字符，该行是注释行。
  - 没有哪一页直接说明这个顺序。证据是间接的：Upgrading to Visual COBOL for Visual Studio 10.0 的“Building the project”（Upgrading_to_VC_for_VS_100.pdf 第 15 页；Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0 第 148–149 页是同样的文字；其 HTML 页是 GUID-66D06BD6）说，COBOL 的制表符宽 8 个字符而 IDE 的宽 4 个，所以代码行可能从序号区和指示区（第 1 到 7 列）开始，而不是从第 8 列开始；`SOURCETABSTOP(n)` 可以修正这一点，n 是编译时一个制表符展开成的空格数。可见各区是在制表符展开之后才区分的。
  - Visual COBOL 3.0 for Eclipse 日文版的 GUID-52F3D647 说法相同；据报告，Net Express 5.1 WP1 的 `rhcdirce`（“由检查器解析时”）也这样说，该页不在 reference/ 中。
  - 查过但对这个顺序没有说明的：HRLHLHINTR01U903、U904、U906、U907、U008 和 U999，HRLHLHCPRO01U065、U066、U070、U981 和 U989，`MFCOMMENT`，`SEQCHK`（HRCDRHCDIR5W），`RESEQ`（HRCDRHCDIR5O），`SOURCEFORMAT`（HRCDRHCDIR63），以及 Server Express 4.0 SP2 的兼容性指南。
- Micro Focus 的 `ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE` 和 `REMOVE` 从其所在位置起改变保留字，无论写在 `$SET` 中还是来自源程序之外（Visual COBOL 11.0 的 HRCDRHCDIR12、13、4C、50 和 5L，以及 Server Express 2.0 的 `cyadir.htm`）。`ADDRSV "w" ...` 保留一个或多个单词；`REMOVE "w" ...` 把它们从列表中去掉，使其可以作为名称。`ADDSYN "r" = "w"` 使一个非保留字代表保留字 `r`；`OVERRIDE` 对一对或多对单词这样做，并且此后 `r` 不再是保留字；`MAKESYN "r1" = "r2"` 使保留字 `r2` 代表 `r1`。`=` 两边必须有空格；`cob` 在其选项中接受的 `==` 在 `$SET` 中被拒绝。不是保留字的单词不能被取别名，保留字也不能作为 `ADDSYN` 或 `OVERRIDE` 的新单词；这样的指令是错误。这些没有与编译器比较过。规则中的 `[names.words]` 对 Micro Focus 也适用。

- **不起作用**的是那些用于列表、消息、速度或程序链接方式的选项，例如 `LIST`、`MAP` 和 `OPT`。它们是 [directives/MF.toml](../../../../crates/cobaltite-rules/directives/MF.toml) 中带 `nothing = true` 的形式。只有默认值与我们的做法一致的选项也在那里，例如 Micro Focus 的 `EBC-COL-SEQ"1"`。对 Micro Focus 而言，这类选项就是 `DIALECT"MF"` 的设置（HRCDRHCDIRB7），以及 Visual COBOL 11.0 手册中其他每个指令页面上给出的默认值，例如 `TERMPAGE` 或 `CANCEL`，只要它不依赖别的设置。
- **其他所有选项都会被** `run` 和 `java` **拒绝**，并给出其位置，无论是不受支持还是未知。`check` 对它们给出一条不确定的消息；但如果拒绝的是[手册未规定的行为](../../unspecified-behaviour.md)中登记的点，例如 2.3 的 CHECKREFMOD（`UDI008`，GUID-874F9C72），则是带其代码的 `unspecified` 类错误，`check` 以 1 退出。
- 对 IBM，选项作用于文件中的下一个程序，再下一个程序重新开始。对 Micro Focus 和 GnuCOBOL，选项对其后的所有程序都保持有效。在文件中出现得太晚、无法对其应作用的内容生效的选项，例如两个程序之间的 `$SET NOTRUNC`，会被拒绝。
- 一次运行中的各程序可以有不同的选项。每个程序按自己的选项行事。
- 按 6.4 版 Programming Guide（SC27-8714-03）中各自页面检查的 IBM 选项（测试 `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`）：
  - `CBL` 和 `PROCESS` 中的 `MDECK` 被拒绝："You cannot specify the MDECK option in a PROCESS (or CBL) statement"（第 386 页）。默认值 `NOMDECK` 被接受，与 `NOADATA` 和 `NOEXIT` 一样。
  - 默认值 `NOJAVAIOP`（`NOJIOP`）被接受，不起作用（第 379 页）。`JAVAIOP`（`JIOP`）仍被拒绝。
  - `CURRENCY` 为数字、`A B C D E G N P R S U V X Z` 之一或其小写、空格或 `* + - / , . ; ( ) " =` 之一时被拒绝，因为字面量不得是这些字符（第 358 页）。
  - `CURRENCY` 的字面量保留大小写：`CURRENCY('f')` 使符号为 `f`，而不是 `F`（第 358 页；测试 `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`）。它必须写在双引号或单引号中，因此 `CURRENCY(F)` 和表意常量被拒绝，以 null 结尾的字面量、DBCS 字面量和国家字面量也被拒绝。
  - 十六进制字面量被接受，因为该页允许它：`CURRENCY(X'24')` 是 `$`。其字节按源程序的编码解释为字符，与 `CURRENCY SIGN` 子句相同。在该编码中不是一个字符的字节被拒绝。
- `TRUNC(OPT)` 与 `TRUNC(STD)` 相同，但标记为 `open`：只有在数字能放进其 PICTURE 时结果才是确定的。
- `ARITH(EXTEND)` 以 31 位数字计算。浮点在该选项下会被拒绝，但按 `ARITH(COMPAT)` 方式计算之处除外（见下文）；不精确的乘方也会被拒绝。`COMBINED-DATETIME` 与 `INTDATE(LILIAN)` 一起使用时也会被拒绝。
- `cobaltite java` 拒绝 `ARITH(EXTEND)`。`DISPSIGN(SEP)` 可以翻译。
- `cobaltite java` 在读取或移入部分之处，与解释器一样执行 `SSRANGE(ZLEN)` 下的引用修饰（cobaltite-java 的测试 `ibm_parts_of_length_0` 比较两者）。在大小随 `OCCURS DEPENDING ON` 变化的组中，以及作为 `CALL` 的实参（BY REFERENCE 或 BY CONTENT）时，它拒绝这样的部分。Micro Focus 的 `SSRANGE"3"` 也是如此，该测试也检查它。
- 在 `SSRANGE(ZLEN)` 下，程序执行时引用修饰的长度可以为 0（6.4 版 Programming Guide 中的 "SSRANGE"）。其起始位置仍须在数据项内。这样的部分是一个零字符的数据项，各语句按其适用于任意大小数据项的规则处理它：从它 `MOVE` 时用空格填充目标（目标为数字时用零），向它 `MOVE` 不改变任何东西，比较时将其视为空格，`DISPLAY`、`STRING` 和 `INSPECT` 在其中找不到任何东西。字面量 0 作为长度无论如何都是错误的，因为 Language Reference 要求长度为正。否则长度必须至少为 1，不是时程序出错终止。`ABD` 和 `MSG` 只决定检查失败时发生什么，而在这里无论哪种情况都是错误。
- 在 `NODYNAM`（IBM 的默认值）下，用字面量 `CALL` 会使被调程序成为调用程序的一部分，`CANCEL` 对它不起作用。一个既以这种方式调用、又被动态调用（通过用数据项 `CALL` 或通过 `DYNAM`）的程序将会存在两份，在这种情况发生时会被拒绝。`SET` 为程序地址时，以同样方式查找程序。
- 在 `PGMNAME(COMPAT)`（IBM 的默认值）下，不在其他程序之中的程序的名称就是其模块的名称：大写，截取前 8 个字符，每个连字符变为 `0`，首字符不是字母时变为一个字母。`PGMNAME(LONGUPPER)` 不截断，`PGMNAME(LONGMIXED)` 按原样取自字面量：此时作为单词的 `PROGRAM-ID` 会被拒绝。无论该选项如何，动态调用和 `CANCEL` 都按模块名查找这样的程序。其他程序之中的程序的名称只用大写。
- 在 `QUALIFY(COMPAT)`（IBM 的默认值）下，名称必须按 1985 年标准的规则唯一，对其他编译器也是如此；cobc 3.2 在任何 `-std` 下都这样做。在 `QUALIFY(EXTEND)` 下，带有其所在全部组项名称的名称即指该数据项，即使另一个数据项在更多的名称中也包含这些名称。对 01 层数据项而言，就是其名称本身。
- 在 `NOZWB` 下，`USAGE DISPLAY` 的带符号整数与字符比较时按 `DISPLAY` 显示的样子进行，符号在某位数字中，因此可以与 `SPACES` 比较。在 `ZWB`（IBM 的默认值）下，比较时不带符号。PICTURE 中有 `P` 的数据项无论如何都会丢失符号；符号单独占一个字符的数据项在 `NOZWB` 下会被拒绝，因为手册没有说明此时比较的是什么。`cobaltite java` 在 `NOZWB` 下拒绝这样的比较。
- 在 `NOADV` 下，用 `ADVANCING` 写的文件的每条记录的第一个字节用于打印机控制字符，不写出。此时带 `LINAGE` 或 `REPORT` 的文件会被拒绝，因为手册没有说明其记录是否有该字节。
- `VLR` 用于长度不同的顺序文件、相对文件或索引文件的记录。在 `VLR(STANDARD)`（默认值）下，对于比程序的记录短或长的记录，`READ` 将 `FILE STATUS` 设为 04。在 `VLR(COMPAT)` 下，如果记录不符合 `RECORD VARYING FROM … TO …`，或在该子句未作说明时不符合程序的记录，则设为 04。这就是 6.4 版 Programming Guide 中 "VLR" 的表格。它也适用于相对文件和索引文件，因为 6.4 版 Language Reference 对每个 `READ` 都有这一规定（"READ statement notes"，以及 "File status key" 中的 04），6.4 版 Migration Guide 的表 11 对 VSAM 文件也给出 04。记录比记录区长的相对文件或索引文件在这里无法打开（39），因此记录永远不会被截断；手册对此没有更多说明。记录长度单一、每条记录前不带长度的顺序文件，仍然只对不完整的最后一条记录给出 04。
- 被拒绝的是 `NUMCHECK` 在针对二进制数据项时带 `ABD`：带 `BIN`、不带任何数据类型，或带多个类型而既无 `BIN` 也无 `NOBIN`，对这些情况 6.4 版 Programming Guide 中的 "NUMCHECK" 没有说明。二进制数据项（但不是 `COMP-5`）的数值位数多于其 PICTURE 时，在其作为发送项使用之处会使程序终止。手册没有说明是哪些用法：6.4 版 Language Reference 只说 2002 年标准定义了这些术语。没有说明的是：二进制数据项作为下标、在引用修饰中、作为 `OCCURS DEPENDING ON` 的对象、作为 `CALL` 的实参（那里的 "Restriction" 对 `BY REFERENCE` 只提到 `ZON` 和 `PAC`），或在 `PERFORM … TIMES` 和 `VARYING`、`SET`、`SEARCH` 和 `GO TO … DEPENDING ON` 中时是否被检查。在大型机不检查的某些地方进行检查，或者反之，会使程序在本应继续执行之处终止，或者反之。按同样的数据类型规则，针对区位十进制数或压缩十进制数带 `ABD` 的 `NUMCHECK` 也被拒绝。这样的无效数字在这里同样会使程序终止（上文的规则 `run.invalid-zoned`），但终止于读取其值之处，而不是 `NUMCHECK` 检查它之处：在每条语句之前检查每个发送项，带 `ALPHNUM` 时也检查移入数字的字母数字发送项，带 `LAX` 时某些值算作有效（6.4 版 Programming Guide 中的 "NUMCHECK"，SC27-8714-03，第 388-390 页）。`NUMCHECK` 带 `MSG` 时不起作用，因为它只增加一条消息。
- 手册也没有说明编译器会去掉 `NUMCHECK` 的哪些检查。因此，带这类数据的程序在运行时是否终止，取决于没有任何页面描述的分析，二进制数据项与区位或压缩十进制数据项都是如此。
  - 从 6.3 起，编译时发现的无效数据会给出错误级消息，"and the check is removed"，无论 `MSG` 还是 `ABD`（6.4 版 Migration Guide，GC27-8715-03，第 xl、172 页）。
  - "There may be fewer messages at higher OPT levels"（6.4 版 Programming Guide，第 389 页）。
  - 检索记录见 [evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove)。
- 在 `ARITH(EXTEND)` 下，接收项和操作数全部为 `COMP-1` 或 `COMP-2` 数据项、且没有乘法和乘方的算术语句会被执行。它以单精度或长精度计算，与 `ARITH(COMPAT)` 相同（6.4 版 Programming Guide 中的 "Floating-point data and intermediate results"，SC27-8714-03，第 800 页）。
  - 其中若有浮点字面量或外部浮点数据项，就成为扩展精度，会被拒绝。
  - cobaltite-interp 的测试 `ibm_extended_floats_sc27_8714_03_p800` 用两个选项比较这类语句。编译后的程序使用相同的下降；Java 整体拒绝 `ARITH(EXTEND)`。
- 被拒绝的是 `ARITH(EXTEND)` 下其他的浮点运算，包括与浮点字面量的比较，它以 128 位的十六进制浮点计算（6.4 版 Programming Guide 中的 "Intermediate results and arithmetic precision" 和 "Floating-point data and intermediate results"）。对此手册没有说明：每次运算的结果有多少位十六进制数字，以及如何舍入到这些位数；定点数据项从这样的数中获得多少位数字（"Conversions and precision" 对 `COMP-1` 给出 9 位、对 `COMP-2` 给出 18 位，对扩展精度则没有说明）；以及 `SQRT` 和 `LOG` 等浮点函数在扩展精度下的结果。在 `ARITH(COMPAT)` 下，运算结果取最接近的可表示数，如上文所述；而扩展精度下的函数需要的不止于此。

用 cobc 3.2 探明的情况：它接受 `$SET` 和 `>>SET` 之后的任何名称，而它不认识的名称，例如 `TRUNC`、`APOST` 和 `IBMCOMP`，不起作用。它忽略 `CBL`、`PROCESS` 和 `>>PROPAGATE`，并给出警告。我们也这样做。因此 `CBL` 或 `PROCESS` 行中的 `DEFINE` 不会给 `>>DEFINE … AS PARAMETER` 提供值（用 `-std=default`、`ibm` 和 `mf` 实测；测试 `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`）。读取器按给它的方言跳过该 `DEFINE` 以及 `NODEFINE`。以库方式调用时，若解析时没有给方言，或给的方言与规则所针对的不同，程序会被拒绝，而不是在它们被另作处理的情况下运行：GnuCOBOL 的规则下它们已生效时，IBM 的规则下它们被忽略时（6.4 版 Programming Guide，SC27-8714-03，第 360-361 页；测试 `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`）。我们不支持而它支持的内容会被拒绝：`ASSIGN` 的其他值，以及处理程序不是 `EXTFH` 的 `CALLFH`，此时每条文件语句都以 FCD3 调用该程序（GnuCOBOL 3.2 手册只有 "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"）。单独的 `CALLFH` 和 `CALLFH"EXTFH"` 被接受，因为 cobc 3.2 生成的代码与没有它们时相同（用 `-C` 实测）。`REMOVE` 被拒绝，因为 cobc 3.2 遇到任何 `REMOVE` 都会中止（在 Windows 上状态为 127，在 Linux 上为浮点异常）；见 [evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove)。`ADDRSV`、`ADDSYN`、`MAKESYN` 和 `OVERRIDE` 从其所在位置起改变保留字，在拷贝簿中以及对其后的程序也是如此。`COMP1"BINARY"` 使 `COMP-1` 成为与 `BINARY-SHORT SIGNED` 相同的数据项，其 PICTURE 不起作用；此时 `COMP-1` 组中带有 `PICTURE` 的数据项是错误，与 cobc 3.2 相同（实测；`GC+ACU` 和 `GC+RM` 也是如此；测试 `comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142`）；文件中最后一个 `COMP1` 对整个文件有效，无论它在何处（规则 `storage.comp-1`，`"float"` 或 `"binary-short"`）。`ASSIGN"EXTERNAL"` 和 `ASSIGN"DYNAMIC"` 对其后 `ASSIGN` 子句中的名称有效，在同一程序中也是如此，即使位于 `ASSIGN` 与名称之间，对其后的程序也有效。在 `ASSIGN"EXTERNAL"` 之后，这样的名称在未声明之处不会成为数据项。

## 可以运行的大型机方言

`DIALECT"VSC23"`、`"VSC24"`、`"COBOL370"` 至 `"COBOL372"`、`"ENTCOBOL"` 和 `"OS390"` 从 2.1 起可以运行，按各版本页面的列表设定指令（HRCDRHCDIRB3、B5、B9、BC）。用户需要改什么见[指南](../../using/directives.md#大型机方言)。

| 设定的指令 | 做法 |
| --- | --- |
| COBOL 3.2 及更早级别中的 `INDD`、`OUTDD`、`NOINDD` 和 `NOOUTDD` | 作为不存在的指令拒绝：它们从 Object COBOL 4.1 起才有（cyadir）。COBOL 3.2 的指令列表只有 `SYSIN`（COBOL for UNIX, MPE/iX 5.0 的 system-reference-2-44）。 |
| 带长度或种类的 `INDD`，从级别 14 到 2.2 Update 1 | 拒绝：那时它的值只有文件名（HRCDRHCDIR3O）。`INDD"SYSIN"` 可以接受。 |
| `INDD`（HRCDRHCDIR3O） | 不带 `FROM` 或来自 `SYSIN` 的 `ACCEPT` [读该文件](#从-indd-的文件-accept)：`SYSIN`，每条记录 80 字节的 EBCDIC；在 2.1 到 2.2 Update 1 中则是文本行。 |
| `OUTDD`（HRCDRHCDIR4Z） | 不带 `UPON` 或写到 `SYSOUT` 的 `DISPLAY` [写到文件](#display-写到-outdd-的文件) `SYSOUT`：2.1 到 2.2 Update 1 是文本行；之后是 121 字节的记录，在任何东西执行之前拒绝（`UDI030`），除非该点设为 `unguaranteed`。其他设备不使用该文件。`DIALECT` 后面的 `NOINDD` 和 `NOOUTDD` 会取消它们，写在前面则不起作用。 |
| 不带值的 `STICKY-LINKAGE`（HRCDRHCDIR6S）：2.1 至 2.2 Update 1，`"ENTCOBOL"` 和 `"OS390"` 除外 | 带参数的程序被拒绝（`UDI075`），因为其页面只有 `"1"` 和 `"2"`；在 `DIALECT` 后面写上其中一个即可。 |
| `"ENTCOBOL"` 的 `PRESERVECASE`：到 2.3 为止的默认值（HRCDRHCDIRC9） | `XML GENERATE` 的名称保留大小写，除非在 `DIALECT` 之前或之后给出 `NOPRESERVECASE`。 |
| `CHARSET"EBCDIC"`（HRCDRHCDIR1Q） | 与单独给出时相同。 |
| 对于 `cobaltite java` | 那里拒绝 `CHARSET"EBCDIC"`、`MAPNAME` 和 `NOTRUNC`，以及同名方言的 `ARITHMETIC"ENTCOBOL"` 和 `"OS390"`。在 `DIALECT` 后面写 `CHARSET"ASCII" NOMAPNAME TRUNC`，这两个方言再加 `ARITHMETIC"VSC2"`，就可以翻译。 |
| `FDCLEAR`（HRCDRHCDIR35），连同 `DEFAULTBYTE"0"` | 每次 `WRITE` 之后记录区是 `LOW-VALUES`，键无效时除外。 |
| `HOSTFD`（HRCDRHCDIR8S），在页面上有它的版本中 | 与单独给出时一样：记录区只在文件打开期间存在。 |
| `FCDCAT` | 省略，见上文。 |

`DISPSIGN`（GUID-D16C5A95）从 4.0 起存在（从 Server Express 到 Visual COBOL 12.0 的 Cumulative Changes，第 63 页），只在使用 IBM 大型机方言时起作用：

| 值 | `DISPLAY` 显示什么 |
| --- | --- |
| `"COMPAT"`，默认值 | 与大型机一样显示符号，同 IBM 的 `DISPSIGN(COMPAT)`：符号在最后一位数字里，`PIC S9(3)` 的 -12 显示为 `01K`。`cobaltite java` 拒绝它，因为 `CHARSET"EBCDIC"` 和 `SIGN"EBCDIC"` 都不翻译；`SEPARATE` 的符号可以显示。 |
| `"SEP"` | 符号在前面：`-012`、`+012`。 |
| `"ROCKET"`，从 11.0 起（gwe1742953112886） | 符号的位置取决于数据定义，与没有这类方言时相同：`012-`；带 `SIGN LEADING`、为 `COMP-3` 或二进制项时为 `-012`。 |

- `COMP` 比其 PICTURE 多显示一位数字，因为这些方言设定 `NOTRUNC`。
- 策略的每个级别都拒绝的有：使用 `SIGN"ASCII"` 时带符号的数的 `"COMPAT"`（`UDI076`），因为它的字节不是大型机的那个字母，`COMP`、`COMP-3` 和 `COMP-5` 也一样，它们先转换为 `USAGE DISPLAY`（HRLHLHPDF80D），但单独的符号除外；`SIGN TRAILING SEPARATE` 的 `"SEP"`（`UDI077`），因为页面说符号总在前面，而 Cumulative Changes（第 28 页）说位置取决于数据定义。
- 3.0 之前，以及没有这类方言时，符号是单独的字符（HRLHLHPDF80D）。在 3.0，使用这类方言时，`USAGE DISPLAY` 中包含在数字里的符号按存储的字符显示（Visual COBOL 3.0 的发行说明，2879364），二进制项的符号是单独的。
- 带符号的 `COMP-3`，在 4.0 之前使用这类方言时，或使用 `VSC2`、`OSVS`、`DOSVS`、`COBOL370`、`ENTCOBOL`、`MVS`、`OS390` 而没有 `DIALECT` 时，在运行之前被拒绝（[`UDT078`](../../unspecified-behaviour.md#已登记的点)），因为厂商的 KB 2315 说那里不显示符号，而手册说有单独的符号。[应该怎么做](../../using/numbers.md#使用大型机指令时的-comp-3)。
- `DISPSIGN` 的其他值被拒绝，`"ROCKET"` 在 11.0 之前也被拒绝。

在级别 11 至 15，所有大型机方言都被拒绝，因为这里只实现了 2.1 及以后的列表。

测试：cobaltite-interp 的 `micro_focus_dialects.rs` 中的 `mainframe_dialects_run_hrcdrhcdirb3_b5_b9_bc`、`display_with_outdd_hrcdrhcdir4z`、`accept_with_indd_hrcdrhcdir3o`、`sticky_linkage_without_a_value_hrcdrhcdir6s`、`signs_with_dispsign_guid_d16c5a95` 和 `dispsign_of_ascii_and_trailing_signs_guid_d16c5a95`，cobaltite-java 的 `mainframe_dialects_hrcdrhcdirb3_b5_b9_bc_guid_d16c5a95`，以及编译后的程序 `entcobol-mf` 和 `entcobol-sep-mf`，以及 `compile.rs` 中的 `mainframe_dialects_refused_when_compiling_as_run_does_hrcdrhcdir4z_hrcdrhcdir3o_hrcdrhcdir6s`；`directive_cases.txt` 中的程序 `mdn-040` 到 `mdn-069`。

## 从 INDD 的文件 ACCEPT

使用 Micro Focus 的 `INDD` 时，不带 `FROM`、来自 `SYSIN` 或其助记名的 `ACCEPT` 是对一个外部文件的 `READ`（HRCDRHCDIR3O）。`cobaltite run`、编译后的程序和 Java 的行为相同。

| 事项 | 做法 |
| --- | --- |
| 文件 | `INDD` 给出的名称，默认是 `SYSIN`，与其他外部文件名一样映射（环境中的 `dd_SYSIN`、`DD_SYSIN` 和 `SYSIN`）。第一个 `ACCEPT` 打开它；运行单元的所有程序接着读同一个文件 |
| 记录 | 默认 80 个字符；默认的 `L` 是文本行，需要[设置平台](../../using/copybooks.md#设置平台)（BKFHFHORGSS005），`R` 是该长度的记录，记录之间没有任何分隔。使用 `CHARSET"EBCDIC"` 时，`L` 从 ASCII 转换，`R` 是 EBCDIC |
| 比记录长的行 | 在 Object COBOL 4.1 中，丢弃该行的其余部分："larger records are truncated to these maximums"（cyadir 的 `SYSIN`，`INDD` 的默认值就是它的设置）。从 Net Express 3.0 和 Server Express 2.0 起没有页面这样说：与 `READ` 一样，运行在该处停止。对应的规则是 `run.files.longer-in-indd-outdd` |
| 较短的项 | 得到前面的字符，记录的其余部分被丢弃（HRLHLHPDF801） |
| 较长的项 | 继续读后面的记录，直到填满（HRLHLHPDF801） |
| 没有文件 | 运行在该 `ACCEPT` 处停止，给出 `OPEN` 的状态 35。无法为这个文件指定 `FILE STATUS` 或声明过程 |
| 文件末尾 | 没有页面说明：运行停止（`UDI078`）；使用 `unguaranteed` 时，没有读到的部分保持原值 |
| `COMP`、浮点、DBCS 和国家字符的项 | 与没有 `INDD` 时一样，在任何东西执行之前拒绝 |
| 指针、对象引用和位项 | 在任何东西执行之前拒绝，因为字符不是地址、对象或位 |
| 这种程序中使用 `RM` 时的 `EXIT PROGRAM` | 在任何东西执行之前拒绝：它关闭程序的文件，而没有页面说明是否也关闭外部文件 |
| 同一名称而长度或种类不同的程序 | 在 `CALL` 处拒绝，与其他有两种描述的 `EXTERNAL` 文件相同；`cobaltite java` 拒绝把它们一起翻译 |
| 级别 12 及以下，种类后面的 `A` 或 `E`（cyadir） | 接受。使用 `CHARSET"EBCDIC"` 时，拒绝 ASCII 的 `R` 和 EBCDIC 的 `L` |

其他设备、`NOINDD`、`DATE` 等与没有该指令时相同。测试：`apps/cobaltite-cli/tests/mf_indd.rs`、`accept_with_indd_hrcdrhcdir3o` 和 `accept_with_indd_hrcdrhcdir3o_udi078`。

## DISPLAY 写到 OUTDD 的文件

使用 Micro Focus 的 `OUTDD` 时，不带 `UPON`、或写到 `SYSOUT` 或其助记名的 `DISPLAY` 是对一个外部文件的 `WRITE`（HRCDRHCDIR4Z）。`cobaltite run`、编译后的程序和 Java 的行为相同。

| 要点 | 做什么 |
| --- | --- |
| 文件 | `OUTDD` 给出的名称，默认 `SYSOUT`，与其他外部文件名一样映射（环境中的 `dd_SYSOUT`、`DD_SYSOUT` 和 `SYSOUT`）。第一个 `DISPLAY` 打开它，不存在时创建；已有内容保留，文本写在其后。运行单元的所有程序写同一个文件 |
| 行 | 默认的 `L`：文本行，需要[设置平台](../../using/copybooks.md#设置平台)（BKFHFHORGSS005），默认最多 132 个字符，与其他行顺序文件一样不带行末空格。使用 `CHARSET"EBCDIC"` 时转换为 ASCII |
| 较长的文本 | 从 Net Express 3.0 和 Server Express 2.0 起，在后面的行中继续（HRLHLHPDF80D）。在 Object COBOL 4.1 中，丢弃其余部分："larger records are truncated to these maximums"（cyadir 的 `SYSIN`，`OUTDD` 的默认值就是它的设置）。对应的规则是 `run.files.longer-in-indd-outdd` |
| `WITH NO ADVANCING` | 下一个 `DISPLAY` 的文本接在同一行，被调用程序的也一样 |
| 之后运行就结束 | 没有页面说明：运行以给出该文本的错误结束（`UDI079`）；使用 `unguaranteed` 时该文本成为最后一行。发生运行时错误之后也一样，该文本在那个错误之前给出 |
| `R` | 没有页面说明其排列：在任何东西执行之前拒绝（`UDI030`）。使用 `unguaranteed` 时，121 长的记录有 120 个字符的文本，其他长度的记录能放多少就放多少，后面是空格 |
| 文件无法打开或写入 | 运行在该 `DISPLAY` 处以状态值停止。无法为该文件指定 `FILE STATUS` 或声明过程 |
| 对同一名称给出另一长度或种类的程序 | 在 `CALL` 处拒绝，与其他有两种描述的 `EXTERNAL` 文件一样；`cobaltite java` 拒绝把它们一起翻译 |
| 12 级及以下，种类之后的 `A` 或 `E`（cyadir） | 接受。使用 `CHARSET"EBCDIC"` 时，ASCII 的 `R` 和 EBCDIC 的 `L` 被拒绝 |
| 这种程序中使用 `RM` 时的 `EXIT PROGRAM` | 与 `INDD` 一样，在任何东西执行之前拒绝 |
| `EXHIBIT`，包括 `NAMED` 和 `CHANGED` | 与 `DISPLAY` 一样把它的一行写入该文件。记录为 121 字节时，在执行任何语句之前拒绝（`UDI030`） |
| 使用 `TRACE` 的 `READY TRACE` | 无论有没有 `OUTDD` 都不执行 |

其他设备和 `NOOUTDD` 与没有该指令时相同。测试：`apps/cobaltite-cli/tests/mf_outdd.rs`、`display_with_outdd_hrcdrhcdir4z`、`display_with_outdd_hrcdrhcdir4z_hrlhlhpdf80d` 和 `display_with_outdd_hrcdrhcdir4z_udi079_udi030`。

## 各产品的 DBSPACE

产品（`--dialect MF:LEVEL-8`）决定没有任何指令时的 `DBSPACE`，以及 `MF"n"` 是否改变它。检索记录见 [evidence](../../../evidence/micro-focus.md#dbspace-default-by-level)。

| 产品 | 默认 | `MF"n"`、`MFLEVEL"n"` |
| --- | --- | --- |
| 级别 7 及以前 | `NODBSPACE` | 不改变 |
| 级别 8（3.0 版） | `NODBSPACE` | 不改变 |
| 级别 9（3.1 版） | `DBSPACE` | 不改变 |
| 级别 10 及以后 | `DBSPACE` | 7 以上设置 `DBSPACE`；7 及以下默认为 `NODBSPACE` |

- 在每个产品中，`DBCS"2"`、`SAA`、不带值或值大于 1 的 `VSC2` 以及 `COBOL370` 都设置 `DBSPACE`（HRCDRHCDIR76、HRCDRHCDIR8L），从级别 12 起才有的 `ENTCOBOL`、`OS390` 和 `MVS` 也设置（HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y）；`VSC2"1"`、`DBCS"3"` 和 `XOPEN` 不设置。其后的 `NODBSPACE` 会取消它。其中多数也设置 `DBCS`（[哪个级别](national-dbcs.md)）。
- 在 `NODBSPACE` 下，源程序中的双字节空格也会变成两个单字节空格，除非设置了 `NOCONVSPACE`（[options.md](options.md)）。级别 8 及以前除外：`CONVSPACE` 从级别 9 才有，所以源程序保持不变，`$SET CONVSPACE` 和 `NOCONVSPACE` 被拒绝。
- 程序有什么变化：[使用指南](../../using/directive-results.md#级别-8-和-9-的产品的-dbspace)。
