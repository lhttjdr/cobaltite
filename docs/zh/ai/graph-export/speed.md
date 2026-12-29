# 图导出：速度、测试与来源

[English](../../../ai/graph-export/speed.md) · 简体中文 · [日本語](../../../ja/ai/graph-export/speed.md)

本文是英文版 [`docs/ai/graph-export/speed.md`](../../../ai/graph-export/speed.md) 的翻译，以英文版为准。

属于 [图导出：控制流与数据流的 JSON lines（格式 25）](README.md)。相关：[文档目录](../../README.md#文档目录)

## 压缩与速度

2026-12-21 测量格式 2（ae20cda59 的 `analyze`）对比格式 1（635884b31）。**输出小 55%，峰值内存低 76%；增量运行快 5.6 到 29 倍**，因为只解析变了的单元。完整运行默认慢 31%，原因是单元的 gzip；用 `--units-plain` 时比格式 1 快 16%。

格式 3（711a01ce0）用 gzip 的快速级别（`Compression::fast()`）而不是默认级别写单元。同一机器、同一项目，2026-12-21，各跑两次：

- 完整运行 20.0 s，默认级别为 41.9 s（20.05、20.01 s 对 41.9、40.9 s）；
- 峰值内存不变（3,083 MB 对 3,087 MB）；
- `units/` 为 169 MB，默认级别为 118 MB。

格式 4 把单元写成二进制单元文件（[单元文件](units.md#单元文件)），不再用 gzip。同一机器、同一项目，2026-12-21，在空闲的机器上（负载平均值低于 10）各跑三次，对比格式 3：

- 完整运行 15.6 到 16.3 s，格式 3 为 19.7 到 19.9 s（−20%）；
- 峰值内存 3,430 到 3,470 MB，格式 3 为 3,050 到 3,120 MB（+12%）：为 `graph.ndjson` 读单元文件的线程各自持有一个单元的行；
- `units/` 为 215 MB，gzip 快速级别为 169 MB，默认级别为 118 MB；`graph.ndjson` 逐字节相同；
- 增量运行（改一个程序，跑两次）两者都是 2.4 s，峰值内存 242 MB 对 210 MB。

格式 5 把每个二进制单元文件再用 gzip 快速级别压缩。在格式 4 的 215 MB 单元文件上单线程实测两种快速压缩：deflate 级别 1（flate2，已有依赖）得到 41.1 MB，压缩 0.60 s，解压 0.33 s；lz4（lz4_flex 库）得到 59.4 MB，压缩 0.65 s，解压 0.20 s。选了 gzip：更小，不加依赖，常用工具能读。同一项目，2026-12-21，在负载平均值低于 8 时各跑三次（机器上的其他工作会让墙钟时间波动，CPU 时间不受影响）：

| | 格式 3（gzip JSON lines，快速） | 格式 4（`.cgu`） | 格式 5（`.cgu.gz`） |
|---|---:|---:|---:|
| `units/` | 169 MB | 215 MB | 41 MB |
| 全部输出 | 2,434 MB | 2,480 MB | 2,307 MB |
| 完整运行，三次中最快 | 20.3 s | 16.0 s | 17.1 s |
| 完整运行的 CPU 时间（user） | 130.0–130.4 s | 126.9–129.1 s | 130.4–131.3 s |
| 峰值内存 | 3,080–3,099 MB | 3,406–3,446 MB | 3,456–3,472 MB |
| 增量运行（改一个程序） | 2.4 s，208 MB | 2.4 s，241 MB | 2.4 s，243 MB |

三种格式的 `graph.ndjson` 逐字节相同。

格式 6 不再为 `not-found` 重写单元文件。格式 5 先写出每个单元文件，等连接算出后，再在单线程上把每个含 not-found 语句的单元解码、重写一遍：proj100 完整运行（2,512 个 not-found 语句）中占 9.0 s，比分析本身（5.7 s）还长；连接本身只用 0.03 s。格式 6 在各线程读单元文件时加上 `not-found`。同一项目，2026-12-21，在负载平均值低于 8 时各跑三次：

| | 格式 5 | 格式 6 |
|---|---:|---:|
| 完整运行 | 16.7–18.6 s | 7.7–7.8 s（−55%） |
| 完整运行的 CPU 时间（user） | 129.6–131.8 s | 121.4–122.1 s |
| 峰值内存 | 3,448–3,506 MB | 3,383–3,513 MB |
| 增量运行，改一个程序 | 2.47 s | 2.34 s |
| 增量运行，删一个程序（重新连接它的调用者） | 2.52 s，解析 1 个单元 | 1.08 s，不解析 |

两种格式的 `graph.ndjson` 和 `upsert.jsonl` 逐字节相同。

### 1000 个程序的仓库

`parse_speed write-corpus ~/corpus 1000 3000` 为 Micro Focus 写出 1000 个约 3000 行的 Pro*COBOL 程序，共 3,004,090 行，另有 104 个共享 copybook：100 个记录 copybook（其中 `REC00` 被 57 个程序 COPY），以及每个程序都 COPY 的 4 个错误处理段。完整运行，`-j 32`，与上面同一台机器，与其他工作共用（运行期间负载平均值 5 到 16）：

| | 完整运行，`-j 32` |
|---|---:|
| 墙钟时间 | 52.1 s |
| CPU 时间（user、sys） | 1,213 s、83 s |
| 峰值内存 | 3,972 MB |
| `units/`（1000 个文件） | 411.6 MB |
| `graph.ndjson`（62,049,275 行） | 22,449.5 MB |
| `manifest.json` | 24.0 MB |
| `links.jsonl` | 29.6 MB |
| `shared.jsonl` | 0.04 MB |

从这次完整运行出发的增量运行，`analyze --base base/manifest.json -j 32`，就地修改变了的文件：

| 改动 | 解析的单元 | 墙钟时间 | 峰值内存 | 输出 |
|---|---:|---:|---:|---:|
| 一个程序（加一行注释） | 1 | 7.4 s | 1,657 MB | 65.7 MB |
| copybook `REC00`（57 个程序） | 57 | 53.2 s | 4,558 MB | 2,382 MB |
| copybook `ERR00`（每个程序），200 个程序 | 200 | 62.1 s | 3,644 MB | 8,557 MB |

每个程序都 COPY 的 copybook 改了，所有单元都变了，输出和完整运行一样大：1000 个程序时是 `upsert.jsonl` 22.4 GB，`apply.sql` 按 200 个程序的运行（200 个为 3,971 MB）推算约 20 GB（每条语句一行，单线程写出）。最后一行只跑前 200 个程序，输出为 `upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、单元 82.5 MB；当时机器负载平均值 72 到 79，墙钟时间包括等待。

`-j` 是多少输出都相同：1000 个程序、`--compress gzip` 的完整运行，`-j 32` 和 `-j 128` 的 `graph.ndjson.gz`、`manifest.json`、`links.jsonl`、`shared.jsonl` 以及 1000 个单元文件各自的 SHA-256 都相同；24 个程序、普通输出，`-j 1` 和 `-j 32` 也相同。内存随 `-j` 增长，每个线程持有自己单元的解析结果：`-j 32` 为 3,899 MB，`-j 128` 为 13,591 MB。

### 测试里的 COBOL

解释器和 Java 运行时测试的源码里有 120 个完整程序（Micro Focus 自由格式 95 个、固定格式 7 个，GnuCOBOL 18 个；其余是由片段经 `format!` 拼出的），Pro*COBOL for Oracle 在 `apps/cobaltite-cli/tests/oracle` 有 35 个样例：共 155 个。每个目录的完整运行和 `--base` 运行都没有崩溃、没有错误：项目没变时一个单元也不解析，改一个程序时只解析该单元。未知原因都是文档里写的那些：`not-found` 是 CALL 的程序不在任何单元里，或 CALL 的数据项的值是这样一个名字；`assign` 是 ASSIGN 到数据项；`call-target` 是 CALL 一个值未知的数据项；以及找不到的 copybook（测试在运行时自己写出它们）。EXECUTE IMMEDIATE 或 PREPARE 里的字面量 SQL 字符串现在按静态 SQL 分析：它的表和列有 `READS` 和 `WRITES`。

由 `format!` 拼出的程序由 `tools/analyze-test-sources.sh` 分析：见[测试里的程序](../ai-loop.md#测试里的程序2026-12-23)。

下面的表是用格式 2 测的。

项目：构建机上的 `~/proj100`，100 个约 3000 行的程序（Micro Focus，含 EXEC SQL 的 Pro*COBOL，104 个共享 copybook），由 `parse_speed write-corpus` 生成。机器：128 核，246 GB；`-j 32`。每个数是 `/usr/bin/time -v` 运行一次的结果（墙钟时间、最大常驻内存）；大小来自 `du -sb` 和 `stat`，单位 10^6 字节。

完整运行，`analyze --project proj100 -o base -j 32`：

| | 格式 1 | 格式 2（默认） | 变化 | 格式 2，`--compress gzip` | 格式 2，`--units-plain` |
|---|---:|---:|---:|---:|---:|
| 墙钟时间 | 29.2 s | 38.1 s | +31% | 64.9 s | 24.5 s |
| 峰值内存 | 12,571 MB | 3,076 MB | −76% | 3,084 MB | 3,073 MB |
| 输出总量 | 5,236 MB | 2,383 MB | −55% | 238 MB | 4,527 MB |
| `units/` | 2,617 MB | 118 MB | −95.5% | 118 MB | 2,262 MB |
| `units/`，每个程序 | 26.2 MB | 1.18 MB | −95.5% | 1.18 MB | 22.6 MB |
| `graph.ndjson` | 2,618 MB | 2,262 MB | −13.6% | 118 MB（`.gz`） | 2,262 MB |
| `manifest.json` | 0.22 MB | 2.36 MB | ×10.8 | 2.36 MB | 2.36 MB |

增量运行，`analyze --base base/manifest.json -o upper -j 32`，底层为同一格式的完整运行：

| 改动 | 解析的单元（1 → 2） | 墙钟时间（1 → 2） | 峰值内存（1 → 2） | 输出（1 → 2） |
|---|---:|---:|---:|---:|
| 一个程序（改一行注释） | 100 → 1 | 23.8 s → 2.7 s | 7,357 → 235 MB | 71.2 → 45.3 MB |
| 一个被 5 个程序 COPY 的 copybook | 100 → 5 | 26.0 s → 4.7 s | 7,376 → 538 MB | 338.4 → 207.1 MB |
| 无改动 | 100 → 0 | 23.7 s → 0.8 s | 7,184 → 234 MB | 0.22 → 2.36 MB |

差别来自：

- 每个单元分析完就以 gzip 写进自己的文件（`units/<unit>.jsonl.gz`），随即丢掉它的行；`graph.ndjson` 和 `upsert.jsonl` 从单元文件流式写出。格式 1 把所有单元的行一直留在内存里，最后再把每个文件拼成一个字符串写出。
- 边的 APOC id 是短键，空属性省略（[行格式](README.md#行格式)）：`graph.ndjson` 小 13.6%。
- `--base` 由清单（`read`）计算键，并复用摘要（`summary`），所以没变的单元不解析。清单因此大了 10.8 倍，100 个程序 2.36 MB。
- ArcadeDB 26.12.1 的 `IMPORT DATABASE` 能直接读 `graph.ndjson.gz`（试过），不能读 zstd，所以只提供 gzip。

默认完整运行多出的时间是单元按默认级别 gzip 的时间；`--compress gzip` 对图再加一份。上层的 `upsert.jsonl` 和 `apply.sql` 仍是纯文本，因为索引工具逐行读它们。


### 格式 8：按类型的体积、默认 gzip、摘要级别

`--stats` 按顶点和边的类型打印图的行数和字节数。对 `proj100`（格式 7：6,183,897 行，2,263.4 MB）和 1000 个程序（格式 7：62,049,275 行，22,458.4 MB）：

| 类型 | 种类 | proj100 行数 | proj100 MB | 1000 程序行数 | 1000 程序 MB |
|---|---|---:|---:|---:|---:|
| `REACHES` | 边 | 4,941,077 | 1,859.2 | 49,553,008 | 18,447.7 |
| `FLOWS_TO` | 边 | 287,500 | 99.9 | 2,875,000 | 987.0 |
| `USES` | 边 | 214,355 | 72.4 | 2,143,843 | 715.3 |
| `CONTAINS` | 边 | 154,301 | 53.0 | 1,543,000 | 523.4 |
| `Statement` | 顶点 | 136,601 | 40.5 | 1,366,000 | 393.9 |
| `HAS_BLOCK` | 边 | 119,600 | 39.7 | 1,196,000 | 392.2 |
| `BasicBlock` | 顶点 | 119,600 | 20.9 | 1,196,000 | 204.6 |
| `WRITES` | 边 | 40,600 | 18.4 | 406,000 | 182.6 |
| `READS` | 边 | 34,800 | 15.6 | 348,000 | 154.7 |
| `PERFORMS` | 边 | 40,500 | 14.6 | 405,000 | 144.3 |
| `DataItem` | 顶点 | 37,076 | 12.5 | 372,546 | 122.8 |
| `HAS_PART` | 边 | 35,573 | 11.6 | 357,558 | 115.0 |
| `Paragraph` | 顶点 | 17,700 | 3.9 | 177,000 | 37.4 |
| `PASSES` | 边 | 576 | 0.2 | 56,000 | 21.0 |
| `CALLS` | 边 | 288 | 0.1 | 28,000 | 8.6 |
| `DEFINES`、`COPIES` | 边 | 2,506 | 0.8 | 24,976 | 7.5 |
| `Program`、`Table`、`Column`、`Copybook` | 顶点 | 1,244 | 0.2 | 1,344 | 0.3 |

**两者中 `REACHES` 都占字节约 82%**（每条边 372 字节，1000 个程序有 4950 万条）。在 `proj100` 上为缩小输出试过的做法（2,263.4 MB JSON lines，用 GNU gzip）：

- **边的 APOC id 用编号 `e1`、`e2`……**（现在就这样写）：gzip -6 124.2 MB → 73.7 MB（−41%），gzip -1 164.5 MB → 102.8 MB。FNV-1a 的 16 个十六进制数字是每条边 8 字节的噪声，有 590 万条边：这是 gzip 唯一去不掉的部分。
- **边两端不要 `labels`**（`"labels":["Statement"]`）：在编号 id 之上，gzip -1 102.8 → 98.5 MB，gzip -6 73.7 → 76.2 MB（反而更大）；没有采用。
- **`REACHES` 不要 `id` 属性**（可以由起点、label、`item` 和终点重新得到）：再去掉 labels 后，gzip -6 73.7 → 56.3 MB（再少 24%）；没有做，因为 schema、删除和查询都按 `id` 指定每条边。
- **顶点 ID 改用短哈希**：能省更多，但 ID（`program:PAYROLL`、`statement:PAYROLL//MAIN#3`……）是导出的接口；没有做。数字本来就是 JSON 数字；位置只写在顶点上一次，不重复写在边上；多数顶点的 `file` 等于 `unit`，但没有去掉。

格式 8 默认写 gzip（`graph.ndjson.gz`、`upsert.jsonl.gz`；纯文本用 `--compress none`），按 8 MB 分段的成员在多个线程上用默认压缩级别写：ArcadeDB 能读，任何 `-j` 下字节相同（有测试）。`--level summary` 和 `--apply-sql` 见上；同一仓库重测，2026-12-21，机器与其他工作共用（时间旁给出负载平均值）：

| | `proj100` | 1000 个程序 |
|---|---:|---:|
| `graph.ndjson.gz` | 68.1 MB（gzip 级别 6 为 124.2 MB；级别 1 为 164.5 MB） | 684.5 MB（级别 1 为 1,694 MB） |
| `units/` | 41.3 MB | 413.6 MB |
| `manifest.json` | 2.4 MB | 24.0 MB |
| 图的 JSON lines | 2,209.4 MB | 21,975.8 MB（原为 22,458.4 MB） |
| 完整运行，默认 `-j`（这里 12） | 18.6 s（负载 362），1,639 MB，CPU 163 s | 145.1 s（负载 310），1,824 MB，CPU 1,391 s |
| 完整运行，`-j 32` | | 71.5 s（负载 37），3,940 MB，CPU 1,382 s |
| `--level summary`：图、单元 | 0.64 MB、0.60 MB | 6.67 MB、6.00 MB（449,332 行，118.5 MB） |
| `--level summary`：运行，默认 `-j` | 13.4 s（负载 310），1,257 MB | 105.6 s（负载 245），1,698 MB |

这些运行期间机器因其他工作的负载平均值很高；CPU 时间是机器自己的。格式 8 之前，1000 个程序的完整运行在 `-j 32` 下是 52.1 s、3,972 MB，纯文本 `graph.ndjson` 22,449.5 MB。

200 个程序的切片（1000 个中的前 200 个，`-j` 用默认值），以它的完整运行为底层做增量：

| 改动 | 格式 7 | 格式 8，默认 | 格式 8，`--level summary` |
|---|---:|---:|---:|
| 一个程序（加一行注释） | | 2.6 s，315 MB，输出 6.1 MB（`upsert.jsonl.gz` 0.67 MB） | |
| copybook `ERR00`（全部 200 个程序） | 62.1 s，3,644 MB，输出 8,557 MB（`upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、单元 82.5 MB） | 28.3 s，1,721 MB，输出 225.2 MB（`upsert.jsonl.gz` 137.3 MB、单元 82.9 MB） | 20.9 s，1,374 MB，输出 7.5 MB（`upsert.jsonl.gz` 1.28 MB） |
| 同上加 `--apply-sql` | （总是写） | 31.5 s（负载 13），1,945 MB，`apply.sql` 3,973 MB（由 `upsert.jsonl.gz` 的 12,443,795 行和删除语句生成的 12,445,198 条语句） | |

它的完整运行：31.1 s（负载 245），1,667 MB，`graph.ndjson.gz` 137.4 MB，单元 82.9 MB；用 `--level summary`：20.4 s，1,292 MB，图 1.29 MB，单元 1.20 MB。当时其他工作带来的负载是 72 到 245。

### 格式 12：共享的到达定义集合

**格式 12 通过共享的 `Definitions` 顶点写到达定义，且不丢信息：10,000 行时图的行数只有原来的十分之一，`analyze` 用 4.1 s 和 1.8 GB，原来是 10.0 s 和 5.1 GB；30,000 行时用 14.0 s 和 1.5 GB，原来是 42.2 s 和 10.2 GB。** 在格式 11 里，每个没有被替换的写都有一条边指向它的存储的每次读，所以 `REACHES` 边随程序大小的平方增长：在 NIST 的 NC 程序里占行数的 35%，10,000 行时占 93%。

- 信息相同：在每个语料上，格式 11 的 `REACHES` 三元组（写、读、项）与格式 12 中 `DEFINES_INTO` 连接 `REACHES` 得到的三元组排序后逐行相同（"三元组"一列）。
- 2026-12-22 在构建机（c7a.32xlarge）上测量，c36d31aaa（格式 11）与格式 12 的 release 构建，`analyze` 用默认 `-j` 和 gzip，`/usr/bin/time`，一次运行（10,000 行：两次）。生成的程序来自 `parse_speed write-corpus`（[performance.md](../../execution/performance.md#实际大小程序的内存2026-12-22)）；NIST NC 是 COBOL 85 测试套件的 95 个 NC* 程序。

| 语料 | 图的行数 | `graph.ndjson.gz` | 单元文件 | `analyze` | 三元组 | 集合、其 `REACHES`、`DEFINES_INTO` |
|---|---:|---:|---:|---:|---:|---:|
| NIST NC，95 个程序 | 648,275 → 493,233 | 8.3 → 6.9 MB | 7.7 → 7.4 MB | 2.25 s，841 MB → 2.08 s，846 MB | 227,651 | 7,968、16,372、48,269 |
| 8 × 3,000 行 | 502,857 → 134,122 | 5.5 → 1.7 MB | 3.3 → 1.9 MB | 1.99 s，896 MB → 1.61 s，698 MB | 402,477 | 764、9,397、23,581 |
| 8 × 10,000 行 | 4,730,874 → 457,207 | 48.8 → 5.4 MB | 22.4 → 6.1 MB | 10.0–10.2 s，5.1–5.2 GB → 4.1–4.2 s，1.8 GB | 4,412,482 | 1,446、31,851、105,518 |
| 2 × 30,000 行 | 9,738,084 → 394,945 | 97.4 → 4.4 MB | 39.2 → 4.5 MB | 42.2 s，10.2 GB → 14.0 s，1.5 GB | 9,502,695 | 844、23,917、134,795 |

- 各次读共享的集合不多：NIST NC 每个程序 84 个集合，3,000、10,000 和 30,000 行的生成程序分别为 96、181 和 422 个。最坏情况仍是平方：每次读看到的写都不同。
- full 级别现在只比控制级别多花一点（[控制级别](units.md#控制级别)）。
- 对查询的代价：到达一次读的写在两跳之外（`in('REACHES').in('DEFINES_INTO')`，[数据流](README.md#数据流)）。
- 已调查并决定（2026-12-22）：测过的其他编码有不带 `id` 的边行、每次读的写放在旁边的文件、块之间的边、记录之间的边、语句对之间的边；更粗的粒度减少不到 5%，因为平方来自每次读的写的集合；旁边的文件 ArcadeDB 无法导入。

## 测试

每种顶点和边、每个 `case` 都有一个小程序，其输出由测试固定：把 JSON lines 排序后，与程序旁的文件比较。用例：

- 控制流：
  - IF；
  - 带 WHEN OTHER 的 EVALUATE；
  - PERFORM，带和不带 THRU，以及 TIMES、UNTIL、VARYING、TEST AFTER；
  - 内联 PERFORM；
  - GO TO、GO TO DEPENDING ON、ALTER；
  - AT END、INVALID KEY、ON SIZE ERROR、ON OVERFLOW、ON EXCEPTION 及其 NOT 形式；
  - EXEC SQL WHENEVER，GO TO 和 DO PERFORM 两种；
  - CICS HANDLE CONDITION；
  - STOP RUN、GOBACK、EXIT PROGRAM；
  - declaratives；
- 数据流：
  - MOVE 和 MOVE CORRESPONDING；
  - INITIALIZE；
  - READ INTO、WRITE FROM；
  - ACCEPT；
  - CALL BY REFERENCE、CONTENT、VALUE；
  - REDEFINES、RENAMES，组项与其子项；
  - 偏移与长度：组项、COMP、COMP-3、OCCURS 及 REDEFINES 它的项、PIC N、PIC G、OCCURS DEPENDING ON 之后的项、含缺失 copybook 的记录，以及只是假定的规则，均与 `cobaltite layout` 一致；
  - 经过分支和经过 PERFORM 的 REACHES；
  - 格式 12 的集合：一次写到达两次读（一个集合）、两次写到达一次读（两个写的集合）、一个语句写两个项而一个语句读它们、写组项到达它的两个字段（每个项一个集合，哈希相同），ID 在另一次运行中以及在不移动语句的编辑之后不变；
  - 不丢信息：每个测试项目里，`DEFINES_INTO` 与 `REACHES` 连接起来得到格式 11 的 `REACHES`，保存在程序旁边的 `reaches.tsv` 里；
- 程序之间：
  - 静态与动态 CALL；
  - ENTRY USING；
  - 两个程序用同一个文件；
  - 带宿主变量的 EXEC SQL SELECT、INSERT、UPDATE、DELETE；
  - 带 COMMAREA 的 CICS LINK；
  - IBM MQ：按其页面方向的 MQOPEN 和 MQCLOSE，实参太少的 MQCLOSE，不是 MQI 调用的名字；
  - PUT 与 GET CONTAINER；
  - RETURN TRANSID；
- 未知：CALL 数据项、ASSIGN 到数据项、宿主变量的 EXECUTE IMMEDIATE；
- EXECUTE IMMEDIATE 和 PREPARE 中的字面量 SQL：与静态语句相同的表和列，宿主变量仍是 `sql-dynamic`；
- `--level control`：没有到达定义的完整图，schema 保留它们的类型，上层可用；每个测试项目里，control 级别的单元文件等于 full 级别的去掉这些行，它的 `links.jsonl` 和 `shared.jsonl` 与 full 级别相同，control 和 summary 级别的清单与 full 级别只差 `level`；
- `--program`：单元的行的与全量图相同（APOC 边的本地编号除外），带它用到的共享顶点，没有到其他单元的 CALLS 和 PASSES；项目里没有的名字和别的级别会报错；
- 位置与 ID：
  - 被 copybook 再 COPY 进来的 copybook 里的语句；
  - 嵌套程序；
  - PROGRAM-ID 相同的两个程序，在同一文件里（`~n`）和在两个文件里（`@<unit>`，含嵌套程序、数据、带 `ambiguous` 的 CALLS 和 RUNS、清单、`--jobs 4`、`--program` 报错与 `NAME@<unit>`，以及 `run --coverage --project` 的 id）；
  - 在上层里加入和删除同一 id 的第二个程序（第一个单元 changed、它的键、它的 links，以及与新写的底层相同）；
  - 改一个段落，其他段落的 ID 不变；
  - Shift_JIS 中有两种码位的字符（≒ X'8790' 和 X'81E0'）：只有编码回去得不到的码位才有 `bytes`，来自 copybook 的语句和一个字面量中有两种码位时也一样；只改码位之后的上层；
- 上层：
  - 改源文件；
  - 改 copybook（所有 COPY 它的单元都变，别的不变）；
  - 删文件；
  - 改设置；
  - 被调程序接口变了（其调用方的 links 变；加 `--whole-callers` 时调用方整个变）；
  - 项目没变（列表为空）；
- 摘要级别：没有普通语句、基本块、数据项，每条边都连到文件里的顶点，摘要级别的上层，其他级别的底层被拒绝；
- `apply.sql`：默认不写，任何 `-j` 字节相同，来自 gzip 或纯文本的 upsert；图和 upsert 默认 gzip，`--compress none` 给出同样的行；`--stats`；
- 导入器：把示例项目的 `graph.ndjson.gz`（多段 gzip）导入 ArcadeDB，并执行用 `--apply-sql` 写出的上层 `apply.sql`。使用 `tools/arcadedb.sh` 的容器（`bash tools/arcadedb-test.sh`）；没有 COBALTITE_ARCADEDB 时这些测试被忽略，并显示原因。

## 基于哪些现有分析

导出复用已有的分析，不另写新的。

- **控制流：**
  - 取自 `cobaltite-semantics` 的 flow（`flow.rs`）：语句级图，含 PERFORM、GO TO、ALTER、SQL WHENEVER、CICS HANDLE；
  - 基本块是其中只有一个入口、一个出口的连续步骤；
  - 边的 `case` 从离开的那个语句的短语读出。
  - `cobaltite-ir` 的 IR 有基本块，但只为能整个编译的程序生成，所以不用。
- **使用：** 取自 `uses.rs`（`Program::uses`，每条带其步骤）、它对存储重叠的判断（REDEFINES、66 级、组项）和 MOVE CORRESPONDING 的配对。到达定义（`Definitions`、`DEFINES_INTO`、`REACHES`）在 flow 上根据这些使用计算，是唯一新增的分析。
- **程序之间：**
  - 调用和实参取自 `calls.rs`；
  - 文件、表和容器取自 `dataflow.rs` 和 `embedded.rs`；
  - 列取自 SQL 的解析结果（能给出时）。
- **位置与 COPY 链：**
  - 取自核心的位置和树里的 `copyStatement` 节点；
  - 链取自 API 的 `Expansion` 和 `CopyEntry`。
- **键：** 取自导出索引缓存。
