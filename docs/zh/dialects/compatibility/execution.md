# 执行程序

[English](../../../dialects/compatibility/execution.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/execution.md)

本文是英文版 [`docs/dialects/compatibility/execution.md`](../../../dialects/compatibility/execution.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

`cobaltite run` 会拒绝（报错）含有任何不支持内容的程序。它遵循 `--dialect IBM`（默认）、`--dialect MF`、`--dialect GC` 或 `--dialect ISO:1985` 的规则，拒绝其他方言。

- IBM 和 Micro Focus 的规则来自其手册；GnuCOBOL 的规则是 cobc 3.2 在默认配置下的行为。关于标准，参见[上文](README.md#方言和版本)的 ¹¹。
- `--dialect RM` 有 RM/COBOL 的存储规则，以及 63 条执行规则中取自其手册的 36 条（[RM-run.toml](../../../../crates/cobaltite-rules/rules/RM-run.toml)）；其余规则（如中间结果保留多少位）手册未说明，因此其程序仍会被拒绝，并给出这些规则的名称。
- `--dialect HITACHI` 有取自其手册和手册所引用的标准的执行规则（[HITACHI-run.toml](../../../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[HITACHI.toml](../../../../crates/cobaltite-rules/rules/HITACHI.toml)）：程序按有值的规则执行；文件尚未支持，带文件的程序在文件规则有值之前被拒绝；依赖没有值的规则的内容会带名称和页码被拒绝。`run.communication` 为 `"none"`：Hitachi 的 `CD`、`SEND` 和 `RECEIVE` 属于 OpenTP1，其中只执行 `CALL` 接口（[input.md](../../using/input/README.md#opentp1)），并且要用其他方言（如 `MF`）的规则，不执行这些语句。
- `--dialect FUJITSU` 只有取自其手册的 `run.communication`（[FUJITSU-run.toml](../../../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）：它没有标准的通信模块。其余规则尚不清楚，因此其程序仍会被拒绝，并给出这些规则的名称。

IBM 与 GnuCOBOL 的不同之处列于 [run.rs](../../../../crates/cobaltite-rules/src/run.rs)。无效的数字和越界的下标对两者都会使程序出错终止，`USING` 或 `GIVING` 的文件无法读取或写入时也是如此，除非有针对该文件的 `USE` 过程（GnuCOBOL 除外，见 [sort-files.md](../../using/sort-files.md)）。只有在文件无法打开时，GnuCOBOL 才会将其略去，并在 `SORT-RETURN` 中放入 16。

使用 `--input` 时，输入来自描述它的文件，参见 [input.md](../../using/input/README.md)。该文件没有说明的内容即为错误。不使用它时，`CALL` 一个不在给定源程序之中的程序也是错误，除非有 `ON EXCEPTION`。

## BY VALUE 和 RETURNING

这是规则 `by-value`。凡 IBM 的手册或 cobc 未作定义之处，一律不作猜测：程序会被拒绝，或在 `CALL` 处出错终止。

| | IBM，依据其 Language Reference | GnuCOBOL，按 cobc 3.2 的做法 |
| --- | --- | --- |
| `BY VALUE` | 二进制数据项、`COMP-1`、`COMP-2`、单个字符（包括国家字符）、`LENGTH OF`、最多 9 位的整数作为 4 字节、浮点字面量作为 `COMP-2` | 任何数字，作为去掉小数点的 8 字节整数：-1.25 传递为 -125。对 `COMP-3` 和 `DISPLAY` 数据项，只使用其中的最后 4 个字节。`COMP-1` 和 `COMP-2` 按原样传递。其他任何数据项按 `BY CONTENT` 传递 |
| 形参 | 同样为 `BY VALUE`，大小和种类相同 | 同样为 `BY VALUE`，且为 `COMP-5`（可以更短），或相同的 `COMP-1` 或 `COMP-2` |
| `BY REFERENCE` 或 `BY CONTENT` 的数值字面量 | 拒绝 | 4 字节的 `COMP-5` 数据项，有小数或更大时为 8 字节 |
| `CALL ... RETURNING` | 另一程序头部中 `RETURNING` 之后的数据项，其描述须相同。它按 `MOVE` 的规则返回（Enterprise COBOL 6.5，第 332 页），所以编辑数据项会再编辑一次 | 另一程序的 `RETURN-CODE` |
| 程序改变了该数据项的下标时 | 程序返回时下标所指的元素：值按 `MOVE` 的规则传送，下标和长度 “evaluated immediately before the data is moved into that receiving field”（Enterprise COBOL 6.4 Language Reference 第 323 页和第 401 页） | 程序返回时下标所指的元素 |
| 头部中的 `RETURNING` | 在被调用且非嵌套的程序中 | 拒绝：cobc 不为该数据项分配存储，使用它会导致崩溃 |

对 RM/COBOL（`by-value = "giving-by-reference"`，RM/COBOL 12 的 Language Reference Manual 第 189-191 页和第 283 页）：没有 `BY VALUE`。`CALL` 和头部的 `GIVING` 或 `RETURNING` 是 `USING` 之后多出的一个 `BY REFERENCE` 实参；在头部它也可以在 `USING` 之前，其数据项须为 `LINKAGE SECTION` 中层号 01 或 77 且没有 `REDEFINES` 的数据项。`CALL` 的 `USING` 实参较少时，该数据项仍然对应 `GIVING` 的数据项。头部没有 `GIVING` 时，`CALL` 的数据项不变；`CALL` 没有 `GIVING` 时，头部的数据项只能作为 `ADDRESS OF` 的操作数，其值为 `NULL`。这些尚不能执行：对于 RM/COBOL，`run` 和编译后的程序拒绝所有 `CALL`，因为没有手册说明程序名是否区分大小写（`URR042`），也拒绝 `ADDRESS OF`，因为没有 `run.pointers` 的规则。Java 拒绝 RM/COBOL。

对 Micro Focus，依据其 Language Reference：

- 系统区的大小与地址相同：4 字节，在地址为 8 字节的规则下为 8 字节。两种大小在解释器和编译后的程序中都测过（`apps/cobaltite-cli/tests/compile` 中的 `giving-address-mf` 和 `giving-address-8-mf`，后者使用地址为 8 字节的规则）。
- `BY VALUE` 将数值字面量、`ZERO` 和 `LENGTH OF` 作为带符号的 `COMP-5` 传递，其字节数与系统区相同，不带小数点。形参是该大小的二进制数据项，`USAGE` 和 PICTURE 不限。数值字面量后面有 `SIZE` 时，具有该字节数，从 1 到系统区的大小。
- `BY VALUE` 的数值字面量可以占满其字节的所有位（HRLHLHPDF804）：1 个字节可容纳 -128 到 255。不带符号的形参得到的 255 是 255，得到的 -1 也是 255；带符号的形参把最高位作为符号。需要更多字节的字面量在运行之前被拒绝。
- 它将二进制数据项作为 `COMP-5` 传递。形参除 `USAGE` 外描述相同，`USAGE` 可以是 `BINARY`、`COMP`、`COMP-4`、`COMP-5` 或 `COMP-X`，字节按其顺序放入。
- 其他不超过系统区大小的数据项和字面量按原样传递，形参的描述须相同。字母数字字面量和国家字符字面量还须少于 8 个字符。
- 浮点数据项、更大的数据项以及数据项的一部分会被拒绝。
- 以 `BY REFERENCE` 或 `BY CONTENT` 传递的数值字面量是去掉小数点的 32 位整数：不为负时为 `COMP-X`，为负时为 `COMP`。形参必须具有相同的描述。地址为 8 字节时也是如此：Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF804 中这句话没有条件，而旁边关于 `BY VALUE` 的那句区分了 32 位和 64 位。Visual COBOL 和 Enterprise Developer 3.0、Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 在这里根本不允许数值字面量。
- NetCOBOL 的 `CALL` 参数中没有数值字面量（其 Language Reference 的 6.4.6，语法规则 8，V11.0 到 V12.2；V10.2 的 COBOL文法書 第 262 页和 V10.5 的第 264 页也是同样的规则）。因此 NetCOBOL 在那里会被拒绝。COBOL2002 以 `BY VALUE` 和 `BY CONTENT` 把数值常量作为 4 字节的二进制数传递，`BY REFERENCE` 不接受常量（拡張仕様編 的 25.4.5，使用の手引 手引編 的 17.1.3）；`BY CONTENT` 时与形参比较（[见下](README.md#constants-as-arguments-of-call-in-cobol2002)）。
- `GOBACK`、`EXIT PROGRAM` 和 `STOP RUN` 可以带 `GIVING` 或 `RETURNING`，两者等价。其值放入系统区，程序自身的 `RETURN-CODE` 保持不变。没有该短语时，系统区得到 `RETURN-CODE`，与 `MOVE` 到该大小的 `COMP-5` 所放入的相同。
  - 其后可以写（HRLHLHPDF907、HRLHLHPDF908、HRLHLHPDFC06）：整数、代替数字常量的 `ZERO`（HRLHLHCLANU014F004）、层号 78 的常量、数据项的 `LENGTH OF`，或数据项，数据项也可以带限定、下标或引用修改。`GOBACK` 和 `EXIT PROGRAM` 还接受数据项的 `ADDRESS OF` 和 `USAGE POINTER` 的数据项。其他常量或表意常量会被拒绝。
  - 数据项的大小必须与系统区相同。`GOBACK` 和 `EXIT PROGRAM` 之后的字母数字数据项可以更短，其字符位置数为 "as is required to hold the return value"（HRLHLHPDF907；示例 HRLHLHEXAM03）。数据项的一部分必须有系统区的大小；其长度由计算得出时（如 `E(1:N)`），如果长度不同，程序在该语句处结束。
  - `STOP RUN` 以该值结束运行，在被调用的程序中和在首部有 `RETURNING` 的程序中也是如此。最先运行的程序中的 `GOBACK` 与它相同（HRLHLHPDF908）。两者都在关闭文件之前取值，所以带 `HOSTFD` 时，该数据项可以在打开的文件的记录区中。
  - 最先运行的程序中的 `EXIT PROGRAM` 继续执行下一条语句，对操作数不作任何求值（HRLHLHPDF907）：不检查下标，形参也不必存在，除非 `EXITPROGRAM"GOBACK"` 使它成为 `GOBACK`。
  - 从 Visual COBOL 3.0 起，运行的状态的大小是 `RETURN-CODE` 的大小，由 `RTNCODE-SIZE` 给出（HRLHLHPDFC06、HRCDRHCDIR5S）。更早的手册以及 Server Express 和 Net Express 的手册没有提到这条指令：那里的数据项是 S9(9) `COMP-5`，或者大小与地址相同。`RETURN-CODE` 本身的每种大小都可以，与没有 `GIVING` 时一样 `MOVE` 到 `COMP-5`，在被其他程序调用的程序中也一样。
  - 程序返回给另一程序的内容的大小是地址的大小（HRLHLHPDF804）。只适合作为状态的数据项或整数，在被调用的程序中于该语句处结束运行；只适合返回给调用者的，在从该程序开始的运行之前就被拒绝。
  - 状态需要 `COMP-5` 数据项：HRLHLHPDFC06 要求操作系统所期望的类型和用法，没有说明其他类型和用法时系统得到什么。其他数字（包括 `PICTURE` 中有小数位或 `P` 的 `COMP-5` 数据项）、文本、组或数据项的一部分属于 [UCA041](../../unspecified-behaviour.md#已登记的点)：任何程序中的 `STOP RUN` 和最先运行的程序中的 `GOBACK` 都在运行任何内容之前被拒绝。只被调用的程序不受影响。指针在每个级别都被拒绝。应该改写成什么，见[用户指南](../../using/status.md)。
  - `STOP RUN` 的整数之后的 `SIZE` 会被拒绝：只有语法图中有它（HRLHLHPDFC20IMG）。
- 如果另一程序的头部没有 `RETURNING`，`CALL ... GIVING`（或 `RETURNING`，带或不带 `INTO`）需要一个大小与系统区相同的数据项，并得到系统区的字节。没有 `GIVING` 时，`RETURN-CODE` 得到程序返回的内容，如同对它进行 `MOVE`，不论其 `USAGE` 是什么。程序返回时，该数据项的类型和 `USAGE` 必须与对方返回的内容一致：整数或 `RETURN-CODE` 为 `COMP-5`，`ADDRESS OF` 为 `USAGE POINTER`，否则与 `GIVING` 之后的数据项相同。对于数字，只看 `USAGE`。否则运行以错误停止。`COMP-5` 和 `COMP-X` 靠字节顺序区分，因此在高位字节在前的机器上不行。另一程序有 `RETURNING` 时，两个数据项的描述必须相同，与 IBM 一样。
  - 返回给没有 `GIVING` 的 `CALL` 的字符必须是一个数字，数据项的一部分、指针或地址的字符也一样。否则运行以错误 163 结束。尚未支持：返回对象引用的程序，Java 会拒绝，因为对象引用在那里没有字节。
  - `GIVING` 之后的数据项，是 `CALL` 之前下标所指的那一个，不管程序怎样改变下标：ANSI X3.23-1985 4.3.8，第 IV-18 页（[证据](../../../evidence/README.md#subscript-of-returning)）。`run`、编译后的程序和 Java 都如此。如果程序设置了 `LINKAGE SECTION` 中数据项的地址，值放入该数据项在 `CALL` 之后所在的位置。如果程序的头部有 `RETURNING`，该数据项从 `CALL` 起就是头部数据项的存储区（HRLHLHDPF602）：值放入它在 `CALL` 时所在的位置，没有地址时运行在该处结束。Java 尚不支持把这种数据项的 `ADDRESS OF` 作为实参，会拒绝这样的程序。
  - `GIVING` 或 `RETURNING` 之后可以是数据项的一部分，如 `T(2:4)`：凡可以使用字母数字数据项的地方，都允许引用修改（HRLHLHCLANU045F005）。只设置这一部分，其起始位置按 `CALL` 之前的值。这一部分的大小须与返回的值相同，长度由数据项或表达式给出时，也按 `CALL` 之前的值：大小不同或超出数据项末尾时，运行在该处结束，不进入程序。`INVOKE` 的 `RETURNING` 之后也可以是数据项的一部分（HRLHLHPDF90D），类库的方法也一样，它们返回的内容可以比这一部分短。`INVOKE` 的数据项只确定一次：在类初始化之前，也在类库调用 "hash" 之类的方法之前。IBM 在 `CALL` 和 `INVOKE` 中都不允许使用数据项的一部分（Enterprise COBOL 6.4 Language Reference 第 323 和 364 页），cobc 3.2 在 `CALL` 中也不接受。
  - `GIVING` 之后的字母数字数据项可以比系统区短：它得到同样大小的字母数字数据项，或整数的前几个字节（HRLHLHPDF907、HRLHLHEXAM03）。大小不同时，运行在程序返回时结束。没有 `GIVING` 的 `CALL` 所调用的程序返回较短的数据项时，在任何级别下运行都会结束，因为没有页面说明 `RETURN-CODE` 得到的是其中的数还是其字符（[UCA050](../../unspecified-behaviour.md#已登记的点)）。
- 程序或方法首部的 `RETURNING` 数据项，用的就是 `CALL` 或 `INVOKE` 的 `RETURNING` 之后的数据项的存储：“the storage for the returning item is allocated in the activating source unit”（HRLHLHDPF602；较旧版本为 HRLHLHPDF307；[证据](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）。数字和其他数据项都是如此，所有版本都一样：
  - 被调用程序看到该数据项原有的值，第二次调用和递归调用时也是如此。如果它不设置该数据项，值保持不变。
  - 它放入的内容立即生效，用别的名称也能看到：例如同时在 `USING` 之后的同一数据项，或方法使用的对象数据。
  - 表的哪个元素，在程序运行之前确定，不管程序怎样改变下标。
  - 由类库调用的方法用自己的存储保存该数据项，因为没有 `CALL` 或 `INVOKE` 给出数据项。
  - 编译后的程序相同。程序能以别的名称看到该数据项时，Java 也只用一份存储：同时在 `USING BY REFERENCE` 之后的同一数据项、`EXTERNAL` 数据项、对象的数据。其他情况下，Java 在调用之前和之后复制该数据项，所以程序通过指针访问到的内容在调用之后才改变。`INVOKE` 的对象引用总是复制：同一对象引用同时在 `USING` 和 `RETURNING` 之后时被拒绝，除非方法只在设置返回值之前使用该形参。
- `CALL` 的 `GIVING` 或 `RETURNING` 之后的数据项不必是数字：
  - 它得到所返回内容的字节，`RETURN-CODE` 保持不变。首部有 `RETURNING` 时，两个数据项的描述相同，或者一个是组项，另一个是相同大小的字母数字项（HRLHLHPDF620S007、HRLHLHPDF620S008）。否则运行在 `CALL` 处结束。
  - 大于系统区（4 字节，地址为 8 字节时是 8 字节）的数据项在运行之前被拒绝（[UCA022](../../unspecified-behaviour.md#已登记的点)）。带 `OCCURS DEPENDING ON` 的数据项取最大长度（HRLHLHPDF620S007）；如果其中的表会移动后面的内容（`ODOSLIDE`），则被拒绝，因为各字节没有固定的位置。
  - 关于从 RM/COBOL 迁移的 sjz1742952238557（GUID-DE0AF376）要求这里是数字，约定 1024 除外。这里不遵循它，因为语言参考没有这样的规则（[证据](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）。
  - 编译后的程序相同。`NCHAR` 类的数据项可以使用，`USAGE NATIONAL` 的数据项和在别处一样被拒绝。Java 在运行之前拒绝 DBCS 字符的数据项、对象引用，以及描述不同的数据项。
- `CALL` 运行时系统的例程不会给 `RETURNING` 或 `GIVING` 之后的数据项任何值，所以在例程做任何事之前拒绝（[UCA040](../../unspecified-behaviour.md#已登记的点)）。“It is an error to specify the GIVING phrase for a called program that does not return a value”（HRLHLHPDF804）。`RETURNING OMITTED` 没有指定数据项，可以使用。
  - 单元测试例程：页面中的 `CALL` 没有这个短语，也没有输出参数（GUID-4F11D926、GUID-E42A30E9、GUID-7412461D、GUID-655B7E7E）。
  - DL/I 的 `CBLTDLI` 和 `AIBTDLI`：COBOL 的格式中没有返回值；状态在 PCB 或 AIB 中（IMS 10 Application Programming Guide，SC18-9698-01，第 45-48 页）。
  - Pro*COBOL 的 SQLLIB：函数在 `RETURN-CODE` 中留下的内容是“unpredictable”（Programmer's Guide 10.2，A-2）。
  - OpenTP1：状态码在第一个实参中，不设置 `RETURN-CODE`（3000-3-D55-A0，第 39 页）。
  - MQI：“No parameter is returned as the value of the function”（IBM MQ 9.4 Developing Applications Reference，第 201 页）。
  - `CALL X"AF"` 只有 `USING`（HRCLRHCALL6W）。
  - 使用 `UCA040=unguaranteed` 时，数据项保持不变，运行结束时给出警告：`run`、`cobaltite test`、编译后的程序和 Java 都是如此。如果描述的 `calls` 回答了 DL/I、OpenTP1 或 MQI 的某个 `CALL`，数据项得到描述所写的值。
- <a id="objects-after-returning"></a>在 Micro Focus 中，`CALL` 或 `INVOKE` 的 `RETURNING` 返回到某个类的对象引用中的对象，必须属于该类或继承自它的类，与 `SET` 相同（HRLHLHPDF620S008）。否则运行在那里结束。检查的是 `CALL` 或 `INVOKE` 放入对象的位置，即使程序或方法改变了该数据项的下标。使用调用约定 1024 时，该位置就是第一个参数（HHMXCHMIXL19）。如果引用的类不在源程序之中（例如类库的类），或者引用带 `FACTORY` 或 `ACTIVE-CLASS`，则不检查。
- `CALL ... GIVING ADDRESS OF` 将 `LINKAGE SECTION` 中某记录的地址设为系统区中的内容，该内容必须是地址。
- Java 翻译通过系统区给出和接收以上全部内容，对象引用除外：Java 在运行之前就拒绝它。

<a id="the-call-convention-1024"></a>
### 调用约定 1024

在 Micro Focus 的调用约定 1024 下，`CALL` 的 `RETURNING` 或 `GIVING` 数据项作为第一个参数以 `BY REFERENCE` 传递，排在 `USING` 的参数之前：“The first parameter is always the RETURNING item for the CALL”（Enterprise Developer 2.1 至 11.0 的 HHMXCHMIXL19，12.0 的 rmz1742952253454）。`run` 和编译后的程序都这样执行。

- 以哪个约定为准：
  - `CALL`（HRLHLHPDF804）或 `PROCEDURE DIVISION` 首部（HRLHLHDPF602）中 `CALL-CONVENTION` 的助记名；一个程序的助记名对其中包含的程序也有效（HRLHLHPDF205）；
  - 否则是 `DEFAULTCALLS` 的约定（HRCDRHCDIR2M），默认为 0；不带值时是首部所写的约定。
- 它改变什么：
  - 被调用的程序看到数据项原来的值，它放入的内容立即在数据项中；
  - `CALL` 的数据项可以是任意类型（sjz1742952238557）和任意大小；
  - 调用者的 `RETURN-CODE` 保持不变，与所有 `GIVING` 相同（HRLHLHPDF804）；
  - 双方都没有 `RETURNING` 时，与标准约定没有区别。
- 在 1024 下，首部中的数据项必须是数字、指针或对象引用；如果源程序中有该程序的原型（带 `EXTERNAL` 或 `PROTOTYPE`），并且其约定是 1024，则可以是任意类型。没有这样的原型时，其他类型在运行前被拒绝：“Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)”（sjz1742952238557，关于不带 `DIALECT"RM"` 的程序）。带 `DIALECT"RM"` 的程序在运行前被拒绝，因为该方言改变的其他行为这里没有全部实现。在标准约定下不遵循该页面（[原因](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)），数据项可以是任意类：语言参考只限制 `BY VALUE` 数据项的类（HRLHLHDPF602），并且有关于 `RETURNING` 之后组项的规则（HRLHLHPDF620S007）。
- 16 个位中只接受 0 和 1024。其他位，无论单独使用还是与 1024 一起使用，都在写有它们的 `CALL`、首部或 `DEFAULTCALLS` 处被拒绝。Enterprise Developer 和 Visual COBOL 2.1 之前拒绝 1024。
- 版本：
  - 2.1 至 2.3 的手册说的是“使用 RM(GIVING) 时”的位 10（日文原文）；从 2.3 Update 1 起没有这个条件。这里对所有这些版本都按没有条件理解，因为关于这个位没有别的说明；
  - Object COBOL 4.1 和 Server Express 2.0 中位 10 是保留的（`prenvi`）。没有找到 Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1 的这一页：它在那里也是保留的，这是推断。
- 没有页面说明的情况被拒绝：只有一方有 `RETURNING`（`UCA018`）、被调用程序的约定不同（`UCA019`）、`RETURNING ADDRESS OF`（`UCA020`）和运行时系统（`UCA021`）；见[已登记的点](../../unspecified-behaviour.md#已登记的点)。
- Java 翻译拒绝 1024：Micro Focus 的 `DEFAULTCALLS` 只用于本机 COBOL（HRCDRHCDIR2M）。

<a id="call-prototypes-of-micro-focus"></a>
### Micro Focus 的调用原型

带有调用原型（`PROGRAM-ID. X IS EXTERNAL.`，HRLHLHPDFX02）的源程序可以运行、编译和翻译成 Java：原型不执行（HRLHLHPDF601），运行从第一个不是原型的程序开始。只有原型的源程序被 `run` 拒绝。

一个原型描述其 `PROGRAM-ID` 所指的程序，以及其每个 `ENTRY` 语句所指的程序（HRLHLHPDF902）。它只对同一源程序中以该名称的字面量进行的 `CALL` 起作用，不对数据项中的名称或指针的 `CALL` 起作用（HRLHLHPDF804）。使用 `CASE` 时，两个名字区分大小写（[小写字母](../../using/program-names.md#small-letters-with-case)）。

`CALL` 从原型取得的内容（HRLHLHDPF602）：

| `CALL` 中 | 处理 |
| --- | --- |
| 没有调用约定 | 用原型的约定 |
| 实参的紧前面没有短语 | 按形参用 `BY REFERENCE` 或 `BY VALUE`，在带其他短语的实参之后也是如此 |
| 二进制 `BY VALUE` 形参对应整数、`ZERO` 或 `LENGTH OF` | 按形参的大小传递（HRLHLHEXAM02，例 4） |
| `BY VALUE` 的二进制数据项与形参的大小或用法不同 | 截断或扩展到形参，即默认的 `PROTOTYPE"RELAXED"`（HRCDRHCDIR7K、HHCLCHCALL14） |
| `RETURNING` 之后的二进制数据项与原型中的大小或用法不同 | 程序得到该数据项的值；返回的值在执行 `NOT ON EXCEPTION` 的语句之前截断或扩展到该数据项（HRCDRHCDIR7K）。即使程序改变了下标，该数据项仍在 `CALL` 时的位置（HRLHLHDPF602） |
| `DELIMITED` 形参的实参 | 传递副本，x"00" 在最后一个非空格字符之后；带 `BY SIZE` 时在整个副本之后 |

- HRLHLHEXAM02 的例 9 对单独的 `DELIMITED` 把 x"00" 放在数据项末尾；这里遵循 HRLHLHDPF602 的一般规则。
- 被省略的形参传给 `DELIMITED` 形参时，仍作为省略的参数传递（HRLHLHPDF60L，一般规则 1c），不产生副本。
- 数据流和对 `CALL` 的检查也使用原型的短语。

运行之前按调用原型和程序原型检查的内容：约定、短语、实参个数、实参的描述、`DELIMITED`，以及 `RETURNING` 是否双方都有或都没有。

- 不符合原型的 `CALL` 是未规定点 `UCA030`，默认拒绝，并给出编译器消息的编号（如果有：`COBCH1056` 至 `COBCH1061`、`COBCH1964`）。编译器给出级别 E 的错误，但仍然生成代码（HHCLCHCALL12），没有页面说明这些代码做什么。
- `RETURNING` 的组项与具有相同数据项、相同顺序的组项相符，名称不计。
- `RETURNING` 之后对象引用的类要计入，在组项之内也是如此，因为该数据项必须有相同的数据定义（HRLHLHDPF602）：类与原型不同时是 `UCA030`。同一名称的多个原型在这个类上不同时是 `UCA032`，没有页面说明以哪个原型为准（HRLHLHPDF101 允许多个原型）。实参不计类。
- 长度可变的字母数字实参（计算得出的引用修改或 `OCCURS DEPENDING ON`）按其可能的最小长度计算：`MSG(1:LEN)` 符合 `PIC X DELIMITED`。如果最小长度比形参短，则拒绝该 `CALL`，除非两者描述相同。
- 引用修改的起始位置或长度是级别 78 的常量时，在运行之前就已知。DBCS 数据项的引用修改按每个字符 2 字节计算。
- 对 `ANY` 不检查描述（HHCLCHCALL13）；用原型的 `TYPEDEF` 描述的数据项符合原型（HHCLCHCALL15）。
- 在默认的 `NSYMBOL"DBCS"` 下，`PIC N` 是 DBCS 数据项（HRCDRHCDIR8A），与 `PIC G` 一样比较：属于字母数字类，每个字符 2 字节；字面量 `N"..."` 和 `G"..."` 也是如此（HRLHLHDBCS01S014）。在 `NSYMBOL"NATIONAL"` 下它属于国家字符类，只符合描述相同的形参：否则是 `UCA034`，形参为字母数字类时是 `UCA030`。
- 没有页面说明的情况是 `UCA031` 至 `UCA037`：见[已登记的点](../../unspecified-behaviour.md#已登记的点)。

指令 `PROTOTYPE`（HRCDRHCDIR7K）决定检查的严格程度：

| 值 | 处理 |
| --- | --- |
| `RELAXED`，默认值 | 如上所述 |
| `NORMAL` | `BY VALUE` 或 `RETURNING` 之后的二进制数据项，如果大小或用法与原型不同，就不符合原型 |
| `STRICT` | 与 `NORMAL` 相同，并且 `CALL` 不从原型取得任何内容：短语和字面量的大小按没有原型时的规则，没有写明调用约定的 `CALL` 不符合调用原型。对应 `DELIMITED` 形参的实参被拒绝，因为页面没有说明是否制作副本 |
| `REQUIRED` | 带字面量的 `CALL` 在源程序中没有调用原型和程序原型时也是错误（COBCH1956），即未规定点 `UCA030`；在 `INFO` 或 `WARNING` 下不是错误。默认值是 `OPTIONAL` |
| `SEVERE` | 不符合原型的 `CALL` 在 `--unspecified` 的每个级别都被拒绝，因为不生成程序。在 `INFO`、`WARNING` 和默认的 `ERROR` 下是 `UCA030`；不符合程序原型的 `CALL` 在 `INFO` 和 `WARNING` 下可以运行，由 `check` 报告（CAL002）。`UCA034` 和 `UCA035` 在任何严重程度下都按各自的级别处理，因为没有页面说明它们是不是错误 |

`REQUIRED`、`OPTIONAL` 和严重级别从 Visual COBOL 和 Enterprise Developer 6.0（级别 21）起接受，因为更早的页面只有检查级别。

**带字面量的 `CALL` 也按同名的程序原型（`PROGRAM-ID. X IS PROTOTYPE.`，HRLHLHPDFX02）检查。** 编译器就是这样做的（Rocket 社区文章 27962，Visual COBOL，附源程序和消息）。每条消息的处理方法见[调用指南](../../using/calls.md#a-call-beside-a-program-prototype)。

- 名称是 `PROGRAM-ID` 中 `AS` 之后的字面量，没有时是它自己的名称（HRLHLHPDFX02）。用数据项的 `CALL` 不检查（HRLHLHPDF804），到达被包含程序的 `CALL` 也不检查。
- 执行不到的 `CALL` 也在运行任何内容之前检查。
- 起作用的是 `LINKAGE SECTION` 和过程部头，而不是 `ENTRY`（HRLHLHPDF101）。没有 `PROCEDURE DIVISION` 时不作比较。
- 同名的调用原型优先（HRLHLHPDFX02，格式 3）；此时与程序原型不符之处由 `check` 和 `lint` 报告。
- `CALL` 不从程序原型取得任何内容：页面只对调用原型这样说明（HRLHLHDPF602）。有了原型就会成为另一种 `CALL` 的情况是 `UCA037`；过程部头含有 `DELIMITED`、`ANY` 或 `REPEATED` 时也是。
- 运行之前无法比较的内容，例如 `X10(1:N)`、`BY REFERENCE` 的数字字面量或过程部头中的 `OPTIONAL`，可以运行，由 `check` 和 `lint` 报告（CAL002）。
- 级别低于 12 的手册没有 `IS PROTOTYPE`，但在这些级别下仍以同样方式读取和检查；只有 `--strict` 会拒绝。

程序原型还由 `CALL 名称 AS X`、`CALL X` 使用；对被包含的程序或公共程序则用 `CALL "名称" AS NESTED`（HRLHLHPDF804）。从级别 12 起可用：

- `X` 写在 `REPOSITORY` 段的程序说明符（`PROGRAM X`）中。它代表程序本身或外层程序、源程序中的程序原型，或源程序中位于本程序之前的程序（HRLHLHPDF206）。`CALL X` 调用原型的 `PROGRAM-ID` 中 `AS` 之后的字面量所指的程序，没有该字面量时调用 `X`。
- 调用约定是首部的约定。
- 一个短语对其后的所有实参有效。没有短语的实参在形参为 `BY VALUE` 时是 `BY VALUE`，否则是 `BY REFERENCE`，字面量是 `BY CONTENT`。
- 实参和形参的个数可以不同：多出的实参被忽略；程序引用没有实参的形参时，运行在那里结束并给出消息（HRLHLHPDF620S001、HRLHLHPDF804）。
- `BY REFERENCE` 的实参必须与形参描述相同；其中一方是组项时，另一方是组项或字母数字数据项，并且实参至少一样长（HRLHLHPDF620S002、HRLHLHPDF620S004）。
- `BY CONTENT` 的实参如果描述不同，就放入与形参描述相同的副本：形参是数字时按 `COMPUTE`，否则按 `MOVE`（HRLHLHPDF620S005；`NESTED` 见 Server Express 4.0 SP2 的 lhpdf602）。`MOVE` 语句不能传送的内容在运行之前被拒绝，例如把数字传给 `PIC A`。
- `RETURNING` 之后的数据项与首部的数据项一致（HRLHLHPDF620S006 至 HRLHLHPDF620S008）。对象引用遵循 `SET` 的规则（HRLHLHPDFC03）：它是通用引用，或者属于首部的类或其超类。如果源程序中没有这些类，则在对象返回时检查，与[所有 `RETURNING`](#objects-after-returning) 相同。
- 不一致的情况在 `--unspecified` 的每个级别都是错误。

尚不支持：

- `CALL ... AS` 的以下情况：外部存储库；首部带 `OPTIONAL`、`REPEATED` 或 `DELIMITED`；带 `ANY LENGTH` 或 `OCCURS DEPENDING ON` 的形参；描述不同的指针或对象引用用 `BY CONTENT` 传递；描述不同的数据项用 `BY VALUE` 传递，或字面量用 `BY VALUE` 传给二进制整数以外的形参；描述不同的国家字符或 DBCS 字符；`RETURNING` 之后的对象引用带 `ACTIVE-CLASS`，或用于与首部不同的接口，或带 `FACTORY` 而源程序没有说明其类的超类。运行之前拒绝；
- 使用调用约定 1024 时、两者之一大于地址时，或数据项的位置由指针给出时，`RETURNING` 的二进制数据项与原型的大小或用法不同：运行之前拒绝；
- 描述在运行前未知或可能比形参短的实参、原型中的 `OPTIONAL` 和 `CONSTANT`、大于地址的 `BY VALUE` 二进制数据项或形参、同时为 `BY VALUE` 和 `DELIMITED` 的形参：运行之前拒绝；
- 带 `CHARSET"EBCDIC"` 的 `DELIMITED`；
- Java 中 `DELIMITED` 的副本、`BY VALUE` 和 `RETURNING` 之后大小不同的二进制数据项的副本，以及 `CALL ... AS` 中描述与形参不同的 `BY CONTENT` 实参的副本，以及实参较少、且程序在翻译没有检查的地方使用没有实参的形参的 `CALL`（[翻译为 Java](../../translation/java.md#程序和调用)）。

`CALL` 被拒绝时应该修改或设置什么，见[用户指南](../../using/calls.md)。

测试：`crates/cobaltite-interp/tests/micro_focus_prototypes.rs`、`crates/cobaltite-semantics/tests/prototypes.rs`、`crates/cobaltite-interp/tests/micro_focus_conventions.rs`（1024）、`crates/cobaltite-interp/tests/micro_focus_dbcs.rs`（`PIC N`）、`call_prototypes_hrlhlhdpf602_hrlhlhpdf804_uca030` 和 `call_as_hrlhlhpdf804_hrlhlhpdfx02_hrlhlhpdf620s001_hrlhlhpdf620s005`（Java）、`call-prototypes-mf.cbl`、`call-prototypes-as-mf.cbl`、`call-prototypes-missing-mf.cbl` 和 `call-prototypes-dbcs-mf.cbl`（编译）。检索记录见[证据](../../evidence/README.md#mf-prototypes)。

### `RETURN-CODE` 和省略的参数

使用 `RETURNING` 时，`CALL` 不改变 `RETURN-CODE`。对于 IBM，在另一程序设置之前，其返回值为 `LOW-VALUES`，因为手册未对此作定义；对于 Micro Focus，它是 `CALL` 的数据项所具有的值（[上文](#by-value-和-returning)）。使用 `OMITTED` 的形参是错误，`CALL` 中的 `SIZE` 和 `UNSIGNED` 不受支持。条件 `IF X IS OMITTED` 按 IBM 的规则被拒绝（[下文](#the-omitted-argument-condition)）。

运行时错误以状态 255（UNIX）或 32（Windows）结束 Micro Focus 的程序，不管 `RETURN-CODE` 是什么（Server Express 2.0 和 4.0 SP2 的 emrunt 4.2.6 “Return-code Values”；Rocket 社区的旧 KB 14751 只提到 255）。Cobaltite 不做的内容，以及没有手册给出数值的其他方言的错误，以 3 结束（[有什么变化](../../using/status.md#a-run-time-error-ends-with-255)）。

对 Micro Focus，每个被包含的程序有自己的 `RETURN-CODE`（HRLHLHCLANU020）；对 IBM 和 GnuCOBOL，外层程序和其中的程序共用一个（[受影响的程序](../../using/directive-results.md#被包含的程序的-return-code)）。

一个形参得到两个实参时，按程序和函数的首部（[怎么做](../../using/calls.md#一个参数得到两个实参)）：

- Micro Focus：允许 `USING` 之后把一个名称写多次，或写存储相同的两个数据项（一个重定义另一个，或两者是同一记录区的记录）（HRLHLHDPF602）。`CALL` 或对函数的引用给两者同一个存储时，程序运行。两个存储按 [`UCA066` 和 `UCA067`](../../unspecified-behaviour.md#已登记的点) 拒绝，因为没有页面说明哪个有效；对函数，引用在运行前被拒绝，形参与返回项之间也是如此。
- IBM：最后传递的值有效，每个名称有自己的实参（Enterprise COBOL 6.4 Language Reference，p. 261）。
- GnuCOBOL：两者都拒绝，与 cobc 3.2 相同。其他方言：拒绝。
- Micro Focus：`USING` 之后最多 62 个名称（HRLHLHDPF602、HRLHLHPDF902）。
- IBM 和 Micro Focus：对唯一的形参所重定义的数据项使用 `SET ADDRESS OF` 时，两者一起移动（Enterprise COBOL 6.4 Language Reference，pp. 225、264；HRLHLHPDF40K、HRLHLHPDFC03）。对重定义该形参的数据项使用 `SET ADDRESS OF` 时也是如此（[指南](../../using/calls.md#setting-the-address-of-a-redefining-item)）。多个形参共用一个存储，或使用 `STICKY-LINKAGE` 时，其旁边的地址是 [`UCA078`](../../using/calls.md#address-beside-redefined-parameters) 点。

`CALL PROGRAM` 在每种方言中都被拒绝（[原因](../../using/calls.md#the-word-program-after-call)）。

测试：`apps/cobaltite-cli/tests/call_cases.txt`，calls-900 至 calls-954、calls-1020 至 calls-1023、calls-1040 至 calls-1055、calls-1059 至 calls-1061、calls-1114 至 calls-1179 和 calls-1250 至 calls-1275，以及同一文件夹的 `address_cases.txt`。

<a id="the-omitted-argument-condition"></a>
### 省略实参条件

`data-name-1 IS [NOT] OMITTED` 按 Micro Focus 和 GnuCOBOL 的规则执行，按其他方言的规则拒绝。`CALL` 给了 `OMITTED`、省略了末尾的实参，或把自己的一个此条件为真的形参整个传下去时，它为真。

- Micro Focus：HRLHLHPDF60L，与 ISO/IEC FCD 1989:2001 8.8.4.1.7 相同。data-name-1 必须是本程序的形参（语法规则 1）；其他数据项在程序运行前被拒绝。
- Micro Focus，传下去：一般规则 1c 没有指定传递方式。所以被省略的形参整个以 `BY REFERENCE`、`BY CONTENT` 或 `BY VALUE` 传下去时，在被调用的程序中也是省略的。此时不制作副本。
- Micro Focus，`SET ADDRESS`：被省略的形参经 `SET ADDRESS` 得到地址后再传下去时，被调用的程序得到什么，没有页面说明；这样的 `CALL` 被拒绝。
- Micro Focus，版本：这个条件从 Net Express 4.0 和 Server Express 4.0（级别 12）开始。它们的 Language Reference 把它列在简单条件中（lrpdf6）；Net Express 3.0 和 3.1、Server Express 1.0 至 2.2 SP1 以及 Object COBOL 4.1 的只列出关系、类、条件名、开关状态和符号条件。级别 12 以下在程序运行前拒绝。
- GnuCOBOL：3.2 的手册中没有。OpenCOBOL 1.1 Programmers Guide（2009）把它作为类条件，其数据项“must be a LINKAGE SECTION item defined on the USING clause”（6.1.4.2.2，注 6，p. 6-6）。cobc 3.2 也接受其他数据项，这里拒绝，因为该指南不允许。
- GnuCOBOL，没有文档说明的部分：[未规定行为策略](../../unspecified-behaviour.md#已登记的点)的两个点，默认拒绝，`measured` 按 cobc 3.2 的做法执行（用 `-std=default` 和 `mf` 实测）。
  - `UCA001`：被省略的形参整个以 `BY REFERENCE` 传下去。在传递它的 `CALL` 处拒绝。
  - `UCA002`：空地址作为实参（`NULL`，或没有地址的 `BASED` 项），以及地址被 `SET ADDRESS` 改变的形参。在求值 `IS OMITTED` 处拒绝。使用 `measured` 时，条件跟随形参现在的地址，与 cobc 3.2 相同：被省略的形参得到地址后为假，存在的形参被设为 `NULL` 后为真。传下去时，形参带着这个地址传递。
  - 被省略的形参的 `BY CONTENT` 副本使 cobc 3.2 因信号停止；这里 `CALL` 以错误结束，因为副本要用该形参没有的存储。
- 对带 `USING` 的 `ENTRY` 执行 `CALL` 之后，它说明的是该 `CALL` 的实参（HRLHLHPDF902）。`ENTRY` 没有写出的形参是省略的。
- 在程序运行前拒绝：在 CICS 程序中（CICS 给它 DFHEIBLK 和 DFHCOMMAREA）。
- 在求值处拒绝：在主程序中，它不是由 `CALL` 激活的；cobc 3.2 不为带 `USING` 的程序生成可执行程序。
- 其他方言：被省略的形参不会被传下去，作为其 `ADDRESS OF` 的记录也不会；`CALL` 以错误结束。
- Java 和编译后的程序拒绝这个条件，并给出其页面。
- 传下去：编译后的程序与 `run` 相同：按 Micro Focus 把形参作为省略传下去，按 GnuCOBOL 在传递它的 `CALL` 处拒绝 `UCA001`；接受 `UCA001` 时，凡是把 GnuCOBOL 形参整个以 `BY REFERENCE` 传下去的 `CALL` 都拒绝编译，从未被省略的形参也是如此，因为编译后的程序不能给出其警告。`SET ADDRESS` 之后，它们传递形参现在的地址；按 Micro Focus，与 `run` 相同，拒绝已得到地址的被省略形参。Java 在任何内容运行前拒绝把在那里可能被省略的形参传下去的 `CALL` 或 `INVOKE`：第一个程序的形参，以及使用了 `ADDRESS OF` 的形参。程序或方法使用的其他形参，Java 翻译的每个 `CALL` 和 `INVOKE` 都会给出。
- 传下去的测试：`omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l_uca001` 和 `set_address_of_omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l`（cobaltite-cli，`tests/compile.rs`）；`omitted_parameter_and_set_address_hrlhlhpdf60l_uca002`（cobaltite-interp，`tests/programs.rs`）；`omitted_parameter_passed_on_is_not_translated_hrlhlhpdf60l`（cobaltite-java，`tests/micro_focus.rs`）。
- 测试：`omitted_argument_condition_hrlhlhpdf60l`、`omitted_argument_condition_of_gnucobol_uca001_uca002`、`omitted_parameter_is_not_passed_on_by_ibm_rules_hrlhlhpdf60l`、`omitted_argument_condition_refused_hrlhlhpdf60l` 和 `conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l`（cobaltite-interp，`tests/programs.rs`）；`micro_focus_instance_of_hrlhlhpdf60m`（方法中，`tests/objects.rs`）；`omitted_argument_condition_is_not_translated_hrlhlhpdf60l`（cobaltite-java，`tests/micro_focus.rs`）；`omitted_and_instance_of_are_not_supported_hrlhlhpdf60l_hrlhlhpdf60m`（cobaltite-cli，`tests/compile.rs`）。

`SORT` 总是保持键相同的记录和表元素的原有顺序。cobc 3.2 对表不这样做，即使有 `DUPLICATES` 也是如此。如果程序的两个 `SORT` 使用同一个工作文件，而只有第二个有 `COLLATING SEQUENCE`，cobc 对两者都使用它。

在下一行继续的字面量，一直到第 72 列都含有空格，即使文件中因编辑器删除而没有这些空格也是如此。在 VARIABLE 格式中是第 250 列，与 cobc 3.2 相同；其后的文本不是程序文本，GC 忽略它，其他方言拒绝它（[input.md](../../using/input/README.md#源程序的编码)）。按 IBM 的手册，并且对 GnuCOBOL 以外的所有其他方言，`REPLACING` 和 `REPLACE` 查找调试行中的单词时，就像 `D` 不存在一样：对 cobc 3.2 而言，这些行是注释。如果程序或其外层程序是 `WITH DEBUGGING MODE`，`run`、编译后的程序和 Java 会执行这些行，`check`、lint、编辑器和 `analyze` 也这样读取。该子句到有它的程序结束为止（HRLHLHPDF203）；对 cobc 而言，它也适用于文件中其后的所有程序（RM/COBOL 也是如此，尚未按其手册）；对 Hitachi 只是注释（[调试行](../../using/other-results.md#调试行)）。在 `REPLACING` 和 `REPLACE` 比较的文本中，按标准（4.2.1，分隔符）和 Micro Focus 的语言参考，连字符不是分隔符：`==AB1234==` 不匹配 `AB1234-NAME` 中的部分。括号和冒号是分隔符，所以像 `==(TAG)==` 这样的伪文本会在 `(TAG)-WEEK` 中匹配，与 Micro Focus 关于部分单词替换的示例相同。IBM 也是如此：“parenthesis can also be used as delimiters, as in (TAG)”（Enterprise COBOL 6.4 Language Reference，SC27-8713-03，第 693-694 页），所以在 IBM 方言下，`(TAG)-ERR-NO` 经 `REPLACING ==(TAG)== BY ==X==` 成为 `X-ERR-NO`（测试 `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`）。库文本可以在冒号中放置占位符，如 `:TAG:-NAME` 中的 `:TAG:`，用于部分单词替换（Visual COBOL 11.0 的 HRLHLHCOMP02，“The COPY Statement”）：REPLACING 把它作为三个文本字比较。没有内容填入时，解析器把它和名字的其余部分读作一个名字，段名也是如此（`:TAG:-SQL-ERROR-00.`）；单独出现时（`:CLAUSES:`）当作 REPLACING 要在那里放入的文本（测试 `placeholder_paragraph_names` 和 `issue_66_and_54_replacing`，在 crates/cobaltite-parser/tests/issues.rs）。

<a id="text-words-of-replacing-and-replace"></a>
在所有方言中，`_` 是所在文本字的一个字母，冒号自成一个文本字。

| 文本 | 现在 | 以前的不同结果 | 来源 |
| --- | --- | --- | --- |
| `W_A` 或 `A_W`，`==W== BY ==V==` | 不替换 | `V_A`、`A_V` | GnuCOBOL：用 cobc 3.2 实测。IBM：单词可以含 `_`，但不能在首位（Enterprise COBOL 6.5 Language Reference，第 3 章，第 11 页）。Micro Focus：HRLHLHCLANU005 |
| `W#A`，`==W== BY ==V==` | `V#A`；对 Micro Focus 不替换，因为 `#` 属于名字 | 全部为 `V#A` | 用 cobc 3.2 实测；tzq1742952433174 |
| `:TAG:`，`==:TAG== BY ==X==` | `X:` | 不替换 | 用 cobc 3.2 实测。IBM：“The colons serve as separators and make TAG a stand-alone operand”（6.5，第 709 页）。Micro Focus：HRLHLHCLANU904 |
| `:TAG:`，`==:== BY ==X==` | `XTAGX` | `:TAGX` | 同上 |
| `LEADING ==:TAG:==`、`TRAILING ==A B==`：单词的一部分含有多个文本字 | 对 GnuCOBOL、IBM 和 Micro Focus 拒绝；RM/COBOL 等其他方言接受 | 被接受 | cobc 3.2：语法错误。IBM：“partial-word-1 consists of one text word”（6.5，第 707 和 717 页）。Micro Focus：HRLHLHCOMP02、HRLHLHCOMP03 |

- **要得到原来的结果，** 请写出整个名字，如 `==W_A== BY ==V_A==`，或写 `LEADING ==W== BY ==V==`。对 `:TAG:`，请写 `==:TAG:==` 而不写 `LEADING`。
- **RM/COBOL：** 它的 Language Reference 中单词没有 `_`；这里的文本字与其他方言相同。
- 测试：apps/cobaltite-cli/tests/conditions.rs 中的 `text_words_of_gnucobol_and_ibm_measured` 和 `parts_of_words_with_colons_of_rm`，以及[用例表](../../../../design/cases/copy-replace.tsv)中的各行。

`COPY REPLACING` 和 `REPLACE` 处理完之后，紧接在左括号前的连字符是减号：`X(A-(B + 1):1)`、`COMPUTE C = A-(B)-D`，EXEC SQL 中的 `:A-(B)` 和 `:A-:B:C`，以及 EXEC CICS 中的 `LENGTH(A-(B))`。
- 单词不以连字符结尾（ISO/IEC FCD 1989:2001 8.3.1.1，第 68 页）；cobc 3.2 在此也做减法。
- `REPLACING` 和 `REPLACE` 比较的单词保留连字符，与 cobc 3.2 相同：`==WS-==` 在 `WS-(TAG)-X` 中匹配，`==A==` 在 `A-(B)` 中不匹配。
- 占位符尚待填入时，`A-(TAG)-D` 是一个单词：单独读取的库文件，以及含有 `REPLACE` 语句而不带 `--preprocess` 读取的程序。在其他地方它是错误，消息会指出[该占位符](../../using/input/README.md#placeholders)。
- 这两条的测试：`replacing_compares_words_with_their_last_hyphen_hrlhlhcomp02`（crates/cobaltite-parser）和 `a_placeholder_which_nothing_filled_in_hrlhlhcomp02`（crates/cobaltite-interp）。
- 测试：`a_hyphen_before_a_parenthesis_is_the_minus_sign_8_3_1_1`（run 和 Java），crates/cobaltite-parser/tests/issues.rs 中的 `a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02`，`a_difference_with_a_parenthesis_8_3_1_1` 和 `a_difference_with_an_indicator_4_19`（SQL，run 和 Java），`a_difference_with_a_parenthesis_in_an_option_8_3_1_1`（CICS）。

`REPLACING` 和 `REPLACE` 逐字符匹配文本，同一字符的两个编码算两个字符。
- 例：Shift_JIS 的 ≒ 有 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 有 X'ED40' 和 X'FA5C'。解码后每对都是同一个 Unicode 字符，所以读取时保留这类字符各自的编码；含其中一个编码的伪文本、单词和字面量，不匹配含另一个编码的库文本，`LEADING` 和 `TRAILING` 也一样。
- Micro Focus：COPY（HRLHLHCOMP02）和 REPLACE（HRLHLHCOMP03）"if, and only if, ... equal, character for character" 时才匹配；一个字符的两种表示不视为等价（HRLHLHDBCS01S007）。IBM Enterprise COBOL 6.4 语言参考 p.702 相同。调查记录在 [evidence.md](../../evidence/micro-focus.md#two-code-characters)。
- 不是从文件读入的文本（编辑器）只有 Unicode 字符，用不同编码读入的文件的编码无法比较：这两种情况按文本判断。
- 测试：crates/cobaltite-parser/tests/two_codes.rs。

用户定义的名字和字面量的比较也区分这两个编码。
- 名字：数据名、条件名、文件名、段落名和节名，只在这类字符的编码上不同的，是两个名字；引用找到用相同编码写的定义，限定符（`OF`、`IN`）也找到用相同编码写的组、文件或节。没有定义使用其编码的引用是未定义的，消息会说明有同样字符但编码不同的名字（HRLHLHDBCS01S007）。
- 字面量保留源程序的编码，所以关系条件、`88 VALUE ... THRU` 和 `EVALUATE` 比较字节：DBCS 字面量 `G"..."` 按编码的二进制值（HRLHLHDBCS0ZU902），字母数字字面量按本机排序序列（HRLHLHPDF60C）。含这类字符的 DBCS 字面量，在哪个编码下都是 DBCS 字面量。
- 含这类字符的国家字面量被拒绝：手册没有指出转换它们的表（HRLHLHCLANU014F003；测试 `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`）。
- 测试：crates/cobaltite-interp/tests/two_code_comparisons.rs。

带 `USE FOR DEBUGGING` 的节只在使用 `--debugging` 时执行，相当于 GnuCOBOL 的 `COB_SET_DEBUG=1` 和 IBM 的运行时选项 `DEBUG`。`cobaltite java` 略去这些节，因为 Java 没有这样的开关。`DEBUG-ITEM` 中的内容由规则 `debug-item` 决定。IBM 的手册没有说明 `DEBUG-LINE` 中的行号如何存放，也没有说明 `DEBUG-CONTENTS` 有多长。我们存放前面补零的行号，`DEBUG-CONTENTS` 中为 30 个字符。在以下情况中，我们不照 cobc 3.2 的做法，因为那必定是错误：

- cobc 的 `LENGTH OF DEBUG-ITEM` 总是 86，即使对某个数据项而言 `DEBUG-CONTENTS` 更长。
- `DEBUG-SUB-1` 至 `DEBUG-SUB-3` 和 `DEBUG-NAME` 中的限定名对 `PERFORM` 中的数据项同样存在。cobc 会略去它们，或给出之前某条语句的下标。没有下标时，它们为空格，`DISPLAY` 会照样显示为空格。
- 如果节执行调试用节之外的段落，下一次 `DEBUG-LINE` 仍然是语句本身的行。对 cobc 而言则是该段落中的某一行。
- `ON SIZE ERROR` 和其他短语以语句本身为准。对 cobc 而言，调试用节中的错误也算在它们头上。
- `WRITE` 和 `DELETE` 的 `INVALID KEY` 短语中的语句与其他地方一样计入。

`DEBUG-SUB-1` 和 `DEBUG-CONTENTS` 在语句之后取值。对于 `INITIALIZE`，它们属于该语句所设置的元素，即使语句改变了下标：`K` 为 3 时，`INITIALIZE K E(K) REPLACING NUMERIC BY 2` 对 `E` 给出 `+0003` 和 `2`（HRLHLHDEBU0A；X3.23-1985 XV-8 规则 14）；对 GnuCOBOL 则属于新下标所指的元素，与 cobc 3.2 相同。对于 `ALL REFERENCES OF` 一个 `INITIALIZE` 没有设置任何内容的项，尚未如此，例如 `INITIALIZE K CX(K) REPLACING NUMERIC BY 2` 中的字母数字项 `CX(K)`：它得到新下标所指的元素，因为没有别处需要之前的下标。如果其他语句改变了自己的下标，使其不再位于表内，例如 `MOVE T (I) TO I` 可能做到的那样，程序会出错终止。

字符采用 ASCII，对 IBM 也是如此。因此没有 `COLLATING SEQUENCE` 时的顺序为 ASCII 的顺序，`ALPHABET` 子句中的数字是 ASCII 字符的编号。

国家字符数据项（`USAGE NATIONAL`、`N"…"`、`NX"…"`、`GROUP-USAGE NATIONAL`）只按 IBM 的规则执行，采用高字节在前的 UTF-16，与其手册所述相同。其他字符在转换为国家字符时被视为 UTF-8，转换回来后又成为 UTF-8：ASCII 和 UTF-8 源程序中的字面量本来就是如此。因此，一个字符可能在字母数字数据项中占多个字节，而在 EBCDIC 代码页中只占一个。

- 不是有效 UTF-8 的文本，以及代理对的一半，会使程序出错终止；如果是字面量，则会被拒绝。在大型机上会有替换字符，具体取决于代码页。
- `NATIONAL-OF` 和 `DISPLAY-OF` 的第二个实参只能是 1208，即 UTF-8。
- `DISPLAY` 按原样以 UTF-16 输出国家字符。只有 `UPON CONSOLE` 会转换它们，与手册相同。`ACCEPT` 在 `FROM CONSOLE` 时也会转换，从其他设备则被拒绝。
- 源程序中没有 `NSYMBOL` 时，没有 `USAGE` 的 `PIC N` 对 IBM 而言是国家字符，因为 IBM 的默认值是 `NSYMBOL(NATIONAL)`。对 Micro Focus 而言是 DBCS，因为那里的默认值是 `NSYMBOL"DBCS"`（Visual COBOL 8.0，HRCDRHCDIR8A），`N"…"` 字面量也是如此。
- `HIGH-VALUE` 为 `NX"FFFF"`。在有 `PROGRAM COLLATING SEQUENCE` 的程序中，它和 `LOW-VALUE` 用于国家字符时会被拒绝。该子句对国家字符的比较没有影响。

以下内容会被拒绝：用于国家字符的 `ORD`、`SUBSTITUTE`、`CONCATENATE`、`STORED-CHAR-LENGTH`、`HEX-TO-CHAR` 和 `BIT-TO-CHAR`，`LINE SEQUENTIAL` 文件和报表中的国家字符数据项，以及对带符号的国家字符数字使用 `STRING`、`UNSTRING` 和 `INSPECT`。`USAGE DISPLAY-1` 数据项的代码页未知。因此它们只能移动到不比它更长的其他数据项，只能在长度相同时比较，只能用于组项、文件和 `CALL`；`VALUE`、`DISPLAY`、空格以及 `G"…"` 之类的字面量会被拒绝。带 `PIC U` 的数据项也会被拒绝。

对 GnuCOBOL，以上全部会被拒绝：cobc 3.2 警告其国家字符数据项尚未完成，并且在从其他数据项 `MOVE` 时向其中放入单字节字符，而从 `N"…"` 则放入双字节字符。

### 其他方言的国家字符和 DBCS 数据项

NetCOBOL 和 COBOL2002 的手册说明了国家字符数据项采用哪种编码：由编译选项在 Shift_JIS 和 UTF-16（NetCOBOL 还有 UTF-32）之间选择，所以程序本身并不表明这一点。Cobaltite 不执行这些国家字符数据项：`cobaltite run` 整体拒绝 NetCOBOL 的程序（`FUJITSU-run.toml`），COBOL2002 的程序按其规则执行，但其国家字符数据项仍在该数据项处被拒绝（`-UniObjGen`），而 ACUCOBOL-GT、RM/COBOL 和 1985 年的标准没有国家字符数据项。查找记录见 [evidence.md](../../evidence/README.md#national-items-of-other-dialects)。

当程序走到其国家字符或 DBCS 数据项时——COBOL2002 按自己的规则，其他方言在规则文件补全了执行程序的规则后——拒绝信息会说出缺少该方言的哪条规则（`crates/cobaltite-ir/src/national.rs`，测试在 `crates/cobaltite-interp/tests/national.rs`）：

- NetCOBOL：`ENCODING` 子句或选项 `ENCODE`，以及其默认值所依赖的平台；Cobaltite 的规则两者都没有。
- COBOL2002：选项 `-UniObjGen`（以及 `-UniEndian`）；不指定时只有一个示例说明国家字符空格。
- ILE COBOL（语法 `ILE`）：选项 `NTLCCSID`、`NATIONAL` 和 `NTLPADCHAR`；Cobaltite 没有 ILE COBOL 的规则。
- ACUCOBOL-GT（语法 `ACU`）、RM/COBOL 12 和 1985 年的标准：它们没有国家字符和 DBCS 数据项，页码见下文。2002 年以后的标准把编码交给实现者。

NetCOBOL（Fujitsu）：

- `PIC N` 是只能为 `USAGE DISPLAY` 的国家字符数据项；没有 `USAGE NATIONAL`（Language Reference 12.2，5.4.9，p. 167）。字面量为 `N"…"`、`NC"…"` 和 `NX"…"`（1.2.3.4，pp. 13–14）。
- `ENCODING` 子句给数据项指定 SJIS（每字符 2 字节）、UTF16（2）或 UTF32（4），小端或大端（5.4.4，pp. 159–160；ALPHABET，4.2.3.4，p. 96）。
- 没有该子句时由编译选项 `ENCODE` 决定。其默认值在 Windows 上为 ENCODE(SJIS,SJIS)，国家字符数据项为 Shift_JIS（User's Guide V13.0 Windows，6.2.3，p. 67）；在 Linux(64) 上为 ENCODE(UTF8,UTF16,LE)，即 UTF-16LE（User's Guide V12.2 Linux(64)，6.2.3，p. 60）。选项未指定字节序时按系统的字节序（A.3.14，p. 690）；V11 之前由选项 RCS 选择（A.3.42，p. 704）。
- 国家字符空格在 Shift_JIS 中为 NX"8140"，在 Unicode 中为 NX"3000" 或 NX"00003000"，在 EUC 中为 NX"A1A1"，在 EBCDIC-JEF 中为 NX"4040"（User's Guide V13.0，M.4.1，p. 958）。指定 NSPCOMP(ASP) 时，它与两个单字节空格（UTF-32 为四个）比较相等（A.3.36，p. 701）。
- 两种编码的数据项既不能比较也不能移动；`MOVE CONV` 进行转换（User's Guide V13.0，6.3.1 和 6.3.2，pp. 71–72；Language Reference 12.2，6.3.4，p. 259）。

COBOL2002（Hitachi）：

- `PIC N` 是隐含 `USAGE NATIONAL` 的日本语项目（日本語項目），每字符 2 字节（言語 拡張仕様編 04-70，1.6.4 和 1.6.5，pp. 42–44）。
- 默认为 Shift_JIS。指定编译选项 `-UniObjGen` 时为 UTF-16，除非 `-UniEndian` 另行指定，在 AIX 上为大端，在 Linux 上为小端（1.2，p. 30；使用の手引 手引編 3021-3-602-50，27.1.1 和表 27-2，pp. 621–627）。Linux 必须指定 `-UniObjGen`；运行时 `CBLLANG=UNICODE` 和 `CBLUNIENDIAN` 必须与之一致（表 27-3，p. 629）。
- 指定 `-UniObjGen` 时，国家字符的 `SPACE` 为 U+3000，`ZERO` 为 U+FF10（1.2.1 和表 1-1，pp. 30–33）。
- ◐ 不指定时，只有一个示例说明空格：24.3.5（pp. 467–468）中 `PIC N(2) VALUE SPACE` 存放四个 X'20'，移动和比较也用 X'20' 填充；指定 `-JPN,V3JPNSpace` 时三者都取 X'8140'。没有任何一页给出 AIX 的 EUC 环境下 `PIC N` 的编码（25.5.1 只列出函数）。

其他：

- ILE COBOL（IBM i 7.3），在 Cobaltite 中没有自己的规则：`USAGE NATIONAL` 为 UCS-2，CCSID 13488，除非 `NTLCCSID` 指定其他值，如 1200（Language Reference，pp. 7–8 和 10–11）。除非给出 PROCESS 选项 `NATIONAL`，`PIC N` 是 DBCS（`DISPLAY-1`）；只有指定 `NATIONALPICNLIT` 时 `N"…"` 才是国家字符字面量（pp. 11 和 34）。`SPACE` 为 NX"0020"，但比较时默认用 NX"3000" 填充，`NTLPADCHAR` 可改变它（pp. 34 和 240）。
- ACUCOBOL-GT 8.1.3：没有国家字符数据项。PICTURE 给出五种类别之一，其中没有国家字符（Reference Manual，p. 5-52）；`NATIONAL` 和 `NATIONAL-EDITED` 只是保留字（Appendices，pp. B-10–B-11）。双字节字符放在字母数字数据项中；CODE_SYSTEM 告诉 `ACCEPT` 和 `DISPLAY` 其代码体系（SJC、EUC、BIG5、KSC、GB、DBC；p. H-44），`LC_ALL` 在 Windows 上指定区域设置（p. H-107）。extend 10.1 增加了 COBOL_CHARACTER_SET（OEM、ANSI、UTF-8 或代码页），作用于程序的全部数据（发行说明，ECN-4363）。
- RM/COBOL 12：没有国家字符数据项：五种类别（Language Reference，p. 124），没有 `USAGE NATIONAL`（p. 140）。DBCS 字符只存在于 UNIX 下的终端，由 `TERM-ATTR DBCS-CHARACTERS` 指定，默认没有前导字节（User's Guide，p. 374）。
- ISO 2002 和 2014：国家编码字符集及其编码由实现者决定；每个字符的字节数相同，且不少于字母数字字符（FCD 1989:2001 和 2009 年的 CD 1.2，8.1.1）。仅凭标准的程序本身，国家字符数据项没有编码。

`PIC U` 和 IBM 的 DBCS 数据项的代码页：

- 在 `reference/` 的手册中，有 `PIC U` 的是 Enterprise COBOL 6.4 和 Visual COBOL 与 Enterprise Developer 6.0 起的 Micro Focus（见 [Micro Focus](national-dbcs.md#utf-8-items-of-micro-focus)）。IBM 的 `PIC U` 总是 UTF-8，CCSID 1208，与 CODEPAGE 无关（Language Reference 6.4，pp. 7–8；Programming Guide 6.4，p. 353）。上述方言都没有它。
- IBM 的 `PIC U` 数据项和 `U"…"` 字面量会被拒绝，并给出这些页码：运行时没有它的三种形式，即每字符 4 字节、用 UTF-8 空格填充的 `PIC U(n)`（p. 176）、`BYTE-LENGTH`（p. 207）和 `DYNAMIC LENGTH`（p. 195），也没有它们的移动、比较和函数。IBM 和 Micro Focus 以外的方言把它们作为只有这两者才有的数据项拒绝。
- IBM 的 DBCS 数据项（`USAGE DISPLAY-1`）采用 CODEPAGE 的 CCSID 中的 DBCS 部分，该 CCSID 必须是表 47 中的混合 EBCDIC 代码页之一：930、939、1390、1399、5026、5035、933、1364、935、1388 或 937。默认的 1140 没有 DBCS 部分（Programming Guide 6.4，pp. 353–354）。由于 Cobaltite 以 ASCII 运行 IBM 的程序，上文对 DBCS 数据项的拒绝保持不变。

- [Micro Focus 的国家字符和 DBCS 数据项](national-dbcs.md)

## 字符不是数字的数

`USAGE DISPLAY` 的数值数据项含有不是数字的字符、而语句把它当作数来读时（算术、比较、`MOVE` 到其他用法的数、下标、`SORT` 的键），由规则 `run.invalid-zoned` 决定结果。它涵盖各位数字、含有符号的那个字符，以及单独的符号：

- GnuCOBOL 为 `"low-four-bits"`，用 cobc 3.2 对 `-std` 的所有值实测（`PROBE62`）：每位数字是其字符的最后四位，10 到 15 也算，不会出错。`'AB1'` 是 121，`' 1 '` 是 10，`'1:2'` 是 202，`PIC 999` 中的 `'-12'` 是 1312。含有符号的字符，其区位是负数的区位 X'7_' 时为负：`PIC S999` 中的 `'12}'` 是 -133。单独的符号只有是 `-` 时才为负，所以 `'*012'` 是 12。
- IBM 和 COBOL 85 标准为 `"error"`，依据为 `open`：这样的数据结果未定义。参见标准的 VI-70 和 XVII-96，以及 Enterprise COBOL 6.4 Programming Guide 第 53 页的 "Checking for incompatible data"，在默认的 `NOINVDATA` 下结果甚至取决于 `OPTIMIZE`（第 377 页）。程序出错终止，错误中给出数据项及其字节。数字必须是 `0` 到 `9`，含有符号的字符必须是该数据项的符号之一，单独的符号必须是 `+` 或 `-`。`INVDATA` 和 `NUMCHECK` 不予遵循。
- Micro Focus 为 `"error-163"`，依据其手册：中间代码默认以运行时错误 163 终止，因为默认打开的运行时开关 `F` 会检查它（Visual COBOL 8.0 和 11.0 的 HRRTRHRTSW0E；COBRT163 "Illegal character in numeric field"）。不带 `CHECKNUM`（默认）的本机代码把数据当作有效，结果未定义（"Incompatible Data"，HRLHLHDPF60RU033；旧知识库文章 3791 和 2343），所以 `cobaltite run` 按中间代码的方式执行。哪些字符无效与 IBM 相同，错误中给出数据项及其字节，后接 `(error 163, COBRT163: the characters of a numeric item do not agree with its picture)`。空格也不算零，因为 `SPZERO` 不是默认值（HRCDRHCDIR64）。`CHECKNUM` 和开关 `-F` 不予遵循。源程序中的 `SPZERO` 予以遵循，见下文“SPZERO”。

在线资料同样让 IBM 保持 open，并为 Micro Focus 找到了上述页面（页面在 `reference/` 中，见其 README）：

- IBM：ibm.com/docs 上 Enterprise COBOL 6.4 的 `ZONEDATA` 页面：默认的 `PFD` 下所有数据都被当作有效，只有 `MIG` 和 `INVDATA(FORCENUMCMP)` 在比较中忽略区位。IBM Support 上的 technote 531373（数据无效时结果不受保证，不同 `OPT` 级别之间也可能不同）和 APAR PH37328（`NOINVDATA`：程序不处理无效数据）。z/Architecture Principles of Operation SA22-7832-13 中的 `PACK` 忽略区位，但编译器不一定用它。
- Micro Focus：运行时开关 `F`（amc.rocketsoftware.co.jp 上 Visual COBOL 8.0 和 11.0 的 HRRTRHRTSW0E）只检查中间代码和用 `CHECKNUM` 生成的代码，否则结果无效。旧知识库文章 3791 和 2343（现在在 community.rocketsoftware.com 上）：没有 `CHECKNUM` 的本机代码把数据当作有效，结果未定义。只有中间代码默认给出错误 163（COBRT163，见 microfocus.com 上 Reuze Developer 6.0 的帮助）。
- 未找到：microfocus.com/documentation 上 Visual COBOL 的页面返回 403 或 444；Wayback Machine 没有 HRRTRHRTSW0E 和 HHPFCHPERF0E 的副本，amc.rocketsoftware.co.jp 上也没有 HHPFCHPERF0E（404）。
- 所用的检索词：查找记录见 [evidence.md](../../evidence/README.md#invalid-zoned-search-terms)。

类条件 `NUMERIC` 不受此规则影响。Java 以同样的方式读这样的数（`Cobol.fromZoned`），对 Micro Focus 也给出错误 163；编译后的程序也一样，包括代码自己读这个数的地方。从这样的数据项 `MOVE` 到另一个 `USAGE DISPLAY` 的数值项有自己的规则，见下一节。

## 字符不是数字的 DISPLAY 数的 MOVE

对 GnuCOBOL，从 `USAGE DISPLAY` 的数值项 `MOVE` 到另一个这样的数据项时，按小数点对齐移动字符，字符不是数字时也一样（`run.zoned-moves = "by-characters"`）。Micro Focus、IBM 和标准是 `"by-value"`：移动的是数值，所以这样的字符按 `run.invalid-zoned` 使程序结束。

用 cobc 3.2 实测，`-std` 的每个值结果相同（`acu` 和 `acu-strict` 加 `-fno-console-is-crt`）：

| 源 | 目标 | 结果 |
| --- | --- | --- |
| `'12A'`，`PIC 999` | `PIC 9999`、`PIC 99`、`PIC 99V99` | `012A`、`2A`、`2A00` |
| `' 1 '`，`PIC 999` | `PIC 9999`；`PIC 999` | `0010`；` 1 `，字节原样 |
| `'-12'`，`PIC 999` | `PIC S9999 SIGN LEADING SEPARATE` | `+0-12` |
| `'12y'`，`PIC S999`（-129） | `PIC S9999`、`SIGN LEADING`、`TRAILING SEPARATE` | `012y`、`p129`、`0129-` |
| `'12:'`，`PIC S999` | `PIC 9999` | `0120`，源变为 `120` |
| `'-1A2'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC S9999` | `01Ar` |
| `'-12A'`、`'-12 '`、`'-000'`，同上 | `PIC S999` | `12A`、`12p`、`00p` |
| `'1?2'`，`PIC 999`；`'12:'`，`PIC S999` | `PIC 9(4) BINARY` | 252；130 |
| `'12:'`、`'12 '`、`'1A2'`、`'12y'`，`PIC S999` | `PIC XBXXX` | `1 20 `（源变为 `120`）、`1 2  `、`1 A2 `、`1 29 ` |
| `'12:'`、`'1A}'`，`PIC S999` | `PIC X(5)`；`X5(2:3)` | `120  `、`1A0  `，源同样改变；` 120 ` |
| `'*1:'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC XBXXX` | `1 :  `，源变为 `+1:` |
| `'12:'`，`PIC S999` | 组项 | `12:  `，字节原样，源不变 |
| `'45:'`，`ZS(I)`，`PIC S999` | `PIC 9999` | `0450`，`ZS(I)` 变为 `450` |

由此得出的规则：

- 描述相同（位数、小数位、符号及其位置）时，字节原样移动。
- 否则目标的每一位取源中距小数点同一位置的字符，源没有该位时为 `0`。空格或 X'00' 变为 `0`。
- 源中带符号的那个字符：数字即该数字，`p` 到 `y` 为该数字且为负，其他为 `0`。单独的符号只有 `-` 为负。
- 目标中单独的符号为 `+` 或 `-`。数字中的负号把该字符的位 X'40' 置上，不论它是什么字符（`A` 仍为 `A`，`?` 变为 X'7F'）；正号不改变它。
- 源中无效的符号在源中被改为有效：数字中为 `0`（空格除外），单独的符号为 `+`。同一 `MOVE` 中其后的目标得到改过的源。
- 带下标的源移动到多个数据项时从副本发送（`MOVE ZS(I) TO I A4`）：符号在副本中改为有效，用于其后的数据项，源本身不变；与源共享字节的数据项得到所发送的内容。
- 字母数字和字母数字编辑目标得到按上述规则读出的数字，符号位置的空格保留，源按 zoned 目标的方式改为有效。组项目标得到原样的字节。
- 二进制和浮点目标得到 `run.invalid-zoned` 读出的数值。

以下情况拒绝并说明原因，因为 cobc 3.2 移动字符所按的规则尚未实现：

- 到数值编辑项：空格保留，浮动符号放在空格之后（`' 1 '` 到 `$$$9` 得 `  1$`）。
- 到压缩十进制项：最后一位取决于 `-std`（`'12:'` 在 `default` 下得 0120，在 `ibm` 下得 012:）。
- 到 national 和 DBCS 项：cobc 3.2 说它的 `USAGE NATIONAL` 尚未完成，并移动单字节的字符。
- 到与源共享字节的数据项（经 `REDEFINES`），描述相同的和如上从副本发送的除外：cobc 得到零或源的字节，字符是数字时也一样（`PIC S999` 中的 `123` 到覆盖它的 `PIC 9999` 得 `0000`，`-123` 到 `PIC 999` 得 `00p`）。
- 来自或去往 picture 中带 `P` 的数据项，未实测。

对 GnuCOBOL，把字符 `MOVE` 到数字得到 cobc 3.2 所得的数：数字，前面有一个符号，一个小数点，空格、制表符、行结束符和逗号可以在任何位置。其他文本的处理办法见[指南](../../using/characters-to-numbers.md)。

| 源，`PIC X(4)` | `COMP-3` 和 `COMP-5` | `PIC S9(4)V99` 和 `PIC --9.99` |
| --- | --- | --- |
| `"12  "`, `" 1 2"`, `"1,2 "` | 12 | 12 |
| `"-12 "`, `"- 12"` | -12 | -12 |
| `"-1.5"`, `".125"` | -1, 0 | -1.50, 0.12 |
| `"12-"`, `"12A"` | 0 | 0 |

- `USAGE DISPLAY` 的整数得到同一个数。文本不是数时，cobc 在那里留下一些数字或零，所以在该语句处拒绝。
- 不全是数字的非数值字面量传送到 `USAGE DISPLAY` 的整数或 `COMP-3` 时，在运行之前拒绝：cobc 把它的字符放在那里。
- 使用 `DECIMAL-POINT IS COMMA` 时，逗号是小数点，句点不起作用。以语句所在的程序为准，而不是运行开始的程序。
- 到 `COMP-1` 和 `COMP-2` 时，每个字符按其最后四位当作一位数字。
- `READ INTO` 和 `RETURN INTO` 以同样方式传送记录的字符，与记录的描述无关，组项也一样。

`cobaltite run` 和编译后的程序都这样做（cobaltite-interp 的测试 `zoned_moves`、`zoned_moves_to_characters` 和 `zoned_moves_refused`，`tests/compile/zoned-moves-gc.cbl`）。Java 做得少一些（cobaltite-java 的 `zoned_moves`）：

- 字符是数字时移动数值，到字符项也一样。
- 不是数字的字符移动到 zoned 数据项或字符项，以 Java 自己的文本拒绝：`run` 和 cobc 一样移动它们（`PIC S999` 中的 `'1A2'` 到 `PIC XBXXX` 得 `1 A2 `）。
- 负零移动到带符号的 zoned 数据项，以 Java 自己的文本拒绝：cobc 和 `run` 保留负号（`-000` 得 `00p`）。
- 上述拒绝的情况以相同的文本拒绝。

## 压缩数字中未使用的半字节

位数为偶数的 `COMP-3` 项和位数为奇数的 `COMP-6` 项，最前面有一个不属于任何一位数字的半字节。它不为零时：

| 编译器 | 读取该数字 | `NUMERIC` |
| --- | --- | --- |
| Micro Focus | ◐ 点 [UAR020](../../unspecified-behaviour.md#已登记的点)：拒绝，或忽略该半字节 | 同一个点 |
| IBM、ISO 1985 | ◐ 点 [UAR027](../../unspecified-behaviour.md#已登记的点)：同上 | 同一个点 |
| RM/COBOL | ◐ 点 UAR027 | ✔ 为真（Language Reference 12，Class Condition） |
| GnuCOBOL | ✔ 忽略该半字节（用 cobc 3.2 实测），两个压缩项的某些比较以及 `SORT` 或 `MERGE` 的键除外，见下文 | ✔ 为真 |

其中是 `A` 到 `F` 时，该项不是 `NUMERIC`。读取它会结束运行，GnuCOBOL 除外。

GnuCOBOL 的情况（用 cobc 3.2 实测）：

- 数值的绝对值增大时，`ADD`、`SUBTRACT` 和 `PERFORM VARYING` 的步进把该半字节一起计算。条件是：不带小数、不超过 18 位的 `COMP-3`，只加一个不超过 9 位或 4 字节的整数，没有 `ROUNDED`，也没有短语。绝对值减小时，该半字节变为零。
- 有 `ON SIZE ERROR` 或 `NOT ON SIZE ERROR` 且只加一个数时，不为零的半字节是溢出错误。
- 尚不支持：把单个数用 `ADD`、`SUBTRACT` 或 `PERFORM VARYING` 的步进加到 `PICTURE` 以 `P` 结尾的数据项（如 `PIC 9(4)P`），而该半字节不为零，或在使用上述短语时得到超出 `PICTURE` 的和的一位数字。cobc 3.2 对有些加数计入该半字节，对有些则不计。运行在该语句处停止。
- `MOVE` 到描述相同的压缩项时复制各字节；到整数位数更多的压缩项时，该半字节作为一位数字移动。
- 其他存入数字的语句把该半字节置零。
- 在 `SORT` 或 `MERGE` 的键中，该半字节作为多一位数字计入，`A` 到 `F` 为 10 到 15。
- 比较时忽略它：与区位项、二进制项、字面量或表达式比较，以及比较两个不带小数、不超过 18 位的压缩项。
- 尚不支持：比较两个压缩项，其中一个在该处有数字，并且其中一个带小数或 `P`、超过 18 位，或两者都是位数相同且为奇数的 `COMP-6`；以及压缩项与某个压缩项的 `ABS`、`MAX`、`MIN`、`MEAN` 或 `MEDIAN` 比较。`P * 1` 和 `P + 0` 视为 `P`。cobc 3.2 在其中一些情况下计入它。运行在比较处停止；如果这样的函数以下标 `ALL` 使用其各项有这样半字节的表，例如 `MAX(T(ALL))`，则在运行之前拒绝（[应该怎么做](../../using/numbers.md#使用-gnucobol-时)）。

## 指针

规则 `run.pointers` 指定程序使用谁的指针：`ibm`，依据 Enterprise COBOL 6.4 的 Language Reference；`gnucobol`，按 cobc 3.2 的做法；或 `micro-focus`，依据 Visual COBOL 8.0 的 Language Reference。其字节顺序与 `COMP-5` 相同（见上文）。

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`、`POINTER-32` | 4 字节 | 8 字节 | 4 字节 |
| `PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER` | 8、4、✘ | 各 8 字节 | 4、✘ 手册中没有、4 |
| 作为发送项的 `ADDRESS OF` | `WORKING-STORAGE`、`LOCAL-STORAGE` 和 `LINKAGE` 中的数据项 | 还有 `BASED` 数据项的 | 还有 `FILE SECTION` 中的 |
| `SET ADDRESS OF` | `LINKAGE` 中 01 层或 77 层的记录，也包括[带 `REDEFINES` 的](../../using/calls.md#setting-the-address-of-a-redefining-item) | 以及 `BASED` 数据项；但不能是外层程序的 `GLOBAL` 数据项，cobc 无法编译 | 与 IBM 相同 |
| `SET ... UP BY`、`DOWN BY` | ✘ 手册中没有 | ✔ | ✔ 在记录之内；超出记录是错误 |
| 比较 | `=` 和 `NOT =`，不能是 `NULL = NULL` | 还有 `<`、`>` 等 | 与 IBM 相同 |
| `MOVE`、`MOVE CORRESPONDING`、`INITIALIZE` | 不允许；略过 | 移动；设为 `NULL` | `MOVE` 从级别 16 起可用，[与 `SET` 相同](../../using/other-results.md#set-和-move-中带-typedef-的-as)，之前不允许；不带 `REPLACING` 时设为 `NULL` |
| `DISPLAY` | 10 位数字；过程指针和函数指针不能显示 | `0x` 加 16 位十六进制数字 | 不允许 |
| `BY REFERENCE`、`BY CONTENT`、`BY VALUE` | ✔ 也可以是 `ADDRESS OF` | ✔ 但不能是 `BY VALUE ADDRESS OF`，cobc 3.2 对它处理有误 | 与 IBM 相同 |
| `ALLOCATE`、`FREE` | ✔ `CHARACTERS` 或 `LINKAGE` 中 01 层或 77 层的记录、`INITIALIZED`、`LOC 24` 和 `31`、`RETURNING` | ✔ `BASED` 数据项的，长度不能带小数 | 与 IBM 相同 |
| `SET ... TO ENTRY`、通过指针 `CALL` | ✔ 也可以是 `ENTRY` 语句的入口点，不能是嵌套程序的；Micro Focus 还有 `ADDRESS OF PROGRAM`，未知名称得到 `NULL` | ✔ 未知名称得到 `NULL` | 与 IBM 相同 |
| Java | ◐ 见[翻译为 Java](README.md#翻译为-java) | ◐ 同左 | ◐ 同左 |

Micro Focus 的 `USAGE EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 和 `SEMAPHORE-POINTER` 会被拒绝；`THREAD-POINTER` 与地址一样长（注 ⁶）。没有手册给出其余的大小：Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 `USAGE` 子句没有，Net Express 3.1、4.0 和 Server Express 2.0 的也没有，接受这类句柄的库例程的页面同样没有（[证据](../../../evidence/README.md#mf-sync-pointer-size)）。

Micro Focus 的线程不会执行：

- 对这四种用法的数据项使用 `OPEN`、`SET` 和 `WAIT` 时，在运行之前拒绝，因为数据项没有大小。
- 启动线程的 `START` 和使用 `THREAD-POINTER` 的 `WAIT` 在运行之前拒绝。`START N` 和 `START PP`（数据项中的程序名或过程指针）是合法的（HRLHLHPDFC05），但被当作文件的 `START`：消息是 `N is not a file`。
- 调用名称以 `CBL_EVENT_`、`CBL_MUTEX_`、`CBL_SEMAPHORE_`、`CBL_MONITOR_` 或 `CBL_THREAD_` 开头的例程时，在第一条语句之前给出警告，运行到该 `CALL` 时结束（[库例程](../../using/library-routines.md)）。
- 程序的 `THREAD-LOCAL-STORAGE SECTION` 按 `WORKING-STORAGE` 执行（HRLHLHPDF304）；方法的该节尚不支持，在运行之前拒绝。

地址是解释器的地址，而不是计算机的地址：是数据项字节中的一个数，因此组项或文件的 `MOVE` 会将其保留下来。

- 已不存在的存储的地址，只有在没有未用过的地址时才会再次分配：4 字节的指针在总计 4 GiB 之后，最早失效的地址最先分配，而相邻的空闲部分必须合并之后则按地址顺序分配；8 字节的指针则从不。因此指向已不存在的存储的指针，例如已结束的程序的 `LOCAL-STORAGE`、已被取消的程序的存储，或 `FREE` 已归还的存储，在使用时都是错误；同样，没有地址的 `LINKAGE` 数据项、`CALL` `NULL`，以及 `FREE` 一个不是 `ALLOCATE` 给出的地址，也都是错误。IBM 的手册说此时发生的事情是未定义的；cobc 3.2 会读取其他存储、崩溃或什么都不做。对 GnuCOBOL，这是我们所知的唯一差异，除此之外只是地址的数值不同。
- 不带 `INITIALIZED` 的 `ALLOCATE` 给出零。
- 调用者没有给出的形参，对 IBM 而言没有地址，与其手册所述相同；对 GnuCOBOL，其 `ADDRESS OF` 为 `NULL`，与 cobc 3.2 的做法相同。

对 Micro Focus，`INITIALIZE` 与指针：

- `INITIALIZE` 是否把指针和对象引用设为 `NULL`，由级别以及指令 `INITPTR` 和 `NOINITPTR` 决定；否则它保持它们不变：
  - 从 2.1 起，`LANGLEVEL"15"` 及以上默认设置，低于它或有 `NOMF`（主机方言即如此）时不设置；`INITPTR` 或 `NOINITPTR` 在每个级别都有效（HRLHLHPDF90B、GUID-71314EC2）；
  - 级别 12 的产品总是设置（lhpdf90b），级别 11 及以下的产品从不设置指针（lrpdf9）；
  - 级别 13 和 14 的产品则拒绝，因为级别 14 的两本手册不一致（[UDI071](../../unspecified-behaviour.md#已登记的点)）；`unguaranteed` 会设置它们；
  - 级别 11 及以下的产品拒绝对象引用，因为 lrpdf9 没有提到它（[UDI072](../../unspecified-behaviour.md#已登记的点)）；`unguaranteed` 保持它不变；
  - `REPLACING` 只针对其他类别时不涉及它们，两者都不会被拒绝；
  - 测试：`initialize_pointers_by_the_level_hrlhlhpdf90b_guid_71314ec2`、`initialize_pointers_at_level_14_udi071_lhpdf90b_hrlhlhpdf90b` 和 `micro_focus_initialize_objects_up_to_level_11_udi072_lrpdf9`（cobaltite-interp）、`initialize_and_alphabetic_by_the_level_hrlhlhpdf90b_guid_71314ec2` 和 `initialize_pointers_at_level_14_udi071_lhpdf90b`（cobaltite-java）、`langlevel-14-pointers-mf`（编译）。
- `INITIALIZE ... REPLACING DATA-POINTER BY` 或 `PROGRAM-POINTER BY` 某数据项，会把该种类的每个指针都设为该数据项，与 `SET` 相同。
- 在指令 `FASTINIT`（3.0 起默认打开；到 2.3 Update 2 为止默认 NOFASTINIT；级别 16 之前按 NOFASTINIT：到级别 12 为止没有 FASTINIT（cyadir），INITIALIZE 不改变 FILLER（Object COBOL 4.1 的 lrpdf9.htm），级别 13 到 15 取 12 和 16 都有的；测试 `fastinit_default_from_3_0_guid_4addae29`）下，在组项的每个表中，先由第一个元素把其 `FILLER` 数据项和指针给予其他元素，再设置各数据项；在带 `OCCURS DEPENDING ON` 的表之后不这样做，在可变长度的数据项中也不这样做。`NOFASTINIT` 保持它们不变。
- 关于 `FASTINIT` 做什么，这里的手册只有 HRLHLHPDF90B 中的那一句：它自己的页面（Enterprise Developer 2.1 到 5.0 和 11.0 的 GUID-4ADDAE29）只说它使普通 `INITIALIZE` 不改变的内容变为未定义，并给出默认值，所以上述情况仍被拒绝。
- `REPLACING OBJECT-REFERENCE` 会被拒绝，因为对象引用只对 IBM 执行；`REPLACING FUNCTION-POINTER` 对所有方言都会被拒绝，指针的类别对 IBM 和 GnuCOBOL 也会被拒绝。

没有任何页面说明 `FUNCTION-POINTER` 的大小，所以这样的数据项会被拒绝：

- Visual COBOL 和 Enterprise Developer 3.0 至 11.0 中它只出现在保留字表（MF12）、`JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 不处理的类型中，以及一个用它重定义 `PIC S9(9) COMP-5` 的 `JSON GENERATE` 例子中（GUID-7D25F3CC）。
- Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 只有 C 的函数指针。

使用 [CICS](../../execution/cics.md) 时，`ADDRESS OF DFHCOMMAREA` 是 COMMAREA 的地址，`EXEC CICS ADDRESS COMMAREA` 给出的也是。`LINK` 执行的程序的存储在该程序结束后即不复存在，但 `GETMAIN` 得到的除外。

- [Micro Focus 的屏幕](screens.md#micro-focus-的屏幕)
- [GnuCOBOL 的屏幕](screens.md#gnucobol-的屏幕)

## XML 和 JSON

这些语句按 IBM 的规则执行，依据其 Language Reference 和 Programming Guide，`GENERATE` 也可以按 cobc 3.2 的做法执行。它们也对 Micro Focus 执行，见下文的 [JSON](#micro-focus-的-json) 和 [XML](#micro-focus-的-xml)。对其他方言它们会被拒绝，因为对这些方言一无所知。所有文本都是 UTF-8；对 IBM，如果在国家字符数据项或组项中，则为 UTF-16。此时 `XML PARSE` 有 `XML-NTEXT`、`XML-NNAMESPACE` 和 `XML-NNAMESPACE-PREFIX`，使用 `RETURNING NATIONAL` 时也有。

两个编译器的不同之处包括：

| | IBM | cobc 3.2 |
| --- | --- | --- |
| 接收项中文本之后的部分 | 保持不变 | 变为空格 |
| 接收项太小 | `COUNT` 为接收项的大小 | `COUNT` 为整个文本的大小，对 XML 再加一 |
| 空元素 | `<A></A>` | `<A/>` |
| `WITH ATTRIBUTES` | 对所有组项 | 只对直接位于记录中的数据项 |
| XML 不能包含的字符 | 拒绝 | 在元素 `hex.NAME` 中用十六进制数字表示，`XML-CODE` 为 417，不算异常 |
| `XML-DECLARATION` | 带编码 | 不带编码，并带一个换行 |
| 表 | ✔ | 拒绝：cobc 只取第一个元素 |

如果接收项太小，对 IBM 而言 `COUNT` 是 "the count of character positions that were actually generated"。这被理解为接收项的大小。

以下内容会被拒绝，因为不知道编译器的行为：

- 对 IBM：
  - 除 1208 以外的所有 `ENCODING`，以及用于国家字符文本的 1200。
  - 含 DBCS 字符的数据项。
  - 带第一个元素属性的 `NAMESPACE`。
  - `JSON PARSE` 为非国家字符数据项给出的 ASCII 以外的字符。
  - `WITH DETAIL`。
  - `VALIDATING`，其模式是 z/OS XML System Services 的 Optimized Schema Representation（OSR，SC27-8714-03 第 634-636 页），这种格式没有公开：SA38-0681-40 只给出存放其地址的控制区（第 210 页）。
  - 按编译器选项 `XMLPARSE(COMPAT)` 方式的 `XML PARSE`。
- 对 `XML PARSE` 而言格式不正确的文档会使程序出错终止，因为手册只给出了少数几种异常的代码：结束标签不匹配，以及前缀未声明。这些会交给处理过程。
- 这样的文档在处理过程为任何事件运行之前就被拒绝，Micro Focus 也是如此（`UXJ005`、`UXJ023`、`UXJ028` 以及不支持的内容），尽管解析器会先给出该处之前的事件。`XML PARSE` 先读取到段末为止的事件。
  - 本会提前结束语句的程序（在 `XML-CODE` 中放入 -1）同样被拒绝。
  - `END-OF-INPUT` 之后的内容取决于处理过程：下一段在处理过程给出后才读取，因此被拒绝时前面各段的事件已经运行。
- Micro Focus 的 XML 语法：`ORGANIZATION IS XML`、`XD`、`IDENTIFIED BY`、`IS ATTRIBUTE`、`COUNT IN`、`NAMESPACE`、`PROCESSING-INSTRUCTION`，以及这类文件的 `OPEN`、`READ`、`WRITE`、`REWRITE`、`DELETE`、`START` 和 `CLOSE`。它能解析，但含有它的程序会被拒绝。
  - 它的页面（Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 HRLHLHXMLS01 到 HRLHLHXMLS17，以及 XML 语法扩展的指南，含 BKDIDIXMLOS002 和 BKDIDIXMLES002 到 009）给出了语法、状态码和示例。Net Express、Server Express 和 Object COBOL 4.1 没有这种语法。
  - 它需要预处理器：`$SET PREPROCESS(PREXML) ENDP`（BKDIDIXMLOS002、BKDIDIXMLEIDBC、HRLHLHXMLS16），而且 `XD` 中不能有 `TYPEDEF`、`EXTERNAL`、`THREAD-LOCAL`、`VALUE` 或 `ANY LENGTH`（BKDIDIXMLES004）。这两点都会检查：没有 `PREPROCESS(PREXML)` 时严格模式会报告这些语法，`XD` 中出现这些子句是错误。
  - HRLHLHXMLS16（“XML Preprocessor Restrictions”，Enterprise Developer 2.1 到 11.0，Visual COBOL 3.0 到 11.0）的其他限制也会检查，适用于“使用 XML 预处理器的应用程序”：设置了 `PREPROCESS(PREXML)`，或源程序中有 `XD` 或 `ORGANIZATION IS XML`：
    - 在 `XD` 中使用的 78 层必须在该 `XD` 中描述，而 `XD` 的 78 层只能在该 `XD` 和过程部中使用（`check.data.xd-constant`），包括子句中和其他 78 层的值中。该页面并没有禁止在 `XD` 中写 78 层。
    - 对 XML 文件的 `READ` 和 `WRITE` 带 `AT END` 或 `INVALID KEY` 是错误（`check.files.xml-phrase`）。页面没有提到的 `NOT AT END` 和 `NOT INVALID KEY` 被拒绝。同一程序中其他组织的文件保留这些短语，这是我们对“Use the XML FILE status variable instead”的解读，不是页面的原话。
    - 数据部中以 `PREXML--` 开头的名字是错误（`check.names.prexml`）。
    - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `level_78_of_an_xd_stays_in_it`、`xml_files_have_no_at_end_or_invalid_key` 和 `prexml_names_are_kept_for_the_preprocessor`。
  - 含有它的程序为何被拒绝：示例显示 PIC X(80) 数据项的 `"Alpha value"` 写出时去掉了尾部空格，PIC 9(18) 的 1235 去掉了前导零（BKDIDIXMLOS002），以及 `<my_tag>data<?somepi?>data</my_tag>`（BKDIDIXMLES006）。它们没有说明符号、小数点、`<` 和 `&` 这类字符、`READ` 在没有对应元素的数据项里留下什么、什么会被截断、写出哪种声明和换行（`LINE ADVANCING`），以及编码。`WRITE` 的状态是写出内容的大小，所以这些都必须精确。
  - `CHECK VALIDITY` 需要模式（schema），流还可以是 URL、管道和 CGI。
- XML 扩展（Visual COBOL 11.0 的书 "XML Extensions"，GUID-94C902E2，与 RM/COBOL 和 ACUCOBOL-GT 的相同）：含有它们的程序会停在找不到的副本上。
  - `XML INITIALIZE`、`XML EXPORT FILE`、`XML IMPORT TEXT`、`XML TRANSFORM FILE` 等语句不是编译器的语法。复制到 WORKING-STORAGE 中的副本 `lixmlall.cpy` 用 `REPLACE` 把它们变成对库 xmlif 的调用（GUID-A1EA9089、GUID-5C5BE432；RM/COBOL XML Extensions User's Guide 12.20 中的 "source text replacement"，`reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`）。
  - 两本书都没有给出 `lixmlall.cpy` 和 `lixmlrpl.cpy` 的文本，`lixmldef.cpy` 只给出了数据项 `XML-data-group`（GUID-889B3758），也没有给出 xmlif 的入口点，而它们读写的文档遵循指令 XMLGEN 生成的模型文件，其格式没有说明（GUID-8813ACAB、GUID-F39B1215）。
  - 只有两个较小的副本给出了全文，但它们含的是 XML 语句而不是调用，所以帮不上忙：`lixmltrm.cpy` 显示 `XML-Status`，执行 `Display-Status`，运行 `XML TERMINATE`，再执行一次 `Display-Status`（GUID-4119B965）；`lixmldsp.cpy` 是段 `Display-Status`，在 `XML-IsSuccess` 为假时重复 `XML GET STATUS-TEXT` 和 `Display XML-StatusText`，直到 `XML-NoMore`（GUID-AAA1CAEE）。
  - 查找记录：[evidence.md](../../evidence/micro-focus.md#mf-xml-extensions)，以及[对这些 copybook 的查找](../../../evidence/README.md#micro-focus-the-copybooks-of-the-xml-extensions-searched-again)。
- 对 GnuCOBOL：作为属性的 `COMP` 和 `COMP-3` 数据项（cobc 会按原样写出其字节）、`COMP-1` 和 `COMP-2`，以及无效的数字。还有 `SUPPRESS` 中 `WHEN` 与 `TYPE` `ATTRIBUTE` 或 `CONTENT` 一起使用的情况：此时 cobc 3.2 可能一直写到磁盘写满。

依据的手册页什么也没写的拒绝，是“手册未规定的行为”登记表中的点：`UXJ001` 至 `UXJ042`（[unspecified-behaviour.md](../../unspecified-behaviour.md#已登记的点)）。

- 消息在程序在该处做的事之后，写出代码、点和查过的内容。
- `[unspecified]` 和 `--unspecified` 的任何级别都不接受它们，因为这些语句没有可取的值；只有 `UXJ029`、`UXJ030`、`UXJ032` 至 `UXJ035` 和 `UXJ039` 至 `UXJ042` 在 `unguaranteed` 级别有值。
- 运行时才遇到的点在运行前就已决定，所以编译后的程序以同样的文本拒绝。
- 测试：`crates/cobaltite-interp/tests/unspecified_markup.rs` 中的 `markup_points_are_refused_at_every_level`，以及 `apps/cobaltite-cli/tests/compile` 中的 `markup-unspecified-mf`。

### Micro Focus 的 JSON

Visual COBOL 和 Enterprise Developer 关于 `JSON GENERATE`（GUID-EA039140，3.0 起）和 `JSON PARSE`（GUID-B0078DBA，5.0 起）的页面及其附录、代码（GUID-199F7690、GUID-77942915）和特殊寄存器（HRLHLHCLANU020，`JSON-CODE` 和 `JSON-STATUS` 为 `S9(9) BINARY`）是 IBM 的翻译：数字和文本如何转换和修剪、名字、转义、`NAME`、`SUPPRESS`、`CONVERTING … BOOLEAN`、`OMITTED`、`COUNT` 以及 `JSON-CODE` 1。因此使用 IBM 的实现，有以下不同：

- 文本为 UTF-8，国家字符接收项则为 UTF-16；没有 `ENCODING`，写它是错误。国家字符数据项[被拒绝](national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项)。
- `INDICATING`、`IGNORING`、`CONVERTING … NULL` 和组项的下标 `ALL` 按 Visual COBOL 11.0（级别 24）执行（c5hUvFM3~REdTprn24lLIg、rO5PKRtYxXpyRfrc_2cbqw、ap9ZLBEBQgJvQ8RYDXbucA）：
  - 这些短语的作用与 IBM 6.4 相同。带任何 `CONVERTING` 的数据项不能再有 `IGNORING`；在 IBM 中只有从 `NULL` 转换时才不能。
  - `JSON PARSE` 的指示项可以在组项之外。文本中没有其数据项的名字时，它也得到“不是 null”的值。
  - 没有页面说明的内容被拒绝：被指示的 null 之后的 `JSON-STATUS`、比表短的数组、对指示项的 `NAME` 或 `SUPPRESS`，以及文本中出现指示项的名字（`UXJ032` 至 `UXJ035` 和 `UXJ039` 至 `UXJ042`，在 `unguaranteed` 有值）；相互矛盾的短语（`UXJ036`、`UXJ037`）；以及对有名字的表使用 `ALL`（`UXJ038`）。[对程序的影响](../../using/json-null.md)。
- 对没有 `CONVERTING` 的 `true` 或 `false`，`JSON PARSE` 给出 `JSON-CODE` 105（IBM：107）；对 `SUPPRESS` 排除的数据项的名字给出 `JSON-STATUS` 2（其附录 E），如同没有该数据项。
- `JSON-CODE` 没有 102、103、107 和 108，也没有 `JSON-STATUS` 4。因此程序运行时拒绝：JSON 值之后还有文本、一个对象中出现两次同一名字、以及为数组的 JSON 文本。对非数字数据项的 JSON 数字（IBM 将其作为整数移动），以及其名字不在文本中的数据项的 `SUPPRESS`（唯一的例子是有名字的）也会被拒绝。
- 数据名开头的 `#` 在 JSON 中不属于名字（Visual COBOL 11.0 的 AseJ0ppO6JrB4gBS5rE5FA、c5hUvFM3~REdTprn24lLIg），只去掉一个，`XML GENERATE` 也是如此（Su1UnFQnEH6nn8hS27gU_Q）。`NAME` 给出的名字保留它。更早的版本没有提到，这里按同一规则。[对程序的影响](../../using/json-names.md)。
- 对没有元素的表，`JSON GENERATE` 写 `[]`（Visual COBOL 11.0 的 c5hUvFM3~REdTprn24lLIg 一般规则 8；Enterprise Developer 12.0 教程的输出 cpb1742952288102）。JSON GENERATE 的附录 B（GUID-6466D4E3）对只含有这种表的组项给出 `null`；这一点不起决定作用，因为教程把这种组项写成 `"children":{"child":[]}`。
- 带 `OCCURS DEPENDING ON` 的表后面的数据项：
  - 使用默认的 `NOODOSLIDE` 时，`JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 接受含有这种数据项的组项。表只有实际存在的元素，后面的数据项仍在全部元素的空间之后（Enterprise Developer 2.1 的 HRLHLHPDF40F）。使用 `ODOSLIDE` 时它们紧接在元素之后；Java 尚不支持。
  - 元素个数必须在 `OCCURS` 的 integer-1 到 integer-2 之间（同页一般规则 4b）；对 `1 TO` 也可以是 0，教程就是这样（abk1742952287635）。其他个数使运行在该语句处结束；从 0 起的较小个数可以接受（`URR060`）。[对程序的影响](../../using/json-tables.md)。
  - 没有 `ODOSLIDE` 时，表中含有另一个带 `DEPENDING ON` 的表会被拒绝（GUID-C0AA0079）。
  - 在 `MOVE` 等其他语句中，使用 `NOODOSLIDE` 且表之后还有数据项的组项具有所有出现（[哪些程序受影响](../../using/occurs-count.md)）。
  - 接收项、`COUNT` 的数据项或文本位于表当前没有的元素的空间内，并且表之后还有数据项时，运行结束：使用 `NOODOSLIDE` 时组项具有所有元素，所以它们重叠。
- `JSON PARSE` 在程序运行时拒绝把 ASCII 以外的字符放入字母数字数据项，因为没有页面说明它们在那里的代码页（`UXJ029`）；`--unspecified UXJ029=unguaranteed` 按源程序的编码放入。
- `JSON GENERATE` 的 `SUPPRESS` 使最外层组项什么都不剩时，4.0 起为它写空对象 `{"G":{}}`（GUID-EA039140，12.0 的 bo4qNheOXKz7ZQdSPlaI1g），3.0 写 `{"G":null}`（3.0 的 GUID-EA039140）。规则是 `run.json-all-suppressed`。它下面什么都不剩的组项在每个版本中都被省略。[示例](../../using/json-null.md#suppress-使组项什么都不剩micro-focus)。
- `JSON GENERATE` 在程序运行时拒绝字母数字数据项中 ASCII 以外的字符，因为没有页面说明它们从哪个代码页变成 UTF-8。程序运行前拒绝 `COMP-1` 和 `COMP-2`，因为附录 C 给 `COMP-2` 的图形被它自己称为无效，也没有说明 `COMP-1` 如何舍入。`NAME` 中 ASCII 以外的名字出于与字符相同的理由被拒绝。
- `JSON PARSE WITH DETAIL` 在没有消息要写时，与不写该短语时一样执行（ap9ZLBEBQgJvQ8RYDXbucA）。
  - `JSON-CODE` 或 `JSON-STATUS` 的每个原因是一条消息，而没有页面说明消息写到哪里、按什么顺序、偏移量怎样计数（`UXJ030`）：这时运行在该语句处结束。
  - `--unspecified UXJ030=unguaranteed` 把代码表（XFDxownIyb4srCaYz71Jpw、fuBtLnZ~pzGPW_x~V7aQ5g）中的句子写到错误输出，并给出警告。

### Micro Focus 的 XML

指令 `XMLPARSE`（GUID-958A71F1）在 Visual COBOL 3.0 到 11.0 中默认为 `XMLSS`，它给出“IBM Enterprise COBOL Version 4 的信息和事件”（GUID-DC36414C）；其事件表（HRLHLHCLANU020）与 IBM 的相同，`XML-CODE` 为 `S9(9) COMP`，`XML-INFORMATION` 为 `S9(9) BINARY`。`XML GENERATE` 的页面（HRLHLHPDFC0G）所讲的数字和文本如何转换和修剪以及转义，与 IBM 的做法相同；默认的 `PRESERVECASE`（HRCDRHCDIRC9）保留名字的大小写。因此使用 IBM 的实现，有以下不同；`XMLPARSE"COMPAT"` 被拒绝，`NOPRESERVECASE` 使 `XML GENERATE` 的数据名变为大写（见“未定义的情况在发生时拒绝”）：

- `XML PARSE` 在程序运行时拒绝含 `&` 的文档：关于引用，`XMLPARSE` 的页面只说本机代码中的 `COMPAT` 把它们作为单独的事件给出，JVM 中的 `XMLSS` 把它们与文本合并，没有说本机代码中的 `XMLSS` 怎么做。未声明的前缀也被拒绝：IBM 对它给出警告，但 XMLSS 的代码（HRLHLHAXME01）只有返回码 0、`C`、10 和 18。不匹配的结束标签给出 `000C3035`，与 IBM 相同。
- `XML GENERATE` 把 XML 不能包含的字符写成名为 `hex.` 加名字的元素，其中是字节的十六进制，与 IBM 相同，但 `XML-CODE` 保持为 0，因为 400 是它唯一的代码。只有十六进制数字都在 0 到 9 之间的字节才这样写出，因为页面没有说字母是大写还是小写，也没有说属性和内容怎么处理；其他情况在程序运行时被拒绝。
- `ENCODING` 只是说明性的，文本为 UTF-8。国家字符数据项、`RETURNING NATIONAL` 以及 `XML-NTEXT`、`XML-NNAMESPACE` 和 `XML-NNAMESPACE-PREFIX` 被[拒绝](national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项)。
- 因页面没有讲而被拒绝的有：`WITH XML-DECLARATION`，页面只讲了国家字符接收项的编码；没有内容的元素（`XML GENERATE` 在程序运行时拒绝它）；以 `xml` 开头的名字，因为页面只说以数字开头的名字加 `_`；ASCII 以外的字符；`COMP-1` 和 `COMP-2`，与 JSON 相同；以及没有元素的表（`UXJ002`）。

阅读了 Enterprise Developer 和 Visual COBOL 3.0 到 11.0 的页面（`XML GENERATE`，HRLHLHPDFC0G；`XML PARSE`，HRLHLHPDFC0F；`XMLPARSE`，GUID-958A71F1；特殊寄存器，HRLHLHCLANU020），它们在这些方面一致。四个未决点都没有写：

1. 原生代码中 `XMLSS` 的引用。
2. `hex.` 元素中字母的大小写。
3. 空元素。
4. 接收项不是 national 时的声明，以及以 `xml` 开头的名字。

Enterprise Developer 3.0 和 4.0 甚至没有关于引用的那句话。较早的产品：

- Net Express 4.0（`lrpdfc`）和 5.0（`lhclan`）以及 Server Express 4.0（`lrclan`）的 `XML PARSE` 给出 IBM Enterprise COBOL 3 的事件，即 `COMPAT`。
- Net Express 3.0 和 3.1、Server Express 1.0 到 5.0 以及 Object COBOL 4.1 没有 XML 语句。
- Net Express 5.0 的 `XML GENERATE`（`lhpdfc0g.htm`，后来取得）是 IBM Enterprise COBOL 3 的文字，没有 `WITH XML-DECLARATION`，4 个点一个都没有说明。`hex.` 的例子只是由 0 组成的数字对，看不出字母的大小写。浮点数的转换与 Visual COBOL 的页面相同。
- Net Express 的默认值 `COMPAT`（GUID-DC36414C）不是 Visual COBOL 的。

这四点也在网上搜索过，又在 Enterprise Developer 和 Visual COBOL 2.1 到 2.3 的页面（文字与 3.0 到 11.0 相同，没有 `GUID-958A71F1` 页面）、Net Express 5.1 WS1 和 6.0 以及 Server Express 5.1 和 6.0 中查过，没有能解决它们的结果。找到的内容中，Visual COBOL 4.0 的“XML considerations”（GUID-FC9A4AF5）讲的是 XML Extensions，不是这一语法。查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-xml-four-points)。所以这些拒绝保持不变，每一项都由测试 `xml_of_micro_focus` 固定。

## IBM 的面向对象 COBOL

对 IBM，用 COBOL 编写的类和方法按 Enterprise COBOL 6.4 的 Language Reference 和 Programming Guide 的描述执行。在 z/OS 上这类类是 Java 类，`java.lang.Object` 是所有类的根。这里不执行任何 Java：一次运行中的类就是随运行给出的那些类，可位于其任一文件中；`java.lang.Object` 只是根，带有 Programming Guide 提到的方法 `equals`，以及 `NEW`。

- 带 `INHERITS` 和一个父类的 `CLASS-ID`，带或不带外部名称的 `REPOSITORY` 段落（不带时按手册所述推导），带其 `WORKING-STORAGE` 的 `FACTORY` 和 `OBJECT`：每个类一份工厂数据，每个对象一份实例数据，继承来的部分也是如此。
- 带 `USING BY VALUE` 和 `RETURNING` 的 `METHOD-ID`、`LOCAL-STORAGE`、`EXIT METHOD` 和 `GOBACK`。方法可以递归。重载方法通过其签名区分：形参的 Java 类型按 Programming Guide 的表格确定，字面量的 Java 类型按其规则确定，例如最多 9 位的整数为 `int`，浮点字面量为 `double`。
- 对对象、类、`SELF` 和 `SUPER` 的 `INVOKE`，方法名为字面量，或者对通用对象引用而言放在数据项中；带 `RETURNING` 的 `NEW`；`ON EXCEPTION` 和 `NOT ON EXCEPTION`。没有 `ON EXCEPTION` 时，方法不存在会使程序终止。
- 通用的或某个类的 `USAGE OBJECT REFERENCE`，带 `VALUE NULL`；对它们的 `SET`（包括设为 `NULL` 和 `SELF`），以及对它们的比较（包括与 `NULL` 比较）。有类型的对象引用只能设为其类的对象或继承自其类的对象。
- `RECURSIVE` 程序，类的客户端必须是这种程序。其 `WORKING-STORAGE` 在所有调用中是同一个，而其 `LOCAL-STORAGE`、形参以及为其所调用程序准备的 `BY CONTENT` 和 `BY VALUE` 副本，在每次调用中各自独立，在前一次调用尚未返回时到来的调用中也是如此。

以下内容会被拒绝：

- Java 的类，例如 `java.lang.String`：对它们的 `INVOKE`，以及继承自它们的类，即使程序只是提到它们。`REPOSITORY` 段落中的 `jobjectArray`，以及 `JNIENVPTR`，因为 JNI 的服务是 Java 的服务。
- 带 `USING` 的 `NEW`（只用于 Java 类），以及 `BY REFERENCE` 或 `BY CONTENT` 的实参。
- `MOVE`、`DISPLAY` 和 `INITIALIZE` 中的对象引用，因为手册只在 `SET`、`INVOKE`、`CALL` 和条件中使用它们。组项的 `INITIALIZE` 保持它们不变。
- 使用指针的程序或方法的递归调用。

对象从不释放，程序无法察觉这一点。

GnuCOBOL 没有面向对象机制，所以对它以上内容都会被拒绝。Micro Focus 有自己的面向对象机制，参见[下文](oo-micro-focus.md#micro-focus-的面向对象-cobol)。

- [Micro Focus 的面向对象 COBOL](oo-micro-focus.md)

## 命令行和环境

在 `--dialect GC` 和 `MF` 下，程序得到 `--` 之后的内容，例如 `cobaltite run PROG.cbl -- one "two 2"`，以及计算机的环境变量。使用 `--input` 时，两者都[在描述中](../../using/input/README.md)。

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`COMMAND-LINE`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ `ACCEPT` 的格式 6（Enterprise Developer 4.0 到 11.0 的 HRLHLHPDF801），名称须放在字母数字数据项中，不能是文字，接收项也须是字母数字项；`DISPLAY ... UPON ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE` 设定的值优先。变量不存在时执行 `ON EXCEPTION`，接收项的值不定（Visual COBOL 和 Enterprise Developer 4.0 到 11.0；3.0、Net Express、Server Express 和 Object COBOL 没有这个格式）：这里不改变它，`ON EXCEPTION` 中读取它的语句会被拒绝；之后在放入新值之前使用它，程序会终止，规则与 `READ` 留下的未定义字节相同（`cobaltite run` 和编译后的程序都是如此；Java 不执行这个语句） |
| `SET ENVIRONMENT` | ✔ | ✘ 其手册中没有 |
| 变量所设值末尾的空格 | 被截去 | 是值的一部分 |
| 对不存在的实参编号 `DISPLAY ... UPON ARGUMENT-NUMBER` | 异常 | 手册未定义，因此程序出错终止 |

对 GnuCOBOL，这是 cobc 3.2 的做法。对 Micro Focus，这来自其手册；手册没有说明三点，我们按 GnuCOBOL 的方式处理：`COMMAND-LINE` 含有不带程序名的实参，实参之间以一个空格分隔；如果没有更多实参，数据项保持不变；如果没有这样的变量，数据项得到空格。程序名，即实参 0，不受支持。程序所设置的内容只对其自身有效，并用于查找其文件。

- [源程序中的选项](options.md)

## cobc 的选项

cobc 的某些选项是规则，由 `--rules` 和项目的 `rules` 给出：

| cobc 3.2 | 规则 |
| --- | --- |
| `-std=ibm`、`-std=mf` | `GC,GC+IBM`、`GC,GC+MF` |
| C 的 `long` 为 8 字节（如在 Linux 上）或 4 字节（如在 Windows 上） | `GC,GC-LP64`、`GC,GC-LLP64` |
| `-fintrinsics=PI,E`、`-fintrinsics=ALL` | 在规则文件中 `[names]` 下的 `intrinsics = ["PI", "E"]` 或 `["ALL"]` |
| `-freserved=EXAMINE`、`-fnot-reserved=FILE`、`-freserved=FOO=DISPLAY` | `[names.words]` 下的 `EXAMINE = "reserved"`、`FILE = "not-reserved"`、`FOO = { alias = "DISPLAY" }` |
| `-freserved-words=ibm`，以及 cobc 的其他列表 | `[names]` 下的 `reserved-words = "ibm"` |
| `-fregister=LIN,COL` | 在 `[names]` 下的 `registers` 中，在方言的寄存器之后加上 `"LIN"` 和 `"COL"` |
| `-fhp-octal-literals=ok`（或 `warning`、`archaic`、`obsolete`） | `[types]` 下的 `hp-octal-literals = true` |

使用 `hp-octal-literals` 时，`%377` 是数 255，与 cobc 3.2 的理解相同：在需要字符的地方也是如此，`DISPLAY %17` 显示 `15`。它最多有 22 位八进制数字。没有该规则时，这样的字面量是错误，与 cobc 相同。`-fhp-octal-literals=skip` 和 `ignore`（cobc 在其下将其视为 0）没有建模。

别名必须代表该方言保留的一个单词。方言没有其语法的保留字因此不能作为名称，但也不会被理解。

GnuCOBOL 的保留字，以及 `-freserved-words` 的各列表（`acu`、`bs2000`、`cobol85`、`cobol2002`、`cobol2014`、`gcos`、`ibm`、`mf`、`mvs`、`realia`、`rm`，以及与不带该选项相同的 `default`），就是 3.2 的 `cobc --list-reserved` 在使用它们时给出的单词，不含它所说的上下文相关的单词。不支持自己文件中的列表。`[names.words]` 修改列表中的单词。GnuCOBOL 保留而这些列表不保留的单词，在源程序声明它之处是名称；作为关键字使用时，严格模式会报告它，因为此时 cobc 什么都编译不了。带 `OVERRIDE` 的 `$SET` 所释放的单词在那里不予考虑。`names.reserved-words` 对其他方言会被拒绝，`[names.words]` 则对 GnuCOBOL 和 Micro Focus 以外的方言会被拒绝；Micro Focus 也用指令改变其保留字（参见[源程序中的选项](options.md#源程序中的选项)）。

使用 `intrinsics` 时，内部函数的名称不带 `FUNCTION` 即表示该函数，即使有数据项同名也是如此。`check` 认识它；`run` 和 `java` 拒绝这样的函数，就像它们拒绝 `REPOSITORY` 中的 `FUNCTION ALL INTRINSIC` 一样；后者只有 `--dialect MF` 会执行。

不带选项时，cobc 3.2 还会做以下事情，我们在 `--dialect GC` 下也这样做：

- 不在 `COPY ... IN` 或 `OF` 所指定的库中的拷贝簿，会从别处获取，就像没有指定库一样，并给出警告。
- 未定义的名称，在由整数、字符字面量和常量构成的、永远不为真的条件之后，只给出警告，例如在有 `78 K VALUE 115` 时的 `IF K < 16`：作用于其后直至下一个条件或 `ELSE` 的语句，在 `END-IF` 之后也是如此，直到句子结束。模型在 `crates/cobaltite-semantics/src/never.rs` 中，包括 `EVALUATE`、`WHEN` 和 `PERFORM ... UNTIL`；规则为 `names.warn-after-constant-conditions`。`check` 对此给出一条备注，`run` 拒绝它。

## Micro Focus 的 LINE SEQUENTIAL 文件

按其手册，使用默认的运行时开关 N（开）和 T（关）：在 x"1F" 及以下的每个字符之前写一个 NUL，读取时再去掉；前面没有 NUL 的制表符变为空格，直到 8 的倍数之后的下一列；空格不写成制表符。行在 Windows 上以 x"0D0A" 结束，在 UNIX 上以 x"0A" 结束（BKFHFHORGSS005）。哪一种由规则的 `platform` 决定，而不是由运行 Cobaltite 的机器决定（[semantic-rules.md](../../execution/semantic-rules.md)）；没有 `platform` 时，这类文件既不读也不写。这类文件可以 `I-O` 方式打开，`REWRITE` 用一条在磁盘上同样长的行替换最后读取的行，如果更长则给出 44。手册没有说明的情况会使程序以不支持为由终止：比记录更长的行（其余部分由下一个 `READ` 读到），以及前面没有 NUL 的控制字符。用在磁盘上更短的行 `REWRITE` 之后旧行剩下什么，是默认拒绝的点 `UFI009`（[文件状态](../../using/file-statuses.md)）。Java 也是如此。

从 Object COBOL 4.1 起，`WRITE` 可以带 `ADVANCING`，因为格式 1 也适用于这类文件（HRLHLHPDFC0E）：

- `BEFORE ADVANCING 1 LINE` 结束该行，与没有该短语的 `WRITE` 相同。在 `platform = "unix"` 时，行数为 2 或更多的 `BEFORE ADVANCING n LINES` 在其后留下 n - 1 个空行，每个是 x"0A"。
- 在 `platform = "windows"` 时，2 行或更多默认被拒绝（`UFI042`）：没有页面说明空行是 x"0D0A" 还是 x"0A"。`--unspecified UFI042=unguaranteed` 写 x"0D0A"。
- `AFTER ADVANCING`、`BEFORE ADVANCING PAGE` 和 `BEFORE ADVANCING 0 LINES` 默认被拒绝（[`UFI042`](../../unspecified-behaviour.md)）：它们在每行的行结束符之外还写出控制字符（COBOL for UNIX 5.0 的 system-reference-2-54），但没有页面说明是哪些。`--unspecified UFI042=unguaranteed` 在记录之前为每行写一个 x"0A"，换页写 x"0C"，并在每条记录之后写行结束符。
- 在 COBOL 3.2 及更早版本中，这类文件的所有 `ADVANCING` 都被拒绝，因为它“must not use the BEFORE or AFTER clause”（3.2 的 file.1）。3.2 之前的版本没有这样的页面，按 3.2 处理。

## Micro Focus 中不存在的文件

使用指令 `OPTIONAL-FILE`（默认，HRCDRHCDIR4W）时，`OPEN I-O` 和 `OPEN EXTEND` 把文件当作 `OPTIONAL`（HRLHLHPDFA07 中的 `OPEN`）：不存在的文件会被创建，状态为 05，即 `OPTIONAL` 文件原本不存在时的状态。带 `NOT OPTIONAL` 时，`OPEN I-O` 给出 35；该短语对 `EXTEND` 不起作用（HRLHLHPDF209）。顺序文件、行顺序文件、相对文件和索引文件都是如此。对 IBM 和 GnuCOBOL，只有带 `OPTIONAL` 的文件会被创建，其他文件给出 35。使用 `NOOPTIONAL-FILE` 时，两者都给出 35，由 `RM` 设定该指令时也一样（BKCGCGRMCIS002F015，Enterprise Developer 2.3 Update 1）。

## 文件未打开时长度无效的记录

记录长度无效，同时文件没有为该语句打开，或 `REWRITE` 之前没有读过记录时，`WRITE` 或 `REWRITE` 有两种可能的状态。在 GnuCOBOL 中取文件的状态 48、49 或 43，与 `cobc` 3.2 相同。在其他所有方言中这是点 `UFI056`，默认在该语句处拒绝；`unguaranteed` 与 GnuCOBOL 相同（[evidence](../../../evidence/README.md#state-before-length)）。

## IBM 中文件的环境变量

文件位于环境变量 `DD_` 加文件名所指之处，或者只用文件名的那个环境变量所指之处；都没有时，就用文件名本身。对 IBM，这个文件名是 assignment-name 的外部名，即 `label-` 和 `S-` 或 `AS-` 之后的部分（SC27-8713-03 第 142 页）。解释器、原生代码和 Java 都这样做。

对 IBM，只用文件名的那个变量存放的是动态分配的选项，而不是路径（规则 `run.files.variable-contents = "allocation"`，"Assignment name for environment variable"，第 143-145 页）：

- QSAM 文件和行顺序文件用 `PATH(` 加绝对路径，此时文件就是它。
- 或者用 `DSN(` 加 z/OS 的数据集，并带第 144 和 145 页为 QSAM 文件和 VSAM 文件画出的选项。这里无法分配数据集，所以 `OPEN` 给出状态 98，选项无效时也一样（第 143 页），对 `SORT ... USING` 和 `GIVING` 也是如此；选项按图检查，选项的值本身属于 z/OS。

其他方言把这个值当作路径：

- GnuCOBOL（cobc 3.2，`-std=default` 和 `ibm`，手工测量）把这个值当作路径，即 `"path"`，RM/COBOL 也是如此（RM/COBOL 12 的 User's Guide 第 24-25 页和第 68-70 页）：这时 `PATH(...)` 是一个不存在的文件夹 `PATH(` 中的名字。
- Micro Focus 也把它当作路径，但查找方式不同，见下文。

<a id="environment-variables-of-files-for-micro-focus"></a>

## 文件的环境变量：Micro Focus

Micro Focus 对文件名（常量、数据项的内容或 `ASSIGN TO EXTERNAL` 的名字）逐个元素进行映射（规则 `run.files.variable-contents = "micro-focus"`；Enterprise Developer 11.0 的「ファイル名マッピング」BKFHFHNAMEU002，与 Visual COBOL 11.0 的 Filename Mapping，xyn1742952235418 相同）。

元素如何映射：

- 元素是分隔符之间的部分，Windows 上分隔符是 `\`，UNIX 上是 `/`。
- 对每个元素，先去掉前面的 `$`，查找环境变量 `dd_` 加该元素，再查找 `DD_` 加该元素（Server Express 4.0 SP2 mgfile 的「Filename Mapping」，例 1 和例 2），只有在 `ASSIGN TO EXTERNAL` 或带 `$` 时才查找只用该元素的变量。
- 找到的值替换该元素，否则保留该元素，但分隔符之前带 `$` 的元素连同其分隔符一起去掉。没有被映射、带 `$` 的最后一个元素保持原样，与单独的 `$file1` 相同：只有以 `$` 开头且含分隔符的名字才去掉第一个元素（Visual COBOL 2.3 Update 2 和 11.0 的 BKFHFHNAMEU002；HHFLCHNAME06）。所以什么都没设置时，`A/$X` 就是 `A/$X`。
- 因此 `ASSIGN TO "$file1"` 位于 `dd_file1`，其次是 `file1`，否则就是 `$file1`（HHFLCHNAME06）；常量 `"F"` 不会用变量 `F`。
- `ASSIGN TO EXTERNAL UT-S-MASTER` 的名字是最后一个连字符之后的部分，即 `MASTER`（HRLHLHPDF209、BKFHFHNAMES006）；其后什么都没有时，程序不执行。
- IBM 的选项 `PATH(` 和 `DSN(` 不读取。
- 分隔符取平台的，平台由规则给出（`platform = "windows"` 或 `"unix"`），而不是运行程序的计算机；平台未知时，两种平台映射结果不同的名字不会打开，程序停止并说明理由。

不支持且出现时拒绝的有：

- `$$` 和 Fileshare 服务器。
- Windows 上或平台未知时的管道：见 [Micro Focus 的管道](#micro-focus-的管道)。

含 `;` 的值给出多条路径，Windows 和 UNIX 都一样（「複数パス」，Visual COBOL 2.3 Update 2 和 11.0 的 BKFHFHNAMES009；Server Express 1.0 到 2.2 和 Net Express 3.0 到 4.0 的 fhname 3.3.1；Server Express 4.0 SP2 到 5.1 和 Net Express 5.0、5.1 的 fhname）。元素依次被每条路径替换，名字的其余部分接在后面。取哪条路径取决于 OPEN：

- `INPUT`、`I-O` 和 `EXTEND` 取找到文件的第一条路径（"対象のファイルが検出された最初のパスに展開されます"）；只有「文件未找到」才转到下一条路径，其他错误就是该 OPEN 的错误。
- 哪条路径里都没有的文件，由创建它的 `I-O` 和 `EXTEND` 在第一条路径中创建；`INPUT` 给出 35。
- 从 Server Express 4.0 SP2 和 Net Express 5.0 起，`OUTPUT` 以及 `SORT ... GIVING` 取第一条路径（"定義されている最初のパス"；"expanded to the first path named"，Server Express 4.0 SP2 的 fhname），除非文件处理器配置文件在 `[XFH-DEFAULT]` 下有 `SEARCHONCREATE=ON`（HRFLRHEXFH29）：这时取找到文件的第一条路径并覆盖该文件，否则取第一条。
- 在此之前，即 Server Express 1.0 到 2.2、Net Express 3.0 到 4.0 以及级别 11 中，`OUTPUT` 也查找文件："For files opened I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created in the first directory in the search sequence"（fhname 的 3.3.1；Server Express 2.2 的日文版相同）。
- `dd_dir=/a;/b;` 且文件只在 `/b` 中时，`dir/f` 的 `INPUT` 和 `EXTEND` 用 `/b/f`，`OUTPUT` 创建 `/a/f`（`MF:SX-2.2` 和 `MF:NE-3.1` 下为 `/b/f`）。
- 在级别 13 到 24 中，`:` 不是路径的分隔符：UNIX 上 `dd_C=d:x` 就是路径 `d:x`（只有 COBOL 3.2 使用 `:`）。

在 OPEN 时、创建任何文件之前拒绝的有：

- 在级别 12（Net Express 4.0，或 5.0 和 Server Express 4.0 SP2）以及 Server Express 4.0 SP1（其英文 File Handling 不在任何镜像上）中，对不在第一条而在其他路径中的文件的 `OUTPUT`：上面两条规则给出不同的文件。
- 一个名字的两个元素都有列表：该页只说明了一个。
- 最后一项之前的空项。最后的空项（如该页自己的 `dd_dir=/a/b;/c/d;`）被忽略，但如果文件不在任何路径中、却在去掉列表元素后的名字处，则拒绝，因为该空项可能表示当前目录，而该页没有说明。
- 库，即含 `.lbr` 的项（「ライブラリ名」，BKFHFHNAMES010），这里没有实现。
- 设置了 COBDATA 时：列表中没有分隔符的路径，或在 `DIALECT"ACU"` 下的任何列表，因为没有页面说明 COBDATA 是否也适用于列表的路径。
- 在 Java 中，`SEARCHONCREATE` 会给出第一条以外的路径或上面的某个拒绝、且存在文件处理器配置文件时的 `OUTPUT`，因为 Java 不读取其中的 `SEARCHONCREATE`。

Object COBOL 4.1 和 COBOL 3.2 对多条路径有各自的规则（见下文）。测试：`cobaltite-runtime` 的 `mapping_of_2_x_bkfhfhnameu002_bkfhfhnames009`，`cobaltite-interp` 的 `micro_focus_2_3_files` 中的程序（`path_lists_of_2_3_bkfhfhnames009`、`path_lists_refused_bkfhfhnames009`、`search_on_create_hrflrhexfh29`、`output_of_lists_before_4_0_sp2_fhname`），以及 `cobaltite-java` 的 `path_lists_bkfhfhnames009` 和 `path_lists_refused_bkfhfhnames009`。

引号和转义字符，两者都在运行时配置中设置（见下文）：

- 含空格的名字放在引号中，引号不是名字的一部分（「ファイル名の動的割り当て」BKFHFHNAMES005 的例 2），在所有平台上都如此：引号是调节项 `filename_quote_char`，默认为 `"`，两个引号表示一个引号（HRRTRHRTCF11，没有指明平台）。
- 设置了调节项 `filename_escape_char` 时，其后的字符原样作为名字的一部分，转义字符本身不是（HRRTRHRTCF12）；`$`、`\` 或 `/` 前的转义字符以及末尾的转义字符会被拒绝，因为没有页面说明映射如何处理它。

映射的步骤按规则给出的版本（`syntax = "MF:<version>"`）；不给版本时按最新版本，即上文所述。各版本的手册在三处不同，每个版本按自己的手册：

- 从 Server Express 4.0 SP2 和 Net Express 5.0 起映射每个元素（Server Express 4.0 SP2 和 5.0、Net Express 5.0 的 fhname；Net Express 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的 fhname_7；Enterprise Developer 3.0 到 11.0 的 BKFHFHNAMEU002）。Enterprise Developer 和 Visual COBOL 2.1 到 2.3 Update 2（级别 16 到 18）也一样：Visual COBOL 2.3 Update 2 的「ファイル名マッピング」BKFHFHNAMEU002，以及 Enterprise Developer 2.1 到 2.3 Update 1 面向 Windows 的 `BKFHFHNAME`；那里 `DD_` 列在 Windows 的环境变量中（2.1 到 2.3 Update 2 的 HRENRHENVV01），按 Server Express 4.0 SP2 的 mgfile 排在 `dd_` 之后。测试：`cobaltite-interp` 的 `elements_of_2_3_bkfhfhnameu002`。
- Server Express 1.0、2.0、2.2 和 Net Express 3.0、3.1、4.0 只映射第一个元素（各自的 fhname；Server Express 2.2 用的是唯一找到的日文页）。名字的其余部分照原样保留。
- 从 Server Express 4.0 SP2 起在 `dd_` 之后找 `DD_`（4.0 SP2 的 mgfile，BKFHFHNAMEU002）。更早的 fhname 都只说 `dd_`，但没说不找 `DD_`（Object COBOL 4.1 两者都找），所以在这些版本中，只有 `DD_` 变量能映射的名字被拒绝。
- Server Express 1.0 到 2.2 在变量名中把元素里的 `.` 写作 `_`（"you must replace the "." with the underscore character"，fhname）；Net Express 不这样，Server Express 4.0 SP2 起也不这样。

Object COBOL 4.1（`MF:OC-4.1`）有自己的步骤（其 fhname 的 2.3）：

- 只映射第一个元素，用 `dd_` 或 `DD_`，`.` 写作 `_`；`ASSIGN TO EXTERNAL` 时也用元素本身；
- 以分隔符、`-` 或数字开头的名字不映射；
- 开头的 `$` 强制映射（2.3.5）：`"$file1"` 找 `dd_file1` 或 `DD_file1`，然后是 `$file1`；都没有时 OPEN 得到 35，不创建文件。只有开头的 `$` 特殊，`x/$y` 只映射 `x`；
- `dd_` 的值含 `;` 时是路径列表（2.3.1）：取第一个存在该文件的路径，否则第一条；OPEN I-O、OUTPUT 和 EXTEND 也一样，哪里都没有时在第一个目录中创建文件；COBDATA 不作用于带分隔符的路径；
- EXTERNAL 名字按最后一个连字符之后的部分映射（"only the last element of the filename following the final hyphen is significant"，2.3.2），依次找 `dd_` 或 `DD_`、其 `$` 变量、变量本身，所以 `UT-S-MASTER` 找 `dd_MASTER`；
- 拒绝：`$` 的值带列表（`;`）、管道或 `&`，用 2.3.5 的句子；只设置了 `file1` 的 `$file1`，因为该页不找 `file1` 而后来的页找；单独的 `$` 或 `$dir/file1`；列表最后之前有空项，或以 `;` 结尾而文件只在去掉该元素的名字处；设置了 COBDATA 时列表中的裸路径；没有变量映射的带连字符的 EXTERNAL 名字；`dd_` 和 `DD_` 都设置且路径不同。

COBOL 3.2（`MF:COBOL-3.2`）在 UNIX 上也有自己的步骤：Micro Focus COBOL System Reference 第 1 卷（HP B2433-90044，Issue 2 April 1994，即 COBOL 3.2.20 的 `main.1` 列出的那本书）第 11 章 External File-name Mapping 的 "Operation"，第 51 页；COBDATA 另见第 2 卷（B2433-90046）第 72 页。它在实质上就是 Object COBOL 4.1 的步骤，区别如下：

- 值中的多条路径用 `:` 分隔，依次查找，开头的 `:` 表示当前目录；哪里都没有的文件在第一条路径中打开或创建（"it will be created in the first directory in the search sequence"；"If no file is found, the first directory is used if a file is to be created"，第 72 页）。每种打开方式都这样查找，包括 EXTEND：第 72 页不分方式；第 51 页虽说多条路径 "for files OPENed for INPUT or I/O"，但其下一句也用于 OUTPUT。
- `ASSIGN TO EXTERNAL`：变量是最后一个连字符之后的部分（`a-b-c-defg` 找 `dd_defg`，再找 `$defg`，再找 `defg`）。
- 开头的 `$` 强制映射：`"$file1"` 找 `dd_file1` 或 `DD_file1`，然后是 `$file1`，都没有时 OPEN 得到 35（"file not found"），因为该页说不再找未映射的名字。值必须是一个文件名：`:` 列表、管道或 `&` 用第 51 页的句子拒绝。
- 值为空的变量不映射（"the contents of this are not set"）。
- COBDATA（`:directory:directory...`）只在没有变量映射该名字时才用（"The full mapping order for files is: 1. Any dd_ or cobcap environment mappings 2. Any ASSIGN TO EXTERNAL mappings 3. Any COBDATA environment mappings"，第 72 页），带 `/` 的名字也用；以 `/` 或 `-` 开头的名字保持原样，设置了 COBDATA 时也是如此。
- 以数字开头的名字不用 `dd_` 映射，但 COBDATA 会映射它，因为其页面只列出 `/` 和 `-`。
- 没有 COBCONFIG 时，运行时配置文件是 `$COBDIR/cobconfig`（见下文）。

`MF:COBOL-3.2` 在 OPEN 时拒绝以下情况，并说明原因：

- UNIX 以外的平台或平台未知：该书是 UNIX 版。
- `dd_` 和 `DD_` 都设置且路径不同。
- `$` 配路径列表、其值中有管道或 `&`，或 `$` 在带 `/` 的名字前（"supported only when mapping is to a file-name"）；没有设置 `dd_file1`、`DD_file1` 和 `$file1` 而设置了 `file1`，因为该页不找 `file1` 而后来的页找。
- 没有变量映射的带连字符的 EXTERNAL 名字。
- 单元素名字的路径列表中有空路径；设置了 COBDATA 时的路径列表。
- `dd_` 映射到的相对路径不在当前目录、却在 COBDATA 的另一个目录中，因为第 72 页没说 COBDATA 是否也作用于它；不以 `:` 开头的 COBDATA（"the search will not work"）。
- `%NLS%`、值开头的 `&`（索引与数据分开）以及管道（`<`、`>`、`|`），这里都不做。
- 外部文件映射器（`environment_mapper`，HRRTRHRTCF06），3.2 没有任何页面说明它。
- 运行时配置文件的 `setenv` 给变量的值与环境原有的值不同：这些值 "override values already set in the environment"（第 2 卷第 19 页），而映射先看 `dd_` 环境变量，再看 cobconfig 的变量。

只给级别 10（`MF:LEVEL-10`）时，它是 COBOL 3.2 或 Object COBOL 4.1：两个步骤得到同一个文件（或没有变量时 `$` 同样得到状态 35）才打开该名字，否则拒绝，并要求给出产品（`MF:COBOL-3.2` 或 `MF:OC-4.1`）。

Java 还没有 3.2 的步骤：`MF:COBOL-3.2` 或只给级别 10 的文件在翻译程序时被拒绝。

测试：`cobaltite-runtime` 的 `mapping_of_cobol_3_2_bb243390044_15145_51` 和 `mapping_by_version`，`cobaltite-interp` 的 `micro_focus_3_2_files` 中的程序，`cobaltite-java` 的 `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`、`path_lists_bkfhfhnames009` 和 `external_names_of_object_cobol_4_1`，以及 `cobaltite-cli` 的 `files_as_the_guide_tells` 中的程序。

只给级别 11（`MF:LEVEL-11`）时，Windows 上是 Net Express 3.0、3.1，UNIX 上是 Server Express 2.0、2.2，由规则的平台决定。

手册分不出版本时，只有该版本可能的每种步骤都得到同一个文件，才打开这个名字；否则程序停止，并说明各步骤得到的文件：

- 级别 12：Net Express 4.0 只映射第一个元素，Server Express 4.0 SP2 映射每个元素。
- Server Express 4.0 SP1（`MF:SX-4.0-SP1`）：其英文 File Handling 不在任何镜像上，Wayback Machine 也没有存档。其日文 fhname 与 2.2 的字节相同，而 Server Express 5.0 和 5.1 的日文页仍写第一个元素、英文页已写每个元素，所以 2.2 之后的日文页不能说明步骤。
- 级别 1 到 9：有 `dd_` 映射（DG/UX 的 COBOL 4.0.5），但没有找到其步骤的页面，所以上面每种步骤都算。

`ASSIGN TO DYNAMIC data-item` 在打开文件时从数据项取文件名（HRLHLHPDF209；BKFHFHNAMES005 及其示例 HHFLCHNAME02），并像其他数据项的内容一样映射，即用 `dd_` 和 `DD_`，不用只有名字的变量。它不能带常量（HRLHLHPDF209）。程序没有声明该数据项时，Micro Focus 的编译器会自动生成一个 PIC X(255) 的数据项（BKFHFHNAMES005），Cobaltite 也这样做：在工作存储节中生成一个 77 级、不带 VALUE 的数据项，程序可以向它 MOVE。没有 `DYNAMIC` 时也是如此，在 `PRINTER` 之后同样，除非指定了 `ASSIGN"EXTERNAL"`（HRLHLHPDF209、HRCDRHCDIR1D）：

- `SELECT F ASSIGN TO OUTNAME` 打开的是程序放进 `OUTNAME` 的文件名，无论该数据项是否声明，而不是名为 `OUTNAME` 的文件。
- 程序必须在 `OPEN` 之前给该数据项赋值（BKFHFHNAMES005）。没有赋值时文件名全是空格，没有页面说明此时会怎样，无论是否设置了 `COBDATA`，运行都在 `OPEN` 处以该信息结束。
- 该数据项的大小如下，带 `DYNAMIC` 时也一样：
  - 从 Net Express 3.0 和 Server Express 1.0 起是 PIC X(255)（Net Express 3.0 到 5.1、Server Express 1.0 到 5.1 的 fhname，BKFHFHNAMES005）。
  - 级别 10 的 COBOL 3.2（System Reference Vol 1，B2433-90044 的 Dynamic File Assignment）和 Object COBOL 4.1（fhname 的 2.2.2）是 PIC X(65)。
  - 级别 1 到 9：没有页面说明其大小，是点 `UFI032`，默认在执行任何内容之前拒绝。`unguaranteed` 按 PIC X(65) 处理。
- `SELECT` 自己的文件名（`SELECT F ASSIGN TO F`）就是文件的名字，与 `select filename-1 assign to printer filename-1` 相同（HRCDRHCDIR1E）。其他文件的名字被拒绝。

只在 `ASSIGN` 中出现的单词永远得不到值，而各版本的页面对它说法不一。例如程序既没有声明 `OUTNAME`，语句和报表的 `SOURCE` 中也没有它时的 `SELECT F ASSIGN TO OUTNAME`。

- 2.3 Update 1、2.3 Update 2 和 6.0：文件名就是所写的单词。这些版本的 HRCDRHCDIR1D 说，在默认的 `ASSIGN"DYNAMIC"` 下子句中是外部文件引用。由于其他版本不同，`check` 和 `lint` 会给出警告 `PRT004`。
- 其他所有版本：点 `UFI027`，默认在执行任何内容之前拒绝。那里的 HRCDRHCDIR1D 说它是数据名，而没有页面说明程序无法赋值的数据项在 `OPEN` 时会怎样。`unguaranteed` 打开以该单词为名的文件。
- 仅限 Micro Focus 9.0：消息说明编译器为该单词生成 `PIC X(255)` 的数据项，程序必须在 `OPEN` 之前给它赋值（eci1743705375553、HRLHLHPDF209），并给出字面量、声明的数据项和 `EXTERNAL`；其他版本保留上面的消息。
- 要在所有版本中打开以该单词为名的文件，请写成文字 `ASSIGN TO "OUTNAME"`，或声明该数据项并把名称传送给它。见 [ASSIGN](../../using/input/README.md#assign)。
- 单词前的 `EXTERNAL` 和 `ASSIGN"EXTERNAL"` 可能指向另一个文件：从 Net Express 3.0 和 Server Express 1.0 起，它们取最后一个连字符之后的部分并转为大写，所以 `EXTERNAL OUT-FILE` 是 `FILE`（HRLHLHPDF209、HRCDRHCDIR1D）。在级别 10 中，没有变量映射的带连字符单词在 `OPEN` 时被拒绝（B2433-90044 第 51 页，fhname 的 2.3.2）。
- 在这个或另一个 `SELECT` 中，单词前有 `DYNAMIC` 时，它在所有版本中都是数据项。
- `SORT` 的工作文件不按名字打开，所以它的单词不会被拒绝。
- 各版本的页面见 [evidence](../../evidence/README.md#mf-assign-undeclared-word)。

HRLHLHPDF209（以及 Server Express 4.0 SP2 的 lhpdf209、Object COBOL 4.1 的 lrpdf2）中的一句 "If the DYNAMIC option is used, the word specified for the external file-name is interpreted as external-file-reference" 与同一页（"the value of literal-1 or data-name-1 ... is the specified file's name"）和 BKFHFHNAMES005 相矛盾；这里遵循后两者。

COBDATA 给出若干位置，Windows 上以 `;` 分隔，UNIX 上以 `:` 分隔；经过上述映射后名字中不含 `\` 或 `/` 的文件，在这些位置中查找（Visual COBOL 11.0 的「環境変数」HRENRHENVV01，4.0 起相同）。

- 该页没有说明的部分取自 Server Express 4.0 SP2 的 COBDATA（cyaenv，付録 A）：空的位置表示当前目录；取第一个能读取该文件的位置；哪里都没有的文件在第一个位置创建。
- COBDATA 已设置时，以 `-` 开头的名字会被拒绝，因为该页说 `dd_` 和 COBDATA 都不映射它，而 11.0 的页面没有说明；平台未知时任何名字都会被拒绝，因为位置的分隔符取决于平台。
- 在 Windows 上，Enterprise Developer 2.1 到 2.2 Update 2 把 COBDATA 列为 "システムで使用するために予約されています"（2.1、2.2、2.2 Update 1 和 2.2 Update 2 的 HRENRHENVV01），所以在这些版本中设置了 COBDATA 时文件会被拒绝；没有产品的级别 16 到 18 也一样（18 是 2.2 Update 2 或 2.3）。从 2.3 起它指定数据文件的位置（2.3 到 2.3 Update 2 的 HRENRHENVV01），在 UNIX 上所有这些版本都如此（BKCYCYAENV）。测试：`cobaltite-interp` 的 `cobdata_on_windows_hrenrhenvv01` 和 `cobaltite-java` 的 `path_lists_refused_bkfhfhnames009`。

用 `DIALECT"ACU"` 编译时，带子路径的名字也在 COBDATA 的各位置中查找，与不带子路径的名字相同："RM/COBOL または ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てでサブパスを使用できますが、各ファイル処理システムの関連する DIALECT 値または IDXFORMAT 値を使用してコンパイルする必要があります"（Enterprise Developer 和 Visual COBOL 3.0 到 11.0 的 HRENRHENVV01）。

- 因此 `COBDATA=/a:/b` 时，`d/in.txt` 是 `/a/d/in.txt` 或 `/b/d/in.txt` 中第一个能读取的。
- 这里只有 `DIALECT"ACU"` 这样做：带 `DIALECT"RM"` 的程序在运行前被拒绝，`"0"`、`"8"` 和 `"21"` 以外的 `IDXFORMAT` 在打开索引文件处被拒绝（见[文件处理器配置](#micro-focus-的文件处理器配置)），单独的 `ACU` 指令不是 DIALECT。
- 拒绝：从根开始的名字（以 `/` 或 `\` 开头，或 Windows 上带驱动器），因为该页没有说明它是否接在位置之后。
- 测试：`cobaltite-runtime` 的 `cobdata`，`cobaltite-java` 的 `cobdata_subpaths`，以及 `cobaltite-cli` 编译测试的 `cobdata-acu-mf`（解释器和原生代码）。

`cobaltite-interp` 的测试 `variables_hold_paths_for_micro_focus`、`assign_to_dynamic` 和 `platform_constants_not_known`，`cobaltite-runtime` 的 `filename_mapping_of_micro_focus` 和 `cobdata`，以及 `cobaltite-java` 的 `filename_mapping` 和 `assign_to_dynamic` 固定了这些行为。解释器、原生代码和 Java 都这样做。

扩展文件映射器 Mfextmap（Enterprise Developer 11.0 的 BKFHFHNAMEU003、BKFHFHNAMES016 至 BKFHFHNAMES019，示例 HHFLCHNAME04；Visual COBOL 没有这些页面）在运行时配置含有 `set environment_mapper=TRUE` 时读取（HRRTRHRTCF06；默认为 FALSE；运行时配置见下文）。

- 在哪里找 `mfextmap.dat`（BKFHFHNAMES017）：设置了 MFEXTMAP 时，在它的每个目录中找，第一个有该文件的目录给出条目；都没有时只看环境变量。没有 MFEXTMAP 时：先当前目录，再 COBDIR 的每个目录。
- 多条路径：MFEXTMAP 和 COBDIR 都可以有多条（"Both MFEXTMAP and COBDIR can have multiple paths defined"，BKFHFHNAMES017 和 Net Express 5.1 fhname 的 Mapper File Location），用 `;` 分隔，即 Windows 上 COBDIR 的形式（`[;] path-name [; path-name ] ...`，Object COBOL 4.1 的 prwrit 1.12）。空路径是当前目录。
- 它的每一行是一个分配名，后面是物理名，含空格时放在引号中（BKFHFHNAMES016）；在上述映射中，它的名字算作环境变量。
- 该调节项只用于原生 COBOL（HRRTRHRTCF06），所以解释器和原生代码读取映射器，Java 不读取。

会被拒绝并说明理由的有：

- UNIX 上的映射器，因为 MFEXTMAP 只出现在 Windows 的环境变量中（HRENRHENVV01），不在 UNIX 的环境变量中（BKCYCYAENV），Object COBOL 4.1 也说 UNIX 上没有它；平台未知时的映射器。
- `mfextmap.dat` 和环境变量给出不同值的名字，或者只有大小写不同才匹配的名字，因为没有页面说明哪个优先。
- 物理名后面的选项，例如 `(printer)`，没有页面说明。

`cobaltite-runtime` 的测试 `external_file_mapper` 固定了这些行为。

常量名字保留其中的空格，因为编译器会给它加上引号（BKFHFHNAMES004）。数据项的值含有空格而不在引号中时，打开文件时会被拒绝：

- BKFHFHNAMES005 说在 Windows 上这样的名字必须放在引号中，而 11.0 及以前的页面都没有说明不加引号时是什么（查阅过：BKFHFHNAMES002、BKFHFHNAMES005、HRRTRHRTCF11 `filename_quote_char`、Server Express 4.0 SP2 的 cyaenv，以及 HRCLRHCALL0A，其中名字在第一个空格处结束，但那是程序名）。
- 在 UNIX 上值也可以放在引号中：虽然只有 BKFHFHNAMES005 的 Windows 示例有引号，但 HRRTRHRTCF11 没有指明平台；以前仅凭该示例而拒绝了它们。

`cobaltite-runtime` 的测试 `filename_mapping_of_micro_focus` 和 `quotes_and_escapes_of_the_configuration` 固定了这些行为；解释器、原生代码和 Java 都这样做，Java 使用默认的引号，因为它不读取配置（见下文）。

查过而没有说明的：Server Express 1.0 至 5.1、Net Express 3.0 至 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的 fhname，Object COBOL 4.1（fhname 2.3 和 2.3.5，pradva 2.4，prwrit 1.12），Enterprise Developer 3.0 至 11.0（BKFHFHNAMEU002、BKFHFHNAMES016 至 BKFHFHNAMES019、HRLHLHPDF209、HRLHLHCLANU005、HRRTRHRTCF06），Enterprise Developer 11.0 的英文 File Handling 页面，Server Express 4.0 SP2 的 cyaenv 和 cyconf，以及 Personal COBOL 1.1（1996）的示例和 `oocobol.err`：

- `ASSIGN TO EXTERNAL` 的字用于 `dd_` 时的大小写：HRLHLHCLANU005 说 COBOL 字中小写等于大写，没有常量时外部名转为大写，但没有列出 external-file-reference；没有页面说明 `dd_` 得到的大小写。Cobaltite 按大写取这个字。
- 映射器与环境变量给出不同值，以及仅大小写不同才匹配的名字：fhname 的 Mapper File Location 和 BKFHFHNAMES017 说没有文件时只看环境变量，BKFHFHNAMEU002 把映射器的条目叫作扩展环境变量，但没有页面说明两者都有这个名字时哪个优先。
- 物理名后面的选项：BKFHFHNAMES016 和 Net Express 5.1 fhname 的 Mapper File Structure 给出 `myfile "my file name(printer)"` 作为文件处理器选项的位置，但这些版本的页面都没有说明有哪些选项、各做什么。

## Micro Focus 的设备名

`device_name_detection` 为 TRUE（默认值，HRRTRHRTCF1S）时，文件名经过文件名映射后若是设备名，文件就在该设备上打开；名字可以来自静态、动态或外部分配（BKFHFHNAMES011）。哪些名字，在哪个平台上：

| 名字 | UNIX | Windows | 是什么 |
| --- | --- | --- | --- |
| `:CI:`、`stdin` | ✔ | ✔ | 标准输入，`ACCEPT` 也读它 |
| `:CI`、`RDR` | 拒绝 | ✔ | 同上 |
| `:CO:`、`stdout` | ✔ | ✔ | 标准输出，`DISPLAY` 也写它 |
| `:CO` | 拒绝 | ✔ | 同上 |
| `:CE:`、`stderr` | ✔ | ✔ | 标准错误，`DISPLAY UPON SYSERR` 也写它 |
| `ERR`、`ERR:` | 拒绝 | ✔ | 同上 |
| `CON`、`CON:` | 拒绝 | ✔ | 控制台：`OPEN INPUT` 时是标准输入，`OUTPUT` 和 `EXTEND` 时是标准输出 |
| `NUL`、`:BB` | 拒绝 | ✔ | 写入的内容被丢弃 |
| `LPT1`、`LPT2` | 文件 | 拒绝 | 打印机 |
| `PRN`、`LST`、`LPT`、`:LP`、`LPT3` 及以后 | 拒绝 | 拒绝 | 打印机 |
| `COM1`、`COM2` 及以后、`AUX` | 拒绝 | 拒绝 | 通信端口 |
| `PUN` | 拒绝 | 拒绝 | 标准辅助流 |

名字的来源：

- 在 UNIX 上，设备是 Server Express 4.0 SP2 的那些，大小写须一致（prdevc 的 15.2.1）；`PRINTER` 和 `PRINTER-1` 分配到的 `LPT1` 和 `LPT2` 是当前目录中的文件（prdevc 的 15.2.3；BKCGCGRMCIS002F004）。HRRTRHRTCF1S（没有指明平台）和 BKFHFHNAMES011 的其他名字，以及这 6 个名字的其他大小写写法，在 UNIX 上都会被拒绝，因为没有页面说明在 UNIX 上以哪个为准。
- 在 Windows 上，名字是 Object COBOL 4.1 的 32 位运行时系统的那些（prdevc 的表 14-1）和 HRRTRHRTCF1S 的那些，不分大小写，因为 BKFHFHNAMES011 和 HHFLCHNAME05 分配的是 `con` 和 `lpt1:`；`CON`、`PRN`、`LPT1` 至 `LPT3`、`COM1` 和 `COM2` 后可以带冒号（BKFHFHNAMES011），`ERR` 也可以（表 14-1）。
- 打印机和端口会被拒绝，因为没有页面说明打印或发送什么。
- 平台未知时，名字除非在两个平台上相同，否则会被拒绝。

只有顺序文件和行顺序文件可以在设备上（Object COBOL 4.1 prdevc 的 16.2.2）：

- 相对文件和索引文件会被拒绝，记录长度可变的顺序文件也会被拒绝，因为没有页面说明其头部是否在那里读写。
- 设备的 `OPEN I-O`、读标准输出、标准错误或 `NUL`、写标准输入都会被拒绝，因为没有页面说明它们做什么。
- 记录从 `ACCEPT` 所读的输入中读取：行顺序文件一次一行，其他文件一次读最长记录那么多字节，这样 `ACCEPT` 得到的是其后的内容；写入的内容去往 `DISPLAY` 所写之处，并与之保持顺序。
- `SORT` 和 `MERGE` 的 `USING` 和 `GIVING` 也同样读写它们。
- `device_name_detection` 为 FALSE 时，这些名字是文件名。
- JVM COBOL 默认使用 Micro Focus 的文件处理程序（GUID-531C23B5），其中没有 `LPT2` 及以后的设备（BKDNDNMIGRS006），而 `device_name_detection` 是原生 COBOL 的调节项，因此 Java 像默认值那样把这些名字当作设备。

`cobaltite-runtime` 的测试 `device_names_of_micro_focus` 和 `files_on_devices`、`cobaltite-interp` 的 `devices_of_micro_focus` 和 `device_name_detection`、`cobaltite-java` 的 `devices`，以及编译程序的 `devices-mf` 固定了这些行为。

## Micro Focus 的管道

在 UNIX 上，名称以 `>`、`<` 或 `|` 开头的文件不是文件，而是该字符之后的命令，由 OPEN 启动（Visual COBOL 2.3 Update 2 的パイプの設定，BKFHFHNAMES012；Net Express 3.0 和 Server Express 1.0 起 fhname 的 "Setting Up Pipes"）。

| 名称 | OPEN | 程序做什么 |
| --- | --- | --- |
| `>command` | `OUTPUT`；`EXTEND` 与之相同（Object COBOL 4.1 的 fhname 2.3.6.1） | `WRITE`：记录送到命令的标准输入（BKFHFHNAMES013） |
| `<command` | `INPUT` | `READ`：记录来自命令的标准输出，直到结束（BKFHFHNAMES014） |
| `\|command` | `I-O` | 两者都有（BKFHFHNAMES015） |

名称的来源：

- 字面量：整个名称就是命令，其中的元素都不做映射。
- 数据项：同上；名称含空格时，与其他含空格的名称一样，必须在数据项中加引号，即 `'">lp -d x"'`（HRRTRHRTCF11）。不加引号时 `OPEN` 被拒绝，什么都不启动。
- 文件名映射的环境变量的值：`dd_fname="<cmd"`（HHFLCHNAME07），也用于 `ASSIGN TO EXTERNAL`（HHFLCHNAME08）和打印机，即 `dd_LPT1=">lp"`（BKCGCGRMCIS002F004）和 `dd_LPT2`。

行为：

- 命令由 `/bin/sh -c` 执行，因为 COBOL 3.2 说明管道是 "set up using the UNIX popen() library routine"（B2433-90044 的 p. 51）。它得到运行单元的环境，包括程序设置的变量，以及其余的标准流。程序先前显示的内容出现在命令的输出之前。
- `WRITE` 把每条记录立即交给命令。`CLOSE` 结束命令的输入并等待它结束。运行结束（`STOP RUN`、第一个程序的 `GOBACK`）和 `CANCEL` 以隐式的 `CLOSE` 同样关闭仍然打开的管道（HRLHLHPDFC06、HRLHLHPDF805），不执行 `USE` 过程。
- 向已经结束的命令 `WRITE`，状态为 9/042（HRERRHRERR18，"Attempt to write on broken pipe"）：`FILE STATUS` 的第二个字节是数字 42。之后 `OPEN` 会像该页建议的那样重新启动命令，之前有没有 `CLOSE` 都可以。
- 命令写到标准输出和标准错误的内容去往运行单元的标准输出和标准错误。`run --json` 和 `test --json` 把它保留下来，放在文档中 `CLOSE` 的位置。
- 运行结束时（出错之后也一样）关闭管道并等待命令，所以不结束的命令会拖住运行。
- 在命令写完之前关闭输入管道，不算命令失败。
- `SORT` 用 `USING` 和 `GIVING` 读写管道。

没有页面说明的情况在发生处被拒绝，每一种都是登记表中的一个点，搜索记录见[证据](../../evidence/README.md#mf-pipes-t0640)：

- `UFI019`：以上表之外的方式 `OPEN`。每一级都拒绝。
- `UFI020`：命令以 0 以外的退出码结束时的 `CLOSE`。此时命令已经运行，并得到了全部记录，所以作业可能已经打印，再次运行程序会再打印一次。`UFI020=unguaranteed` 以状态 00 继续。仍然打开的管道在运行结束时和 `CANCEL` 时同样被拒绝，退出码是 3，而不是程序的退出码；出错之后，运行以该错误结束，拒绝的消息是它前面的一行。
- `UFI021`：在双向管道上写只有 `X"1A"` 的一行。该页在最后一条记录之后写它，但针对的是 Windows 的命令（BKFHFHNAMES015、HHFLCHNAME09）。`unguaranteed` 把它当作输入的结束，于是 `| sort` 能给出结果。
- `UFI022`：在双向管道上 `REWRITE`。每一级都拒绝。

以下也被拒绝：

- 相对文件和索引文件，以及变长记录：管道是 LINE SEQUENTIAL 或 RECORD SEQUENTIAL（BKFHFHNAMES012）。
- 对有多个元素或带 `$` 的名称，由变量启动进程（Object COBOL 4.1 的 fhname 2.3.6.1）。
- Windows（这里不执行它的命令），以及没有指定平台的规则。
- COBOL 3.2、Object COBOL 4.1 和级别 10：它们的页面只允许由变量设置管道，并排除有多个记录或 `RECORDING MODE` 的文件，而这里不检查这些。级别 10 之前的版本，这里没有其文件处理。

对于双向管道：

- 程序在读取之前可以写任意多条记录：命令在此期间写出的内容会保留下来。
- `READ` 一直等到命令写出内容或结束。像 `sort` 这样自己也在等待输入结束的命令永远不会回答；慢的命令看起来也一样。
- 页面用只有 `X"1A"` 的一行结束输入（BKFHFHNAMES015；UNIX 上为 `UFI021`）。较早的例子，即 Server Express 1.0 和 2.0 的 fhname 中带一次 `WRITE` 和一次 `READ` 的 `| sort`，没有标记，也没有页面说明那里是什么结束了输入。这个程序在这里会一直等待。
- 30 秒没有输出之后，在标准错误上给出一次警告，说明这一情况并指出该标记。
- `COBALTITE_PIPE_WAIT=<秒数>` 用于无人看管的运行，使这样的 `READ` 以错误结束。不设置时 `READ` 没有最长时间。
- `COBALTITE_PIPE_WARNING=<秒数>` 用于测试，是给出该警告之前的时间；不设置时为 30。
- 如果两者之一不是从 1 起的秒数，双向管道的 `OPEN` 被拒绝。

Java 和编译后的程序行为相同。测试：`crates/cobaltite-interp/tests/mf_pipes.rs`，`crates/cobaltite-java/tests/micro_focus.rs` 的 `pipes_*`，`apps/cobaltite-cli` 的 `tests/compile/pipes-mf.cbl`、`run_keeps_the_order_of_a_pipe_*`、`run_waits_for_a_two_way_pipe_*` 和 `run_keeps_what_a_command_writes_*`。

## 同一路径上打开的两个 Micro Focus 文件

一个运行单元中的两个文件，只有都以 `INPUT` 打开时才能同时打开同一路径。另一个文件已打开该路径时，其他任何 `OPEN` 的状态都是 9/065，磁盘上的文件不会有任何变化。从 Net Express 3.0 和 Server Express 1.0 起都是如此，包括 2.3 Update 2；`run`、编译后的程序和 Java 相同。

| 新的 OPEN \\ 另一个文件的打开方式 | INPUT | OUTPUT | I-O | EXTEND |
| --- | --- | --- | --- | --- |
| INPUT | 00 | 9/065 | 9/065 | 9/065 |
| OUTPUT | 9/065 | 9/065 | 9/065 | 9/065 |
| I-O | 9/065 | 9/065 | 9/065 | 9/065 |
| EXTEND | 9/065 | 9/065 | 9/065 | 9/065 |

- 规则来自共享模式（HRLHLHCPRO01U019、BKFHFHSHAFS002）和 `OPEN` 的表（HRLHLHPDFA07）：适用于同一程序的文件、运行单元中其他程序的文件，以及 `SORT` 和 `MERGE` 的 `USING` 和 `GIVING`。
- 这是文件的使用者之间的规则（BKFHFHSHAFS002），所以在带有 OpenTP1 服务程序的运行中，各进程之间也适用（[input.md](../../using/input/README.md#opentp1)）。使用 `AUTOLOCK`、`FILESHARE`、`MS`、`LOCK MODE` 或 `SHARING` 时，两个进程与一个运行单元的两个文件一样，可以同时打开该文件，并对每条记录加锁。
- 状态的第二个字节是数字 65，即 X"41"（BKFHFHSHAFS012）。没有 `FILE STATUS` 和声明部分时，运行以 `failed with the status 9/065` 结束。
- 同一路径指磁盘上的同一文件：符号链接、硬链接、路径的其他写法，以及都在 `LPT1` 上的两个无名打印机也算在内。`/dev/null` 这样的设备不算，因为它不保存记录。
- 另一个文件 `CLOSE` 之后，或其程序被 `CANCEL` 之后，`OPEN` 成功。`EXTERNAL` 文件对所有程序是同一个文件，所以第二次 `OPEN` 的状态是 41。不存在的 `OPTIONAL` 文件以 `INPUT` 打开时没有打开任何文件；`I-O` 和 `EXTEND` 会创建它，之后它与其他文件一样处于打开状态。
- 使用 `AUTOLOCK` 或 `FILESHARE`（HRCDRHCDIR1F、HRCDRHCDIR36）时，以 `INPUT`、`I-O` 或 `EXTEND` 打开的文件共享路径，顺序文件也一样，见[记录锁](#micro-focus-的记录锁)。`OUTPUT`，以及相对文件或索引文件的 `EXTEND`，仍然独占，状态为 9/065。
- 使用指令 `MS` 时，相对文件和索引文件为 `LOCKING IS AUTOMATIC` 或 `MANUAL`，也对记录加锁（HRLHLHDMSO01U913），处理相同。没有该子句的顺序文件以上表为准。
- 只要两个文件之一在 `SELECT` 中写有 `LOCKING IS EXCLUSIVE`（HRLHLHDMSO01U913），或在 `OPEN` 中写有 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING`（HRLHLHDMSO01U914），别人就都不能打开该路径：第二个 `OPEN` 的状态为 9/065，两个文件都以 `INPUT` 打开时也是如此（HRLHLHPDF61F）。对行顺序文件它不改变任何事：这种文件以 `INPUT` 打开时没有这样的锁（HRLHLHPDF61FU904），以上表为准。`OPEN` 中的 `LOCKING` 先于 `SELECT` 中的。受影响的程序见[使用指南](../../using/directive-results.md#ms-下的-locking-is-exclusive)。
- `LOCK MODE`、`SHARING` 和 `OPEN` 的 `WITH LOCK` 会改变上表，见[下文](#micro-focus-的-lock-mode-和-sharing)。
- 拥有同一 `EXTERNAL` 文件的各程序，其 `AUTOLOCK`、`FILESHARE`、`MS`、`LOCKING`、`LOCK MODE` 或 `SHARING` 可以不同。没有页面说明以哪个程序为准（HRCDRHCDIR1F、HRLHLHDMSO01U913），因此当另一个文件已打开该路径，并且结果取决于此时，`OPEN` 被拒绝：按一个已调用的程序是 9/065，按另一个则两者都能打开。如果只有其中一个程序独占该文件，则拒绝该 `CALL`，[见下文](#micro-focus-的-lock-mode-和-sharing)。其他情况下文件正常打开。
- 运行时可调参数 `intra_process_record_locking`（HRRTRHRTCF0S）和 `strict_file_locking`（GUID-0DC41FD2）默认为 TRUE，即这里所述的行为；FALSE 被拒绝。
- 同时打开同一个索引文件的各个文件在内存中共用一份记录，各有自己的位置（HRLHLHCPRO01U019）。以 `INPUT` 打开、但描述的键或记录长度不同的文件各有一份。如果其间有别的程序改动了磁盘上的文件，全部为 `INPUT` 时下一个 `OPEN` 会重新读取，否则被拒绝。
- 在 COBOL 3.2、Object COBOL 4.1 和级别 10 及以前，这样的 `OPEN` 不受检查，也没有页面说明记录会怎样。这是点 `UFI024`，默认在 `OPEN` 处拒绝。`unguaranteed` 让两个文件都打开，各自独立。两个都是 `INPUT` 的文件在那里也允许。
- 两个相对文件，或 Micro Focus、IBM、ISO 1985 的两个索引文件，以 `I-O` 打开同一路径时，一个可以删除另一个已读取的记录。没有页面说明此后顺序存取的 `REWRITE` 或 `DELETE` 的状态：这是点 `UFI028`，默认在该语句处拒绝；`unguaranteed` 给出 23，不作任何改动。它适用于 GnuCOBOL 以外的所有方言；在 GnuCOBOL 中是 `UFI030`：默认拒绝，`measured` 给出 00，不作任何改动，与 `cobc` 3.2 相同（[evidence](../../evidence/README.md#change-of-a-deleted-record)）。

搜索记录见 [evidence](../../evidence/README.md#mf-one-path-t0641)。

### Micro Focus 的 LOCK MODE 和 SHARING

`LOCK MODE`、`SHARING`、`OPEN` 的 `WITH LOCK`、`READ` 的锁短语以及 `COMMIT` 和 `ROLLBACK` 都会执行。只打开一次的文件不需要加任何锁，因为此时没有别人能打开它。一个运行单元的两个文件同时打开时，对它们的记录加锁，见[下文](#micro-focus-的记录锁)。同时进行的运行见[下文](#两个运行使用同一个-micro-focus-相对文件或索引文件)。在其他所有情况下，如果第二个 `OPEN` 也可以打开该文件，并需要对每条记录加锁，则在发生处拒绝。

文件如何共享，由下列各项中最先出现的一项决定（HRLHLHCPRO01U019、BKFHFHSHAFS002）：

| 子句或短语 | 还有谁能打开该文件 |
| --- | --- |
| `OPEN` 的 `SHARING`（HRLHLHPDFA07），其次是 `SELECT` 的 `SHARING` | `NO OTHER`：没有。`READ ONLY`：`INPUT`。`ALL OTHER`：所有 |
| `OPEN` 的 `WITH LOCK` | 没有，等同于 `LOCK MODE IS EXCLUSIVE` |
| `LOCK MODE IS EXCLUSIVE`（HRLHLHPDF209） | 没有 |
| `LOCK MODE IS MANUAL` 或 `AUTOMATIC` | 所有 |
| `MS` 的 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING`，行顺序文件除外（HRLHLHPDF61F） | 没有 |
| `MS` 的 `LOCKING IS MANUAL` 或 `AUTOMATIC`、`AUTOLOCK`、`FILESHARE` | 如上文 |
| `RM`（HRCDRHCDIR5R），行顺序文件除外 | 所有，等同于 `LOCK MODE IS AUTOMATIC` |
| 都没有 | 上表 |

- 两个文件都必须允许对方。“没有”对两个 `INPUT` 文件也成立：第二个 `OPEN` 的状态为 9/065。COBOL 3.2、Object COBOL 4.1 和级别 10 及以前不检查自己运行单元的文件，因此两者都会打开。
- `OUTPUT` 以及相对文件和索引文件的 `EXTEND` 始终独占（HRLHLHPDFA07）。带 `SHARING WITH ALL OTHER` 或 `READ ONLY` 时，同一页的表却允许别人打开这样的文件。这是点 `UFI025`，默认拒绝；`unguaranteed` 给出 9/065，在两个运行之间也是如此。
- 对行顺序文件，`LOCK MODE` 只是注释（HRLHLHPDF209）：以指令和打开方式为准。因此 `LOCK MODE IS AUTOMATIC` 不会让别人也能打开它，而 `LOCK MODE IS EXCLUSIVE` 加上 `AUTOLOCK` 则会。
- 如果一个程序独占某个 `EXTERNAL` 文件（`LOCK MODE IS EXCLUSIVE`、`LOCKING IS EXCLUSIVE`、`SHARING WITH NO OTHER`），而另一个程序不独占，则在 `CALL` 处拒绝，因为没有页面说明以哪个为准（HRLHLHPDF409）。
- 执行之前拒绝：行顺序文件的 `OPEN` 中的 `SHARING`；没有 `LOCK MODE` 的文件不以 `INPUT` 打开时的 `SHARING WITH ALL OTHER`（HRLHLHPDFA07）；`RETRY`；`MS` 的 `LOCKING` 与 `LOCK MODE` 同时出现。

`READ` 的短语（Visual COBOL 2.3 Update 2 的 HRLHLHPDFB03）；表中没有的在执行之前拒绝：

| 短语 | 可以使用的文件 | 其他情况 |
| --- | --- | --- |
| `WITH LOCK` | `LOCK MODE IS MANUAL`，带 `MULTIPLE` 时也可以（HRLHLHPDF611） | `EXCLUSIVE` 时为 `COBCH0351`（HRERRHSERR9W） |
| `WITH KEPT LOCK` | 带 `LOCK ON MULTIPLE RECORDS` 或 `ROLLBACK` 的 `MANUAL` | 只锁一条记录时为 `COBCH0352`（HRERRHSERR9X） |
| `WITH NO LOCK` | `MANUAL`、`AUTOMATIC`，以及没有该子句时的 `AUTOLOCK` 或 `RM` | `COBCH0350`（HRERRHSERR9V） |
| `WITH IGNORE LOCK` | 索引文件，以及顺序读取的相对文件 | |
| `WITH WAIT` | 除行顺序文件以外的所有文件 | |

- 行顺序文件不能使用这些短语。
- 使用 `MS` 且没有 `LOCK MODE` 时，`WAIT` 只是注释（HRLHLHDMSO01U915），`LOCK` 用于它所共享的相对文件和索引文件。
- `COMMIT` 和 `ROLLBACK` 释放记录的锁，不释放文件的锁（HRLHLHPDF808、HRLHLHPDFB06），所以对只打开一次的文件不改变任何东西。`ROLLBACK` 不撤销已写入的内容，有 `WITH ROLLBACK` 时也是如此，因为没有 Fileshare 服务器。

搜索记录见 [evidence](../../evidence/README.md#mf-record-locks)。

### Micro Focus 的记录锁

一个运行单元的两个相对文件、索引文件或记录顺序文件在同一路径上同时打开时，它们相互锁定记录，在 `run`、Java 和编译后的程序中都是如此。对另一个文件已锁定的记录执行 `READ`、`REWRITE` 或 `DELETE`，状态为 9/068（BKFHFHSHAFS010、BKFHFHSHAFS012）。两个运行之间，记录顺序文件、相对文件和索引文件都有记录锁（[两个运行](#两个运行使用同一个-micro-focus-相对文件或索引文件)）。在 `run` 中，从相同的版本起，OpenTP1 的各进程之间也有记录锁。每个进程是一个单独的运行单元（PCBL0114，(9)）：`COMMIT`、`ROLLBACK` 和 `UNLOCK` 不影响其他进程的锁（HRLHLHPDF808、HRLHLHPDFB06、HRLHLHPDFC0A），所以只在一个进程之内才询问 `UFI036`；会等待另一个进程的 `READ` 被拒绝。带 `USING` 的 `SORT` 或 `MERGE` 没有记录锁：需要记录锁的第二个 `OPEN` 被拒绝。

以 `I-O` 打开的文件中，锁定记录的是下列语句；以 `INPUT` 打开的文件不锁定记录：

| 子句或指令 | 什么会锁定 |
| --- | --- |
| `LOCK MODE IS AUTOMATIC`（HRLHLHPDF209） | 每个 `READ`，带 `WITH NO LOCK` 的除外（HRLHLHPDFB03） |
| `AUTOLOCK`、`FILESHARE` 或 `RM`，用于没有该子句的文件（HRCDRHCDIR1F、HRCDRHCDIR36、HRCDRHCDIR5R） | 相同 |
| `LOCK MODE IS MANUAL` | `READ WITH LOCK`、`WITH KEPT LOCK` 或 `WITH WAIT` |
| `MS` 的 `LOCKING`（HRLHLHDMSO01U913） | `AUTOMATIC`（默认）：每个 `READ`。`MANUAL`：`READ LOCK`，可锁定多条记录 |
| `WRITELOCK` 或 `FILESHARE`（HRCDRHCDIR7C、HRCDRHCDIR36） | 在可锁定多条记录的文件中，`WRITE` 和 `REWRITE` 也锁定 |

什么会释放锁（BKFHFHSHAFS008、BKFHFHSHAFS011、HRLHLHPDF611）：

- 只锁定一条记录的文件：该文件的下一条语句，`START` 除外。
- 带 `LOCK ON MULTIPLE RECORDS` 或 `ROLLBACK` 的文件，以及 `MS` 的 `LOCKING IS MANUAL`：只有下一项所列的。
- 两者都适用：`UNLOCK`（HRLHLHPDFC0A）、`CLOSE`、对该记录的 `DELETE`（HRLHLHPDF80B），以及对所有文件的 `COMMIT` 和 `ROLLBACK`（HRLHLHPDF808、HRLHLHPDFB06）。

另一个文件遇到已锁定的记录时：

- `READ` 的状态为 9/068，不论它自己是否要锁定记录。记录仍会放入记录区，下一个 `READ NEXT` 再次到达同一条记录。这是错误，既不是 `AT END` 也不是 `INVALID KEY`；`INTO` 不传送任何内容。没有页面说明 `RELATIVE KEY` 是否得到它的编号：见下面的 `UFI037`。
- `REWRITE` 和 `DELETE` 的状态为 9/068，不作任何改动（HRLHLHPDFB07、HRLHLHPDF80B）。`START` 不看锁（HRLHLHPDFC05）。
- `READ WITH IGNORE LOCK` 读取该记录。在使用 `NODETECTLOCK` 的程序中，不锁定记录的 `READ` 也是如此（HRCDRHCDIR2N）。
- 需要等待的 `READ` 被拒绝，因为持有锁的文件在同一个运行中，永远不可能释放它：`WITH WAIT`（HRLHLHPDFB03）；使用 `RETRYLOCK`（`RM` 也会设定它）时，则是每个 `READ`（HRCDRHCDIR5P）。`RETRYLOCK` 对下列文件无效，其 `READ` 与没有它时一样为 9/068；针对打开方式的 `USE`（如 `ON INPUT`）不算指名该文件：
  - 从 2.3 Update 1 起：在使用 `RM` 的程序中，有 `FILE STATUS` 并且有指名该文件的 `USE` 的文件。三者缺一不可。到级别 18 为止，`FILE STATUS` 与 `RM` 一起使用会被拒绝，所以只有从 3.0（级别 19）起的程序才能三者兼有。
  - 在 Server Express 中以及到 2.3 为止：没有 `FILE STATUS` 的文件，或有指名该文件的 `USE` 的文件。
- 每条 `READ` 按源程序中它之前的最后一个 `RETRYLOCK` 或 `NORETRYLOCK` 执行（HRCDRHCDIR5P、HHBUCHCOMP08）。两个程序都有该文件时，以哪一个的 `FILE STATUS` 和 `USE` 为准，没有页面说明，下面是本项目的规定（[证据](../../../evidence/README.md)）：
  - `GLOBAL`：`USE` 写在描述该文件的程序中才算，有没有 `GLOBAL` 都一样。写在被包含的程序中的不算。
  - `EXTERNAL`：以含有 `READ` 的程序的 `FILE STATUS`、`USE` 和指令为准。
- 使用 `MS` 时 `WAIT` 只作说明（HRLHLHDMSO01U915）。
- 状态的第二个字节是数值 68，即 X"44"。没有 `FILE STATUS` 和声明部分时，运行以 `failed with the status 9/068` 结束。

顺序文件（HRLHLHPDF611、HRLHLHPDFB03、BKFHFHSHAFS003）：

- 以 `I-O` 打开的记录顺序文件按上表加锁。得到 9/068 之后，下一个 `READ` 又到达同一条记录。
- 两个文件可以同时扩展一个文件，其间别的文件可以读取它，都不需要锁。每条记录立即完整写入，次序就是 `WRITE` 语句的次序。读取者到达文件末尾后，必须先关闭文件才能读到新的记录：它的下一个 `READ` 状态为 46。
- 行顺序文件的记录从不锁定：使用 `AUTOLOCK` 时，两个文件可以同时以 `I-O` 打开它，各自随意写入。
- 以 `INPUT` 打开的文件能看到另一个文件替换或添加的内容。

限制：

- **版本**。一个运行单元的文件能看到彼此的锁，依据是 `RUNITLOCKDETECT` 的默认值：从 Server Express 5.0 起、在每个 Visual COBOL 中以及从级别 13 起为 ON（HRFLRHEXFH1W）。在那之前为 OFF，或没有页面说明（Net Express 4.0 至 5.1）：这时拒绝第二个 `OPEN`。
- **没有页面说明的情况**默认拒绝，而且只在某条语句取决于它时才拒绝。`unguaranteed` 按记录未锁定继续，对 `UFI037` 则使数据项保持原值：
  - `UFI033`，在第二个 `OPEN` 处：以 `I-O` 打开的文件只因 `SHARING` 而允许别人打开，没有 `LOCK MODE IS MANUAL` 或 `AUTOMATIC` 时，锁定什么。
  - `UFI034`：在 `LOCK MODE IS AUTOMATIC` 的文件中，`READ WITH IGNORE LOCK` 是否锁定记录。
  - `UFI035`：只锁定一条记录的文件，在另一条语句失败之后是否仍持有锁。
  - `UFI036`：`UNLOCK` 是否也释放运行单元的另一个 `SELECT` 在同一路径上锁定的记录。
  - `UFI037`：`READ NEXT` 或 `PREVIOUS` 之后，`RELATIVE KEY` 是否为已锁定记录的编号。数据项已经是这个编号时不涉及此点。
    - 程序在 `READ` 之后继续，在向该数据项存入内容之前第一条使用它的语句处拒绝。只是反复读取直到记录解锁的循环不会被拒绝。语句使数据项保持原值时，不算存入内容，例如 `ON SIZE ERROR`、带 `RETURNING` 的 `CALL` 的 `ON EXCEPTION`，或者 `UNSTRING` 没有字符可存入该数据项。
    - 以下也算使用：使用包含它的组项（例如对组项执行 `MOVE`），用 `STRING` 存入该数据项，按键 `READ`，`START`，非顺序存取的 `WRITE`、`REWRITE` 和 `DELETE`，以及传递该数据项或同一记录中位于它之前的数据项的 `CALL`。
    - 无法跟踪使用时，在 `READ` 处拒绝：数据项为 `GLOBAL` 或 `EXTERNAL`，位于 `LOCAL-STORAGE`、`LINKAGE SECTION` 或文件记录中，或者其地址被取用；`CALL` 以 `BY REFERENCE` 传递它，而运行中的某个程序取用 `LINKAGE` 数据项的地址或设有 `STICKY-LINKAGE"2"`，或者该程序在返回之前可能再次被调用；或者程序含有屏幕语句、`XML`、`JSON`、`EXEC CICS`、`EXEC DLI`、`INVOKE` 或 `USE FOR DEBUGGING`。
- **记录不在一起的情况**。两个文件只有在内存中共用记录时，才能看到彼此的锁和改动。不共用时，除非两者都是 `INPUT`，否则拒绝第二个 `OPEN`：
  - 通过同一文件的两个硬链接打开。在 UNIX 上按设备号和文件号识别，在 Windows 上按卷序列号和文件索引识别。如果 Windows 不提供这些值（例如某些网络驱动器），则拒绝第二个 `OPEN`，除非两者都只读，或两个文件的创建时间不同。
  - 索引文件在第一个 `OPEN` 之后被别的程序在磁盘上改动，例如程序启动的命令。
  - 两者的组织不同，例如一个是相对文件，另一个是索引文件或顺序文件。
  - 两个顺序文件对记录的描述不同：只有一个是行顺序文件，只有一个的记录长度可变，或固定长度记录的长度不同。
- **`EXTERNAL` 文件**。拥有该文件的各程序以不同方式锁定记录时，没有页面说明以哪个为准（HRLHLHPDF409、HRLHLHPDF209）。如果另一个文件也打开着该路径，则拒绝该 `OPEN`，或拒绝引入第二个程序的 `CALL`。
- **记录长度**。相对文件或索引文件的第二个 `OPEN` 的记录长度不同，或索引文件的键不同，而两者之一可以写入时，状态为 39（HRLHLHPDFA07、HRLHLPDF613U907）。这只在第一个文件打开期间成立；键不同的已关闭文件见 [options.md](options.md) 中的 `KEYCHECK`。

程序中应当怎样设置，见[使用说明](../../using/input/README.md#一个运行两次打开的文件micro-focus)。

## Micro Focus 的 READ PREVIOUS

对 `ACCESS SEQUENTIAL` 或 `DYNAMIC` 的相对文件和索引文件，每个版本都执行 `READ ... PREVIOUS`（HRLHLHPDFB03）。`run`、编译后的程序和 Java 的行为相同。用于顺序文件或 `ACCESS RANDOM` 时是错误，因为只有 `READ` 的格式 3 有它。

| 之前的语句 | 读到什么 |
| --- | --- |
| `OPEN` | 读不到：`AT END` 条件，状态 10 |
| `START` | `START` 找到的记录；该记录已不存在时，为它前面的记录 |
| 成功的 `READ` | 按同一个键，那条记录前面的一条 |
| 因记录被锁定而得到 9/068 的 `READ` | 再次是同一条记录 |
| 没有找到记录的 `READ` 或 `START` | 读不到：状态 46 |

- **在文件开头**状态为 10。之后只能用 `READ NEXT`，而没有页面说明它读哪条记录。默认拒绝（`UFI038`）；`unguaranteed` 按同一个键读第一条记录。`START` 和按键的 `READ` 不受限制（[指南](../../using/input/README.md#从后往前读取文件micro-focus)）。再次 `READ PREVIOUS` 的状态为 46，其后的每个顺序 `READ` 也是 46。
- **在文件末尾**，`READ NEXT` 得到状态 10 之后，`READ PREVIOUS` 和 `READ NEXT` 都不能用：状态 46（HRLHLPDF613U908）。要从最后一条记录往回读，请先用带 `LESS THAN OR EQUAL` 的 `START`，或按键 `READ`。
- 候补键的**重复值**按相反的顺序读出。状态 02 表示按该键的下一条记录有相同的值（HRLHLPDF613U904）。对 `READ PREVIOUS` 也是指下一条，所以重复值中的第一条得到 02，最后一条得到 00。
- **`RELATIVE KEY`** 得到该记录的编号。**锁**及其短语与 `READ NEXT` 相同（[记录锁](#micro-focus-的记录锁)）。

## 两个运行使用同一个 Micro Focus 相对文件或索引文件

一个运行打开着相对文件、索引文件或顺序文件时，另一个运行不能打开它，除非双方都以 `INPUT` 打开：后者的 `OPEN` 状态为 9/065，文件不会有任何变化。因此任何运行都不会抹掉另一个运行写入的内容。无法加锁时，运行仍继续，会写入的运行发出警告。`run`、编译后的程序和 Java 相同，彼此之间也是如此。

- 哪个 `OPEN` 失败，由[同一路径上打开的两个 Micro Focus 文件](#同一路径上打开的两个-micro-focus-文件)中的表决定：该规则适用于所有文件连接符，不论它们在哪里（HRLHLHCPRO01U019、BKFHFHSHAFS002、HRLHLHPDFA07、BKFHFHSHAFS012）。带 `USING` 的 `SORT` 同样会失败。
- 对每个版本都成立。COBOL 3.2、Object COBOL 4.1 和级别 10 及以前不检查自己运行单元的文件，但会检查其他运行单元的文件（[evidence](../../evidence/README.md#mf-two-runs)）。
- 使用 `AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE` 或 `SHARING` 时，两个运行可以都打开该文件，并对每条记录加锁（HRCDRHCDIR1F、HRCDRHCDIR36、HRLHLHDMSO01U913、HRCDRHCDIR5R、HRLHLHPDF209），记录顺序文件、相对文件和索引文件都是如此。如果只有一个运行使用它们，状态为 9/065。`OUTPUT`，以及相对文件或索引文件的 `EXTEND` 也是如此，除非带有 `SHARING WITH ALL OTHER` 或 `READ ONLY`：那是 `UFI025`。
- 使用 `LOCK MODE IS EXCLUSIVE`、`MS` 的 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING`、`SHARING WITH NO OTHER` 或 `OPEN ... WITH LOCK` 时，运行独占该文件，`INPUT` 也是如此：另一个 `OPEN` 的状态为 9/065。
- `I-O` 或 `EXTEND` 文件的 `SHARING WITH READ ONLY` 只供读取者写入，只与读取者共享的读取者只在读取：它们不能一起打开，也都不能与和所有人共享的写入者一起打开。每组在数据旁边留下一个标记（`.cobaltite-writes`、`.cobaltite-reads`、`.cobaltite-for-readers`），第二个 `OPEN` 如果找到它不能同处的组的标记，就得到 9/065。和所有人共享的读取者可以与任何和所有人共享的写入者一起打开。按表双方都可以、但一般规则不允许的情况（带 `SHARING` 的 `OUTPUT`，或相对文件或索引文件的 `EXTEND`）是 `UFI025`。如果第三个运行正在读取，并且只与读取者共享，则为 9/065。
- 记录顺序文件、相对文件和索引文件都可以由几个运行一起打开：记录顺序文件用 `EXTEND` 和 `I-O`，相对文件和索引文件用 `I-O`，以及与之并存的 `INPUT`。为此两个运行都需要 `LOCK MODE IS MANUAL` 或 `AUTOMATIC`、`RM`、`AUTOLOCK` 或 `FILESHARE`；对行顺序文件只有 `AUTOLOCK` 或 `FILESHARE` 有效（HRLHLHPDF209、HRLHLHPDF611、HRCDRHCDIR1F）。
  - 只读取的运行如果也使用其中之一，也可以同时打开它；不使用的读取者得到 9/065。
  - 对记录顺序文件，每条记录立即完整写入文件，几个运行的记录之间没有确定的次序（HRLHLHPDFB03）。对相对文件和索引文件，每次修改写入 `<name>.cobaltite-records` 的条目表，最后由能写入的运行在 `CLOSE` 时把它们写入数据文件。
  - 其中一个以 `I-O` 打开时，记录按与一个运行内相同的规则锁定（[记录锁](#micro-focus-的记录锁)）：对另一个运行已锁定的记录执行 `READ`、`REWRITE` 或 `DELETE`，状态为 9/068（BKFHFHSHAFS010、BKFHFHSHAFS012、HRLHLHPDFB07、HRLHLHPDF80B）；`UFI033`、`UFI035`、`UFI036`、`UFI028` 和 `UFI037` 在到达该处的运行中决定。
  - `READ WITH WAIT`（HRLHLHPDFB03），以及使用 `RETRYLOCK` 时的每个 `READ`（HRCDRHCDIR5P），一直等到另一个运行释放记录，没有时限（"until no lock is found"，HRFLRHEXFH1T），并给出那时的记录。几个运行等待时下一个轮到谁，手册没有说明，这里不作保证。互相等待的两个运行永远不会结束。
  - 以 `INPUT` 打开的运行能读到另一个运行后来替换的内容，已经预读的记录也是如此；对相对文件和索引文件，也读到条目中的修改。任何运行都不会读到另一个运行正在写入的记录的一部分。
  - 与同一运行中另一个 `SELECT` 共用记录的文件也是如此，即使那个 `SELECT` 是不带子句的 `INPUT`，在它 `CLOSE` 之前不让任何运行写入（HRLHLHCPRO01U019、HRLHLHPDFA07）。
  - 以下情况拒绝第二个 `OPEN`：双方对记录的描述不同（相对文件和索引文件是键、记录长度、相对还是索引）；带 `USING` 的 `SORT`；没有记录锁的版本（那里 `REWRITE` 需要独占文件）；使用同一个 `EXTERNAL` 文件的程序锁定的内容不同。在另一个运行旁边以 `I-O` 打开、没有 `LOCK MODE` 只有 `SHARING` 的文件是 `UFI033`：默认拒绝，`unguaranteed` 不锁定任何记录。
- GnuCOBOL、IBM 和 ISO 1985 的相对文件和索引文件使用同一个锁，与子句无关：一个运行写，或几个运行读。失败的 `OPEN` 的状态为 61 或 93，ISO 1985 的运行停止：见[指南](../../using/other-results.md#另一个运行打开着的相对文件或索引文件)。因此 Micro Focus 的运行与其他方言的运行互相隔开，各得自己的状态。这些方言的顺序文件不加锁，也不检查锁：尚未实现，cobc 3.2 对它们也给出 61。每个方言的每个 `OPEN` 都查看一次 `<name>.cobaltite-records`：不能应用未写入数据的条目时，程序以消息 `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them` 拒绝。

实现方式：

- 从 `OPEN` 到写回文件的 `CLOSE`，相对文件或索引文件都在运行的内存中。在此期间，运行持有操作系统的锁，锁加在数据旁边的空文件 `<name>.cobaltite-lock` 上；如果另一个运行也可能打开该文件，还有 `<name>.cobaltite-shared`。顺序文件还可能有 `<name>.cobaltite-writes`（可以与别人共享的运行正在写入）、`<name>.cobaltite-reads`（只与读取者共享的运行正在读取）、`<name>.cobaltite-for-readers`（只与读取者共享的写入运行），`OPEN` 时还会短暂地有 `<name>.cobaltite-gate`。如果另一个运行也可能写入该文件，`<name>.cobaltite-records` 保存它的记录锁，并说明每个运行怎样打开它；对相对文件和索引文件，它还有一个文件头和每条 `WRITE`、`REWRITE`、`DELETE` 一个条目（有条目时文件头以 `cobrec2` 开头）：任何运行打开着数据文件时，修改留在那里；被终止的运行留下它们；末尾不完整的条目会被截去；最后一个运行在 `CLOSE` 时把它们写入数据文件并删除该文件；如果它只读取，则留给下一个以 `I-O` 打开该文件的运行。被终止的运行还会留下它的空文件：没有运行持有它们的锁，所以不会妨碍任何运行，下一个以同样方式共享该文件的运行会删除它们。失败的 `OPEN` 不会妨碍其他运行。最后一个打开该文件的运行会删除它们，但有条目时不删除 `<name>.cobaltite-records`。
- 符号链接或路径的其他写法对应同一个锁。`CLOSE` 写入链接所指的文件，链接仍是链接，各方言都是如此。
- 在 UNIX 上，硬链接在这里也是同一个文件（HRLHLHPDFA07）：
  - 如果 `OPEN` 的表不允许两者同时打开，通过另一个硬链接打开该文件的运行得到 9/065。各运行通过 `/var/tmp` 中的空文件互相发现，这些文件的名称以 `cobaltite-` 和文件的设备号、文件号开头。
  - `CLOSE` 修改过的相对文件或索引文件时，在原处写入，所有方言都如此，因此所有名称都有这一修改。用硬链接做的副本会随之改变：备份请使用真正的副本。
  - 如果两个运行都可以打开同一个相对文件或索引文件（例如使用 `LOCK MODE`），则拒绝第二个 `OPEN`：请在两个程序中使用同一名称。通过不同名称共享一个顺序文件的运行，看不到对方的记录锁。
  - `CLOSE` 在原处修改文件之前，全部新内容已在旁边的副本 `<name>.<process>.whole` 中。如果运行在这一刻被终止或磁盘出错，副本会保留，并且在使用或删除它之前，对该文件的每个 `OPEN` 都被拒绝：[怎么办](../../using/indexed-files.md#没有写完的文件)。运行无法在其中建立文件的文件夹里的文件也是如此；这时副本在 `/var/tmp` 中。
  - `/var/tmp` 不同的运行无法通过不同名称互相发现：在不同容器中、在使用 `PrivateTmp` 的服务中，以及在通过 NFS 共享文件的不同主机上。如果 `/var/tmp` 中的标记无法建立或打开，会有警告：`other runs are not kept from the file`。
  - 在某个运行打开文件期间建立的链接，从下一次 `OPEN` 起才算。在 Windows 上，运行之间发现不了硬链接，`CLOSE` 会给该名称一个新文件。
- 运行结束时系统释放锁，被强行终止时也是如此。这时空文件可能留下，两个读取者同时关闭时也可能留下。它不妨碍任何运行，下一个运行会删除它。
- 如果不能使用 `<name>.cobaltite-records`，文件的锁仍然保留。记录文件的 `I-O` 独占该锁，如果另一个运行打开着文件则被拒绝；其他方式一起继续。每种情况都给出警告。
- 较新版本的 `<name>.cobaltite-records` 可能含有尚未写入数据的修改，因此绝不删除或改动它。对它旁边的文件，任何方言的每个 `OPEN` 都被拒绝。有效版本 2 的旁文件中有未写入数据的条目时，Micro Focus 的相对文件或索引文件程序会应用它们；不能应用它的程序被拒绝；数据文件的长度和校验和与条目之前和之后都不相符时，任何方言都拒绝。相对文件或索引文件的 `OPEN OUTPUT` 丢弃本版本的旁文件，因为它清空数据文件。
- 运行通过几个硬链接打开同一文件时，按固定次序取得所有这些名称的锁，因此两个这样的运行不会永远互相等待。如果系统在 `READ` 或 `REWRITE` 中途停住一个运行，其他运行会一直等到它继续或结束。
- 如果无法加锁，程序继续运行。`INPUT` 以外的 `OPEN` 对每个文件警告一次，指出文件名，说明其他运行没有被挡在外面。以下情况如此：运行不能在该文件夹中创建文件，文件系统不支持锁，锁文件的名称过长，该名称已被别的东西占用，或运行无法打开它。
- 没有锁的 `OPEN INPUT` 不警告，因为它不会丢失别人写入的内容。但它也不挡住别人，所以另一个运行写入时，读取者可能看到旧记录，或看不到记录。
- 没有锁时，`OPEN OUTPUT` 不清空文件，因为另一个运行可能正打开着它：由 `CLOSE` 替换。
- `CLOSE` 写出一个新文件，再用它替换旧文件。如果运行不能在文件夹中创建文件，但能写该文件本身，`CLOSE` 就在原处写入，各方言都是如此。这种方式不是原子的：中途中断时，文件可能同时含有新旧两部分内容。如果该文件也不能写，`CLOSE` 的状态为 30，文件保持原样。
- 文件被其他程序打开时，Windows 不允许替换它，例如病毒扫描程序；对 Java 程序来说，另一个运行在 `OPEN` 时查看该文件也算。`CLOSE` 会在最多 5 秒内反复重试。如果那时文件仍被打开，`CLOSE` 的状态为 30，文件保持原样。
- <a id="the-status-of-a-full-disk"></a>磁盘已满的状态，在 Micro Focus 中是 9/007，即字符 `9` 加上一个数值为 7 的字节，适用于所有组织方式和每条写入语句（Visual COBOL 2.3 Update 2 至 11.0 的 BKFHFHFSTAS008，12.0 的 hfq1742952287070；[证据](../../evidence/micro-focus.md#mf-full-disk)）。手册页以 `WRITE` 为例；`REWRITE`、`DELETE`、`OPEN` 和 `CLOSE` 也得到它，是我们对其一般规则的理解。手册页说 ANSI'74 的状态也是如此，但要求这种状态的 `NOANS85` 在这里被拒绝。`INVALID KEY` 不处理它，`USE` 过程会处理。没有 `FILE STATUS` 时运行结束，消息中有 `failed with the status 9/007`（错误 007，HRERRHRERR09）。其他方言中是 34。
- `CLOSE` 的状态为 30，或为磁盘已满的状态时，运行从 `OPEN` 起对该文件所做的写入、修改和删除全部丢失，尽管每个 `WRITE`、`REWRITE` 和 `DELETE` 的状态都是 00。因此程序不仅要在 `WRITE` 之后，也要在 `CLOSE` 之后检查 `FILE STATUS`。对共享的相对文件或索引文件，修改留在数据文件旁边的条目中，由下一个运行写入。
- 相对文件或索引文件无法保存时，标准错误上也会有一条警告，一次运行中每个文件只提示一次，各方言都是如此，程序没有关闭的文件也一样：`warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost: ...`，末尾是系统给出的原因。如果同一运行中另一个可写的文件也打开着这些记录，则写作 `lost unless another file of the run which has it open saves them at its CLOSE`。程序自己关闭文件时，状态也会说明这一点。文件若是被留着未关闭，在运行结束或 `CANCEL` 时就没有状态可以说明，运行显示 `F could not be written`，并以退出码 3 结束，Micro Focus 为 [255](../../using/status.md#a-run-time-error-ends-with-255)（Windows 上为 32）。`run`、编译后的程序和 Java 都一样。
- <a id="open-output-and-folders"></a>Micro Focus 的 `OPEN OUTPUT`：如果名字是一个文件夹的名字，状态是 9/021；如果文件所在的文件夹不存在，状态是 9/009，即字符 `9` 加上一个数值为 21 或 9 的字节（运行时错误 021 和 009，Server Express 2.0 的 emrunt）。所有组织方式和所有版本都是如此。各手册对 021 的说法不一致：Server Express 以及 Enterprise Developer 7.0、8.0 和 12.0 的英文目录称其为致命错误，6.0 至 11.0 的日文目录称其可恢复。有 `FILE STATUS` 时，这两类 I/O 错误都给出 `9` 和错误编号（emrunt 的 4.2.2），这里就是这样做的。其他方言给出 37 和 30。要在不存在的文件夹中创建文件的 `OPEN I-O` 和 `OPEN EXTEND` 也给出 9/009（HRERRHRERR0B；[文件状态](../../using/file-statuses.md)）。程序应查询什么，见 [Micro Focus 的文件](../../using/files.md)。
- <a id="writing-through"></a>在 Micro Focus 中，指令 `WRITETHROUGH`（HRCDRHCDIR7D）和文件处理器配置文件的 `WRITETHRU=ON`（HRFLRHEXFH26）使每次改动在其 `OPEN`、`WRITE`、`REWRITE` 或 `DELETE` 结束之前就写到磁盘上："Ensure that all modifications are flushed to disk before the completion of each operation that updates the file"（Server Express 2.0 的 fhcnfg）。磁盘已满时，得到 9/007 的是该语句而不是 `CLOSE`，它的改动也不在文件中。这样失败的 `WRITE` 也不移动 `LINAGE-COUNTER`。顺序文件的 `REWRITE` 这样失败后，文件中是旧记录还是新记录无法知道。
  - 对相对文件或索引文件，每次改动都像 `CLOSE` 那样写出整个文件；在共享的文件中，旁文件里的条目在语句结束前已经在磁盘上，数据文件在 `CLOSE` 时写入。
  - `SORT` 和 `MERGE` 是一个操作：`GIVING` 的文件在 `CLOSE` 时写到磁盘上。
  - `WRITETHRU=ON` 写在任何标签下都对运行的所有文件起作用；某个程序中的 `WRITETHROUGH` 对所有程序中的同一 `EXTERNAL` 文件起作用。没有它时，改动是稍后（"at a later stage"，yza1742952086742）写入的，立即写入也符合这一点。
- <a id="a-full-disk-and-sequential-files"></a>对顺序文件的 `WRITE` 会把记录留在缓冲区里，缓冲区满时以及 `CLOSE` 时才写入磁盘；其他运行也能扩展该文件时除外。因此磁盘已满时，每个 `WRITE` 的状态都可能是 00，而 `CLOSE` 才是磁盘已满的状态。Micro Focus 的手册也讲到这样的缓冲区（`WRITETHRU`，HRFLRHEXFH26）。这时无法知道哪些记录已在文件中。各方言都会在标准错误上给出警告，一次运行中每个文件只提示一次：`warning: the end of the file F (data) could not be written, so records may be missing in it although their WRITE was successful: ...`。程序没有关闭的文件，会像上面那样结束运行。

测试：`apps/cobaltite-cli/tests/two_runs.rs`，`crates/cobaltite-runtime` 中 `run_lock.rs`、`run_records.rs` 和 `one_path.rs` 的测试，以及 `crates/cobaltite-java/tests/run_records.rs`。

## Micro Focus 的运行时配置

运行开始时、执行第一条语句之前，按规则 `run.configuration = "micro-focus"` 读取运行时配置文件（Enterprise Developer 11.0 的 HRRTRHRTCF01）。

文件在哪里：

- COBCONFIG 指定该文件；没有 COBCONFIG 时，UNIX 上是 `$COBDIR/etc/cobconfig`（Server Express 4.0 SP2 cyconf 的 14.2），Windows 上是 `$COBDIR\cobopt.cfg`（Net Express 3.1 fhname 的 3.5.3）。
- 在 Windows 上，Enterprise Developer 和 Visual COBOL 2.1 到 5.0（级别 16 到 20）用 COBCONFIG_ 指定该文件（"COBCONFIG_ (Windows) または COBCONFIG (UNIX)"，Visual COBOL 2.3 Update 2 和 Enterprise Developer 5.0 的 HRRTRHRTCF01；2.1 到 5.0 的 HRENRHENVV01）；从 6.0 起又用 COBCONFIG（6.0 到 10.0 的 HRRTRHRTCF01）。在这些版本中设置了 COBCONFIG 时，运行开始时拒绝，与 COBCONFIG_ 同时设置时也拒绝，因为没有页面说明哪个优先，而 HODD00COMP 说两者都可能导致运行时错误；平台未知时，这些级别中设置任一变量都会被拒绝。测试：`cobaltite-runtime` 的 `where_the_file_of_2_1_to_5_0_is_hrrtrhrtcf01` 和 `cobaltite-interp` 的 `cobconfig_of_2_x_on_windows_hrrtrhrtcf01`。
- COBOL 3.2（`MF:COBOL-3.2`）读的是 `$COBDIR/cobconfig`（"called $COBDIR/cobconfig if COBCONFIG is undefined"，其 System Reference 第 2 卷 B2433-90046 第 19 页）。该书是 UNIX 版，所以在 Windows 上两处有文件都拒绝。只给级别 10（`MF:LEVEL-10`）时，`$COBDIR/cobconfig` 与 `$COBDIR/etc/cobconfig` 不相同则拒绝（`cobaltite-runtime` 的测试 `where_the_file_of_cobol_3_2_is_bb243390046_15153_19`，以及 `cobaltite-interp` 的 `cobconfig_of_cobol_3_2_bb243390046_15153_19`）。
- 平台未知时，只有这两个文件之一存在才拒绝运行。
- COBDIR 含有多个路径时，处理与[文件处理器配置](#micro-focus-的文件处理器配置)相同：其中之一有该文件就拒绝运行，可用 COBCONFIG 指定文件。测试：`cobaltite-runtime` 的 `a_cobdir_with_several_paths_bb243390046_15153_19` 和 `cobaltite-cli` 的 `cobconfig_with_several_paths_in_cobdir_hrrtrhrtcf01`。
- 文件不存在不是错误（HRRTRHRTCF01）。

文件的内容：

- 各行按 HRRTRHRTCF01S001：`set tuner=value`、`setenv name value`、`#` 注释和空行，每行最多 80 个字符；以 0 开头的数是八进制，以 `0x` 开头的是十六进制（cyconf 的 14.3）。
- 错误的行，或者超出调节项范围的值，会像 COBRT079 那样使运行停止（HRERRHRERR1T），除非之前已将 `cobconfig_error_report` 设为 FALSE，此时跳过该行（HRRTRHRTCF04）。
- 不是调节项的名字不报告（cyconf 的 14.4），COBOL 3.2 除外（见下）；大小写不同的调节项会被拒绝，因为没有页面说明大小写是否有区别。
- `setenv` 在 UNIX 上为本次运行设置变量，优先于环境（HRRTRHRTCF01）；在 Windows 上以及平台未知时会被拒绝。

HRRTRHRTCF02 的 53 个调节项中，以下会改变 Cobaltite 的结果，按其页面实现：

| 调节项 | 页面 | 作用 |
| --- | --- | --- |
| `cobconfig_error_report` | HRRTRHRTCF04 | FALSE：跳过其后的错误行 |
| `command_line_accept` | HRRTRHRTCF0R | TRUE：第一个 ACCEPT 的作用与 ACCEPT FROM COMMAND-LINE 相同，标准输入上行顺序文件的第一个 READ 得到命令行；之后的都读取输入（Micro Focus COBOL for UNIX 的 Passing the Command Line，MPE/iX 5.0）。各页面说法不一致的情况会被拒绝：ACCEPT 取走命令行之后，另一个程序的 ACCEPT 或 READ；READ 取走之后，ACCEPT 或另一个文件、另一次打开的 READ；第一个 ACCEPT 的目标不是字母数字项；第一个 READ 的文件不是行顺序文件 |
| `current_year`、`current_month`、`current_day` | HRRTRHRTCF0V、HRRTRHRTCF0U、HRRTRHRTCF0T | `ACCEPT` 和函数得到的日期；未设置的部分仍取计算机的 |
| `current_hour`、`current_minute`、`current_second` | HRRTRHRTCF1A、HRRTRHRTCF1B、HRRTRHRTCF1C | 时间，同上 |
| `datewarp_dynamic`、`timewarp_dynamic` | HRRTRHRTCF1D、HRRTRHRTCF1N | TRUE：日期或时间从所设的值起像时钟一样前进 |
| `device_name_detection` | HRRTRHRTCF1S | 默认的 TRUE：设备名就是设备（见上文的设备名）；FALSE：它们是文件名 |
| `environment_mapper` | HRRTRHRTCF06 | 上文的外部文件映射器；仅 Windows |
| `filename_quote_char`、`filename_escape_char` | HRRTRHRTCF11、HRRTRHRTCF12 | 上文的文件名引号和转义字符；以 NUL 作引号是点 `URR050` |

不成立的日期，例如月份只有 30 天时的 `current_day=31`，以及部分动态、部分静态设置的日期或时间，会被拒绝，因为页面没有说明此时如何。

`mainframe_floating_point`（HRRTRHRTCF1I，默认 FALSE，仅原生 COBOL）和优先于它的环境变量 `MAINFRAME_FLOATING_POINT`（“環境変数の設定はチューナーの設定よりも優先されます”；HCOMCMFLTPRUNNING）决定 COMP-1 和 COMP-2 的格式：`true` 是 IBM 十六进制格式，其他任何值是 IEEE（“「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります”，HCOMCMFLTPS006、HCOMCMFLTPS007；Server Express 4.0 SP2 的 cyaenv）。

- Micro Focus 的规则给出的就是 IEEE（默认的 NONATIVE-FLOATING-POINT，HRCDRHCDIRBD），所以调节项 FALSE 以及 `true` 以外的变量值都被接受。
- 配置文件中的 `setenv` 优先于环境。
- 运行中所有程序都用 `NATIVE-FLOATING-POINT` 编译时不拒绝，因为它使这些程序不论变量和调节项如何都是 IEEE（HRCDRHCDIRBD、HCOMCMFLTPS002、HCOMCMFLTPS007）。只要有一个程序没有它，运行就像下面那样被拒绝。
- 十六进制格式在运行开始时被拒绝：变量为 `true`，或变量未设置而调节项为 TRUE 时。页面给出了它的范围（HCOMCMFLTPS010），并说结果“IBMメインフレームと互換性のある”（cyaenv），但没有说明运行时如何用它计算，也没有说明 DISPLAY 显示这种数据项的什么；而这里格式在下降程序时就已确定。
- `TRUE`、`True` 等 `true` 的其他写法会被拒绝，因为页面没有说明它们是否算作 `true`。
- 在 JVM COBOL 中由 MAINFRAME-FLOATING-POINT 指令决定格式（GUID-1A961A27）。

查过：HRRTRHRTCF1I、HRCDRHCDIRBD、GUID-1A961A27、HRENRHENVV01、BKCYCYAENV、HCOMCMFLPT、HCOMCMFLTPUSING、HCOMCMFLTPS002、HCOMCMFLTPRUNNING、HCOMCMFLTPEVAR、HCOMCMFLTPS005 到 HCOMCMFLTPS008、HCOMCMFLTPS010（Enterprise Developer 11.0），以及 Server Express 4.0 SP2 的 cyaenv。

其余 38 个调节项都按各自的页面逐个做了决定。按页面只影响速度、内存、跟踪、日志或转储、调试器，或程序之外的环境的调节项，接受其页面允许的任何值；语法不允许的值会像 COBRT079 那样终止运行：

| 调节项 | 页面 | 为什么运行结果不变 |
| --- | --- | --- |
| `default_cancel_mode`、`subsystem_cancel_mode` | HRRTRHRTCF0Y、GUID-F8CFC95F | "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません" |
| `dynamic_dictionary_limit`、`memory_free_check_size`、`memory_strategy`、`shared_memory_segment_size`（从 8192 起） | HRRTRHRTCF10、HRRTRHRTCF0N、HRRTRHRTCF0O、HRRTRHRTCF18 | 内存，以及这里的程序无法破坏的内存检查；`memory_strategy` 只接受其页面允许的组合 |
| `core_filename`、`stackdump_on_error`、`stackdump_filename`、`debug_on_error`、`debugger_command`、`profile_behavior`、`mfpm_logging(option)`、`os_error_log` | HRRTRHRTCF1U、GUID-01F265AD、GUID-416FFB20、HRRTRHRTCF0W、HRRTRHRTCF0X、HRRTRHRTCF16、HRRTRHRTCF1L、HRRTRHRTCF1R | 转储、调试器、性能分析器、跟踪和 Windows 事件日志 |
| `signal_regime(sig)`、`signal_regime=1`、`reduce_java_signals`、`putenv_interface`、`no_mfredir`、`remote_64bit_access` | HRRTRHRTCF0J、GUID-CB638058、GUID-9725BA66、HRRTRHRTCF1Q、GUID-ECF9AC56 | 外部信号、JVM 的选项、设置环境变量所用的函数、对 _MFREDIR 的搜索、远程文件系统 |
| `lock_mode`、`printer_redirection` | HRRTRHRTCF0C、HRRTRHRTCF0E | 为其他进程在文件中加锁的方式，仅在 FILEMAXSIZE=4 时；打印行是否经过 Windows 的打印后台程序 |
| `keisen_white`、`dbcs_text_enable_clip` | GUID-16C13212、GUID-348A29A9 | Windows GUI 窗口中的颜色和像素 |
| `mfpm_access_cancelled_data`、`mfpm_external_data31`、`entry_point_mapper_alias_exists_error`、`entry_point_mapper_search_order` | HRRTRHRTCF1J、HRRTRHRTCF1K、HRRTRHRTCF1P、HRRTRHRTCF1F | 只对 AMODE 程序起作用，而 AMODE 指令在这里被拒绝；或只与入口点映射器一起起作用，而它在下面被拒绝 |

`core_on_error` 接受 0 和 3，在 Windows 上还接受 131：1、2、129 和 130 时，进程在生成核心文件后不关闭文件就结束，页面说"データ ファイルが破損されることがあります"，但没有说怎样损坏；129 到 131 只用于 Windows（HRRTRHRTCF0M）。以下调节项只接受默认值：

| 调节项 | 页面 | 为什么拒绝其他值 |
| --- | --- | --- |
| `acu_library` | GUID-DD639017 | TRUE 加载 aculibs，即 ACUCOBOL-GT 兼容的库例程、`C$RERR` 和带有文件操作扩展错误信息的 F-ERRNO 等外部数据项，这里没有实现 |
| `ansi_input_mode` | HRRTRHRTCF03 | TRUE 以 Windows 的 ANSI 字符集而不是 OEM 字符集读取按键；以 Windows 的任一字符集读取按键这里都没有实现 |
| `arguments_are_initial` | HRRTRHRTCF0P | TRUE 给出操作系统传入的参数，触发程序（`run`、`cobrun`）为参数 0，主程序为参数 1；页面没有说明既不经触发程序也不经可执行文件的运行，而这里的运行正是这样（点 `URR051`） |
| `command_line_linkage` | HRRTRHRTCF05 | 只在链接后的可执行文件中起作用；COMMAND-LINE-LINKAGE 指令已实现。不同于该平台默认值（Windows 上为 FALSE，UNIX 上为 TRUE）的值是点 `URR045`。平台未知时默认值也未知，所以任何值都被拒绝 |
| `entry_point_mapper` | HRRTRHRTCF1E | 页面没有说明它映射的名字从哪里来（点 `URR046`） |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 在装入程序时发生，页面没有说明那是什么时候（点 `URR047`） |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE 把进程内两次打开的文件的共享和锁交给操作系统，页面没有说明（点 `URR048`） |
| `screen_cols`、`screen_lines` | HRRTRHRTCF0F、HRRTRHRTCF0G | 屏幕是终端的屏幕或输入描述中的屏幕；页面没有说明 0 是什么，也没有说明控制台不能是那个大小时会怎样。默认值无法写出，所以任何值都被拒绝（点 `URR052`、`URR053`） |
| `strict_file_locking` | GUID-0DC41FD2 | FALSE 恢复的旧锁和共享方式没有说明（点 `URR049`） |

该配置用于原生 COBOL；JVM COBOL 读取 COBCONFIGJVM，这是一个 Java 属性文件，没有页面列出其键（HRRTRHRTCF01），因此设置了 COBCONFIGJVM 时 Java 拒绝运行。`cobaltite-runtime` 的测试 `tuners_of_the_configuration_file`、`where_the_file_is` 和 `date_and_time_of_the_configuration`（各点见 `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11`）、`cobaltite-interp` 的 `run_time_configuration` 和 `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` 以及 `cobaltite-java` 的 `configuration_of_jvm_cobol` 固定了这些行为；原生代码与解释器相同。

<a id="tunables-of-cobol-3-2"></a>

### COBOL 3.2 的可调参数

COBOL 3.2（`MF:COBOL-3.2`）有自己的 14 个运行时可调参数，而不是上面的 53 个调节项：见其 System Reference Vol 2（B2433-90046）第 26 章 p. 19 的 "Run-time Tunables"。不在其中的名称（包括后来级别的调节项）在运行开始时即被拒绝。

- 与后来级别相同、其页面说法一致而实现的：`cobconfig_error_report`（FALSE 时略去其后的错误行）和 `command_line_accept`（第一个 ACCEPT 取命令行）。
- 接受页面允许的任何值，因为不改变运行结果：

| 可调参数 | 原因 |
| --- | --- |
| `dynamic_dictionary_limit`、`dynamic_memory_limit`、`shared_memory_segment_size`（8192 起） | 内存；"the behavior of logical and real CANCELs is identical" |
| `isam_block_size`（512、1024、2048、4096） | 磁盘上索引文件的节点，而这里的索引文件有自己的格式。p. 19 允许这四个值；Vol 2 p. 54 和发行说明只列出 512、1024 和 4096 |
| `lock_mode`（0 到 2） | 为其他进程在文件中加锁的方式 |
| `program_search_order`（1 到 3） | 每种顺序都先找与运行时系统链接的程序，这里一次运行的程序就是这样；它们只在之后搜索的文件夹上不同，而这里的运行不搜索任何文件夹 |

- 只接受默认值，其他值作为这里未实现而拒绝：`noretry_on_decl`（RETRYLOCK 的锁定记录重试）、`skip_on_lock`（NODETECTLOCK 下锁定记录之后的 READ NEXT）和 `same_proc_excl_detection`（TRUE 使同一运行单元的 OPEN 受到其他运行单元的检查，即 "file locked" 9/065：3.2 的发行说明、User Guide pp. 35 和 36、Vol 1 p. 30；这里没有实现运行单元之内的这些检查）。
- `isam_open_key_check` 两个值都接受，它决定 3.2 程序 OPEN 索引文件时是否检查键。
  - TRUE 在 OPEN 时检查键，冲突时给出 39（Language Reference p. 58 的 OPEN 规则 6、p. 80 的状态 39、p. 85 的 Fixed File Attributes；发行说明的 "ISAM Key Check"）。
  - 默认值 FALSE 在 OPEN 时不核对键（p. 19），而 3.2 的任何页面都没说此时 OPEN 和其他 I/O 怎么做：键不是文件的键或与记录不符的 OPEN 被拒绝：这是点 `URR054`，没有哪一级接受（NOKEYCHECK 是 `URR055`）。只有级别 10 时仍是普通拒绝，要求指明产品。键相符时与 TRUE 相同。
  - 只有级别 10 时，TRUE 给出 39，因为 3.2 和 Object COBOL 4.1 都如此；FALSE 时这样的 OPEN 被拒绝，并要求指明产品。更晚的级别不论该文件写了什么都检查键（KEYCHECK，HRCDRHCDIR3Z）。
  - Micro Focus 程序创建的索引文件记录自己的键，键不同的程序得到 39（HRLHLHPDF209、HRLHLPDF613U907），`run`、编译后的程序和 Java 都是如此。没有这份记录的文件只在记录与键矛盾时得到 39，否则得到 00：[索引文件及其键](../../using/indexed-files.md)。
  - `ALTERNATE RECORD KEY` 的 `SUPPRESS` 在每个版本中都执行，`run`、编译后的程序和 Java 都是如此（fhmisc、HRLHLHPDF209），变长记录也一样，COBOL/2 1.2 起支持（COBOL 3.2 的 changes.1）：键全部由被抑制的字符组成的记录不进入该键的索引，第二个这样的记录的 `WRITE` 得到 00。由不同字符组成的值被拒绝（`UFI057`），没有 `DUPLICATES` 的键也被拒绝（`UFI058`）：[副键中被抑制的值](../../using/sparse-keys.md)。
  - `OPEN INPUT REVERSED`、`DELETE FILE`、`START WITH SIZE`、由几部分组成的键、`ASSIGN TO LINE ADVANCING FILE` 和 `ASSIGN TO DISK` 在 `run`、编译后的程序和 Java 中都执行（HRLHLHPDFA07、HRLHLHPDF80C、HRLHLHPDFC05、HRLHLHPDF209）。`REVERSED` 用于定长记录的记录顺序文件，`SIZE` 用于索引文件。`WRITE` 相对记录 0 时为 9/129。页面没有说明的情况默认拒绝，或在每个级别都拒绝（`UFI064` 到 `UFI067`、`UFI069`）：[文件](../../using/files.md#使运行结束的文件语句)。
  - 第一个程序属于更晚级别的运行按该级别的规则读取文件，而那些规则没有 `isam_open_key_check`。其中的 3.2 程序不知道文件设置了什么，所以这样的 OPEN 被拒绝，信息会说明是哪个级别读取了文件。
  - Java 在运行前拒绝 3.2 和级别 10 的每个文件（见上文的文件名映射），所以到不了这样的 OPEN；编译后的程序与 `run` 相同。
- 只接受默认值，其他值是点 `URR044`（未规定行为），因为各页没有说明运行结果：`command_line_linkage=FALSE`（p. 19；User Guide p. 18 的 Passing the Command Line）和 `long_filenames=FALSE`（p. 19；Vol 1 p. 59 对过长的名字只说 "a file status error"，没有代码）。
- 点 `URR043`，所有级别都拒绝：不是 3.2 可调参数的名称、注释以外超过 80 个字符的行（页面只对注释说明 80）、连行尾超过 80 个字符的注释（"The maximum number of characters permitted in a comment line is 80, including any new-line"）、以 0 开头的数字（页面只说 "integer"；八进制和十六进制出自 Server Express 4.0 SP2 的 cyconf 14.3）。
- 可调参数的语法不允许的值会带着该行结束运行，但没有 COBRT079 这个编号，因为页面没有给出（"Any errors detected will be reported and the RTS will terminate"）。
- 在 Windows 上以及平台未知时，文件的每一行都被拒绝，`set` 和 `setenv` 都一样：这本书是 UNIX 版，既没说 3.2 在那里读哪个文件，也没说如何读。
- 只有级别 10（`MF:LEVEL-10`，即 3.2 或 Object COBOL 4.1）按两者读取每一行，两者读法不同的行被拒绝，并要求指明产品。平台未知时，拒绝信息改为指出平台，因为 3.2 只在 UNIX 上读该文件。
- 测试：`cobaltite-runtime` 的 `tunables_of_cobol_3_2_bb243390046_15153_19` 和 `unchecked_keys_of_cobol_3_2_bb243390046_15153_19`；`cobaltite-interp` 的 `tunables_of_cobol_3_2_when_run_bb243390046_15153_19`、`isam_open_key_check_of_cobol_3_2_language_reference_58_80_85` 和 `cobconfig_of_level_10_without_platform_bb243390046_15153_19`；编译测试的 `keycheck-mf32` 和 `keycheck-on-mf32`；`cobaltite-java` 的 `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`。搜索记录见 [evidence](../../evidence/README.md#mf-3-2-tunables)。

## Micro Focus 的文件处理器配置

文件处理器配置文件在运行开始时、运行时配置文件之后读取，由同一规则 `run.configuration = "micro-focus"` 决定。改变程序所见行为的选项只在取默认值时接受；索引文件的格式不是默认值时，打开索引文件的运行在开始时被拒绝。

文件的位置（未注明的均为 Visual COBOL 2.3 Update 2 的页面）：

- 由 EXTFH 指定，运行时配置文件的 `setenv` 设置的 EXTFH 也算；否则为 `extfh.cfg`（BKFHFHCNFGU002）。
- 2.3 的页面没有说明 `extfh.cfg` 在哪里。说明了的页面一致：UNIX 上先 `$COBDIR/etc/extfh.cfg`，再当前文件夹（Server Express 4.0 SP2 的 fhcnfg 6.1；Visual COBOL 8.0 的 BKFHFHCNFGU002）；Windows 上先当前文件夹，再 `%COBDIR%\etc\extfh.cfg`（Visual COBOL 8.0 的 BKFHFHCNFGU002）。
- 使用其中第一个存在的文件；都不存在不是错误。平台未知时，只有后两者都存在才拒绝运行。
- COBDIR 含有多个路径时（Windows 上用 `;` 分隔，UNIX 上用 `:` 分隔，平台未知时两者都算）：没有页面说明是否在每个路径里查找该文件。如果其中之一有 `etc/extfh.cfg`，而且该文件会起作用，就拒绝运行；如果都没有，则按没有 COBDIR 运行。EXTFH 最先查看，所以可用它确定使用哪个文件。COBDIR 中路径（一个或多个）两边的引号不算路径的一部分，UNIX 除外；没有页面提到引号。解释器、本机代码和 Java 一致。测试：`cobaltite-runtime` 的 `where_the_file_is_bkfhfhcnfgu002`、`cobaltite-cli` 的 `a_cobdir_with_several_paths_bkfhfhcnfgu002` 和 `cobaltite-java` 的 `where_the_handler_file_is_bkfhfhcnfgu002`。

文件的内容：

- 方括号中的标记，说明其后的选项适用于哪些文件（`[XFH-DEFAULT]`、文件夹、扩展名、文件名；GUID-040699E3），以及 `NAME=value` 形式的选项（HRFLRHEXFH0P）。
- 这里不判定标记适用于哪些文件：被拒绝的值在任何标记下都被拒绝。
- 在运行开始时、第一条语句之前拒绝：既不是标记也不是选项的行（没有页面说明此文件中的注释），第一个标记之前的选项（没有页面说明它适用于哪些文件），以及既不在 HRFLRHEXFH0P 的 71 个选项之中、也不是 6 个条带化选项（BKFHFHCNFGS008）的名字，71 个选项的大小写不同的写法也算。条带化选项的名字和值不区分大小写（"大文字と小文字を区別しません"，BKFHFHCNFGS008；BKFHFHCNFGS009 中的 `Striping=on`）；其他选项没有页面这样说明。

77 个选项，每个都按其页面决定（HRFLRHEXFH0Q 到 HRFLRHEXFH32、列表中的 `GUID-` 页面，条带化为 BKFHFHCNFGS008）：

| 选项 | 接受 |
| --- | --- |
| `COMMITFLUSH`、`FASTREAD`、`FILEPOINTERSIZE`、`FSIDXINTEGRITY`、`IDXDATBUF`、`INDEXCOUNT`、`LOADONTOHEAP`、`LOG`、`LOGFILENAME`、`NODESIZE`、`RELDATBUF`、`SEQDATBUF`、`TRACE`、`TRACEFILEEXTEND`、`TRACEFILENAME`（15 个） | 任何值：它们只改变速度、内存、跟踪、日志、Fileshare 或文件在磁盘上的存放方式 |
| `WRITETHRU` | 默认值 `OFF`，以及 `ON`（HRFLRHEXFH26）；写在任何标签下都对运行的所有文件起作用：见[直接写入磁盘](#writing-through)。没有手册页说明其他值（包括小写的 `on`）的作用，因此运行在开始前就停止，Java 也一样 |
| `IDXFORMAT` | 默认值 `0`，以及与 `0` 相同的 `8`（"8 と同等"，HRFLRHEXFH15）；`17` 到 `21` 不能在 `[XFH-DEFAULT]` 之下（HRFLRHEXFH15），在那里被拒绝；其他格式也接受，但带有打开索引文件的语句（`OPEN`，或带 `USING`、`GIVING` 的 `SORT`、`MERGE`）的运行在开始时、第一条语句之前被拒绝，除非程序带有 `IDXFORMAT` 指令且指令优先于此文件，这[取决于版本](#directives-and-the-file-handler-configuration-file) |
| `IDXNAMETYPE`、`LSFILETERM`、`LSRECDELIM`、`RELRECDELIM` | 只接受平台的默认值（Windows 上为 `0`、`ON`、`0D0A`、`0D0A`；UNIX 上为 `1`、`OFF`、`0A`、`0A`）；平台未知时拒绝 |
| `C$FORMAT`、`CONVERTSTATUS`、`DATAFILE`、`FILESUFFIX`、`INDEXFILE`、`STRIPE-x` | 完全不接受：它们没有默认值，其作用这里没有实现 |
| `INTEROP` | `RM`，用于只打开记录长度相同的记录顺序文件的程序；打开其他文件的运行在开始时被拒绝（[rm-files.md](../../using/rm-files.md)）。`ACU` 被拒绝，其他值被忽略（GUID-D5474B13） |
| `MAXSTRIPEDIGITS`、`MAXSTRIPEFILES`、`MAXSTRIPESIZE`、`STRIPENAMETYPE`、`STRIPING`（条带化，BKFHFHCNFGS008） | 只接受默认值 `2`、`16`、`1073741824`（1 GB）、`0` 和 `OFF` |
| `SEARCHONCREATE` | 默认值 `OFF`，以及 `[XFH-DEFAULT]` 下的 `ON`，此时 OPEN OUTPUT 在列表的各路径中查找文件（HRFLRHEXFH29，见[文件的环境变量：Micro Focus](#文件的环境变量micro-focus)）；其他标签下的 `ON` 会被拒绝："[XFH-DEFAULT] タグの下でグローバルに設定することだけが可能です" |
| 其余 43 个 | 只接受默认值，例如 `SPACEFILL=ON`、`KEYCHECK=ON`、`LOCKTYPE=0` 和 `FILEMAXSIZE=8`。写出 `KEYCHECK=ON` 时对带有 `NOKEYCHECK` 的程序的影响[取决于版本](#directives-and-the-file-handler-configuration-file) |

<a id="directives-and-the-file-handler-configuration-file"></a>
**指令与文件处理器配置文件。** 以哪一个为准取决于版本：

| 版本 | 程序和文件中的 `IDXFORMAT` | `NOKEYCHECK` 与文件中写出的 `KEYCHECK=ON` |
| --- | --- | --- |
| COBOL 3.2 及更早，级别 13 到 15 | 未确定：拒绝，[UFI050](../../unspecified-behaviour.md#已登记的点)；`unguaranteed` 时以指令为准 | 未确定：拒绝，[UFI051](../../unspecified-behaviour.md#已登记的点)；`unguaranteed` 时以指令为准 |
| Object COBOL 4.1（级别 10） | 指令；但指令为 `"0"` 时以文件为准（Server Express 的 mgdirs） | 同上 |
| Server Express，级别 11 | 文件（mgdirs） | 文件：键不同时 `OPEN` 返回 39。在 `[XFH-DEFAULT]` 以外的标签之下时，运行在开始时被拒绝 |
| Net Express，级别 12 | 文件。这是我们的选择：按同一代的 Server Express 处理，因为 Net Express 5.1 的 mgdirs 只提到 Server Express | 同上 |
| Enterprise Developer、Visual COBOL，级别 16 起 | 指令（HRCDRHCDIR3N、HRFLRHEXFH15） | 未确定：拒绝，UFI051，因为 HRCDRHCDIR3Z 与 HRFLRHEXFH1C 互相矛盾 |

- 只有带有打开索引文件的语句的运行才受此文件影响。两边都是 `0` 或 `8` 时，结果与优先顺序无关。
- 指令给出这里不实现的格式时，检查程序时就拒绝，即使应以文件为准。
- `run`、编译的程序和 Java 的行为相同。由 Java 代码启动、不经过 `main` 的翻译程序，在第一条语句之前读取该文件。
- 其他选项中，Java 只读取 `WRITETHRU` 和 `CONVERTSTATUS`。
- 测试：`cobaltite-cli` 的 `file_cases` 中的 IXF-109 到 IXF-111 以及 IXF-142 之后的各行，和 `cobaltite-rules` 的 `every_release_has_its_order_of_directive_and_handler_file`。

`IDXFORMAT` 指令（HRCDRHCDIR3N）接受 0 到 255 的任何整数，但 `"2"` 除外，它不能与 `ANS85` 同用。取 `"0"` 或 `"8"` 时程序与没有该指令时相同；取 `"21"` 时（从 2.2 Update 2 起），索引文件的格式与没有该指令时相同，不是 RM/COBOL 的格式，错误输出对每个文件提示一次；带有 RM/COBOL 标记的文件在 `OPEN` 时被拒绝，并保持原样。取其他格式时，打开索引文件的程序在编译时于该语句处被拒绝，不打开索引文件的程序照常运行。

`FILETYPE` 指令（Visual COBOL 11.0 的 HRCDRHCDIR37，12.0 的 nip1742952235334）接受 `"0"`（默认值）和 `"21"`（RM/COBOL 的文件），后者从 Enterprise Developer 和 Visual COBOL 2.2 Update 2 起才有（2.1 到 2.2 Update 1 的页面把 12 到 255 写成保留值）。其他值被拒绝。`FILETYPE"integer"` 立即设定 `IDXFORMAT"integer"`：`"0"` 设定 `IDXFORMAT"0"`，因此与文件处理器配置文件的先后和直接给出的 `IDXFORMAT"0"` 一样（`filetype-0-extfh-mf`），之后的 `IDXFORMAT` 可以改变 `"21"` 设定的格式。`$SET`：任意。在程序中的 `$SET FILETYPE"0"` 不改变任何设定，所以带它的程序和没有它时一样运行；在程序中的 `$SET FILETYPE"21"` 和 `IDXFORMAT"21"` 一样被拒绝。

使用 `FILETYPE"21"` 时，只有索引文件采用 RM/COBOL 的格式："By default, the File Handler handles all sequential and relative data files, but if you want to handle them through the RM/COBOL file handler, use the INTEROP=RM configuration option"（GUID-8F9ACEE9、GUID-D5474B13）（[`INTEROP=RM` 的作用](../../using/rm-files.md)）。因此记录顺序文件、行顺序文件和相对文件与没有该指令时逐字节相同。索引文件与使用 `IDXFORMAT"21"` 时一样保存，并给出提示。为已有的 RM/COBOL 文件要求 `FILETYPE"21"` 的页面（sjz1742952238557、GUID-DE0AF376）没有指明组织，这里遵循指明了组织的页面。使用 `FILETYPE"21"` 时，所有文件的状态都是 RM/COBOL 的状态，即使之后给出 `IDXFORMAT` 也是如此："FILETYPE=21 コンパイラ指令が有効になっている場合は、常に、RM/COBOL ファイル状態コードが返されます"（2.3 Update 1 到 11.0 的 BKCGCGRMSCS003，12.0 的 uxs1742952241456），不论文件的组织是什么：见[对照表](../../using/rm-files.md)。2.2 Update 2 的页面没有提到该指令，因此那里 `FILE STATUS` 与它同时使用时被拒绝。单独的 `IDXFORMAT"21"` 不改变状态。

描述同一 EXTERNAL 索引文件的程序 `IDXFORMAT` 不同时被拒绝，因为没有页面说明打开它时采用哪个程序的指令。解释器和原生代码一致：

- 文件处理器配置文件的 `IDXFORMAT` 是这里不实现的格式时，若某个程序打开该文件，而描述它的某个程序没有 `IDXFORMAT`，则无论哪个程序在前，运行都在开始时被拒绝（`extfh-idxformat-external-mf`、`extfh-idxformat-external-first-mf`）。只在其内部程序中打开的 `GLOBAL` 文件同样被拒绝（`extfh-idxformat-global-mf`）。
- 描述中格式与其他程序不同的程序在被调用时被拒绝，与 EXTERNAL 文件描述中的其他差异相同（`external-idxformat-differs-mf`）。`"0"`、`"8"` 和没有该指令视为同一格式（`external-idxformat-same-mf`）。
- 查找过的：EXTERNAL 子句（HRLHLHPDF409）指向文件处理的手册，File Control Entry（HRLHLHPDF209）只列出必须相同的子句；见[检索记录](../../../evidence/README.md#micro-focus-idxformat-of-external-files)。

JVM 翻译目前只读取文件处理器配置文件中的 `WRITETHRU` 和 `CONVERTSTATUS`。`cobaltite-runtime` 的测试 `options_of_the_list_hrflrhexfh0p`、`lines_of_the_file_guid_040699e3` 和 `where_the_file_is_bkfhfhcnfgu002`，`cobaltite-interp` 的 `index_format_hrcdrhcdir3n`，以及 `cobaltite-cli` 编译测试的 `extfh-idxformat-mf`、`extfh-idxformat-sort-mf`、`extfh-idxformat-none-mf`、`extfh-idxformat-given-mf`、上述五个 EXTERNAL 和 GLOBAL 用例以及 `extfh-option-mf`（解释器和原生代码）固定了这些行为。

## 可以执行的内容

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET` | ✔ 对含 `OCCURS DEPENDING ON` 的组项执行 `INITIALIZE`：Micro Focus 7.0 及以后设置所有可能的出现次数，使用 `ODOSLIDE` 时拒绝（HRLHLHPDF90B）；从 Net Express 4.0 到 6.0 设置到当前次数为止，使用 `ODOSLIDE` 时为 `URR059`；更早的版本以及 IBM 和 X3.23-1985 则拒绝（[哪些程序受影响](../../using/initialize-depending.md)）。对这种组项，`BY` 之后为数据项的 `INITIALIZE REPLACING` 只适用于 Micro Focus 7.0 及以后。对 Micro Focus 还支持 `FILLER`、`VALUE` 和 `DEFAULT`（HRLHLHPDF90B），但含指针、对象引用或位数据项的组项尚未支持。Java 拒绝这三个短语，因为它翻译的 `INITIALIZE` 目前只设置零和空格。其他方言尚未支持。`INITIALIZE` 在设置第一个项之前，一次性求出所有操作数的下标和引用修改，适用于 Micro Focus、IBM、X3.23-1985 和 RM/COBOL（[指南](../../using/move-subscripts.md#initialize)）。GnuCOBOL 对每个项重新求值：`BY` 之后为数据项时与 cobc 3.2 相同，为字面量时尚未如此。除 GnuCOBOL 外，`SET` 在第一个接收项之前只取一次发送的内容，并按每种形式的页面确定接收项（[指南](../../using/move-subscripts.md#set)）。对 Micro Focus 和 IBM，发送的内容与接收项共用存储时停止（[`URR061`](../../using/overlapping-operands.md#set-共用存储时)）。IBM 尚未完成：接收项位于 `ADDRESS OF` 某记录之后，而其下标在该记录中时，使用语句执行前的下标。 |
| 带 `ROUNDED`、`ON SIZE ERROR` 的 `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE` | ✔ 对 Micro Focus（以及 RM/COBOL），手册说值未定义的、没有 `ON SIZE ERROR` 的长度错误会结束程序；`HOSTARITHMETIC`、`TRUNC` 和保留其字节的数据项按其页面执行（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`CONTINUE`、`STOP RUN`、带字面量的 `STOP`、`GOBACK` | ✔ |
| `MOVE`、`ADD` 和 `SUBTRACT` 的 `CORRESPONDING` | ✔ 其中某个数据项的名称出现多次时不行，其中某次移动不被允许时也不行 |
| `ALTER` | ✔ 不能针对带 `DEPENDING ON` 的 `GO TO`，cobc 3.2 允许这样做。对 IBM 和标准，每当控制从编号不同的节进入时，编号 50 及以上的节都恢复初始状态，从其中的 `PERFORM` 返回时除外。对 GnuCOBOL，它们保持原样。对 IBM，带 `RECURSIVE` 的程序和方法中的 ALTER 在运行前拒绝（Enterprise COBOL 6.4 Language Reference，第 317 页） |
| `STRING`、`UNSTRING`、`INSPECT` | ✔ 对 IBM、ISO 1985 和 Micro Focus，`STRING` 和 `UNSTRING` 在开始时只计算一次下标、引用修改、长度和函数；对 GnuCOBOL 与 cobc 3.2 相同；`INSPECT TALLYING` 也是如此，RM/COBOL 与 IBM 相同（[指南](../../using/string-subscripts.md)）。`INSPECT TALLYING` 的数据项可以是函数。带 `TRAILING` 的 `INSPECT`：Micro Focus 从级别 16 起（HRLHLHPDF90C，格式 5）和 GnuCOBOL；不包括 RM/COBOL 12 的，其 `BEFORE` 和 `AFTER` 从末尾算起；对 Micro Focus，不接受其手册禁止的写法：`STRING` 送入集团项、对文本来说太小的 `POINTER`、没有 `DELIMITED BY` 的 `DELIMITER IN` 和 `COUNT IN`；对 IBM、ISO 1985 和 RM/COBOL，不接受其页面禁止的写法，对 ISO 1985 和 RM/COBOL，`STRING` 的接收项和 `UNSTRING` 的发送项不能是数据项的一部分（[应该修改什么](../../using/strings-functions.md)）。对函数使用 `UNSTRING`：Micro Focus、IBM、ISO 1985 和 GnuCOBOL；送入任何 `USAGE` 的数：Micro Focus 和 GnuCOBOL。对 Micro Focus 和 IBM，默认拒绝共用存储的操作数，因为其手册称结果未定义（`URR061`，HRLHLHDPF60RU031，也包括 `MOVE`、算术、`INITIALIZE`、`INTO` 和 `FROM`；仅 IBM：`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本（identifier-4）共用存储，即使两者都没有改变，Enterprise COBOL 6.4 Language Reference 第 387 页；[哪些继续运行](../../using/overlapping-operands.md)） |
| `SEARCH`、`SEARCH ALL` | ✔ 不能有不带语句的 `WHEN`，也不能 `VARYING` 存放元素个数的数据项 |
| `DISPLAY` | ✔ 对 Micro Focus，不能是带符号的 `COMP-X`；使用[大型机的指令，或 4.0 之前使用其方言](../../using/numbers.md#使用大型机指令时的-comp-3)时，也不能是带符号的 `COMP-3`（`UDT078`） |
| `CALL`、`CANCEL`、嵌套程序、`LOCAL-STORAGE` | ✔ 在给定的源程序之间，其他程序按 `--input` 的描述；使用没有 `VALUE` 的数据项时给出警告（[没有值的 LOCAL-STORAGE](../../using/other-results.md#local-storage-without-a-value)） |
| 第一个程序的参数 | ✔ 按 `--input` 的描述，也可以作为 `PARM` |
| Micro Focus 的 `ENTRY` | ◐ 在最外层程序中，并且在程序本身被调用之后，也可以带 `USING`；不支持与首部不同的调用约定，也不支持控制从前一条语句来到它，参见 [mfunit.md](../../execution/mfunit.md#entry) |
| `CALL` 中和 `PROCEDURE DIVISION` 头部中的 `BY VALUE` 和 `RETURNING`、`OMITTED` | ◐ 参见[下文](#by-value-和-returning) |
| 省略实参条件 `IS OMITTED` | ◐ 按 Micro Focus 和 GnuCOBOL 的规则，参见[上文](#the-omitted-argument-condition) |
| Micro Focus 的 INSTANCE OF 条件 `IS INSTANCE OF` | ◐ 用 COBOL 编写的类和类库的类，参见 [oo-micro-focus.md](oo-micro-focus.md#the-instance-of-condition) |
| 顺序文件和 `LINE SEQUENTIAL` 文件、长度不同的记录、`FILE STATUS` | ✔ 对 Micro Focus，带其手册所描述的头部，但不含文件的创建时间。短记录连同头部占 8 字节，这是我们对手册的理解。磁盘已满时，即使每个 `WRITE` 都是 00，`CLOSE` 也可能失败：[如何提示](#a-full-disk-and-sequential-files) |
| 索引文件，带备用键 | ✔ 以顺序文件形式保存；不读取其他产品的索引文件 |
| 相对文件 | ✔ 按 GnuCOBOL 的方式保存 |
| 用于文件的 `SORT` 和 `MERGE`、`RELEASE`、`RETURN` | ✔ 也支持带 `RECORD VARYING DEPENDING ON` 的 `SD`（HRLHLHPDF40I），GnuCOBOL 除外。除 GnuCOBOL 外，不能写在声明部分或 `SORT`、`MERGE` 的过程中，`MERGE` 中同一文件也不能出现两次（[哪些程序受影响](../../using/sort-files.md)） |
| 用于表的 `SORT` | ✔ |
| `SORT-RETURN` | ✔ 对 IBM，在手册未说明会发生什么的情况下不能放入 16 |
| 程序的 `COLLATING SEQUENCE`、`SORT` 和 `MERGE` 的 `COLLATING SEQUENCE` | ✔ 不能是 `EBCDIC`，也不适用于索引文件 |
| `LINAGE`、`LINAGE-COUNTER`、带 `END-OF-PAGE` 的 `WRITE` | ✔ 不适用于 `EXTERNAL` 文件，这类文件也不能被读取，程序也不能修改 `LINAGE-COUNTER` |
| `RECORD CONTAINS`，包括长度与记录不同的情况，数字也可以写成常量 | ✔ |
| `RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF`、`LABEL RECORDS` | ✔ Micro Focus 4.0 及以后的 `RECORD DELIMITER` 写了另一种文件时会被拒绝：[`UFI053`](../../using/record-delimiter.md) |
| `VALUE OF FILE-ID` | ✔ 对 Micro Focus [决定文件名](../../using/file-id.md)，对 RM/COBOL 仅在 `ASSIGN` 只有设备时如此；其他方言以 `ASSIGN` 中的名称为准。不支持与单独的 `ASSIGN TO PRINTER` 同用 |
| `CODE-SET` | ✔ 只适用于由 ASCII 字符构成的字母表 |
| `SAME RECORD AREA` | ✔ |
| 带 `LOCK`、`REEL`、`UNIT` 和 `NO REWIND` 的 `CLOSE`，带 `NO REWIND` 的 `OPEN` | ✔ 没有磁带，因此 `REEL` 和 `UNIT` 使文件保持打开，`FILE STATUS` 为 07 |
| `OPTIONAL` 文件 | ✔ |
| 开关：`UPSI-0` 至 `UPSI-7`，对 GnuCOBOL 还有 `SWITCH-0` 至 `SWITCH-36` | ✔ 起初为关，或按 `--switches` 或 `--input` 的指定 |
| `SPECIAL-NAMES` 中用于 `DISPLAY`、`ACCEPT` 和 `ADVANCING` 的设备名 | ✔ 不包括 `SYSPUNCH`。对于 `ADVANCING`，IBM 在这里只有表示下一页的 `C01` 和表示同一行的 `CSP`，因为其他的取决于打印机；对 GnuCOBOL，它们全部转到下一页；对 Micro Focus，`C01` 至 `C12`、`S01` 至 `S05` 和 `CSP` 相当于 `AFTER ADVANCING 1 LINE` |
| 连接表达式（`&`） | ◐ 对 Micro Focus 和 GnuCOBOL，字面量和级别 78 常量的连接表达式：一个字面量，其值是它们依次相连，表意常量是一个字符，类别与其他操作数相同；不能把字母数字和国家字面量放在一起，不能有数字或带 `ALL` 的表意常量，对 Micro Focus 不能超过 160 个字符（HRLHLHCLANU014F006；cobc 3.2 接受更长的，`-std=mf` 下也是如此）。带其他操作数的属于托管 COBOL，会带理由拒绝：它用 `ToString` 或 `toString` 转换不是字符串的操作数（Visual COBOL 8.0 的 GUID-CF8F85BD，只有这一版这样说），这对 `PIC X` 项（保留或去掉尾部空格）或数字会给出什么，Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的语言参考都没有说明；更早的手册只有字面量。它们会被解析，其中的名字会被检查 |
| `SPECIAL-NAMES` 中的 `CLASS` | ✔ 字符为 ASCII 字符，其编号也是 ASCII 编号 |
| `SPECIAL-NAMES` 中的 `NUMERIC SIGN` | ✔ 用于自身及所在组都没有 `SIGN` 子句的项。cobc 3.2 只接受 `TRAILING SEPARATE`；对 GnuCOBOL 不拒绝其他形式 |
| `READ PREVIOUS` | ✔ 适用于 [Micro Focus](#micro-focus-的-read-previous) 的相对文件和索引文件，以及 GnuCOBOL 的索引文件（参见上文） |
| `LOCK MODE`、`SHARING`、`UNLOCK` 以及与锁有关的短语 | ◐ 适用于 GnuCOBOL（不起作用），以及 Micro Focus 中只打开一次的文件（[LOCK MODE 和 SHARING](#micro-focus-的-lock-mode-和-sharing)）和一个运行单元的相对文件与索引文件之间（[记录锁](#micro-focus-的记录锁)） |
| 调试行、`USE FOR DEBUGGING`、`DEBUG-ITEM` | ✔ 对 IBM 只适用于过程，与其手册相同。对 GnuCOBOL 和标准也适用于数据项和文件，但不包括 cobc 略过数据项的地方：`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、`CALL`、`INTO` 以及 `ADD` 或 `SUBTRACT CORRESPONDING` 所改变的内容，除非是 `ALL REFERENCES`；以及在后一种情况下 `INTO`、`FROM`、`RELEASE`、`SORT` 的键，以及 `PERFORM` 中 `UNTIL` 以外的短语。也不适用于数据项的一部分，也不适用于其他说明性过程中 |
| 用于文件错误的说明性过程：`USE AFTER ERROR` | ✔ 也适用于 `SORT` 和 `MERGE` 的 `USING` 和 `GIVING` 的文件（HRLHLHPDFC04、HRLHLHPDFA01；Enterprise COBOL 6.4 Language Reference，p. 453；X3.23-1985，XI-11 和 XI-19），GnuCOBOL 除外。过程返回后，对 Micro Focus，`OPEN` 或 `CLOSE` 失败时 `SORT` 继续执行，`SORT-RETURN` 为 16 时只到下一条记录为止（之后已没有记录时默认拒绝，`UFI060`）；`WRITE` 超出文件边界时两者都继续执行；否则默认拒绝（`UFI043`）。对其他方言，运行在此结束；对 IBM，`SORT-RETURN` 为 16 时结束的是 `SORT`（见 [SORT](../../using/sort-files.md)）。以另一种方式 `OPEN` 已打开的文件、且两种方式各有一个 `USE` 时，也默认拒绝（`UFI044`）。针对 `INPUT`、`OUTPUT`、`I-O` 或 `EXTEND` 的过程适用于以该方式打开或正在以该方式打开的文件，但不适用于另一个 `USE` 指名的文件（X3.23-1985，VII-51）；使用 GnuCOBOL 时在 `CLOSE` 之后也适用。先查找含有该语句的程序，再依次查找其外层各程序的 `GLOBAL` 过程（X-34） |
| 报表：`REPORT SECTION`、`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ COBOL 85 的报表，不包括 `CODE`、`GLOBAL` 以及后来的标准才有的内容，例如 `PRESENT WHEN`、`OCCURS`、多栏以及 `SOURCE` 的表达式。程序不能修改 `LINE-COUNTER`。[用报表名执行 `GENERATE`](../../using/report-totals.md) 时最多只能有一个 DETAIL，IBM 和 GnuCOBOL 除外。[报表名可以限定](../../using/report-totals.md#两个报表中有相同的名字)组和带 `SUM` 的数据项，GnuCOBOL 除外。对 GnuCOBOL 支持更少，参见上文 |
| 其他说明性过程，从说明性过程中 `GO TO` 出去 | ✘ |
| 从标准输入、日期和时间 `ACCEPT` | ✔ 也可以按 `--input` 的描述。对 IBM 和标准，超过 80 个字符的数据项获得多行，作为 80 个字符的记录，`FROM CONSOLE` 除外 |
| 用于屏幕的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION` | ◐ 对 Micro Focus（包括 ACUCOBOL-GT 的窗口语法）和 GnuCOBOL，参见 [Micro Focus](screens.md#micro-focus-的屏幕) 和 [GnuCOBOL](screens.md#gnucobol-的屏幕) |
| 用于命令行和环境的 `ACCEPT` 和 `DISPLAY` | ✔ 对 GnuCOBOL 和 Micro Focus，参见[上文](#命令行和环境) |
| 通信模块：`CD`、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT MESSAGE COUNT` | ✔ 对 COBOL 85 标准，对 GnuCOBOL 也同样处理，因为 cobc 3.2 对它们什么都不做；✔ 对 12 级为止的 Micro Focus，1985 年的部分需要 `COMS85`；✘ 对 IBM，IBM 没有它；✘ 对 Hitachi（其 `CD` 是 OpenTP1 的数据通信功能，3021-3-605-60 第 8 章）和 Fujitsu（B1WD-3304-05ENZ0 第 2 章），它们也没有。参见 [communication.md](../../execution/communication.md) |
| COBOL 85 的所有内部函数 | ✔ |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`COMBINED-DATETIME`、`CONCATENATE`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD`、`DISPLAY-OF`、`E`、`EXP`、`EXP10`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`HIGHEST-ALGEBRAIC`、`INTEGER-OF-FORMATTED-DATE`、`LOWEST-ALGEBRAIC`、`NATIONAL-OF`、`NUMVAL-F`、`PI`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`STORED-CHAR-LENGTH`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TEST-FORMATTED-DATETIME`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`、`YEAR-TO-YYYY` | ✔ 对于无效的日期、时间和数字，程序出错终止，而 GnuCOBOL 给出空格或 0 |
| 用于任意个数实参的函数的下标 `ALL`，例如 `SUM(T(ALL))` | ✔ 在 `--dialect GC` 下也可以，尽管 cobc 3.2 没有它 |
| 给出数字的函数的 `DISPLAY` | ✔ 对 GnuCOBOL；IBM 的手册中没有 |
| 其他内部函数 | ✘ |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5` 和编辑型数据项 | ✔ |
| Micro Focus 的 `BINARY (n)`、`COMP-5 (n)` 等，占 n 个字节，使用 `IBMCOMP` 时占下一个字的字节数（2、4、8 或 16） | ◐ 字节能容纳 PICTURE 的所有值时，与其他二进制数据项相同；字节更少时，没有哪一页说明放不下的数会怎样（HRLHLHPDF40Q）；带字节数的组中的文本项（字母、字母数字或编辑项）是 `DISPLAY` |
| Micro Focus 带表达式的 78 级常量 | ◐ 整数和前面已描述的常量，也包括外层程序的 `GLOBAL` 常量（本程序在其后有同名常量时为 [UDT077](../../unspecified-behaviour.md#已登记的点)），从左到右计算，使用 `LEVEL78-PREC` 时按算术表达式的次序（[options.md](options.md#level78-prec)）；11.0 起还有 `**`、`B-AND`、`B-OR` 和 `B-XOR`，但没有 `B-NOT`；不带 `OCCURS` 的数据项（组项只有在下一个项已结束它时才可以，见[指南](../../using/data-descriptions.md#组项的长度)）或字面量的 `LENGTH OF` 和 `SIZE OF`（常量之后的 `PICTURE` 需要它时也计算，如 `PIC X(L)`，前提是该数据项在那里已完整；测试 `length_of_an_item_in_a_picture_hrlhlhpdf40r`），以及 `LINKAGE SECTION` 中或 `EXTERNAL` 记录中数据项的 `NEXT` 和 `START OF`，此时从其 01 级数据项起算（HRLHLHPDF40R、HRLHLHEXAM0B）。其他情况从 `DATA DIVISION` 的起点起算，而其记录位于何处没有说明，所以只计算同一记录中两个这样的偏移之差，如 `NEXT - START OF R`（记录本身的布局是确定的；Personal COBOL 1.1 的 `widget.cbl`）；带 `OCCURS` 的数据项的 `LENGTH OF` 是否为一次出现的长度也没有说明。这些在使用常量的地方（也包括 PICTURE、OCCURS 或 VALUE 子句）作为登记表的点 UDT047 和 UDT048 被拒绝（测试 `constants_with_offsets_outside_linkage_and_lengths_of_tables_are_points_udt047_udt048_hrlhlhpdf40r`）。`DATE-COMPILED` 是编译开始的日期，格式为 YYYYMMDD（5.0 至 11.0 的 HRLHLHPDF40R）：这里是分析的日期，`run`、`java` 和编译器都先做分析；设置了环境变量 `SOURCE_DATE_EPOCH`（自 1970 年起的秒数，UTC）时为其日期；索引缓存以该日期作为使用它的单元的键的一部分（测试 `date_compiled_in_a_constant_hrlhlhpdf40r`）；3.0、4.0 和 2.3 Update 2 的页面没有它，所以严格模式在 5.0 之前报告它（测试 `micro_focus_date_compiled_in_a_constant_from_5_0_hrlhlhpdf40r`） |
| Micro Focus 算术表达式中的 `B-AND`、`B-OR`、`B-XOR`、`B-EXOR` 和 `B-NOT` | ◐ 操作数为不带符号、不超过 8 字节的 `COMP-5` 和 `COMP-X` 数据项以及数字字面量；其他操作数被拒绝，因为页面不允许，或没有页面说明其各位（[指南](../../using/bitwise.md)）；使用 `ARITHMETIC"OSVS"` 时拒绝 |
| `COMP-1`、`COMP-2` | ✔，但不能用于函数需要整数之处，不能与 `REMAINDER` 一起使用，对 GnuCOBOL 也不能与 `ROUNDED` 一起使用 |
| 国家字符数据项、`PIC N` | ◐ 只对 IBM，参见[上文](#执行程序)；对 Micro Focus 拒绝并给出理由，参见[那里](national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项)；其他方言拒绝并说出所需的选项或说明没有这种数据项，参见[那里](#其他方言的国家字符和-dbcs-数据项) |
| DBCS 数据项、`PIC G` | ◐ 对 IBM 只限不依赖于其代码页的内容；对 Micro Focus 在指令 `DBCS` 下按源程序的代码页（Shift_JIS 或 EUC-JP）执行，拒绝的内容见[那里](national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项) |
| `PIC U` | ✘ 拒绝并给出其三种形式的页码（IBM：总是 UTF-8，参见[那里](#其他方言的国家字符和-dbcs-数据项)）；Micro Focus 从 6.0（级别 21）起给出其页码拒绝，低于该级别则作为该版本没有的内容拒绝，参见[那里](national-dbcs.md#utf-8-items-of-micro-focus) |
| `PIC X` 和 `PIC U` 的 `DYNAMIC LENGTH` | ✘ 在所有方言中拒绝，并给出页码：这种数据项的长度在运行时变化，从零到它的 `LIMIT`，包含它的组项也是如此（IBM：Enterprise COBOL 6.4 Language Reference，pp. 177、195–196；Micro Focus：Visual COBOL 7.0 到 12.0 的 GUID-281996F7；Hitachi：COBOL2002 言語 拡張仕様編 3021-3-605-60，22.5.1，p. 435；其他：ISO/IEC 1989:2014，13.18.19）。它们没有布局，`check` 报告 `check.layout.length`。cobc 3.2 没有这个子句（任何 `-std` 都是语法错误）。测试：`crates/cobaltite-interp/tests/dynamic_length.rs` |
| Micro Focus 中超出连接节数据项的 `L(1:N)` | ✔ 直到实参所在的 01 级末尾，或该地址处存储的末尾；使用 `SSRANGE"2"` 或 `"3"` 时到数据项末尾（[哪些程序受影响](../../using/directives.md#ssrange)）；Java 只在被调程序与调用方一起翻译时支持 |
| 指针、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED` | ◐ 参见[上文](#指针) |
| Micro Focus 的下标，`BOUND`、`NOBOUND` 和 `BOUNDOPT` | ✔ 按整个表检查，或直到记录或参数的末尾（[哪些程序受影响](../../using/table-bounds.md)）；在 Java 中，使用 `BOUND` 而表是 Java 数组时，以及在函数中与 `ALL` 并用时，尚不支持 |
| 位于组项末尾的 `OCCURS DEPENDING ON` | ✔ 值从 `OCCURS` 的第一个数到第二个数；Micro Focus 对 `1 TO` 还允许 0，GnuCOBOL 允许从 0 起的任何值。其他值使运行结束；从 0 起的较小的值可以接受（`URR060`）（[哪些程序受影响](../../using/occurs-count.md)）。`LINKAGE SECTION` 之外的表，如果其个数是含有该表的组，则在运行之前被拒绝，即使没有语句使用它：`A is not an integer`（HRLHLHPDF40F） |
| 其后还有内容或位于表内的 `OCCURS DEPENDING ON` | ✔ 对 IBM：其后的内容随元素个数移动，元素的长度与其中的内容一致。对 GnuCOBOL 的 `-std=ibm`，只适用于其后还有内容的情况，且记录中不能有 `REDEFINES`，因为此时 cobc 3.2 找不到这些数据项。对使用 `NOODOSLIDE` 的 Micro Focus，记录中表之后还有内容时，含有该表的每个组项都具有所有出现（HRLHLHPDF40F，[哪些程序受影响](../../using/occurs-count.md)），位于另一个可变长表中的可变长表则需要 `ODOSLIDE`。不适用于其他方言：cobc 在 `-std=default` 下拒绝它，在 `-std=mf` 下行为不一致。记录中还有 `SYNCHRONIZED` 二进制数据项时不行，在 `RENAMES` 中、作为文件的键、在报表中或与下标 `ALL` 一起使用时也不行。对 IBM，对这类数据项 `INITIALIZE` 是错误。如果表的个数位于外层表的同一个元素中，并且有语句使用它，则在运行之前被拒绝（Micro Focus 为使用 `ODOSLIDE` 时）：`N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`（Enterprise COBOL 6.4 Language Reference，PDF 第 233 页；HRLHLHPDF40F）。对 IBM 和 RM，任何表的元素都不能作为个数；对 GnuCOBOL，带下标的元素不能作为个数：`N(2) cannot have a number of occurrences, as it is an element of a table`（RM/COBOL 12 Language Reference，消息 0438，PDF 第 527 页）。cobc 3.2 在 `-std=ibm`、`mf` 和 `rm` 下接受位于同一个元素中且不带下标的个数；Cobaltite 尚未支持 |
| `OCCURS UNBOUNDED` | ◐ 适用于 Micro Focus 3.0 及以后（HRLHLHPDF40F）、IBM 5.1 及以后（Enterprise COBOL 6.5 Language Reference，第 208–210 页）和 GnuCOBOL（实测），用 `run`、`compile` 和 `java`（[指南](../../using/occurs-unbounded.md)）：在 `LINKAGE SECTION` 中，作为参数或通过 `SET ADDRESS OF`。存储是实参或该地址的存储，超出它时运行结束。按手册页，不能用于 `BY CONTENT`、`RETURNING` 之后、`ALLOCATE` 和 `JSON PARSE`，也不能作为 `LENGTH`（对 IBM 还有 `BYTE-LENGTH`）以外的函数的参数。尚不支持而拒绝的：位于另一个表中的这种表、对该组项的 `INITIALIZE` 和 `XML PARSE`；在 Java 中还有一个记录中的两个这种表、对这种表的 `SORT`、字符函数中的下标 `ALL`、使用 `SSRANGE"3"` 时长度可能为 0 的部分、方法和 `INVOKE`。对 Micro Focus，表之后还有内容时需要 `ODOSLIDE`；出现次数在其中的组项只有在接受 `URR069` 这一点时才能作为接收项：它应取最大长度，而它没有最大长度（[`types.unbounded-receiver`](../../execution/semantic-rules.md)） |
| `GLOBAL` 数据、文件和说明性过程 | ✔ |
| `EXTERNAL` 数据 | ✔ 对 IBM 和 Micro Focus 不能带 `VALUE`；用更长的记录 `REDEFINES` 它只适用于 Micro Focus |
| `EXTERNAL` 文件 | ✔ 前提是所有程序以同样方式描述它们（[如何共享路径](#同一路径上打开的两个-micro-focus-文件)可以不同），且含有其名称、键和长度的数据项也是 `EXTERNAL` |
| `EXEC SQL`，包括 `PREPARE`、`EXECUTE` 和游标 | ◐ 只在使用 `--input` 时，其中写明了[它给出的结果](../../using/input/sql.md#sql)；也包括 Db2 的从 `FINAL TABLE (INSERT ...)` 的 `SELECT`，内层的宿主变量会送出（SQL Reference SC27-8859-02，第 1055 页） |
| 多行的或非下一行的 `FETCH`，多行的 `INSERT`、`UPDATE`、`DELETE`，作为宿主变量的表 | ◐ [使用 `--input` 时](../../using/input/sql.md#多行以及非下一行) |
| `DESCRIBE`、`PREPARE ... INTO` | ◐ 用于 Db2 的 `SQLDA`，不含 `INPUT` 和标签 |
| 带描述符的 `OPEN`、`FETCH`、`EXECUTE` | ◐ 用于带指针的 Db2 `SQLDA`，`SQLTYPE` 为 448、452、454、456、480、484、492、496、500 和 504，使用 OpenESQL 时 COMP 项还可加 8192，COMP 指示变量可加 4096（[字节顺序](../../using/input/openesql.md#sqlda-order-of-bytes)，点 `USQ142` 和 `USQ143`），448 和 456 的长度从 Server Express 2.0 起为 COMP-5，在那之前和带 8192 时是点 `USQ143`；`FETCH` 的行集和带 `FOR n ROWS` 的 `EXECUTE` 可用宿主变量数组。编译后的程序拒绝 IBM 的 480（十六进制） |
| 存储过程的结果集 | ✘ |
| `EXEC CICS` | ◐ 只在使用 `--input` 时；[常用命令](../../execution/cics.md#命令)。`START` 启动的任务一个接一个地执行；API 参考把顺序留给了 CICS，因此该顺序是 Cobaltite 自己的选择。带描述中远程系统 `SYSID` 的文件和队列命令被传送到该系统的文件和队列；到那里的 `START` 只写出；到那里的 `LINK` 和 `CANCEL` 被拒绝（[功能传送](../../execution/cics.md#function-shipping)）。容器接受 IANA 名字或 CCSID 的代码页以及 `CONVERTST(NOCONVERT)`；CCSID 会改变的数据被拒绝，UTF-16 的 CCSID 1200、1201 和 1202 之间除外（[容器的转换](../../execution/cics.md#conversion-of-containers)）。在 `CHARSET"EBCDIC"` 下只运行字符仅为名字和 CICS 设定的文本的命令，EIB 为 EBCDIC，以及到只有描述说明的程序的 `LINK` 和 `XCTL`，其值转换为 EBCDIC 后放入；其余拒绝（[CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)） |
| `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` | ◐ 只在使用 `--input` 时，其中有 PCB、数据库和消息；[常用调用和命令](../../execution/dli.md#调用和命令) |
| `JSON GENERATE`、`XML GENERATE` | ◐ 对 IBM、Micro Focus 和 GnuCOBOL，参见 [XML 和 JSON](#xml-和-json) |
| `JSON PARSE`、`XML PARSE` | ◐ 对 IBM 和 Micro Focus；cobc 3.2 没有它们 |
| 面向对象 COBOL：类、方法、`INVOKE`、对象引用 | ◐ 对 IBM，限于用 COBOL 编写的类，参见[上文](#ibm-的面向对象-cobol)；对 Micro Focus，限于用 COBOL 编写的类（包括类扩展）以及类库的 Base、Behavior 和 CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、Callback、entryCallback、ExceptionManager、Filename 和 event 的一部分，依据 Server Express 2.0，参见[上文](oo-micro-focus.md#micro-focus-的面向对象-cobol) |
| `RECURSIVE` | ✔ 对 IBM，但不能带指针。对 Micro Focus，有 `LOCAL-STORAGE SECTION` 的程序是递归的，其中的程序也是；带 `RECURSIVE` 而没有该节的程序会被拒绝，因为手册既说它是递归的，又说只有带 `LOCAL-STORAGE SECTION` 的程序才能再次被调用（HRLHLHPDFX02、HRLHLHPDF306） |
