# 编译程序：工作原理

本文是英文版 [`docs/translation/native.md`](../../translation/native.md) 的翻译，以英文版为准；译自提交 `2bf62d21`。

`cobaltite compile` 如何用 LLVM 生成本机程序，面向修改它的人。

相关：[java](java.md) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

`cobaltite compile` 用 LLVM 将 COBOL 程序生成本机程序。支持哪些内容见 [compatibility.md](../dialects/compatibility/README.md#编译程序)，其余的会被拒绝。本文面向修改 `crates/cobaltite-llvm` 和 `crates/cobaltite-native` 的人。

## 用法

    cobaltite compile PROG.cbl SUB.cbl --dialect IBM -o prog
    ./prog < input

程序的行为与 `cobaltite run` 对同样源程序的行为相同：相同的输出、文件、消息和退出码。

- 它接受 `cobaltite run` 用于读取源程序的选项（`--dialect`、`--preprocess`、`-I`、`--project` 等），以及 `--switches`，即程序启动时各开关的初始状态。
- 第一个程序是主程序；相互调用的程序必须一起编译。
- 尚不能编译的内容会被拒绝（报错），并给出语句的位置和 `not supported when compiling: …`，此时不写出任何东西。

### 程序运行时

`cobaltite run` 在程序运行时得到的东西，编译后的程序在执行时得到：

- 其参数是程序名之后的参数（`ACCEPT … FROM ARGUMENT-VALUE` 等）。
- `COBALTITE_DEBUGGING=1` 打开 `USE FOR DEBUGGING`，与 `--debugging` 相同。`0` 或没有该变量时保持关闭；其他任何值会在程序开始前结束程序。
- `COBALTITE_INPUT=case.toml` 给出[输入的描述](../using/input/README.md)，与 `--input` 相同（见下文）。
- `COBALTITE_MCS` 与 `--mcs` 一样给出消息控制系统：一个文件，或带端口的主机。
- `COBALTITE_STARTED_BY` 和 `COBALTITE_STARTED_BY_TERMINAL` 相当于 `--started-by` 和 `--started-by-terminal`。

输入的描述使用解释器同样使用的 `cobaltite-description`。它给出：

- `ACCEPT` 的值；
- 带 `tick` 的日期和时间；
- 开关（代替程序编译时的开关）；
- `debugging`；
- 参数、环境和文件；
- 通信模块的消息（`communication`）；
- 第一个程序被调用时的参数（`parm` 和 `parameters`）；
- 不存在的程序的行为（`calls`）。
- 带 `opentp1` 时，执行 OpenTP1 的单进程部分（见下文）。

与 `--input` 一样，此时不能有参数或 `COBALTITE_DEBUGGING`，并且描述中有但未用到的内容会在结束时报告。

描述中针对特定语句的部分，与 `cobaltite run` 相同：

- 带 `sql` 时，描述中有对 `EXEC SQL` 的回答，与 `cobaltite run` 相同。带 `EXEC SQL` 的程序需要一个描述，否则它在开始前就结束，与 `cobaltite run` 相同。
- 带 `cics` 时，描述中有 CICS 给出的内容，与 `cobaltite run` 相同，用于编译后的程序所具有的命令（见下文）。
- 带 `ims` 时，有 IMS 为 `EXEC DLI` 给出的内容。
- 带 `keys` 时，描述中有在屏幕上键入的内容，屏幕写到标准输出，与没有终端时的 `cobaltite run` 相同。
- 没有 `keys` 时，如果标准输入和输出是终端，屏幕就是该终端，与 `cobaltite run` 相同；两者都没有时，屏幕上的语句会结束运行。

### clang、LLVM 和运行时

- `--clang <file>`：要使用的 clang，否则为 `COBALTITE_CLANG` 指定的，否则为 `PATH` 上的。clang 编译 LLVM IR 并链接程序。
- `--native-lib <file>`：运行时 `libcobaltite_native.a`（Windows 上为 `cobaltite_native.lib`）。默认是 `cobaltite` 可执行文件旁边的那个，也就是 `cargo build -p cobaltite-native` 放置它的位置。
- `--emit-llvm`：只把 LLVM IR 写到 `<program>.ll`，不调用 clang。
- `--optimize <level>`：传给 clang 的优化级别，`0`、`1`、`2`、`3`、`s`、`z` 或 `fast`；不给时为 `-O2`。

LLVM 不链接进 cobaltite，也不必与它一起构建：任何 LLVM 17 或更新版本的 clang 都可以，因为 IR 使用不透明指针。测试使用 Linux 上 LLVM 20.1.8 的官方构建。

程序以 `-O2`（或 `--optimize` 给出的级别）链接，除 Windows 外剥离符号，并链接运行时所需的系统库。它在 Linux 和 Windows 上测试过；[Windows](#windows) 一节说明了在那里已知的情况。

`--native-lib` 也可以是共享库（`libcobaltite_native.so`）：程序动态链接它，运行时按其所在目录的 rpath 找到它。Linux 上的测试用 clang 从 `libcobaltite_native.a` 生成一次共享库（`-shared -Wl,--whole-archive`），并以 `--optimize 0` 把每个程序链接到它：静态链接每个程序需 0.5 s，动态只需 0.1 s；不优化时 clang 编译大程序快三倍。程序的行为不变（tests/native/mod.rs）。

## 如何生成

```
sources ──cobaltite run's front end──▶ cobaltite_ir::Program ──cobaltite-llvm──▶ .ll ──clang──▶ program
                                                                                            ▲
                                                           libcobaltite_native.a ───────────┘
```

`cobaltite-llvm` 从 `cobaltite_ir::lower()` 得到与解释器相同的程序，并以文本形式写出 LLVM IR。生成的代码自身所做的事情：

- **数据。** 每个程序的存储是一个全局数组 `@m<n>`，带有中间表示的初始值。`INITIAL` 程序及其中包含的程序还有一个常量副本 `@first<n>`，在它们返回之后据此重新生成。
- **每次调用自己拥有的东西。** `LOCAL-STORAGE`、程序头中 `RETURNING` 之后的数据项，以及 `RECURSIVE` 程序为其调用的程序所做的 `BY CONTENT` 和 `BY VALUE` 副本，属于 `Program::local`：每次调用时都如初始状态，且每次调用各有一份。对 Micro Focus，`RETURNING` 之后的数据项则是多出的一个形参，即 `CALL` 或 `INVOKE` 的数据项（HRLHLHDPF602，`Program::returning_storage`）；自己的存储只用于由类库调用的方法。每次调用有自己的存储的程序中，`LOCAL-STORAGE` 或 `LINKAGE` 中表的索引属于 `Program::local`（见下文的每次调用的索引）；程序在调用尚未返回时可以再次被调用时，语句在运行期间保存的位置（如 `PERFORM … TIMES` 的次数、节的结果或 `IF` 的条件）也属于它。
  - 在 `cbl_enter` 之后，`cbl_activation` 从 `@first<n>` 将它们设为初始状态：对于调用一个不处于活动状态的程序，放在 `@m<n>` 中；对于在程序返回之前再次调用的 `RECURSIVE` 程序，放在运行时的存储中。
  - 程序的函数向运行时询问其本次调用把它们放在哪里（`cbl_local`、`%local`），这些位置就从那里计算，而不是从 `@m<n>` 计算；`cbl_came_back` 释放该存储。
  - 解释器用 `Frame::local` 和 `area_at` 做同样的事。
  - `PERFORM` 的框架保持 `TIMES` 的次数和执行自身的节的参数，之前用 `cbl_save_frame` 保存，之后用 `cbl_restore_frame` 恢复；`Program::frames` 的每个范围如果在 `Program::local` 中，就从本次调用的存储取，否则从程序的存储取。
- **指针。** 地址不是机器的地址，而是解释器也使用的 `cobaltite_runtime::pointer::Addresses` 中的地址。
  - 程序的记录（`ProgramMeta::records`，来自 `cbl_memories`）、`EXTERNAL` 记录、第一个程序被调用时的参数，或 `ALLOCATE` 给出的存储，在第一次被询问时得到一个地址（`cbl_address_of`），已不存在的存储的地址，只有在没有未用过的地址时才会再次给出。
  - 指针所指位置的记录由 `cbl_based` 找到，它同时给出有多少字节，以便做与参数相同的检查。
  - 已经不存在的存储会失去其地址：`cbl_came_back` 释放的调用自有存储、`CANCEL` 和 `FREE`，以及调用之后的 `BY CONTENT` 副本（`cbl_forget_copy`）。原来在那里的参数得到 `@cbl_gone`，代码在使用参数之前会检查它。为此，当程序有指针时，运行时知道每次调用拥有什么（`cbl_frame_enter`）。
  - 与解释器中一样，带指针的程序在返回之前不会被再次调用。
  - 指向程序的指针具有同一 `Addresses` 中的地址：`cbl_program_address` 在执行 `SET … TO ENTRY` 语句时为它找到程序，就像对数据项中名字的 `CALL` 那样，并像解释器一样用 `cobaltite_runtime::pointer::entry` 决定它是什么的地址（也可以是输入描述中说明的程序）。
  - [MF] `cbl_outermost_address` 用于 `ADDRESS OF PROGRAM`：只查找独立程序，未知名字得到 0，并在程序结束时给出警告。
  - 通过它的 `CALL` 询问 `cbl_called` 那是哪个程序，并像对数据项中的名字那样在各程序上做 switch。
  - 在执行取消的程序的规则这样规定的地方，`CANCEL` 会取走程序的地址（`Addresses::cancelled`）。
- **控制流。** 每个程序是一个 LLVM 函数 `@p<n>`，其基本块就是中间表示的基本块 `b<id>`。
  - `IF`、`EVALUATE`、`GO TO`、`GO TO … DEPENDING ON` 和 `ALTER` 是分支和 switch。
  - `PERFORM` 像解释器那样在运行时中保存其栈（`cbl_perform`、`cbl_return`），使得与另一个 `PERFORM` 重叠的 `PERFORM` 在解释器会结束它的地方结束；跳回是在 `PERFORM` 可能返回到的那些块上的一个 switch。
- **CALL 和 CANCEL。** 对字面量的 `CALL` 在编译时解析，使用与解释器相同的函数（`cobaltite_runtime::programs::find_program`）。
  - 对字母数字数据项中名字的 `CALL` 会询问运行时（`cbl_find_program`），运行时在元数据中有各程序的名字、每个程序的外层程序以及 `COMMON`，代码在各程序上做 switch，转到对找到的程序的调用。
  - 实参是一个指针数组和一个长度数组：程序从那里可以使用多少字节。
  - 实参是否与形参相符（`BY VALUE` 与否），以及 `BY VALUE` 副本的字节是否要按相反顺序排列（`cbl_reverse`），在编译时用解释器的函数（`cobaltite_ir::passed`）确定；`RETURNING` 是否与程序相符（`cobaltite_ir::check_returning`）也是如此；不相符时，代码以解释器的消息结束运行。
  - 有 `RETURNING` 时，程序返回的内容像 `MOVE` 那样传送到其数据项（对 Micro Focus 则不传送，因为两者是同一存储）；否则被调用程序的 RETURN-CODE 成为调用方的 RETURN-CODE：传送其字节；两者描述不同时（`cobaltite_ir::is_same_number`），例如两种方言，则像 `MOVE` 那样传送。
  - 程序是否已返回、是否被调用过、是否要重新开始，都保存在运行时中：
    - `cbl_calls` 会结束运行，如果一个 IBM 程序既在 `NODYNAM` 下以字面量调用、又被动态调用；`cbl_called_again` 在处理完参数之后结束运行，如果一个程序在返回前再次被调用而它不是 `RECURSIVE`，与解释器相同；
    - `cbl_enter` 告知程序是否要重新开始（因为它是 `INITIAL`、在 `INITIAL` 程序中，或已被取消），此时代码把其数据复制为初始状态，并撤销 `ALTER` 所做的改动。在调用尚未返回时再次被调用的程序如果有 `ALTER`，`cbl_enter` 把外层调用的值保存到 `Ctx::altered[id]`（每个程序一个栈，与 `activations` 并列），并把 `GO TO` 设为 -1；`cbl_came_back` 再把它们取走。`cbl_alters` 的表说明这些全局量在哪里，没有 CICS 链接的递归程序也有。
  - 不存在的程序可以是输入描述中说明的程序：`cbl_described` 告知是否如此，此时代码找出 `BY REFERENCE` 的实参，`cbl_described_call` 用解释器也使用的 `cobaltite_description::given` 中的函数设置描述所说的内容。为此，元数据中有调用不存在程序的那些程序及其外层程序的数据项。
  - `CANCEL`（`cbl_cancel`）关闭该程序及其中包含程序的文件，这些程序在下次调用时重新开始；对于只在 `NODYNAM` 下以字面量调用过的 IBM 程序，它什么也不做。
- **位置。** 数据项是其程序的数组中的一个偏移。
  - 下标经过 `cbl_occurrence` 检查，引用修饰经过 `cbl_part`。
  - 在 `OCCURS DEPENDING ON` 移动位置或改变长度的地方，代码像解释器的 `within` 那样逐个计数地计算被省去的部分，`cbl_occurrences` 检查每个计数。
  - 程序被调用时没有给出的参数，或过短的参数，会以解释器的消息结束运行。
  - 外层程序的参数（其 `LINKAGE SECTION` 中的 `GLOBAL` 数据项）位于该程序最后一个尚未返回的调用中，与解释器的 `parameter` 找到它的方式相同：代码向运行时询问它（`cbl_frame`），当有程序包含在其他程序中时，运行时知道每次调用拥有什么（`cbl_frame_enter`）。指名这种数据项的输入描述以同样的方式找到它。
- **代码中的数。** 算术经过运行时（`cbl_n_item`、`cbl_n_binary`、`cbl_store` 等），使用解释器计算时所用的数。在编译时就能确定结果相同的地方，代码自己完成计算，使用 128 位整数（`cobaltite-llvm` 的 `emit/inline.rs`）。
  - 代码中完成的有：当所有数据项都是二进制数（`BINARY`、`COMP`、`COMP-4`、`COMP-5`、`COMP-X`）、区位十进制数（`DISPLAY`）或压缩十进制数（`COMP-3`），且运算符是 `+`、`-` 和 `*` 时，带或不带 `ROUNDED` 和 `ON SIZE ERROR` 的 `COMPUTE`、`ADD`、`SUBTRACT` 和 `MULTIPLY`，数的比较，以及下标。
  - 除法只有在除数是不为零的常量、且规则把商的小数位限制在其形式之内时才进入代码，这是 IBM 的做法：GnuCOBOL 和 Micro Focus 以 38 位和 40 位小数计算商，128 位放不下。
  - 每个表达式都有其值的界限，来自其数据项的字节（按运行时读取它们的方式）；只有当任何值都不会超过 38 位数字，也不会超过规则以有限位数的十进制数计算时那种形式的位数时，才这样做，从而除了存储数据项之处以外，没有任何东西会失败或被截断。
  - 和的小数位取小数位较多的那个操作数的，积取两者之和，商取其形式的；数据项的小数位比值少时多余的被截掉，比值多时补零。
  - `ROUNDED` 在截掉最后一位小数之前，把这一位的一半向远离零的方向移动，与 `Number::put` 的舍入相同。
  - `ON SIZE ERROR` 在存储之前，先按与下面相同的数字位数或字节判断数据项是否装得下这个值，整字节的带符号数据项在零两侧的范围并不相同。装得下的值在代码里存储；装不下的值作为字面量交回运行时（`cbl_n_literal`），再由 `cbl_store` 走尺寸错误一贯走的那条路，因此代码里不会有第二份运行时的规则。
  - 存储按 `cobaltite_runtime::Number::put` 的方式进行：无符号时取绝对值，`TRUNC(STD)` 等之下的 `BINARY` 取 `PICTURE` 的位数，否则取字节能容纳的部分。
  - 区位十进制和压缩十进制数据项的读写按 `Number::get` 和 `Number::put` 的方式进行，符号在第一位或最后一位数字中、在单独的一个字符中，或在最后半个字节中；不是数字的字节以 `cbl_n_item` 结束运行的方式结束运行（`cbl_not_a_number`）。
  - 下标只有在没有小数位时才进入代码。不在其表范围内的下标以 `cbl_occurrence` 的消息结束运行（`cbl_bad_occurrence`）。运行时计算的表达式中的下标留给运行时，因为出错之后它不再检查这些下标。
  - 完全不这样做的情况：
    - 在程序跟踪未定义字节的地方，因为运行时在存储内容时会遗忘这些字节；
    - 带 `USE FOR DEBUGGING` 时；
    - 编译时设置了 `COBALTITE_NO_INLINE`（测试使用它）时。
- **顺序。** 解释器在执行到语句时才确定每个位置，这在下标依赖于该语句之前所存内容的情况下很重要，例如 GnuCOBOL 的 `UNSTRING … INTO I A(I)`。如果方言在开始时只计算一次（`run.string-subscripts`），其值在语句之前保存到程序自己的一个数据项中。因此，其操作数是在执行过程中逐个确定的语句（`STRING`、`UNSTRING`、`INSPECT` 和内部函数）由多次调用构成：一次开始，每个操作数在代码找到它之后立即一次，以及一次结束。
- **独立段。** 在规则要求重新初始化的地方，从一个段进入独立段的路径会经过一个块，这个块重置 `ALTER` 在那里所做的改动，与解释器的 `renew_segment` 相同；从 `PERFORM` 返回则不会。
- **说明性过程（declaratives）。** 在文件语句之后，`cbl_declared` 告知状态要求哪个说明性过程，由 `connection::done` 决定；它像段落一样被执行，从它返回到失败语句之后的语句。
  - 文件所在程序的外层程序中的说明性过程（`USE GLOBAL`）在另一个函数中：拥有这种说明性过程的程序的函数把说明性过程的编号作为最后一个参数（调用时为 -1），转到该说明性过程，并在其结束时、`cbl_return` 给出 `DECLARED` 时返回。
  - 它得到该程序被调用时的参数，运行时从调用中保存了这些参数（`cbl_frame_enter`、`cbl_frame`），就像解释器中该程序的帧所保存的那样。
  - 说明性过程在执行到结束之前是否再次被需要，是在所有尚未返回的调用上确定的（`cbl_performing`），因为每个调用都在运行时中保存其 `PERFORM` 语句。
- **USE FOR DEBUGGING。** 调试用的节由 `cbl_debug` 执行，它保存关于上一条语句的条件，直到节返回；是否执行调试节的条件（`cbl_debugs`）是开关，以及程序中当前没有正在执行的调试节。
- **EXTERNAL 数据和文件。**
  - 各程序的哪些 EXTERNAL 记录是同一个，在编译时用解释器的函数（`cobaltite_ir::externals`）确定；每个都是一个全局量 `@x<n>`，大小取最大的。
  - 同名的 EXTERNAL 文件是运行时的同一个文件。
  - 大小和描述是否一致取决于哪个程序先被调用，所以运行时在程序第一次被调用时检查，使用编译器对每两个描述所得出的结果，与解释器相同。
- **EXEC SQL。** 运行时用解释器也使用的 `cobaltite_description::sql` 执行语句（`cbl_sql`）：语句及其各部分是 `cobaltite_runtime::sql`，对宿主变量的位置是泛型的，共享的代码通过其 `Memory` trait 访问存储。
  - 元数据中有每条语句及其游标和所在程序的 SQLCA，其中的位置是该语句的一个位置表中的索引，表中带有每个位置的名字和描述。
  - 由于解释器只在语句使用某个位置时才确定它，而这可能是在语句向存储中放入内容之后，例如 `FETCH` 在表之后的宿主变量之前设置的 `OCCURS DEPENDING ON` 的计数，代码随语句给出它自己的一个函数 `@sql<n>`，运行时在使用某个位置时调用它。该函数像程序中其他任何语句那样，用程序本次调用所拥有的内容找到该位置，因而支持下标、引用修饰、`OCCURS DEPENDING ON`、指针以及该程序及其外层程序的参数，并像解释器那样结束运行，例如对程序被调用时没有给出的参数。
  - 对于表中的宿主变量，运行时给出出现的编号，它就是最内层的下标；对于十六进制浮点数的宿主变量，该函数按程序的算术计算它的方式给出其值，与解释器相同。
  - `SQLDA` 指向的位置按解释器的方式、用 `cobaltite_runtime::pointer` 的地址找到，十六进制浮点数的值则用元数据为该算术指定的数求得。
  - `WHENEVER` 询问上一条语句是如何结束的（`cbl_sql_ended`）。
- **OpenTP1。** OpenTP1 程序的 `CALL`（`cbl_opentp1_call`）使用解释器也使用的 `cobaltite_description::opentp1::execute`，以及 `Around`、`Session` 和 `Files`。描述必须是单进程的（`OpenTp1::is_single_process`：没有 `requests`、RPC 或 XATMI 的服务程序、MCF 或 DAM/TAM 文件）；范围外的描述在程序开始前结束，消息为 `not supported: [opentp1] in the description of a compiled program`（`OPENTP1_NOT_YET`），在 `texts_in_ebcdic` 之前。编译器把被拒绝程序的字面量 `CALL` 存入 `Meta::opentp1_refused`（`Meta::VERSION` 56）；开始时依次为：mq 拒绝；单进程描述时，opentp1 拒绝（EBCDIC，然后是字面量）和 `Files::new`（S1 没有文件）；打开 mq 客户端；然后仅对超出单进程范围的描述检查 D2 拒绝（在 `texts_in_ebcdic` 之前）。单进程描述不会被 D2 拒绝，也不读取任何文件。钩子在 `emit/opentp1.rs` 和 `native/opentp1.rs`；参数使用 `native/args.rs` 中共享的 `Argument` 和 `Args`。运行结束时在 `cbl_stop` 中调用 `opentp1_ends`。
- **EXEC CICS。** 运行时用解释器也使用的 `cobaltite_description::cics::exec` 执行命令（`cbl_cics`）：命令是 `cobaltite_runtime::cics::Command`，对其选项所具有的内容是泛型的，共享的代码通过其 `Executes` trait 访问存储、EIB 和描述。
  - 与 `EXEC SQL` 一样，元数据中有每条命令，其选项是位置表中的索引，代码随命令给出它自己的一个函数 `@cics<n>`，在运行时使用某个位置时找到它：它在哪里、其记录从那里延续多远（例如长度为 `EIBCALEN` 的 `COMMAREA`）、程序为它计算的数，或它的地址。
  - 作为字面量或表意常量的名字在编译程序时就已知，`SEND MAP FROM` 的记录的字段也是如此。
  - EIB 是 EXTERNAL 记录 `DFHEIBLK`，第一个程序作为事务的程序启动，带有 `cics.commarea` 的 COMMAREA。被 `CALL` 调用的用于 CICS 的程序首先得到 EIB 和 DFHCOMMAREA（`cbl_cics_called`）。
  - `HANDLE CONDITION`、`HANDLE AID` 和 `HANDLE ABEND` 转到标号：运行时在命令之后给出的可以是某个标号的块的编号，代码就转到那里；没有被任何东西处理的异常终止以其消息结束运行。
- **LINK、XCTL 和 RETURN。** 运行时像解释器一样保存链接级别。
  - 对于 `LINK`，它开始一个级别并给出程序的编号，命令之后的代码调用该程序，带着运行时为它准备的内容（`cbl_cics_arguments`），作为其运行单元的主程序：`EXIT PROGRAM` 在那里继续。
  - `XCTL` 和 `RETURN` 不做跳转：运行时记下程序要离开到哪一层（`cobaltite_native::cics` 中的 `unwinding`），当命令或调用给出这一点时，每个函数都离开（在 `CALL` 之后以及外层程序的说明性过程之后的 `cbl_unwinding`），并做它以其他方式离开时所做的事：结束其 `PERFORM` 和帧。
  - `LINK` 之后的代码向运行时询问接下来怎么办（`cbl_cics_linked`）：在它之后继续、离开，或者 `XCTL` 在该级别中启动的程序，代码再依次调用这个程序；`main` 在链接级别 0 做同样的事（`cbl_cics_main`）。
  - 链接级别 0 的 `RETURN` 以那里的程序的 `RETURN-CODE` 结束运行（元数据中有其位置），除非在这个任务之后还有 `START` 启动的任务（见下文）。
  - 如果异常终止的 `HANDLE ABEND` 标号位于以 `LINK` 启动当前程序的某个程序中，各程序以同样的方式离开，直到那个程序，它在 `LINK` 之后转到该标号的块。
  - 在解释器中，每个级别的程序和 EXTERNAL 记录都在新的存储中。编译后的程序只有一份内存 `@m`，所以一个级别如果使用了它之前某个级别所用的程序（`Ctx::load`），就会保存那个程序所拥有的内容，而程序从 `@first` 如初始状态那样开始；级别结束时再放回去。这包括它的字节、`ALTER` 让其 `GO TO` 转到的地方（全局量 `@alt`，`main` 用 `cbl_alters` 告诉运行时）、它的文件，以及运行时对其调用所知道的内容（`crate::levels`）。
  - EXTERNAL 记录以零开始，与解释器相同。只有已经结束的级别使用过的程序在下一次重新开始，其文件在运行结束时关闭，因为解释器中的文件在那之前一直打开。
  - 有两种情况不能这样做，会以 "not supported" 结束运行：
    - 程序的存储中有某个链接级别的 COMMAREA，而之前的级别必须看到其原样；
    - 或者给出过它的地址，那个地址那时会是另一份存储的地址。
- **START。** `START` 启动的任务在第一个任务之后一个接一个地执行，按解释器的顺序（`cobaltite_description::cics::exec::Tasks`）。
  - 当一个任务结束而之后还有任务时（其链接级别 0 的程序返回、在那里执行 `RETURN`，或在任何程序中执行 `STOP RUN`；程序有 `START` 时用 `cbl_stop_task` 代替 `cbl_stop`），各程序像某个级别中的 `RETURN` 那样离开，直到 `main`，`cbl_cics_main` 启动下一个任务并给出其程序，`main` 在链接级别 0 调用它。
  - 之前任务的程序和 EXTERNAL 记录所拥有的内容就不复存在，与级别结束时相同，`GETMAIN` 和 `ALLOCATE` 的存储也是如此：它们如初始状态那样开始。
  - 最后一个任务以其程序的 `RETURN-CODE` 结束运行。
- **EXEC DLI。** 运行时用解释器也使用的 `cobaltite_description::dli::exec`，通过其 `Executes` trait 执行命令（`cbl_dli`）。命令是 `cobaltite_runtime::dli::Command`，其位置像 `EXEC CICS` 的那样，由代码中的函数 `@dli<n>` 找到。
  - PCB 的掩码是运行时的存储：批处理程序按 PSB 中的顺序把它们作为参数得到。
  - 运行正常结束时（`cbl_stop`），程序所做的被提交，消息被发出；CICS 的同步点也会提交或回滚，`EXEC DLI TERM` 也是如此。
  - `CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'` 是对不存在程序的调用：在 `cbl_described` 之前，代码像解释器那样询问 `cbl_is_dli` 它是否是 DL/I 的调用，如果是，`cbl_dli_call` 带着其所有实参的位置和名字执行它。如果第一个实参是二进制数，它就是其余实参的计数。调用自己检查它用到的字节，与运行时库的例程相同。
- **屏幕。** 屏幕上的 `DISPLAY` 和 `ACCEPT`、`SCREEN SECTION` 以及 Micro Focus 的 `CALL X"AF"` 由运行时（`cbl_screen`）用解释器也使用的 `cobaltite_description::screens`，通过其 `Executes` trait 执行，Micro Focus 的规则和 GnuCOBOL 的规则都是如此。
  - 语句是 `cobaltite_runtime::screen::program`，与解释器中的相同，带有位置的编号，这些位置像 `EXEC CICS` 的那样由代码中的函数 `@scr<n>` 找到。
  - 屏幕被使用期间，用于控制台的 `DISPLAY`、`ACCEPT` 和带字面量的 `STOP` 转到屏幕上，与解释器相同，因此 `cbl_display_end` 和 `cbl_pause` 接受程序。
  - 终端是 `cobaltite run` 也使用的 `cobaltite_console::Console`；运行结束时，在运行于结束时输出的内容之前，它恢复原状。
- **XML 和 JSON。** `JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 由运行时（`cbl_markup`）用解释器也使用的 `cobaltite_description::markup`，通过其 `Executes` trait 执行。
  - 语句是 `cobaltite_runtime::markup`，与解释器中的相同，其位置像 `EXEC CICS` 的那样由代码中的函数 `@mk<n>` 找到，该函数还得到出现的编号：组项中的数据项由其外层各表的出现编号找到，这些编号由运行时给出，其位置的前几个下标就是这些编号（`cbl_given_occurrence` 把每个编号作为下标检查）。组项的其他下标运行时也从代码得到。
  - 对于 `XML PARSE`，`cbl_xml_start` 开始文档，在查找下一个事件的块的末尾，`cbl_xml_event` 告知是否还有事件：有则代码执行处理过程，它像 `PERFORM` 那样返回到该块；否则语句结束。
  - 运行时像解释器那样，按调用的深度和该调用的 `PERFORM` 栈保存文档。
- **对象。** Micro Focus 的原生 OO COBOL 按 `cobaltite run` 的方式执行。尚未编译：IBM 的面向对象 COBOL。
  - 运行时持有各对象、每个类的类对象，以及每个尚未返回的方法的对象（`objects.rs`，与解释器的 `objects.rs` 相同）；对象引用中是其对象的编号，因此 "hash" 给出的值与 `cobaltite run` 相同。
  - `OBJECT` 或 `CLASS-OBJECT` 段落的数据是当前对象的数据，由 `cbl_object_data` 给出；这类段落的 `@m<n>` 保持初始状态，每个对象复制一份；以 `WITH DATA` 继承的类与其父类共用一份。
  - `INVOKE` 询问 `cbl_invoke`，它按解释器的顺序根据名字找到方法，执行类库中 Base 和 Behavior 所做的事，并告诉代码调用哪个方法：代码像调用程序那样以 `CALL` 的参数调用它，在可能具有该名字的方法上做 switch。类收到第一个消息之前，`cbl_invoke` 让代码先调用该类的程序，即它的 `PROCEDURE DIVISION`，然后再次执行 `INVOKE`。
  - 方法以 `cbl_self` 开始，它把对象放入 `SELF`、把其类对象放入 `SELFCLASS`，并以 `cbl_method_back` 结束。`ProgramMeta::unit` 告诉运行时有哪些类和方法。
  - 类库的其他类和 NilObject 所做的事由 `cobaltite-runtime` 中的类库（`objects.rs`）完成，解释器也用它：`cbl_invoke` 把参数连同表示每个数据项是什么的 `SHAPE_*` 位、以及 `RETURNING` 后的数据项交给它，使它像 `run` 那样检查它们。
  - Callback、entryCallback 和 ExceptionManager 在 `objects/callbacks.rs` 中，与解释器相同：对 Callback 或 entryCallback 的 `invoke`，以及 Base 的 "raiseException"（其异常处理程序是一个 Callback），`cbl_invoke` 给出 `LEFT_CALL` 乘以程序数再加上要调用的方法或程序，其参数是 `cbl_left_arguments` 给出的地址（存储的在前），代码像调用程序那样调用它，并使用 `INVOKE` 的 `RETURNING` 后的数据项；方法名可能是这些之一的 `INVOKE` 也有这些分支。每个参数告诉运行时它的传递方式，因此 BY CONTENT 和 BY VALUE 在解释器拒绝之处同样被拒绝；SUPER 给出 `SELF`，异常处理程序得到它。
  - SortedCollection 在 `objects/sorted.rs` 中：要询问它的排序方法或元素的 "lessThanOrEqual"，`cbl_invoke` 给出 `SORT_CALL` 乘以程序数再加上该方法，代码以两个对象引用调用它，把它返回的值作为数交给 `cbl_sort_answer`，然后再次执行 `INVOKE`，排序从那里继续，与解释器相同。
  - 对不存在的程序的 `CALL` 先询问 `cbl_extension` 它是否是类扩展，如果是就注册其方法。
- **报表编写器。** 它与解释器中一样被降低为普通语句和 `PRINT`，由 `cbl_print` 和 `cbl_print_page` 打印。
- **结束。** `main` 调用 `cbl_start`，告诉运行时每个程序和每个 EXTERNAL 记录的存储在哪里（`cbl_memories`），以描述给出的参数调用第一个程序（`cbl_parameters`，该程序的数据项在元数据中），然后以其 RETURN-CODE 调用 `cbl_stop`。

其他一切都是对运行时的调用：数字、`MOVE`、比较、`DISPLAY`、`ACCEPT` 和文件。凡是可能与解释器行为不同的，都不内联完成。

## 运行时

`cobaltite-native` 是一个静态库，导出 `extern "C"` 函数 `cbl_*`。它们通过调用相同的 Rust 函数来做解释器所做的事：

- `cobaltite-runtime` 的函数（`statements.rs`、`strings.rs` 和 `calls.rs` 中有为此从解释器中移出的函数）；
- 以及 `cobaltite-ir` 中依赖于规则的决定（`arithmetic.rs`：用哪种数来计算）。

因此，改变语句的行为只需改一处。

运行时需要知道而程序不知道的内容在**元数据**中：

- 数据项的描述（`Kind`）；
- 每个程序的规则和排序序列；
- 常量、文本、位置和文件；
- 开关的初始状态；
- 每次内部函数调用是什么。

`cobaltite-llvm` 用 postcard 把它写进一个全局数组，`cbl_start` 读取它；代码按索引引用其各部分。格式是 `cobaltite_native::Meta`，带有一个由运行时检查的版本，因为程序及其运行时必须属于同一版本的 cobaltite。

### ABI

- 除与 `PERFORM` 有关的函数外，所有函数都接受 `cbl_start` 返回的上下文 `ctx`。
- 布尔值是 `i1 zeroext`；`u32` 是 `i32`，`u64` 是 `i64`。
- 数字是句柄 `i32`，指向上下文的一个 arena，`cbl_at` 在每条语句时清空它。数的种类 `ty` 为：0 表示 40 位数字，1 表示精确，2 表示浮点，3 表示十进制，由 `cobaltite_ir::arithmetic::Numbers` 对每次计算决定。
- 源是一个标记、一个索引、一个指针和一个长度：
  - 数据项（标记 0，其 `Kind` 的索引）；
  - 常量（1，元数据中的索引）；
  - 或本语句中函数给出的结果（2，`cbl_at` 也会遗忘它）。

| 函数 | 作用 |
| --- | --- |
| `cbl_start(meta, len) -> ctx` | 读取元数据，打开标准输入和输出。 |
| `cbl_at(ctx, position)` | 当前正在执行的语句，用于消息。 |
| `cbl_fail(ctx, text)` | 以消息结束运行：[Micro Focus 的运行时错误](../using/status.md#a-run-time-error-ends-with-255)退出码为 255，在 Windows 上为 32，其他为 3。 |
| `cbl_run_time_error(ctx, text)` | 同上，用于文本由编译器生成的运行时错误。 |
| `cbl_stop(ctx, kind, ptr, len)` | 关闭文件，并以 `ptr` 处的 RETURN-CODE 结束。 |
| `cbl_n_literal`、`cbl_n_item`、`cbl_n_binary`、`cbl_n_negate`、`cbl_n_decimal`、`cbl_not_a_number` | 数字。 |
| `cbl_arithmetic`、`cbl_computed`、`cbl_store`、`cbl_compute_start`、`cbl_compute_end` | 算术语句，带 `ON SIZE ERROR`。 |
| `cbl_limited_division`、`cbl_whole_quotient`、`cbl_remainder`、`cbl_puts_remainder` | `DIVIDE … REMAINDER`。 |
| `cbl_area_kept` | 上一条 `WRITE` 是否没有改变记录区；如果没有，Micro Focus 的 `FDCLEAR` 就不清空它。 |
| `cbl_outcome`、`cbl_succeed` | 上一条语句是否失败，用于 `ON SIZE ERROR`、`AT END` 等。 |
| `cbl_occurrence`、`cbl_bad_occurrence`、`cbl_occurrences`、`cbl_part`、`cbl_beyond_parameter`、`cbl_missing_parameter` | 位置。 |
| `cbl_order`、`cbl_order_floating`、`cbl_compare`、`cbl_class`、`cbl_characters`、`cbl_switch`、`cbl_target` | 条件，以及 `GO TO … DEPENDING ON`。`cbl_compare` 接受程序，以使用其排序序列。 |
| `cbl_set_switch` | 开关的 `SET`。 |
| `cbl_fill` | 对长度会变化的数据项的 `INITIALIZE`。 |
| `cbl_move_from`、`cbl_move_to` | 数据项或常量的 `MOVE`，到一个或多个数据项。 |
| `cbl_display_item`、`cbl_display_constant`、`cbl_display_end` | `DISPLAY`。`cbl_display_end` 接受程序，因为屏幕被使用期间控制台在屏幕上。 |
| `cbl_accept`、`cbl_accept_clock` | 一行或 80 字符记录的 `ACCEPT`；日期、星期或时间的 `ACCEPT`。 |
| `cbl_string_start`、`cbl_string_item`、`cbl_string_pointer` | `STRING`。 |
| `cbl_unstring_start`、`cbl_unstring_delimiter`、`cbl_unstring_more`、`cbl_unstring_field`、`cbl_unstring_end`、`cbl_unstring_count` | `UNSTRING`。 |
| `cbl_inspect_start`、`cbl_inspect_start_text`、`cbl_inspect_operand`、`cbl_inspect_phrase`、`cbl_inspect_search`、`cbl_inspect_tallied`、`cbl_inspect_put` | `INSPECT`。 |
| `cbl_call_begin`、`cbl_call_number`、`cbl_call_text`、`cbl_call_currency`、`cbl_call_integer`、`cbl_call_seconds` | 内部函数的实参，按 `cobaltite_ir::NumberCall::steps` 等的顺序。 |
| `cbl_every_begin`、`cbl_every_table`、`cbl_every_texts`、`cbl_every_numbers` | 下标 `ALL` 所代表的实参。 |
| `cbl_number_function`、`cbl_n_from`、`cbl_text_function`、`cbl_as_stored`、`cbl_result_part`、`cbl_display_result` | 内部函数，以及对其结果的处理。 |
| `cbl_shown_begin`、`cbl_shown_again`、`cbl_call_shown`、`cbl_every_shown`、`cbl_shown_argument` | 对 `MAX`、`ORD-MAX`、`MEDIAN`、`ABS` 等所代表的实参做 `DISPLAY`，用于 GnuCOBOL：先是选出它的那个数，然后是 `DISPLAY` 对每个实参显示的内容，随机数恢复为之前的状态，因为解释器会计算两次。 |
| `cbl_open`、`cbl_page`、`cbl_open_page`、`cbl_close` | 打开和关闭文件。文件有 LINAGE 子句时 `cbl_open` 返回 true，此时程序求出其值并交给 `cbl_page`，然后由 `cbl_open_page` 结束 `OPEN`。 |
| `cbl_read`、`cbl_write_begin`、`cbl_write`、`cbl_rewrite`、`cbl_delete`、`cbl_start_key`、`cbl_unnamed_key`、`cbl_unlock` | 顺序文件、行顺序文件、相对文件和索引文件上的记录语句。对带 `NOKEYCHECK` 的文件，不带 `KEY` 的 `READ` 或 `START` 之前调用 `cbl_unnamed_key`。`cbl_write_begin` 接受换行（advancing），有 LINAGE 时其后跟 `cbl_page`，因为解释器在记录之前求出它们。 |
| `cbl_sort_begin`、`cbl_sort_using`、`cbl_sort_records`、`cbl_sort_giving`、`cbl_sort_end`、`cbl_release`、`cbl_return_record`、`cbl_stop_sort`、`cbl_sort_table` | `SORT` 和 `MERGE`，使用解释器也使用的 `cobaltite_runtime::sorting`。键在元数据中；SORT-RETURN 作为数据项给出，程序没有它时为空指针。如果程序在 SORT-RETURN 中放了 16，`cbl_stop_sort` 给出 `SORT` 之后的块，并离开为它执行的内容。 |
| `cbl_some_undefined`、`cbl_used`、`cbl_used_behind`、`cbl_answered`、`cbl_used_by_answer`、`cbl_defines`、`cbl_writing`、`cbl_read_marks`、`cbl_read_refused`、`cbl_carry_take`、`cbl_carry_put` | `READ` 留下的未定义字节，按 `cobaltite_ir::undefined` 的规则，仅用于带有可能产生这种字节的文件的程序：检查被使用的位置（只在存在未定义字节时才查找这些位置）、`INITIALIZE`、随后的 `WRITE` 或 `REWRITE` 的记录，`READ` 之后的标记（外层程序的 `GLOBAL` 文件或 `EXTERNAL` 文件读到较短记录时则结束运行，因为它们不被跟踪），以及字符的 `MOVE` 从发送项带到每个接收项的标记。没有语句会去掉所有标记：标记在存入值之处和存储不再存在之处去掉，在 `CALL`、`INVOKE` 或 `EXEC CICS LINK` 处去掉其 `BY REFERENCE` 参数（`LINK` 的 `COMMAREA`）的标记，`RETURNING` 数据项的标记则在它得到值之处遗忘；参数所在记录中参数之后的内容，在知道调用什么之后才检查：对形式参数更长的程序用 `cbl_used_behind`，对 `[[calls]]` 则检查到记录末尾（`cbl_used_by_answer`）；DL/I 和 MQ 自己要求它们用到的字节有值（`cbl_dli_call`、`cbl_mq_call`）；在其他 `EXEC CICS` 命令和 `EXEC DLI` 处先检查数据项中的名称和数值；它们和 `EXEC SQL` 都不预先遗忘标记，运行时在 CICS、DL/I 和 SQL 放入字节之处清除这些字节的标记，并在它们从存储取出字节之处恰好检查取出的字节。向存储中放入内容的函数自己清除那里的标记。 |
| `cbl_declared`、`cbl_perform_declarative`、`cbl_performing` | 说明性过程：上一条语句要求哪一个，以及对它的 `PERFORM`，即返回到失败语句之后的语句。`cbl_performing` 查看所有尚未返回的调用。 |
| `cbl_declaring`、`cbl_frame_enter`、`cbl_frame_leave`、`cbl_frame` | 由拥有说明性过程的程序中所包含的程序执行的说明性过程：为此对那个程序的函数的调用，以及那个程序被调用时的参数。 |
| `cbl_performs`、`cbl_performs_end`、`cbl_perform`、`cbl_return` | 程序一次调用的 `PERFORM` 栈，运行时知道它属于哪个程序。在调用所针对的说明性过程结束时，`cbl_return` 给出 `DECLARED`。 |
| `cbl_save_frame`、`cbl_restore_frame` | `PERFORM` 的框架，保持 `TIMES` 的次数和自行执行的节的参数：之前保存 `Program::frames` 的范围，之后恢复；在 `Program::local` 中的范围从本次调用的存储取，否则从程序的存储取。 |
| `cbl_debug`、`cbl_debugs` | `USE FOR DEBUGGING`：对调试节的 `PERFORM`，它保存关于上一条语句的条件，以及是否执行调试节。 |
| `cbl_outside_operand`、`cbl_outside`、`cbl_choose_argument` | 参数、命令行和环境，使用解释器也使用的 `cobaltite_runtime::outside`。 |
| `cbl_print`、`cbl_print_page` | 报表的行和页。 |
| `cbl_invoke`、`cbl_self`、`cbl_method_back`、`cbl_object_data`、`cbl_set_object`、`cbl_set_class`、`cbl_same` | [MF] `INVOKE`、方法的开始与结束、当前对象的数据、对象引用的 `SET`，以及两个对象引用是否指向同一对象。 |
| `cbl_pause` | 带字面量的 `STOP`，在对字面量 `DISPLAY` 之后；只有存在操作员时才等待一行，与解释器相同，屏幕被使用期间在屏幕上等待。 |
| `cbl_screen`、`cbl_accept_escape_key` | 屏幕上的 `DISPLAY` 和 `ACCEPT` 以及 `CALL X"AF"`：元数据中的第 `n` 条语句，带有找出其位置的函数，与 `cbl_cics` 相同。以及 GnuCOBOL 的 `ACCEPT … FROM ESCAPE KEY`。 |
| `cbl_markup`、`cbl_xml_start`、`cbl_xml_event`、`cbl_given_occurrence` | `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` 和 `XML PARSE`：元数据中的第 `n` 条语句，带有找出其位置的函数，与 `cbl_cics` 相同，该函数还得到出现的编号（`cobaltite_native::markup::MarkupLocate`）；`cbl_xml_event` 给出是否为另一个事件执行处理过程。 |
| `cbl_receive`、`cbl_message_count`、`cbl_send_advances`、`cbl_send_lines`、`cbl_send`、`cbl_purge`、`cbl_switch_paths` | 通信模块，使用解释器也使用的 `cobaltite_mcs::cd`。程序给出 CD 的区域；其名字和方向在元数据中。`ADVANCING` 的行数只在有意义时才求值，对末尾的数据项由 `cbl_send_advances` 告知。 |
| `cbl_is_new`、`cbl_initial_cd` | 带 `INITIAL` 的 CD 在其程序重新生成时的区域；在运行开始的那个程序中，它说明运行是为什么而启动的。 |
| `cbl_find_program`、`cbl_no_program`、`cbl_calls`、`cbl_called_again`、`cbl_enter`、`cbl_came_back`、`cbl_leave`、`cbl_cancel` | `CALL` 和 `CANCEL`，使用解释器也使用的 `cobaltite_runtime::programs`。`cbl_came_back` 在取走程序返回的内容之后，`cbl_leave` 在把它放到目标位置之后。 |
| `cbl_with_1024` | 在 Micro Focus 的调用约定 1024 下，`CALL` 数据项中的名称而没有程序叫这个名称时：如果它是运行时系统的例程（`UCA021`）就结束运行，与解释器一样由 `cobaltite_description::services` 判断。 |
| `cbl_returning_from` | 运行时系统的例程的 `CALL` 在 `RETURNING` 之后有数据项时，在例程做任何事之前结束运行（`UCA040`），与解释器一样由 `cobaltite_description::services` 判断。在接受它的级别下程序继续运行，运行结束时给出警告。 |
| `cbl_activation`、`cbl_local` | 程序每次调用自己拥有的东西：为一次调用将其设为初始状态，以及最后一个尚未返回的调用把它放在哪里。 |
| `cbl_reverse` | 按相反顺序排列 `BY VALUE` 副本的字节。 |
| `cbl_get_address`、`cbl_outermost_address`、`cbl_put_address`、`cbl_address_of`、`cbl_based`、`cbl_based_address`、`cbl_moved_address`、`cbl_allocate`、`cbl_free`、`cbl_forget_copy`、`cbl_beyond_address`、`cbl_storage_gone`、`cbl_program_address`、`cbl_called` | 指针，见上文。 |
| `cbl_caller`、`cbl_caller_back` | 在 `CALL` 和外层程序的 `GLOBAL` 说明性过程前后：调用方的栈，与解释器的相同，用于 `MODULE-CALLER-ID`。 |
| `cbl_described`、`cbl_described_call` | 对不存在、但输入描述中有说明的程序的 `CALL`。`cbl_described` 接受 `CALL` 如何接收返回内容（`RETURNS_NONE` 等），`cbl_described_call` 接受 `RETURNING` 的数据项，没有时为空指针。 |
| `cbl_opentp1_call_kind`、`cbl_opentp1_refused_call`、`cbl_opentp1_call` | OpenTP1 程序的 `CALL`：是否是其中之一（`0` 不是，`1` 执行，`2` 在调用处拒绝），在 CALL 的位置给出被拒绝程序的消息，以及带参数数组的调用（`cobaltite_native::opentp1`，共享的 `Arguments` 在 `native/args.rs` 中），与 `cbl_mq_call` 相同。 |
| `cbl_sql`、`cbl_sql_ended` | `EXEC SQL`：元数据中的第 `n` 条语句，带有找出其位置的函数（`cobaltite_native::sql::SqlLocate`）以及该函数从调用中得到的内容；以及用于 `WHENEVER` 的、上一条语句是否以 `NOT FOUND`（0）、`SQLERROR`（1）或 `SQLWARNING`（2）结束。 |
| `cbl_cics`、`cbl_cics_called` | `EXEC CICS`：元数据中的第 `n` 条命令，带有找出其位置的函数（`cobaltite_native::cics::CicsLocate`）以及该函数从调用中得到的内容；它给出程序是继续（`GOES_ON`）、离开（`LEAVES`），还是调用 `LINK` 启动的程序（`CALLS` 减去该程序的编号，见 `cobaltite_native::cics::CALLS`）。以及对用于 CICS 的程序的 `CALL`：它使用 EIB 的哪些部分必须已知，源程序中的第一个程序首先得到 EIB 和 DFHCOMMAREA。 |
| `cbl_cics_linked`、`cbl_cics_main`、`cbl_cics_arguments`、`cbl_unwinding`、`cbl_alters`、`cbl_stop_task` | 链接级别和任务，见上文：在某个级别的程序返回之后，在 `LINK` 处和 `main` 中，下一个任务在那里开始；以什么调用那个程序；程序在调用之后是否离开，或转到其 `HANDLE ABEND` 标号；`ALTER` 改变的 `GO TO` 转到哪里，没有 CICS 链接的递归程序也有；在这个任务之后还有任务时的 `STOP RUN`。 |
| `cbl_dli` | `EXEC DLI`：元数据中的第 `n` 条命令，带有找出其位置的函数，与 `cbl_cics` 相同；程序在它之后继续，或者运行以其状态给出的异常终止结束。 |
| `cbl_is_dli`、`cbl_dli_call` | 对不存在程序的 `CALL`：它是否是 DL/I 的 `CALL 'CBLTDLI'` 或 `CALL 'AIBTDLI'`，以及该调用，带有其实参的指针、长度和名字，如果第一个实参是二进制数，即计数，还带有它的类型，否则为 `u32::MAX`。 |
| `cbl_memories`、`cbl_parameters`、`cbl_parameter_addresses`、`cbl_parameter_lengths` | 各程序和 EXTERNAL 记录的存储在哪里，以及按描述，第一个程序被调用时的参数。 |

文件语句接受 `Areas`，这是一个结构，包含文件所需的程序存储：

- `ASSIGN` 中的名字（当它是数据项时）；
- FILE STATUS；
- 记录区及其 `Reach`；
- 四个以指针、长度、`Kind` 索引和名字位置表示的数据项（RELATIVE KEY、`RECORD VARYING DEPENDING ON` 的数据项、接收读取长度的数据项，以及 LINAGE-COUNTER），文件没有的那些为空指针。

在名字、FILE STATUS 和这四个数据项各自之后跟着一个 `Reach`，用于位于参数中的数据项：

- 程序被调用时是否给出了它的全部；
- 用于消息的名字；
- 数据项的结束位置；
- 参数的长度。

运行时在使用这样的数据项而无法使用时结束运行，因为解释器只在使用数据项时才确定其位置。

出于同样的原因，不总是在同一位置的数据项，以及不在固定位置的记录区，在其 `Reach` 中为 `LOCATED`。不总是在同一位置的数据项是：

- 带下标的；
- 带引用修饰的；
- 被 `OCCURS DEPENDING ON` 移动的；
- 在 `LOCAL-STORAGE SECTION` 中的；
- 在指针所指位置的记录中的；
- 或外层程序的参数。

运行时每次使用这样的数据项时，在语句之前所做的事情之后，用程序为该文件准备的函数 `@loc<program>.<file>` 找到它。该函数得到是哪个数据项（`ASSIGNED`、`STATUS` 等）以及程序本次调用所拥有的内容（其实参），并用与语句相同的代码找到位置。

接着是：

- 元数据中该语句的说明性过程的索引：`OPEN` 每种方式的说明性过程，`connection::done` 从中选择；
- 以及该函数及其得到的内容，或空指针。

运行时对文件所做的事在解释器也使用的 `cobaltite_runtime::connection` 中：

- `Connection` 是连接器的文件及其打开方式和锁；
- `Opened` 是顺序文件、带键文件或排序文件；
- `Shape` 是打开时需要知道的内容，由 `cobaltite_ir::shape` 生成；
- `done` 是状态所导致的行为：继续、执行说明性过程或结束运行。

签名在 `crates/cobaltite-llvm/src/emit.rs` 的 `DECLARATIONS` 中以及 `crates/cobaltite-native/src/lib.rs` 中。ABI 只属于这一版本的 cobaltite：不保证旧版本编译的程序能与新的运行时一起工作。

## Windows

GitHub Actions 的测试在 Windows（`windows-latest`）上运行，其 clang 在 `PATH` 上，所以 `tests/compile.rs` 也在那里编译、链接并执行其程序，它们的行为与 `cobaltite run` 相同。已知的情况：

- **代码。** LLVM IR 没有目标三元组，所以 clang 为其运行的机器编译它，即 `x86_64-pc-windows-msvc`。对运行时的调用只传递指针和不超过 64 位的整数，两种调用约定对它们的传递方式相同。
- **运行时。** 在 Windows 上，`cargo build --release -p cobaltite-native` 生成 `target\release\cobaltite_native.lib`，`--native-lib` 会在 `cobaltite.exe` 旁边找到它。
  - 它必须与程序为同一目标构建：使用 `x86_64-pc-windows-msvc` 的 Rust 时，clang 用 Visual Studio 的链接器和库进行链接（即 Build Tools 和 Windows SDK，该目标的 Rust 本来就需要它们）。
  - `x86_64-pc-windows-gnu` 的 Rust 则需要 MinGW 版的 clang。
- **链接。** `cobaltite compile` 给 clang 传递 `cobaltite_cli::link::LIBRARIES` 中的库，它们因系统而异。
  - 在 Windows 上，它们还包括 winapi 为 crossterm（运行时的屏幕）列出的那些库，例如 `user32`。
  - 在 macOS 上，rustc 还会给出 `-framework CoreFoundation`，它收在 `cobaltite_cli::link::FRAMEWORKS` 中。
  - 一个测试在每个系统上检查它们正是 rustc 所说的运行时所需的库：

        cargo rustc -p cobaltite-native --lib -- --print native-static-libs

  - `compile` 在编译 `tests/compile` 中的程序时，除了只是假定的规则之外，不得输出任何东西，所以链接器发出警告时测试会失败。
  - Rust 的库是针对 DLL 形式的 C 运行时（`/MD`，即该列表中 `/defaultlib:msvcrt` 所代表的）构建的，而 MSVC 版 clang 链接静态的 C 运行时（`libcmt`），除非它得到 `-fms-runtime-lib=dll`；链接器是否对此发出警告，要在 GitHub Actions 的测试中查看。
- **程序。** clang 是否会给 `-o prog` 加上 `.exe` 尚待查看：测试给程序命名时不带 `.exe`，而 Windows 两者都能找到。Windows 上不传 `-s`，因为 MSVC 链接器不剥离符号。程序从 Rust 的库（`GetCommandLineW`）得到参数，并用 `cobaltite run` 所用的路径和变量查找其文件。
- **COBOL 85 测试套件**尚未在 Windows 上编译过。

## 测试

- `apps/cobaltite-cli/tests/compile.rs` 编译 `tests/compile` 中的程序并执行它们，检查其输出、消息、退出码和文件与 `cobaltite run` 的相同。它还检查：
  - 不支持的内容会被报告；
  - `tests/inline` 中的程序在 `cobaltite run` 中、编译后，以及用 `COBALTITE_NO_INLINE` 编译后行为相同，分别使用 `<name>.rules` 所指名的 `tests/inline/rules` 中的每种规则：IBM、Micro Focus 和 GnuCOBOL 的规则，二进制数按 `PICTURE` 或按字节，算术为有限位数、精确或 40 位数字。
- `COBALTITE_NIST_COMPILE=1` 使 `tests/nist.rs` 编译 COBOL 85 测试套件的程序，而不是用 `cobaltite run` 执行它们：

      COBALTITE_CLANG=…/clang COBALTITE_NIST_COMPILE=1 COBALTITE_NIST=NC \
          cargo test --release -p cobaltite-cli --test nist -- --nocapture

  - 被编译的程序必须给出与 `cobaltite run` 的表相同的行；`target/tmp/nist-compiled/<dialect>/messages.tsv` 说明是什么阻止了其余程序被编译，按阻止的程序数排列。
  - 编译后的程序一旦其行与表中的相同就被删除；只有不同的程序留在那里。
  - 程序如果因被拒绝（报错）以外的原因没有编译，例如磁盘已满或链接器失败，测试会失败并给出其名字。

两者都先构建运行时。没有 clang 时 `tests/compile.rs` 会跳过；`tests/nist.rs` 这时会失败，运行时无法构建时也会失败，因为要求了编译。没有 `COBALTITE_GOLDEN=full` 时，它只取少数几个程序，没有 `COBALTITE_NIST_COMPILE` 时也一样。
