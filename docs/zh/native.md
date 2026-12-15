# 编译程序：工作原理

本文是英文版 [`docs/native.md`](../native.md) 的翻译，以英文版为准；译自提交 `50744e7`。

`cobaltite compile` 用 LLVM 将 COBOL 程序生成本机程序。支持哪些内容见 [compatibility.md](compatibility.md#编译程序)；尚待完成的内容见 [todo.md](../todo.md#compile-programs)。本文面向修改 `crates/cobaltite-llvm` 和 `crates/cobaltite-native` 的人。

## 用法

    cobaltite compile PROG.cbl SUB.cbl --dialect IBM -o prog
    ./prog < input

它接受 `cobaltite run` 用于读取源程序的选项（`--dialect`、`--preprocess`、`-I`、`--project` 等），以及 `--switches`，即程序启动时各开关的初始状态。第一个程序是主程序；相互调用的程序必须一起编译。程序的行为与 `cobaltite run` 对同样源程序的行为相同：相同的输出、文件、消息和退出码。尚不能编译的内容会被拒绝（报错），并给出语句的位置和 `not supported when compiling: …`，此时不写出任何东西。

`cobaltite run` 在程序运行时得到的东西，编译后的程序在执行时得到：其参数是程序名之后的参数（`ACCEPT … FROM ARGUMENT-VALUE` 等），`COBALTITE_DEBUGGING=1` 打开 `USE FOR DEBUGGING`，与 `--debugging` 相同（`0` 或没有该变量时保持关闭；其他任何值会在程序开始前结束程序）。 `COBALTITE_INPUT=case.toml` 给出[输入的描述](input.md)，与 `--input` 相同，使用解释器同样使用的 `cobaltite-description`：`ACCEPT` 的值、带 `tick` 的日期和时间、开关（代替程序编译时的开关）、 `debugging`、参数、环境、文件、通信模块的消息（`communication`）、第一个程序被调用时的参数（`parm` 和 `parameters`），以及不存在的程序的行为（`calls`）。与 `--input` 一样，此时不能有参数或 `COBALTITE_DEBUGGING`，并且描述中有但未用到的内容会在结束时报告。编译后的程序在程序开始前拒绝（报错）带 `keys`（它们没有屏幕）、`cics`、`ims` 或 `sql` 的描述。`COBALTITE_MCS` 与 `--mcs` 一样给出消息控制系统：一个文件，或带端口的主机；`COBALTITE_STARTED_BY` 和 `COBALTITE_STARTED_BY_TERMINAL` 相当于 `--started-by` 和 `--started-by-terminal`。

- `--clang <file>`：要使用的 clang，否则为 `COBALTITE_CLANG` 指定的，否则为 `PATH` 上的。 clang 编译 LLVM IR 并链接程序。
- `--native-lib <file>`：运行时 `libcobaltite_native.a`（Windows 上为 `cobaltite_native.lib`）。默认是 `cobaltite` 可执行文件旁边的那个，也就是 `cargo build -p cobaltite-native` 放置它的位置。
- `--emit-llvm`：只把 LLVM IR 写到 `<program>.ll`，不调用 clang。

LLVM 不链接进 cobaltite，也不必与它一起构建：任何 LLVM 17 或更新版本的 clang 都可以，因为 IR 使用不透明指针。测试使用 Linux 上 LLVM 20.1.8 的官方构建。程序以 `-O2` 链接并剥离符号。它只在 Linux 上试过； [Windows](#windows) 一节说明了关于 Windows 已知的情况。

## 如何生成

```
sources ──cobaltite run's front end──▶ cobaltite_ir::Program ──cobaltite-llvm──▶ .ll ──clang──▶ program
                                                                                            ▲
                                                           libcobaltite_native.a ───────────┘
```

`cobaltite-llvm` 从 `cobaltite_ir::lower()` 得到与解释器相同的程序，并以文本形式写出 LLVM IR。生成的代码自身所做的事情：

- **数据。** 每个程序的存储是一个全局数组 `@m<n>`，带有中间表示的初始值。`INITIAL` 程序及其中包含的程序还有一个常量副本 `@first<n>`，在它们返回之后据此重新生成。
- **每次调用自己拥有的东西。** `LOCAL-STORAGE`、程序头中 `RETURNING` 之后的数据项，以及 `RECURSIVE` 程序为其调用的程序所做的 `BY CONTENT` 和 `BY VALUE` 副本，属于 `Program::local`：每次调用时都如初始状态，且每次调用各有一份。在 `cbl_enter` 之后，`cbl_activation` 从 `@first<n>` 将它们设为初始状态：对于调用一个不处于活动状态的程序，放在 `@m<n>` 中；对于在程序返回之前再次调用的 `RECURSIVE` 程序，放在运行时的存储中。程序的函数向运行时询问其本次调用把它们放在哪里（`cbl_local`、`%local`），这些位置就从那里计算，而不是从 `@m<n>` 计算；`cbl_came_back` 释放该存储。解释器用 `Frame::local` 和 `area_at` 做同样的事。
- **指针。** 地址不是机器的地址，而是解释器也使用的 `cobaltite_runtime::pointer::Addresses` 中的地址：程序的记录（`ProgramMeta::records`，来自 `cbl_memories`）、`EXTERNAL` 记录、第一个程序被调用时的参数，或 `ALLOCATE` 给出的存储，在第一次被询问时得到一个地址（`cbl_address_of`），且同一地址决不给出两次。指针所指位置的记录由 `cbl_based` 找到，它同时给出有多少字节，以便做与参数相同的检查。已经不存在的存储会失去其地址：`cbl_came_back` 释放的调用自有存储、`CANCEL` 和 `FREE`，以及调用之后的 `BY CONTENT` 副本（`cbl_forget_copy`）；原来在那里的参数得到 `@cbl_gone`，代码在使用参数之前会检查它。为此，当程序有指针时，运行时知道每次调用拥有什么（`cbl_frame_enter`）。与解释器中一样，带指针的程序在返回之前不会被再次调用；指向程序的指针被拒绝（报错）。
- **控制流。** 每个程序是一个 LLVM 函数 `@p<n>`，其基本块就是中间表示的基本块 `b<id>`。`IF`、`EVALUATE`、 `GO TO`、`GO TO … DEPENDING ON` 和 `ALTER` 是分支和 switch。`PERFORM` 像解释器那样在运行时中保存其栈（`cbl_perform`、`cbl_return`），使得与另一个 `PERFORM` 重叠的 `PERFORM` 在解释器会结束它的地方结束；跳回是在 `PERFORM` 可能返回到的那些块上的一个 switch。
- **CALL 和 CANCEL。** 对字面量的 `CALL` 在编译时解析，使用与解释器相同的函数（`cobaltite_runtime::programs::find_program`）。对字母数字数据项中名字的 `CALL` 会询问运行时（`cbl_find_program`），运行时在元数据中有各程序的名字、每个程序的外层程序以及 `COMMON`，代码在各程序上做 switch，转到对找到的程序的调用。实参是一个指针数组和一个长度数组：程序从那里可以使用多少字节。实参是否与形参相符（`BY VALUE` 与否），以及 `BY VALUE` 副本的字节是否要按相反顺序排列（`cbl_reverse`），在编译时用解释器的函数（`cobaltite_ir::passed`）确定；`RETURNING` 是否与程序相符（`cobaltite_ir::check_returning`）也是如此；不相符时，代码以解释器的消息结束运行。有 `RETURNING` 时，程序返回的内容像 `MOVE` 那样传送到其数据项；否则被调用程序的 RETURN-CODE 成为调用方的 RETURN-CODE。程序是否已返回、是否被调用过、是否要重新开始，都保存在运行时中：`cbl_calls` 会结束运行，如果一个程序在返回前再次被调用而它不是 `RECURSIVE`，或者一个 IBM 程序既在 `NODYNAM` 下以字面量调用、又被动态调用，与解释器相同；`cbl_enter` 告知程序是否要重新开始（因为它是 `INITIAL`、在 `INITIAL` 程序中，或已被取消），此时代码把其数据复制为初始状态，并撤销 `ALTER` 所做的改动。不存在的程序可以是输入描述中说明的程序：`cbl_described` 告知是否如此，此时代码找出 `BY REFERENCE` 的实参，`cbl_described_call` 用解释器也使用的 `cobaltite_description::given` 中的函数设置描述所说的内容。为此，元数据中有调用不存在程序的那些程序及其外层程序的数据项。`CANCEL`（`cbl_cancel`）关闭该程序及其中包含程序的文件，这些程序在下次调用时重新开始；对于只在 `NODYNAM` 下以字面量调用过的 IBM 程序，它什么也不做。
- **位置。** 数据项是其程序的数组中的一个偏移。下标经过 `cbl_occurrence` 检查，引用修饰经过 `cbl_part`。在 `OCCURS DEPENDING ON` 移动位置或改变长度的地方，代码像解释器的 `within` 那样逐个计数地计算被省去的部分， `cbl_occurrences` 检查每个计数。程序被调用时没有给出的参数，或过短的参数，会以解释器的消息结束运行。
- **顺序。** 解释器在执行到语句时才确定每个位置，这在下标依赖于该语句之前所存内容的情况下很重要，例如 `UNSTRING … INTO A(I) COUNT IN I`。因此，其操作数是在执行过程中逐个确定的语句（`STRING`、`UNSTRING`、 `INSPECT` 和内部函数）由多次调用构成：一次开始，每个操作数在代码找到它之后立即一次，以及一次结束。
- **独立段。** 在规则要求重新初始化的地方，从一个段进入独立段的路径会经过一个块，这个块重置 `ALTER` 在那里所做的改动，与解释器的 `renew_segment` 相同；从 `PERFORM` 返回则不会。
- **说明性过程（declaratives）。** 在文件语句之后，`cbl_declared` 告知状态要求哪个说明性过程，由 `connection::done` 决定；它像段落一样被执行，从它返回到失败语句之后的语句。文件所在程序的外层程序中的说明性过程（`USE GLOBAL`）在另一个函数中：拥有这种说明性过程的程序的函数把说明性过程的编号作为最后一个参数（调用时为 -1），转到该说明性过程，并在其结束时、`cbl_return` 给出 `DECLARED` 时返回。它得到该程序被调用时的参数，运行时从调用中保存了这些参数（`cbl_frame_enter`、`cbl_frame`），就像解释器中该程序的帧所保存的那样。说明性过程在执行到结束之前是否再次被需要，是在所有尚未返回的调用上确定的（`cbl_performing`），因为每个调用都在运行时中保存其 `PERFORM` 语句。
- **USE FOR DEBUGGING。** 调试用的节由 `cbl_debug` 执行，它保存关于上一条语句的条件，直到节返回；是否执行调试节的条件（`cbl_debugs`）是开关，以及程序中当前没有正在执行的调试节。
- **EXTERNAL 数据和文件。** 各程序的哪些 EXTERNAL 记录是同一个，在编译时用解释器的函数（`cobaltite_ir::externals`）确定；每个都是一个全局量 `@x<n>`，大小取最大的。同名的 EXTERNAL 文件是运行时的同一个文件。大小和描述是否一致取决于哪个程序先被调用，所以运行时在程序第一次被调用时检查，使用编译器对每两个描述所得出的结果，与解释器相同。
- **报表编写器。** 它与解释器中一样被降低为普通语句和 `PRINT`，由 `cbl_print` 和 `cbl_print_page` 打印。
- **结束。** `main` 调用 `cbl_start`，告诉运行时每个程序和每个 EXTERNAL 记录的存储在哪里（`cbl_memories`），以描述给出的参数调用第一个程序（`cbl_parameters`，该程序的数据项在元数据中），然后以其 RETURN-CODE 调用 `cbl_stop`。

其他一切都是对运行时的调用：数字、`MOVE`、比较、`DISPLAY`、`ACCEPT` 和文件。凡是可能与解释器行为不同的，都不内联完成。

## 运行时

`cobaltite-native` 是一个静态库，导出 `extern "C"` 函数 `cbl_*`。它们通过调用相同的 Rust 函数来做解释器所做的事： `cobaltite-runtime` 的函数（`statements.rs`、`strings.rs` 和 `calls.rs` 中有为此从解释器中移出的函数），以及 `cobaltite-ir` 中依赖于规则的决定（`arithmetic.rs`：用哪种数来计算）。因此，改变语句的行为只需改一处。

运行时需要知道而程序不知道的内容在**元数据**中：数据项的描述（`Kind`）、每个程序的规则和排序序列、常量、文本、位置、文件、开关的初始状态，以及每次内部函数调用是什么。`cobaltite-llvm` 用 postcard 把它写进一个全局数组，`cbl_start` 读取它；代码按索引引用其各部分。格式是 `cobaltite_native::Meta`，带有一个由运行时检查的版本，因为程序及其运行时必须属于同一版本的 cobaltite。

### ABI

除与 `PERFORM` 有关的函数外，所有函数都接受 `cbl_start` 返回的上下文 `ctx`。布尔值是 `i1 zeroext`； `u32` 是 `i32`，`u64` 是 `i64`。数字是句柄 `i32`，指向上下文的一个 arena，`cbl_at` 在每条语句时清空它；数的种类 `ty` 为：0 表示 40 位数字，1 表示精确，2 表示浮点，3 表示十进制，由 `cobaltite_ir::arithmetic::Numbers` 对每次计算决定。源是一个标记、一个索引、一个指针和一个长度：数据项（标记 0，其 `Kind` 的索引）、常量（1，元数据中的索引），或本语句中函数给出的结果（2，`cbl_at` 也会遗忘它）。

| 函数 | 作用 |
| --- | --- |
| `cbl_start(meta, len) -> ctx` | 读取元数据，打开标准输入和输出。 |
| `cbl_at(ctx, position)` | 当前正在执行的语句，用于消息。 |
| `cbl_fail(ctx, text)` | 以消息结束运行，退出码 3。 |
| `cbl_stop(ctx, kind, ptr, len)` | 关闭文件，并以 `ptr` 处的 RETURN-CODE 结束。 |
| `cbl_n_literal`、`cbl_n_item`、`cbl_n_binary`、`cbl_n_negate`、`cbl_n_decimal` | 数字。 |
| `cbl_arithmetic`、`cbl_computed`、`cbl_store`、`cbl_compute_start`、`cbl_compute_end` | 算术语句，带 `ON SIZE ERROR`。 |
| `cbl_limited_division`、`cbl_whole_quotient`、`cbl_remainder`、`cbl_puts_remainder` | `DIVIDE … REMAINDER`。 |
| `cbl_outcome`、`cbl_succeed` | 上一条语句是否失败，用于 `ON SIZE ERROR`、`AT END` 等。 |
| `cbl_occurrence`、`cbl_occurrences`、`cbl_part`、`cbl_beyond_parameter`、`cbl_missing_parameter` | 位置。 |
| `cbl_order`、`cbl_order_floating`、`cbl_compare`、`cbl_class`、`cbl_characters`、`cbl_switch`、`cbl_target` | 条件，以及 `GO TO … DEPENDING ON`。`cbl_compare` 接受程序，以使用其排序序列。 |
| `cbl_set_switch` | 开关的 `SET`。 |
| `cbl_fill` | 对长度会变化的数据项的 `INITIALIZE`。 |
| `cbl_move_from`、`cbl_move_to` | 数据项或常量的 `MOVE`，到一个或多个数据项。 |
| `cbl_display_item`、`cbl_display_constant`、`cbl_display_end` | `DISPLAY`。 |
| `cbl_accept`、`cbl_accept_clock` | 一行或 80 字符记录的 `ACCEPT`；日期、星期或时间的 `ACCEPT`。 |
| `cbl_string_start`、`cbl_string_item`、`cbl_string_pointer` | `STRING`。 |
| `cbl_unstring_start`、`cbl_unstring_delimiter`、`cbl_unstring_more`、`cbl_unstring_field`、`cbl_unstring_end`、`cbl_unstring_count` | `UNSTRING`。 |
| `cbl_inspect_start`、`cbl_inspect_operand`、`cbl_inspect_phrase`、`cbl_inspect_search`、`cbl_inspect_tallied`、`cbl_inspect_put` | `INSPECT`。 |
| `cbl_call_begin`、`cbl_call_number`、`cbl_call_text`、`cbl_call_currency`、`cbl_call_integer`、`cbl_call_seconds` | 内部函数的实参，按 `cobaltite_ir::NumberCall::steps` 等的顺序。 |
| `cbl_every_begin`、`cbl_every_table`、`cbl_every_texts`、`cbl_every_numbers` | 下标 `ALL` 所代表的实参。 |
| `cbl_number_function`、`cbl_n_from`、`cbl_text_function`、`cbl_as_stored`、`cbl_result_part`、`cbl_display_result` | 内部函数，以及对其结果的处理。 |
| `cbl_shown_begin`、`cbl_shown_again`、`cbl_call_shown`、`cbl_every_shown`、`cbl_shown_argument` | 对 `MAX`、`ORD-MAX`、`MEDIAN`、`ABS` 等所代表的实参做 `DISPLAY`，用于 GnuCOBOL：先是选出它的那个数，然后是 `DISPLAY` 对每个实参显示的内容，随机数恢复为之前的状态，因为解释器会计算两次。 |
| `cbl_open`、`cbl_page`、`cbl_open_page`、`cbl_close` | 打开和关闭文件。文件有 LINAGE 子句时 `cbl_open` 返回 true，此时程序求出其值并交给 `cbl_page`，然后由 `cbl_open_page` 结束 `OPEN`。 |
| `cbl_read`、`cbl_write_begin`、`cbl_write`、`cbl_rewrite`、`cbl_delete`、`cbl_start_key`、`cbl_unlock` | 顺序文件、行顺序文件、相对文件和索引文件上的记录语句。`cbl_write_begin` 接受换行（advancing），有 LINAGE 时其后跟 `cbl_page`，因为解释器在记录之前求出它们。 |
| `cbl_sort_begin`、`cbl_sort_using`、`cbl_sort_records`、`cbl_sort_giving`、`cbl_sort_end`、`cbl_release`、`cbl_return_record`、`cbl_stop_sort`、`cbl_sort_table` | `SORT` 和 `MERGE`，使用解释器也使用的 `cobaltite_runtime::sorting`。键在元数据中；SORT-RETURN 作为数据项给出，程序没有它时为空指针。如果程序在 SORT-RETURN 中放了 16，`cbl_stop_sort` 给出 `SORT` 之后的块，并离开为它执行的内容。 |
| `cbl_forget`、`cbl_used`、`cbl_defines`、`cbl_writing`、`cbl_read_marks` | `READ` 留下的未定义字节，按 `cobaltite_ir::undefined` 的规则，仅用于带有可能产生这种字节的文件的程序：在不跟踪的语句处遗忘它们、检查被使用的位置、`INITIALIZE`、随后的 `WRITE` 或 `REWRITE` 的记录，以及 `READ` 之后的标记。向存储中放入内容的函数自己清除那里的标记。 |
| `cbl_declared`、`cbl_perform_declarative`、`cbl_performing` | 说明性过程：上一条语句要求哪一个，以及对它的 `PERFORM`，即返回到失败语句之后的语句。`cbl_performing` 查看所有尚未返回的调用。 |
| `cbl_declaring`、`cbl_frame_enter`、`cbl_frame_leave`、`cbl_frame` | 由拥有说明性过程的程序中所包含的程序执行的说明性过程：为此对那个程序的函数的调用，以及那个程序被调用时的参数。 |
| `cbl_performs`、`cbl_performs_end`、`cbl_perform`、`cbl_return` | 程序一次调用的 `PERFORM` 栈，运行时知道它属于哪个程序。在调用所针对的说明性过程结束时，`cbl_return` 给出 `DECLARED`。 |
| `cbl_debug`、`cbl_debugs` | `USE FOR DEBUGGING`：对调试节的 `PERFORM`，它保存关于上一条语句的条件，以及是否执行调试节。 |
| `cbl_outside_operand`、`cbl_outside`、`cbl_choose_argument` | 参数、命令行和环境，使用解释器也使用的 `cobaltite_runtime::outside`。 |
| `cbl_print`、`cbl_print_page` | 报表的行和页。 |
| `cbl_pause` | 带字面量的 `STOP`，在对字面量 `DISPLAY` 之后；只有存在操作员时才等待一行，与解释器相同。 |
| `cbl_receive`、`cbl_message_count`、`cbl_send_advances`、`cbl_send_lines`、`cbl_send`、`cbl_purge`、`cbl_switch_paths` | 通信模块，使用解释器也使用的 `cobaltite_mcs::cd`。程序给出 CD 的区域；其名字和方向在元数据中。`ADVANCING` 的行数只在有意义时才求值，对末尾的数据项由 `cbl_send_advances` 告知。 |
| `cbl_is_new`、`cbl_initial_cd` | 带 `INITIAL` 的 CD 在其程序重新生成时的区域；在运行开始的那个程序中，它说明运行是为什么而启动的。 |
| `cbl_find_program`、`cbl_no_program`、`cbl_calls`、`cbl_enter`、`cbl_came_back`、`cbl_leave`、`cbl_cancel` | `CALL` 和 `CANCEL`，使用解释器也使用的 `cobaltite_runtime::programs`。`cbl_came_back` 在取走程序返回的内容之后，`cbl_leave` 在把它放到目标位置之后。 |
| `cbl_activation`、`cbl_local` | 程序每次调用自己拥有的东西：为一次调用将其设为初始状态，以及最后一个尚未返回的调用把它放在哪里。 |
| `cbl_reverse` | 按相反顺序排列 `BY VALUE` 副本的字节。 |
| `cbl_get_address`、`cbl_put_address`、`cbl_address_of`、`cbl_based`、`cbl_based_address`、`cbl_moved_address`、`cbl_allocate`、`cbl_free`、`cbl_forget_copy`、`cbl_beyond_address`、`cbl_storage_gone` | 指针，见上文。 |
| `cbl_caller`、`cbl_caller_back` | 在 `CALL` 和外层程序的 `GLOBAL` 说明性过程前后：调用方的栈，与解释器的相同，用于 `MODULE-CALLER-ID`。 |
| `cbl_described`、`cbl_described_call` | 对不存在、但输入描述中有说明的程序的 `CALL`。`cbl_described` 接受 `CALL` 如何接收返回内容（`RETURNS_NONE` 等），`cbl_described_call` 接受 `RETURNING` 的数据项，没有时为空指针。 |
| `cbl_memories`、`cbl_parameters`、`cbl_parameter_addresses`、`cbl_parameter_lengths` | 各程序和 EXTERNAL 记录的存储在哪里，以及按描述，第一个程序被调用时的参数。 |

文件语句接受 `Areas`，这是一个结构，包含文件所需的程序存储：`ASSIGN` 中的名字（当它是数据项时）、 FILE STATUS、记录区，以及四个以指针、长度、`Kind` 索引和名字位置表示的数据项（RELATIVE KEY、 `RECORD VARYING DEPENDING ON` 的数据项、接收读取长度的数据项，以及 LINAGE-COUNTER），文件没有的那些为空指针。在名字、FILE STATUS 和这四个数据项各自之后跟着一个 `Reach`，用于位于参数中的数据项：程序被调用时是否给出了它的全部、用于消息的名字、数据项的结束位置以及参数的长度。运行时在使用这样的数据项而无法使用时结束运行，因为解释器只在使用数据项时才确定其位置；出于同样的原因，带下标的、带引用修饰的或被 `OCCURS DEPENDING ON` 移动的数据项被拒绝（报错）。最后一个字段是元数据中该语句的说明性过程的索引：`OPEN` 每种方式的说明性过程， `connection::done` 从中选择。运行时对文件所做的事在解释器也使用的 `cobaltite_runtime::connection` 中： `Connection` 是连接器的文件及其打开方式和锁，`Opened` 是顺序文件、带键文件或排序文件，`Shape` 是打开时需要知道的内容，由 `cobaltite_ir::shape` 生成，`done` 是状态所导致的行为：继续、执行说明性过程或结束运行。

签名在 `crates/cobaltite-llvm/src/emit.rs` 的 `DECLARATIONS` 中以及 `crates/cobaltite-native/src/lib.rs` 中。ABI 只属于这一版本的 cobaltite：不保证旧版本编译的程序能与新的运行时一起工作。

## Windows

编译后的程序尚未在 Windows 上链接过。已知的情况：

- **代码。** LLVM IR 没有目标三元组，所以 clang 为其运行的机器编译它。`tests/compile` 中每个程序的 IR 都用 clang 20.1.8 为 `x86_64-pc-windows-msvc` 编译过（`clang --target=x86_64-pc-windows-msvc -O2 -c`），每次都得到 COFF 目标文件。对运行时的调用只传递指针和不超过 64 位的整数，两种调用约定对它们的传递方式相同。
- **运行时。** 在 Windows 上，`cargo build --release -p cobaltite-native` 生成 `target\release\cobaltite_native.lib`，`--native-lib` 会在 `cobaltite.exe` 旁边找到它。它必须与程序为同一目标构建：使用 `x86_64-pc-windows-msvc` 的 Rust 时，clang 为 MSVC 链接，这需要 Visual Studio 的链接器和库（即 Build Tools，该目标的 Rust 本来就需要），以及 Windows 版 LLVM 的 clang。 `x86_64-pc-windows-gnu` 的 Rust 则需要 MinGW 版的 clang。
- **链接。** 在 Windows 上，`cobaltite compile` 给 clang 传递 `-lws2_32 -luserenv -lntdll -lbcrypt -ladvapi32 -lkernel32`。这些是在尝试之前写下的，需要对照机器上 Rust 标准库实际所需的库进行检查：

      cargo rustc --release -p cobaltite-native --crate-type staticlib -- --print native-static-libs

  它列出所需的库；`compile.rs` 缺少的都要加进去（其中可能有 `dbghelp`）。Rust 的库是针对 DLL 形式的 C 运行时（`/MD`）构建的，而 MSVC 版 clang 默认链接静态的 C 运行时（`libcmt`）：如果链接时警告 `libcmt` 与其他库冲突，或因 C 运行时的符号而失败，clang 需要 `-fms-runtime-lib=dll`，这正是该列表中 `/defaultlib:msvcrt` 所代表的选项。
- **程序。** 尚未见到 clang 是否会给 `-o prog` 加上 `.exe`；`-o prog.exe` 是稳妥的名字，而 `tests/compile.rs` 和 `tests/nist.rs` 给程序命名时不带 `.exe`，需要在那里检查。Windows 上不传 `-s`，因为 MSVC 链接器不剥离符号。程序从 Rust 的库（`GetCommandLineW`）得到参数，并用 `cobaltite run` 所用的路径和变量查找其文件。

试用方法：构建 cobaltite 和运行时，把 clang 放到 `PATH` 上或 `COBALTITE_CLANG` 中，然后运行 `cargo test --release -p cobaltite-cli --test compile`，它编译并执行 `tests/compile` 中的程序，并与 `cobaltite run` 的结果比较。

## 测试

- `apps/cobaltite-cli/tests/compile.rs` 编译 `tests/compile` 中的程序并执行它们，检查其输出、消息、退出码和文件与 `cobaltite run` 的相同。它还检查不支持的内容会被报告。
- `COBALTITE_NIST_COMPILE=1` 使 `tests/nist.rs` 编译 COBOL 85 测试套件的程序，而不是用 `cobaltite run` 执行它们。被编译的程序必须给出与 `cobaltite run` 的表相同的行；`target/tmp/nist-compiled/<dialect>/messages.tsv` 说明是什么阻止了其余程序被编译，按阻止的程序数排列。

      COBALTITE_CLANG=…/clang COBALTITE_NIST_COMPILE=1 COBALTITE_NIST=NC \
          cargo test --release -p cobaltite-cli --test nist -- --nocapture

两者都先构建运行时，没有 clang 时跳过。
