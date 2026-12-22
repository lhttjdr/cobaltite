# 速度与内存：测量了什么，改了什么

本文是英文版 [`docs/performance.md`](../performance.md) 的翻译，以英文版为准。

每项速度和内存优化背后的测量。

相关：[corpus](corpus.md) · [graph-export](graph-export.md) · [文档目录](README.md#文档目录)

本文记录为速度和内存所做改动背后的测量，供以后的改动对照。每一步都是单独的提交，改动前后都测量过，并确认树和输出不变。整个仓库扫描的速度见 [compatibility.md](compatibility.md#源格式和嵌入语言)，图导出的速度见 [graph-export.md](graph-export.md#压缩与速度)。

所有测量都在构建机（128 个 CPU，即 64 个核、每核两个线程）上进行。C6 的内存在 release 构建上测量（heaptrack）；单元测试是 debug 测试二进制。

## 包含大量 COPY 的程序的内存（2026-12-21）

**大量拷贝的解析，堆峰值从 717.3 MB 降到 537.4 MB（−25%），每个单词约 0.93 KB，原为 1.1 KB。** 这个例子来自在实际项目程序上的使用（[corpus.md](corpus.md#实际项目中的程序2026-12-19)）：一个 150 行的拷贝簿拷贝 200 次，COPY 展开后 578,000 个单词，占用 625 MB。

- 程序：由 `parse_speed generate-copies N` 生成，用 `parse_speed time copies` 解析。
- 用 heaptrack 测量（`cobaltite check --preprocess`）。各步骤之前：堆峰值 704 MB，RSS 751 MB（在合并后的 main 上为 717 MB 和 757 MB）。

各步骤之前内存的去向：

- 树的叶子（`TreeBuilder::leaf`、`add_child`）：约 190 MB；
- 把行切分成记号（`subtoken`、`from_parts`）和 `ProgramArea`：约 265 MB；
- `WaterTagger`，为把每个记号标为 LAND 或 WATER 而复制它（`with_tag_set`）：116 MB；
- `holding_push`：24 MB；`read_all` 的 `Vec`：约 48 MB。

| 步骤 | 堆峰值 | RSS | 测试 |
| --- | --- | --- | --- |
| 1. LAND 和 WATER 放在记号上的 `Cell` 中（和 `skipped` 一样），不再复制记号（`data.rs` 中的 `Token::with_island`） | 717.3 → 656.6 MB | 775.6 → 709.9 MB（heaptrack 的 RSS 峰值 824.5 → 755.5 MB） | |
| 4. 在 `up()` 时对节点的子节点 `shrink_to_fit`，`read_all` 中使用精确容量（源代码的 `Vec` 交还多余的空间） | 656.6 → 633.8 MB | 709.9 → 688.4 MB | |
| 2. 紧凑的位置：`Position` 为 24 B，不再是 48 B；文件和行的列放在共享的 `Rc<Place>` 中（列只在因制表符而不同时才存） | 633.8 → 564.5 MB | 688.4 → 625.0 MB | `position_is_small` |
| 3. 更小的叶子：每个记号一个的 `Tree` 为 80 B，不再是 96 B；父节点放在 `Cell` 而不是 `RefCell` 中，在子节点中的位置是一个 `i32`，与两个标志放在一起 | 564.5 → 537.4 MB | 625.0 → 598.5 MB | `tree_is_small`、`parent_and_place` |

- 步骤编号按计划时的顺序，表中按测量的顺序排列。
- 步骤 2 和 3 之后 golden full 通过。
- 剩下最大的部分是行的记号，即切分和拼接（`subtoken`、`from_parts`）。实际大小的程序无需更多：见[实际大小程序的内存](#实际大小程序的内存2026-12-22)。
- 原来 3 到 17 s、443 KB 超过 120 s 的耗时，来自没有 `END-EXEC` 的 `EXEC` 语句；现在是线性的（[compatibility.md](compatibility.md#源格式和嵌入语言)）。

## 实际大小程序的内存（2026-12-22）

**实际大小的程序解析得下：一个程序的 `check` 在 3,000 行时峰值 92 MB，10,000 行时 100 MB，30,000 行时 206 MB，其中 68 MB 是语法。** C6 的问题就此回答，解析器无需再改；200 份同一副本（537 MB，见上）是极端情况。装不下的是大程序上 `analyze` 的图。

- 程序：`parse_speed write-corpus` 生成的虚构 Micro Focus 用 Pro\*COBOL 仓库（`EXEC SQL`、游标、CALL、用 `REPLACING` 复制的共享副本），release 构建，峰值 RSS 由 `/usr/bin/time` 测得，使用 `tools/ai-loop/measure.py`（[ai-loop.md](ai-loop.md#重新解析是瓶颈吗2026-12-22)）。
- 不用 `--project` 时同样的检查峰值为 79、85 和 191 MB：当时用它时 `check` 和 `lint` 会再构建一次语法。现在只构建一次：见 [check 和 lint 只构建一次语法](#check-和-lint-只构建一次语法2026-12-22)。

| 内容 | 3,000 行 | 10,000 行 | 30,000 行 |
| --- | --- | --- | --- |
| 一个程序的 `check --project` | 92 MB | 100 MB | 206 MB |
| 用命令行选项 `check` 一个程序 | 79 MB | 85 MB | 191 MB |
| 全部程序的 `check --project`，每个程序一个线程 | 4.5 GB（64） | 685 MB（8） | 444 MB（2） |
| 项目的 `analyze` | 1.5 GB（64） | 5.3 GB（8） | 12.3 GB（2） |
| 改一个程序后的 `analyze --base` | 238 MB | 738 MB | 5.1 GB |
| 打开并修改这些文件的进程（`loop_phases`） | 306 MB（16 个文件） | 942 MB（4） | 2.6 GB（1）；峰值 5.1 GB |

- 当时 `check --project` 的每个线程各自构建语法，每份约 68 MB：所以 64 个程序要 4.5 GB，现在是 1.3 GB。
- 最后一行是打开的文件所保留内容的上限：该进程还生成了它们的图，而释放的内存并不总是还给系统。
- 没有用 heaptrack：峰值 RSS 已能回答装不装得下。

## check 和 lint 只构建一次语法（2026-12-22）

**`check` 和 `lint` 带 `--project` 时为所有线程只构建一次语法：检查一个 3,000 行的程序用 0.74 s 和 80 MB，原来是 1.09 s 和 92 MB；64 个线程检查 64 个这样的程序用 1.55 s 和 1.3 GB，原来是 4.13 s 和 4.5 GB。** 带 `--project` 的检查现在和用命令行选项的检查花费相同。

- 以前：语法在 `cmd_semantic` 中为命令行选项构建一次（`--project` 并不用它），又在每个线程的 `Session::default()` 中再构建一次。
- 现在 `reading::Shared` 构建一套：按命令行选项，或带 `--project` 时按项目给第一个文件的设置。每个线程都用它解析。只有当某个文件的设置要求别的语法（别的语法文件夹或别的单词规则）时，线程才为它另建语法。
- 测试：`reading::tests::threads_share_the_grammars_built_once`（apps/cobaltite-cli/src/reading.rs）检查两个线程的解析器用的是同一套语法，带与不带 `--project` 都检查。
- 在[实际大小程序的内存](#实际大小程序的内存2026-12-22)的语料上测得，release 构建，`/usr/bin/time`，取 3 次中最好的一次（全部程序取 1 次），每个二进制各测两轮。

| 命令 | 3,000 行 | 10,000 行 | 30,000 行 |
| --- | --- | --- | --- |
| 一个程序的 `check --json --project .` | 1.09 → 0.74 s，92 → 80 MB | 2.09 → 1.75 s，97 → 86 MB | 5.53 → 5.26 s，204 → 191 MB |
| 一个程序的 `lint --json --project .` | 1.12 → 0.78 s | 2.22 → 1.86 s | 6.01 → 5.65 s |
| 全部程序的 `check --json --project .` | 4.13 → 1.55 s，4.5 → 1.3 GB（64） | 2.42 → 1.94 s，683 → 537 MB（8） | 5.71 → 5.41 s，443 → 419 MB（2） |
| 用命令行选项 `check --json` 一个程序（未变） | 0.74 s，79 MB | 1.74 s，85 MB | 5.23 s，191 MB |

- 64 个程序的 1.3 GB 是各线程的解析，每个约 20 MB，加在那一套语法之上。

## 图的到达定义所用的时间（2026-12-22）

**图的 REACHES 不再随程序大小的立方增长：一个 30,000 行程序的图单元从 509 s 降到 21 s，两个这样的程序的 `analyze` 从 539 s 降到 43 s。** 剩下的时间随图本身增长，而图的 REACHES 边随程序大小的平方增长（3,000、10,000、30,000 行的程序分别有 60,000、571,000 和 480 万行图）；在各种大小下每行图约 3 到 4 µs，主要花在构造和压缩 JSON 上。

- `cobaltite_graph::data::reaches` 的改动：写入按其所在的存储排序（先按程序，再按 REDEFINES 之后的 01 或 77 层数据项），存储内按在记录中遍历的位置排序。一个存储的写入是一段连续的位，对整个数据项的写入所替换的写入是其中的一个子区间，因此 kill 集合不再两两比较所有写入。数据流按逆后序处理节点；一个读取只查看它自己存储的那些位。
- 输出不变：3,000、10,000 和 30,000 行程序的 `analyze` 图与改动前逐字节相同（只有 `manifest.json` 中可执行文件的哈希不同），图测试（`cobaltite-cli --test graph`）在期望文件不变的情况下通过。
- 在构建机（c7a.32xlarge）上用 release 构建测量，程序同 [实际大小程序的内存](#实际大小程序的内存2026-12-22)（`parse_speed write-corpus`，3,000 行和 10,000 行各 8 个程序，30,000 行 2 个）；`loop_phases` 是 `tools/ai-loop/measure.py` 运行的 cobaltite-backend 示例，`analyze` 用 `/usr/bin/time` 计时。
- 改动后对 30,000 行的 `analyze` 做 perf：`reaches` 占采样的 4%，deflate 占 16%，其余主要是 JSON 和写单元文件。

| 项目 | 3,000 行 | 10,000 行 | 30,000 行 |
| --- | --- | --- | --- |
| 一个程序的图单元（`loop_phases`，各编辑的中位数） | 323 → 190 ms | 8.8 → 2.0 s | 509 → 21 s |
| 项目的 `analyze` | 2.14 → 2.03 s（8） | 16.96 → 10.24 s（8） | 539 → 43.3 s（2） |
| `analyze` 的峰值 RSS | 894 → 862 MB | 5.46 → 5.29 GB | 10.9 → 10.1 GB |

- `analyze` 的内存现在是它所写的图的内存，而不是数据流的。要更少就需要更少的 REACHES 边，那会改变输出：格式 12 做到了（[格式 12 的大小与时间](#格式-12-的大小与时间2026-12-22)）。

## control 与 summary 级别所用的时间（2026-12-22）

**8 个 10,000 行程序的 `analyze --level control` 现在用 3.4 s 和 1.8 GB，原来是 7.6 s 和 4.8 GB：control 与 summary 级别不再计算它们不写出的 REACHES 边。** 以前它们先建出整个图，再丢掉 REACHES 行；现在级别不是 `full` 时，`cobaltite_graph::unit_with` 不做 `reaches` 的数据流。

- 输出不变：在两个语料上，每个级别的 `graph.ndjson` 和单元文件都与改动前的二进制逐字节相同；只有 `manifest.json` 不同（二进制的哈希以及用它算出的单元键）。
- 由 `control_level_is_full_without_reaches`（`cobaltite-cli --test graph`）固定：每个图测试项目在 control 级别的每个单元文件，都等于 full 级别的去掉到达定义（REACHES 行；自格式 12 起还有 `Definitions` 顶点和 `DEFINES_INTO`）。
- full 级别不变。
- 在构建机（c7a.32xlarge）上测量，release 构建，`parse_speed write-corpus` 生成 3,000 行和 10,000 行各 8 个程序，`/usr/bin/time`，两次运行的平均（full 级别：四次运行的范围）。

| `analyze` | 3,000 行（8） | 10,000 行（8） |
| --- | --- | --- |
| `--level full` | 1.92–1.96 s，872–904 MB，改动前后相同 | 9.78–9.97 s，4.98–5.24 GB，改动前后相同 |
| `--level control` | 1.74 → 1.52 s，784 → 712 MB | 7.57 → 3.40 s，4.76 → 1.81 GB |
| `--level summary` | 1.64 → 1.40 s，727 → 683 MB | 7.25 → 3.25 s，4.75 → 1.83 GB |

## 格式 12 的大小与时间（2026-12-22）

**图的格式 12 把每组到达的写只写一次，作为一个 `Definitions` 顶点，而不是每对写和读一条 `REACHES` 边：8 个 10,000 行程序的 `analyze` 用 4.1 s 和 1.8 GB，原来是 10.0 s 和 5.1 GB；2 个 30,000 行程序用 14.0 s 和 1.5 GB，原来是 42.2 s 和 10.2 GB。** 时间和内存花在构建、保存和压缩 `REACHES` 行上，而不是计算它们；去掉这些行后，full 级别的开销与 control 级别相差无几。

- 信息不变：在 NIST NC 和三种大小上，格式 11 的 `REACHES` 三元组都等于格式 12 经 `Definitions` 顶点连接后的三元组；图测试项目由 `reaches_through_definitions_equal_format_11`（`cobaltite-cli --test graph`）固定。
- 在构建机（c7a.32xlarge）上测量，c36d31aaa（格式 11）与格式 12 的 release 构建，`parse_speed write-corpus` 和 COBOL 85 测试套件的 95 个 NC 程序，`analyze` 用默认 `-j` 和 gzip，`/usr/bin/time`，一次运行（10,000 行：两次）。大小和集合数见 [graph-export.md](graph-export.md#格式-12共享的到达定义集合)。

| `analyze --level full` | NIST NC（95） | 3,000 行（8） | 10,000 行（8） | 30,000 行（2） |
| --- | --- | --- | --- | --- |
| 时间 | 2.25 → 2.08 s | 1.99 → 1.61 s | 10.0–10.2 → 4.1–4.2 s | 42.2 → 14.0 s |
| 峰值 RSS | 841 → 846 MB | 896 → 698 MB | 5.1–5.2 → 1.8 GB | 10.2 → 1.5 GB |
| 图的行数 | 648,275 → 493,233 | 502,857 → 134,122 | 4,730,874 → 457,207 | 9,738,084 → 394,945 |

## 语言服务器：使用分析（2026-12-23）

**30,000 行程序的语义模型现在用 0.83–1.08 s，原来是 1.02–1.25 s；10,000 行用 267–308 ms，原来是 289–332 ms。** 为了给出关于值的提示（设置前被使用、从未使用、被调用程序需要什么），使用分析原来要多次遍历流程：每个项目一次，每个把项目传给调用的步骤一次，参数的每次使用一次。现在每个程序只把流程归约为强连通分量一次，之后每次遍历这些分量可回答 64 个这样的问题。结果相同。

- 改动：`uses::analyze`（cobaltite-semantics）。遍历所用的图（`following`）不变：PERFORM 之后是它所执行内容的开头；过程结束之后，是它后面的内容，以及在此结束的每个 PERFORM 后面的内容；对于保留到下一次调用的数据，每个返回的步骤之后是各入口。`Later` 求出强连通分量（Tarjan，不用递归），按拓扑顺序把每个问题的一位沿边传递。若一个步骤的分量可从某集合的分量到达，或它与集合中的某个步骤同在一个带环的分量里，它就在该集合之后。三处对每个项目或每条语句扫描全部使用的地方改成了按索引查找。
- 在剖析中的占比：30,000 行时 `uses::analyze` 约 180 ms（占 `lsp_phases` 采样的 3.9%，整个模型为 18.1%），其中提示部分现在约 30 ms（0.7%）。改动前使用分析用 378 ms。
- 结果相同：在三个仓库的 14 个程序上（每个先打开再编辑），改动前后的构建给出的 `lsp_phases` 输出除时间外完全相同，包括计数、所属程序和模型散列值。cobaltite-semantics 的 `uses::tests` 保留旧的遍历作为参照。它在 15 个程序上（循环、PERFORM THRU、GO TO 与 GO TO DEPENDING、顺序落入、ALTER、节、ENTRY、GOBACK、嵌套程序、一个超过 64 个步骤的程序）对每个步骤和若干步骤集合与新代码比较，保留与不保留的数据都比。它还检查提示和参数效果与旧代码相同。
- 在构建机（c7a.32xlarge，128 个 CPU）上测量，同时另有一个任务在跑轻量测试；每轮中改动前后交替运行。

语义模型（ms，`lsp_phases`，每个仓库的全部程序，打开并编辑，三轮，从低到高）：

| 程序 | 改动前 | 改动后 |
|---|---|---|
| 3,000 行（8 个程序） | 73–84 | 70–81 |
| 10,000 行（4 个） | 289–332 | 267–308 |
| 30,000 行（2 个） | 1,016–1,249 | 828–1,083 |

- 模型现在大致随行数同步增长：从 3,000 行到 10,000 行 ×3.6（行数 ×3.3），从 10,000 到 30,000 行 ×3.1（行数 ×3）。
- 使用分析中仍未改动的部分：对每个项目，要遍历其记录的全部使用，才能找到它自己的使用和共享其存储的项目的使用（`sharing`）；还要检查它之前那些未使用的项目。这两处在剖析中都没有显现。`calls::headers`（CICS COMMAREA 参数）在 30,000 行时约 40 ms。

## 语言服务器：语义模型（2026-12-23）

**30,000 行程序的语义模型现在用 1.0–1.4 s，原来是 1.9–2.2 s；10,000 行用 0.29–0.38 s，原来是 0.40–0.46 s。** 对 Pro\*COBOL 每条 EXEC SQL 语句中的每个名字，名字解析都要遍历程序的所有段落，并且每次都重新生成名字的文本。现在改为在段落名集合中查找，该集合每个程序只建一次。结果相同。

- 改动：`resolve::references`（cobaltite-semantics）要判断 SQL 中的名字是否为本程序的段落，因为 WHENEVER 的段落属于其作用范围内每条 SQL 语句所在的程序（Pro\*COBOL Programmer's Guide，G 8-15、8-17）。原来的查找是二次的：30,000 行时占 `lsp_phases` 采样的 15%。名字解析在 3,000 行时用 21–25 ms，30,000 行时用 1.06–1.14 s；现在 3,000、10,000、30,000 行分别用 8、30、98 ms。
- 结果相同：`lsp_phases` 输出服务器所显示的模型内容的散列值：名字的定义、使用和消息，以及不含计时的索引条目。在三个仓库的 14 个程序上（每个先打开再编辑），改动前后的构建给出相同的散列值、消息和所属程序。测试 `whenever_labels_of_pro_cobol`（cobaltite-semantics，`tests/model.rs`）固定了两种情况。
- 没有做只为改动的程序重建的增量模型。被测文件每个只有一个程序，所以它缩短不了编辑。模型也不能跨解析保留：每次解析都生成新节点，而模型在许多地方持有这些节点。
- 在构建机（c7a.32xlarge，128 个 CPU）空闲时测量。剖析是在带帧指针的构建（`RUSTFLAGS="-C force-frame-pointers=yes"`）上用 `perf` 做的；`perf` 需要 `kernel.perf_event_paranoid` 为 1 或更小。

语义模型（ms，`lsp_phases`，每个仓库的第一个程序，打开后编辑三次，从低到高），改动前后在同一台机器上：

| 程序 | 改动前 | 改动后 |
|---|---|---|
| 3,000 行 | 82–88 | 74–79 |
| 10,000 行 | 398–456 | 295–382 |
| 30,000 行 | 1,921–2,242 | 1,043–1,360 |

- 编辑到诊断的延迟（`lsp_latency.py`，三个位置的中位数，3 轮）：3,000 行 460–465 ms，10,000 行 945–1,026 ms，30,000 行 2,639–3,012 ms。下面 2026-12-22 的测量为 442–459、952–1,039 和 3,087–3,314 ms。这次的解析较慢（30,000 行时 938–1,003 ms，当时 753–840），所以收益只显示为 0.3–0.5 s，少于模型省下的 0.6–0.9 s。
- 仍是超线性的：使用分析（`uses::analyze`），3,000、10,000、30,000 行分别为 16、78、378 ms。为了给出关于值的提示，它从每个传递某项的步骤出发遍历一次流程。这需要另一种算法，而不是一次查找。 同日已改：见上面的“语言服务器：使用分析”。

## 语言服务器：每次编辑的延迟（2026-12-22）

**现在一次编辑到诊断要 3,000 行 0.45 s、10,000 行 1.0 s、30,000 行 3.2 s。此前是 0.69–0.78 s、3.3–5.2 s 和 24–33 s。** 文件的索引条目原先为每个 CALL 和 EXEC SQL 语句搜索一次整棵树，以找出它所属的程序；现在改为沿语句的父节点向上查找。剩下的主要是语义模型和解析；不需要红绿树。

- 改动：cobaltite-backend 的 `index::program_of` 原先逐个程序在其树中搜索该语句，是二次方的。现在先按节点建好程序的查找表，每个语句沿父节点向上，遇到的第一个程序就是最内层的程序。
- 结果相同：证据是 `index.rs` 的单元测试。它们在三个文件的每个节点上比较向上查找与整树搜索：一个含嵌套程序（其中一个以字面量命名）和由副本带入、用 REPLACING 复制到两个程序中的语句；一个在 DECLARATIVES 中有 CALL，并有由 EXEC CICS LINK 和 XCTL 启动的程序；一个是方法中调用程序的类。在下面三个仓库的 14 个程序上比较旧的和新的 `lsp_phases`，所有调用和表找出的程序也相同，但旧的构建没有保留，所以无法重做。
- 索引条目（单次编辑）：3,000 行 253–327 ms → 13–14 ms，10,000 行 2.3–7.9 s → 45–66 ms，30,000 行 21.6–31.0 s → 125–156 ms。

`didChange` 之后服务器做的事（apps/cobaltite-lsp）：

- `Server::take` 保存新文本并丢弃分析结果。服务器等到编辑器 250 ms 内没有新消息（`PAUSE`），然后 `catch_up` → `Server::analysis` → `Analysis::new`。
- 解析复用保留的内容：`CobaltiteBackend::parse_again` 为每个文件保留一个 `KeptParse`，只解析编辑可能波及的部分（即 [ai-loop.md](ai-loop.md#重新解析是瓶颈吗2026-12-22) 测量的路径）。
- 语义模型对每次解析整体重建一次（`Worker::model`），在 `index_parsed` 中进行。随后 `index_parsed` 生成文件的索引条目（`find`：程序、调用、副本、表、消息、调用摘要）。
- `Projects::add` 检查程序之间的调用，`Analysis::check` 从缓存的模型取得名称并把所有消息转成诊断，然后发送 `publishDiagnostics`。
- 需要分析结果的请求（`definition`、`documentSymbol`）会立即进行分析，不等待。
- 编辑器每次修改都发送全文（`TextDocumentSyncKind::FULL`）。当时不提供 hover 和 completion：服务器回答 -32601。现在已提供，与 `definition` 使用相同的名称；其延迟尚未测量。

测量方法：

- `tools/ai-loop/lsp_latency.py` 像编辑器一样通过标准输入输出驱动 release 版 `cobaltite-lsp`。数字见 [tools/ai-loop/report/lsp-latency.md](../../tools/ai-loop/report/lsp-latency.md)。
- 程序：`parse_speed write-corpus` 生成的虚构 Micro Focus 用 Pro\*COBOL 仓库（同 [ai-loop.md](ai-loop.md#重新解析是瓶颈吗2026-12-22)），3,000 行 8 个、10,000 行 4 个、30,000 行 2 个。打开其中一个程序，其余在后台读取。
- 编辑：在开头（WORKING-STORAGE SECTION 之后加一个数据项，第 7 行）、中间和末尾（在一个句子后加一条语句）各三次（`--rounds`，默认 3；改动前那次是五次）。每次从 `didChange` 计时到该版本的 `publishDiagnostics`。
- 各阶段：cobaltite-lsp 的示例 `lsp_phases` 用与服务器相同的后端调用处理相同的各版本文本，逐项计时。“其他”是延迟中除这些阶段和等待之外的部分。
- 构建机（128 CPU），本分支的 release 版，改动前后各测一次。

一次编辑到诊断的延迟（ms，单次编辑，最低到最高）：

| 程序 | 改动前延迟 | 现在延迟 | 等待 | 复用保留内容的解析 | 语义模型 | 索引条目（`find`） | 名称、调用检查 |
|---|---|---|---|---|---|---|---|
| 3,000 行 | 690–780 | 442–459 | 250 | 87–111 | 84–89 | 13–14 | 1 |
| 10,000 行 | 3,315–5,165 | 952–1,039 | 250 | 250–286 | 388–444 | 45–66 | 3–5 |
| 30,000 行 | 24,084–33,190 | 3,087–3,314 | 250 | 753–840 | 1,878–1,995 | 125–156 | 13–18 |

- 编辑位置没有影响：开头、中间和末尾相差在 5% 以内。
- T0148 根据所测各阶段预计约 0.46 s、1.05 s 和 3.3 s；现在服务器用 0.45 s、0.98–1.01 s 和 3.23–3.26 s（各位置的中位数）。
- 改动前，编辑在两个水平之间交替，服务器和 `lsp_phases` 都如此，所以不是负载造成的：30,000 行时同一位置的第一、三、五次 32–33 s，第二、四次 24–25 s（索引阶段 30.5 s 对 21.8 s），其他大小也一样。原因没有找到。现在 10,000 行和 30,000 行时偶数次快 3–8%，3,000 行时不快。
- 释放上一版本用 6–9、26–42 和 92–108 ms，在等待期间进行。

其余（ms；内存单位 MB）：

| 程序 | 打开到诊断 | 后台读取项目 | 编辑后立即 `definition` | `documentSymbol` | `definition` | `hover`、`completion` | 打开后 RSS | 服务器峰值 RSS | `lsp_phases` 峰值 RSS |
|---|---|---|---|---|---|---|---|---|---|
| 3,000 行 | 1,284 → 1,027 | 1.4 → 1.1 s | 465–486 → 211–217 | 2.7 | 0.3 | 不提供 | 94 | 829 | 97 |
| 10,000 行 | 4,449 → 2,074 | 4.8 → 2.2 s | 3,153–3,783 → 748–763 | 1.8 | 0.1 | 不提供 | 118 | 1,088 | 146 |
| 30,000 行 | 29,129 → 5,824 | 28.6 → 6.5 s | 24,156–25,649 → 2,929–3,015 | 11.2 | 0.1 | 不提供 | 274 | 1,581 | 380 |

- “编辑后立即 `definition`”跳过等待，所以比延迟低 240–300 ms。改动前它的各次都落在两个水平中较低的那个，所以旧数字只能与偶数次编辑比较。
- 打开文件和后台读取得到的改善与编辑相当：为索引读取的每个文件也要经过 `find`。
- 服务器的峰值来自后台读取其他程序；仅打开的程序只需要 `lsp_phases` 那么多。这次改动没有改变内存。

下一步最能缩短延迟的，按顺序：

1. **语义模型。** 它现在是最大的部分：3,000 行 19%，10,000 行 41–45%，30,000 行 61%。其中一个二次的查找已在 2026-12-23 修正（见上文“语言服务器：语义模型”）；只为改动部分重建模型缩短不了这些编辑。
2. **缩短等待。** 250 ms 是每次编辑的下限：占 3,000 行延迟的 55%、10,000 行的 25%、30,000 行的 8%。改为 100 ms 在每种大小下都能省 150 ms。
3. **解析复用：无需再做。** 已经接上。
4. **不需要红绿树。** 它只能缩短解析中词法分析之后的部分：59、150 和 490 ms（[ai-loop.md](ai-loop.md#重新解析是瓶颈吗2026-12-22)），占延迟的 13–15%，在每种大小下都少于模型。

hover 和 completion 加起来不难：`definition` 用已找到的名称在 0.1–0.3 ms 内回答。

## 整个仓库扫描的内存（2026-12-21）

**解析一个 3,000 行的程序，峰值为 30.37 MB，原为 38.99 MB（−22%）；用 128 个线程扫描 1,000 个这样的程序需要 2.9 GB，原为 4.1 GB。** 每个线程持有自己文件的树，所以峰值随线程数增长；语法是共享的。

- 程序：`parse_speed write-corpus` 语料中的一个程序，3,000 行，`--dialect MF --preprocess -I copy`，用 `scan_mem`（cobaltite-parser 的一个 example）测量。每一步都用 `parse_speed digest` 在 4 个程序上核对（相同），并跑过测试。
- 语法占 11.8 MB。共享语法使一次扫描从 10.7 GB 降下来。
- 整个扫描，前 → 后：1,000 个程序、128 个线程 4.1 GB → 2.9 GB；其中 256 个程序、32 个线程 1.3 GB → 924 MB，8 个线程 377 MB → 287 MB；输出和时间相同。

各步骤之前峰值时内存的位置（`check --jobs 1` 的 heaptrack 和 valgrind massif；解析峰值比语法高 27.1 MB，解析后保留 16.7 MB）：

- 树节点：75,854 个，每个 80 B 加 16 B 的 `Rc`，共 7.3 MB，其中 43,245 个是叶子；子节点列表 0.7 MB；
- 记号：42,506 个，每个分三次分配（56 B 的 `Token` 加 16 B 的 `Rc`，48 B 的 `Range` 加 16 B 的 `Rc`，文本 `Rc<str>`），7.1 MB；
- 在解析提交之前保留的流（`pending`）：89,216 项，每项 24 B，容量 131,072 的 `VecDeque`，3.1 MB；
- 解析器记住的内容（`outcomes`、`no_pairs`、`limits`、`no_limits`，每个最多 10,000 项，以及 `get_keyword` 的单词）：4.4 MB；
- 读入 `Items` 的源代码（读了两次，由 `with_names` 和 `with_statements`）及其他：约 2 MB。

| 步骤 | 峰值 | 高于语法 | 测试 |
| --- | --- | --- | --- |
| 1. `Data` 为 16 字节，不再是 24：`Data::Custom` 的自定义数据很少见，放在瘦 `Rc`（`CustomDataRef`）后面。`Tree` 为 72 字节，不再是 80 | 38.99 → 36.50 MB | 27.13 → 24.65 MB | `data_is_small`、`tree_is_small` |
| 2. 解析器的发现一次最多保留 1,000 个，不再是 10,000 个（`MOST_FINDINGS`）：在长文件上这些表占峰值的 4.4 MB，现在 0.4 MB。解析没有变慢（0.408 s → 0.398 s，`scan_mem` 现在会打印） | 36.50 → 32.69 MB | 24.65 → 20.83 MB | |
| 3. 节点的子节点放在 `Cell<Vec<..>>` 而不是 `RefCell` 中（查看时取出，`Tree::with_children`），所以 `Tree` 为 64 字节，不再是 72 | 32.69 → 32.08 MB | 20.83 → 20.22 MB | |
| 4. `Parse::with_names_and_statements` 为名字和已定义的语句只读一次源代码；以前每次读取都保留为各自的 `Items` | 32.08 → 31.39 MB | 20.22 → 19.54 MB | |
| 5. 记号把它唯一的范围存在自身中（`Ranges::One`），不再放在单独的 `Rc<[Range]>` 中；多个范围（续行、替换）仍放在 `Rc` 中。少了 42,506 次分配；记号连同 `Rc` 为 96 字节，不再是 136 | 31.39 → 30.37 MB | 19.54 → 18.51 MB | `token_is_small` |

- 步骤 5 之后，语法的 `Words` 依据 `Token::range_id`（在记号的副本上相同），而以前用的是 `Rc<[Range]>` 的指针。
- 高于语法的 18.51 MB 剩下的部分：树 6.1 MB（75,854 个节点，每个 80 B 连同其 `Rc`），记号 5.8 MB（42,506 个，每个 96 B 连同其 `Rc`，文本 1.0 MB），`pending` 流 2.1 MB，子节点列表 0.8 MB，其他 3.7 MB。

## 语法匹配的速度（2026-12-21）

**两轮改动使 10,000 行解析的指令数从 36.0 G 降到 32.0 G（−11%），`parse_speed time` 的时间减少 6% 到 13%。** 匹配（每个文件 0.33 s）没有单一的热点，所以每一轮都去掉若干小的开销。

- 对 20 个程序运行 `batch` 的平面剖析：Parse::rewind 5.5%，base_skip 4.6%，holding_push 和 holding_pop 5.6%，matches 3.5%，peek 3.3%，ChoiceTable::next 2.5%，malloc 和 free 约 3%。
- 两轮之前，对 10,000 行的 `parse_speed time` 运行 callgrind：十次解析共 36 G 条指令；2,790 万次分配，16% 的指令在 malloc 和 free 中；Parse::matches 3.4%，accepts 1.9%，holding_push 1.6%，holding_pop 1.3%，push_frame 1.3%，rewind 1.2%，bookmark 1.0%，peek 0.9%，look_ahead 0.9%，使用 SipHash 的 is_keyword_in_scope 1.1%，Data::drop 1.6%，Items::unshift 1.3%。

`parse_speed time` 对它生成的程序（Micro Focus，固定格式）运行五次中最短的一次：

| 行数 | 之前 | 第 1 轮之后 | 第 2 轮之后 |
| --- | --- | --- | --- |
| 1,000 | 0.048 s | 0.046 s | 0.045 s |
| 8,000 | 0.392 s | 0.373 s | 0.364 s |
| 15,000 | 0.792 s | 0.703 s | 0.694 s |
| 30,000 | 1.605 s | 1.435 s | 1.394 s |

第 1 轮之后，用 `check --jobs 128` 处理语料中的 1,000 个程序需要 6.8 s。

### 第 1 轮：指令 36.0 G → 33.0 G（−8.4%），分配 2,790 万 → 2,710 万

- 作用域中的关键字（`is_keyword_in_scope`）和 `Names` 的集合原是使用 SipHash 的 `HashSet`，现在是 `FastSet`（10,000 行的解析中查找单词 360 万次）；语法检查的 `visiting` 集合也一样。
- `can_match_empty_inputs` 在其 9,500 次调用中每次都重新计算，读取作用域时递归调用 330 万次：现在按节点保存在 `StartsCache` 中。
- `comparable_eq` 用 `eq_ignore_ascii_case` 比较 ASCII；`skip_other` 使用 `comparable_cow`，所以大写的字面量不再产生 `String`；`Dispatched` 表和 `keyword_memo` 改为 `FastMap`。
- `holding_push` 即使没有平衡器也为平衡器克隆记号；`Token::has_tag` 只检查 island；`balance_number` 比较数字时不再构造迭代器。
- 试过并放弃：把 `Delayed` 改为就地的两个标记加 `Rc` 中的其余部分（而不是 `Rc` 节点的列表），更慢了（0.055 s 对 0.048 s），因为每个书签都要复制它。
- 那里剩下的：每个等待中的开始标记一次分配（10,000 行 326,000 次），`accepts` 的每个帧一次（`Rc<Frame>`，236,000 次，因为 `Around` 持有栈），以及每次解析生成的记号。

### 第 2 轮：指令 33.0 G → 32.0 G（−3.0%）

- `Needed::simplify`：`directive_parser` 对源代码每一行都要询问的 `directive` 规则的 `Needed`，原是一棵有 119 个文本的树，对不是指令的一行要做 32 次 `contains`。现在合并嵌套的 `All` 和 `Any`，写了两次的只写一次（一个 `Any` 的 `CBL` 和 `PROCESS` 出现了三次），一个 `Any` 的所有分支都需要的文本先问（八个 `$` 指令的 `$` 原来问八次）。现在 20 次 `contains`（测试 `needed_simplifies`）。`Needed::is_in` 原占 0.9 G 条指令，现在 0.5 G。
- `directive_parser` 不再为 `to_uppercase` 复制一份大写的行。
- `last_program_words`（用于 `procedureWithoutHeader`）原为 `pending` 的每个单词生成 `Rc<str>`，再保留最后四个：现在只读末尾（0.53 G → 0.03 G）。
- 试过并放弃：`is_keyword_in_scope` 让 Scoped 解析器和它的 Future 体共享集合（它们相同），但 Scoped 规则的体不是 Future，所以每次调用只多了一次匹配：33.2 G，更慢。

## 单元测试的时间（2026-12-21）

**工作区全部 163 个测试二进制运行的墙钟时间为 48 s（原 138 s），CPU 时间 3,843 s（原 12,674 s）。** 测试及其用例不变。时间由 CPU 决定：128 个核最快也要 99 s 才能完成 12,674 s，所以省下的每一秒 CPU 都反映在墙钟时间上。

- 在构建机上用 `RUST_TEST_THREADS=8` 测量，机器同时有其他工作；开始时在协调者的合并运行中为 330 s。
- 合并 `main` 之后（含 `nist.rs` 和 `sql.rs` 的 NIST 和 SQL 改动）为 56 s，第二轮之后为 48 s。

| 步骤 | 测试二进制的 CPU | 墙钟时间 |
| --- | --- | --- |
| 开始（162 个二进制） | 12,674 s | 138 s |
| Java 运行时每个测试二进制编译一次，而不是每个程序一次 | 8,408 s | 122 s |
| `CobolParser::new` 的语法每个进程构建一次 | 6,239 s | 101 s |
| `javac` 和 `java` 使用 `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC` | 4,854 s | 88 s |
| 原来逐个运行每个用例的一个程序的测试，现在最多 16 个线程 | 4,890 s | 81 s |
| 合并 `main`：`nist.rs` 和 `sql.rs` 的 NIST 套件和 SQL 编译器 | 4,068 s | 56 s |
| JDK 的编译器放在每个测试线程的一个 JVM 中，而不是每个程序一个 `javac` 进程 | 3,843 s | 48 s |

每一步改了什么：

- Java 测试每个测试都用 `javac` 重新编译 30,000 行的 Java 运行时，每次 15 s 的 CPU。这些 JVM 参数适合短运行：JIT 编译得更少，一次 `javac` 从 15.6 s 降到 2.8 s。
- `CobolParser::new` 为每个测试用例重新构建语法，每次约 0.4 s 的 CPU。
- 多线程运行使最后一列的用例从 49–98 s 的墙钟时间降到 2–16 s：`rules.rs`、`semantics.rs`、`unit_test.rs`、`dialects.rs`、`backend/tests/changes.rs`，以及更早的 `compile.rs`、`format.rs`、`diagrams.rs`。它们共用 `tests/parallel/mod.rs`（`COBALTITE_TEST_JOBS` 或 16 个线程）。
- `cobaltite-java` 的 Java 测试为每个程序启动一个 `javac`，启动要 0.3 s 以上，带着运行时的 classpath 约需 1 s 的 CPU：155 次编译占了 `objects` 的 183 s CPU 的大部分。现在每个测试线程的 JVM 中有一个小的 `Compiler`，用 `ToolProvider.getSystemJavaCompiler()` 和相同的选项编译：`objects` 需要 64 s（其中 31 s 在编译器 JVM 中），Java 测试 498 s，原为 739 s。上面的 4,068 s 和 3,843 s 计入了测试留下运行的 JVM（`sql.rs` 的编译器和 `common/mod.rs` 的编译器）。
- `crates/cobaltite-parser/tests/changes.rs` 和 `gnucobol_words.rs` 的两个测试原来逐个修改并尝试它们的用例；现在最多用 16 个线程。格式化器的测试原来每个测试都构建解析器的语法；现在使用 `CobolParser::new`，语法只构建一次。
- debug 构建的 `nist`，单独以 `COBALTITE_GOLDEN=full` 在测试框架的 8 个线程上运行：60.3 s → 9.7 s。`water_of_the_recovery` 原来在一个线程上解析套件的每个程序（59.9 s，什么也没发现）；现在多线程解析（4.7 s）。每个方言的程序最多用 32 个线程（原为 16 个，最初为 128 个）。
- `sql.rs` 的 Java 部分（109 个测试，626 个程序在 Java 中运行），`RUST_TEST_THREADS=8`：墙钟时间 57.7 s → 15.7 s，CPU 735 s → 110 s。原来每个程序的 `javac` 启动要 0.3 s 以上：现在编译器常驻在自己的 JVM 中（最多 8 个，其中是 JDK 的编译器，一个程序 20 ms），Java 源代码相同的程序只编译一次（626 个中的 498 个）。
- `backend/tests/backend.rs`：`whole_cobol85_suite` 原来逐个解析套件的 500 个文件，`COBALTITE_GOLDEN=full` 时墙钟时间 47.8 s，就是整个批次的墙钟时间。现在最多用 16 个线程解析，每个线程有自己的后端（后端在自己的工作线程上解析）：单独 4.1 s，19 个测试。

剩下的：

- CPU 主要花在解析和运行 COBOL 上：`nist`（1,063 s，在 `nist.rs` 中），`compile`（520 s，在 `compile.rs` 中），`format`（301 s：每个用例格式化整个套件，并重新解析每种格式以比较其树），`diagrams`（227 s：语法 spec），`sql`（158 s，在 `sql.rs` 中），`unit_test`（158 s），`rules`（98 s），`dialects`（71 s）。`backend` 在一个线程上用 54 s 的 CPU。
- CLI 测试启动的 `cobaltite` 命令在每个进程中构建内嵌的语法，debug 构建中约 0.3 s 的 CPU：这是最后一个重复的准备工作，测试无法在进程之间共享它。
- 用 `RUST_TEST_THREADS=16` 代替 8 得到 87 s：没有收益。

## 发布测试的时间（2026-12-21）

**合并测试的三个发布阶段单独运行各需 2 到 24 s，原为 23 到 146 s。** 它们与单元测试同时运行，都用 `COBALTITE_GOLDEN=full`：golden、NIST Java（`COBALTITE_NIST_JAVA=1`）和 NIST 编译（`COBALTITE_NIST_COMPILE=1`）。在 56c8809fd 的批次（155）中，NIST Java 85 s，NIST 编译 58 s，golden 9 s，整个批次 85 s。

| 阶段 | 最初 | 现在 | 改了什么 |
| --- | --- | --- | --- |
| golden | 22.6 s | 1.9 s | 文件最多在 16 个线程上检查 |
| NIST 编译 | 78 s | 20.9 s | 运行时作为共享库，`--optimize 0`；CPU 2,060 s → 900 s |
| NIST Java | 146 s | 23.6 s | 运行时每个方言编译一次；32 个线程；编译器常驻在 JVM 中；`java` 使用 `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC`；CPU 16,900 s → 1,900 s |

- golden：原来一个解析器逐个检查文件；现在每个线程一个（`tests/parallel`）。
- NIST 编译：原来每个程序都用 clang `-O2` 链接 169 MB 的静态库（链接 0.5 s，大程序 2 s，`-O0` 时 0.8 s）。`cobaltite compile --optimize <level>` 把它传给 clang（默认 -O2），`--native-lib` 可以是共享库，测试只生成一次 `libcobaltite_native.so`，并用 `--optimize 0` 链接它。
- NIST Java：原来每个程序都重新编译 622 KB 的 `Cobol.java`（运行时只编译一次后 146 s → 51 s）；每个方言 16 个线程 → 32 个（41 s）；每个程序启动 `javac`，启动要 0.3 s 以上：现在编译器常驻在自己的 JVM 中，每个方言 8 个，一个程序 20 ms（23.6 s）。同样改动之后，debug 的 `nist` 二进制单独测得 85 s → 9.7 s（见上）。
- 在这些改动的工作树上运行合并脚本（163 个 debug 测试二进制，在运行中构建：54 s，golden、NIST Java、NIST 编译；不含 Oracle）：总计 110 s，测试 110 s，golden 3 s，NIST Java 40 s，NIST 编译 79 s；163 个二进制的 2,219 个测试全部通过。
- 按墙钟时间剩下最慢的二进制是 `backend`（一个线程 48 s），其次是 `sql.rs` 的 Java 部分（37 s）和 `compile`（33 s）。
