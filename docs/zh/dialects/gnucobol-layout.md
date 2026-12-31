# GnuCOBOL 的记录布局

本文是英文版 [`docs/dialects/gnucobol-layout.md`](../../dialects/gnucobol-layout.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

GnuCOBOL 3.2 如何布局记录，`--dialect GC` 遵循这些规则。

相关：[semantic-rules](../execution/semantic-rules.md) · [typedef](typedef.md) · [compatibility](compatibility/README.md) · [文档目录](../README.md#文档目录)

cobc 3.2 在其默认配置（`-std=default`）、64 位下如何布局记录。这就是 `--dialect GC` 所遵循的：大小在 [GC.toml](../../../crates/cobaltite-rules/rules/GC.toml) 中，偏移在 [layout.rs](../../../crates/cobaltite-semantics/src/layout.rs) 中。

- 直接带 88 级的 `PIC X(n) COMP-5` 数据项保持为字符：`MOVE 5` 存入 `5 `（X"3520"），`ADD` 被拒绝，88 级的 `VALUE` 正确（cobc 3.2 实测）。
## 规则

- `COMP`、`BINARY`、`COMP-4`、`COMP-5`：1、2、4 或 8 个字节，取能容纳其数字位的最少字节数。
- `COMP-X`、`COMP-N`：能容纳其数字位的最少字节数，也可以是 3、5、6 或 7。
- `COMP-6`：每个字节两位数字，不带符号。
- 带 `PIC X(n)` 的 `COMP-5`，n 最多为 8：相当于 2、4、7、9、12、14、16 或 18 位数字的数，所以 `PIC X(3) COMP-5` 占 4 个字节。
- `COMP-9` 与 `COMP-1` 相同，`COMP-10` 和 `COMP-15` 与 `COMP-2` 相同。
- 以字符字面量为 `VALUE` 的数据项不需要 PICTURE。
- `PIC LX(10) DEPENDING ON N` 占 10 个字节，无论 `N` 是多少。
- `INDEX` 占 4 个字节，`POINTER` 和 `PROGRAM-POINTER` 占 8 个。
- 对 `DISPLAY`，`PIC 1` 每个位置占一个字节。使用 `USAGE BIT` 时各位置被紧缩，但每个数据项从自己的字节开始。
- 组项上的 `SYNCHRONIZED` 被忽略；其中的数据项不继承它。
- 松弛字节直接放在数据项之前、其组项之内。表的元素在最后一个数据项的位置处填充，该数据项因而移到元素的末尾。
- `SIGNED-LONG`、`UNSIGNED-LONG` 和 `BINARY-C-LONG` 是 C 的 `long`，在 64 位 Windows 上为 4 个字节，在 64 位 Linux 上为 8 个。只用 `GC` 时，它们被报告为不确定。`--rules GC,GC-LP64` 给它们 8 个字节，与 Linux 和 macOS 上相同，`GC,GC-LLP64` 给 4 个，与 Windows 上相同。用 Linux x86-64 上的 cobc 3.2 以及 Windows 上 MSYS2 的 cobc 3.2 测得：此时它们与 `BINARY-DOUBLE` 和 `BINARY-LONG` 相同，带 `SYNCHRONIZED` 时也是如此。

仅凭 cobc 的源代码不足以判断：从中读出的规则在 `PIC 1`、`long` 数据项和组项上的 `SYNCHRONIZED` 方面都是错的，直到实际测量之后才得到纠正。

## 与编译器比较

[compare_layouts.rs](../../../crates/cobaltite-semantics/examples/compare_layouts.rs) 编译并执行随机生成的记录，比较其中数据项的位置：

    cargo run --release -p cobaltite-semantics --example compare_layouts -- \
        --cobc <path of cobc> --seed 77 --programs 25

在 Windows 上，如果 cobc 不是从其自带的 shell 启动，它需要 `COB_CONFIG_DIR`，即其安装目录中的 `share/gnucobol/config` 文件夹。在 12,266 个数据项中没有差异。

## OCCURS DEPENDING ON

另外比较了 11,509 个数据项，使用 `-std=default`、`ibm` 和 `mf`，其中三分之一的记录以这样的表结尾；所有数据项都在应在的位置。但 cobc 3.2 在这些记录的长度上有错误，我们不予遵循：

- 使用 `-std=default` 和 `ibm` 时，它把记录中各数据项的长度相加。所以表之前的松弛字节没有计入长度，带 `REDEFINES` 的数据项被计算两次。对这种记录的 `DISPLAY` 会显示其后面的字节，`MOVE ALL` 会覆盖它们。
- 使用 `-std=ibm` 时，表之后数据项的位置也以同样方式计算，所以那里带 `REDEFINES` 的数据项位于它所重定义的数据项之后。

所以，在带 `REDEFINES` 的记录中表之后还有数据项的程序，不按这些规则执行。表中含有带 `OCCURS DEPENDING ON` 的表的程序也不执行：使用 `-std=ibm` 时，cobc 按其前面各出现都取可能的最大数量来确定一个出现的位置，而按实际的数量来确定该出现中某个数据项的位置。

另一个差异是，使用 `-std=ibm` 时，含有该数字的组项在有内容传送给它时，其长度也只按该数字计算。IBM 的手册说，除非记录中在它之后还有内容，否则它得到其所能容纳的全部内容。

除此之外，使用 `-std=ibm` 时，表之后的数据项随出现次数移动，与 IBM 的编译器相同。使用 `-std=mf` 时，它们保持在为全部出现预留的空间之后，这是 Micro Focus 的默认行为，但在含有这种表的组项之后，它们会移动。使用 `-std=default` 时，表之后不能有任何内容。

## 其他配置

cobc 3.2 的其他 `-std` 也以同样方式测量过：64 位，种子 77 和 4242，各 25 个程序，还有它们的 `-strict` 形式。使用以下规则时没有差异：

| `-std` | `--rules` | 与 `-std=default` 的不同 |
| --- | --- | --- |
| `default`、`cobol2002`、`cobol2014`、`xopen` | `GC` | |
| `ibm` | `GC,GC+IBM` | `BINARY` 和 `COMP` 占 2、4 或 8 个字节 |
| `mf` | `GC,GC+MF` | 二进制数据项占能容纳其数字位的最少字节数，也可以是 3、5、6 或 7；带 `PIC X(n)` 的 `COMP-5` 占 n 个字节；`SYNCHRONIZED` 不在任何数据项之前放松弛字节 |
| `cobol85` | `GC,GC+COBOL85` | `SYNCHRONIZED` 不在任何数据项之前放松弛字节 |
| `mvs`、`realia` | `GC,GC+MVS` | `BINARY` 和 `COMP` 占 2、4 或 8 个字节 |
| `bs2000` | `GC,GC+BS2000` | 布局与 `mvs` 相同；`COMP` 截到 PICTURE，`PERFORM` 与 `-std=default` 一样保持活动并共用一个计数 |
| `acu` | `GC,GC+ACU` | `COMP-1` 是 2 个字节的二进制数据项 |
| `rm` | `GC,GC+RM` | 上面两项都有 |
| `gcos` | `GC,GC+GCOS` | 2、4 或 8 个字节，以及它自己的用法词：`COMP` 是 `COMP-3`，`COMP-1` 是 `BINARY-SHORT`，`COMP-2` 是 `BINARY-LONG`，`COMP-5` 和 `COMP-8` 是 `PACKED-DECIMAL`，`COMP-9` 是 `FLOAT`，`COMP-10` 是 `FLOAT-LONG`，`COMP-15` 是 `FLOAT-EXTENDED` |

程序可以用 `GC,GC+MVS`、`GC,GC+BS2000` 执行，也可以用 `GC,GC+ACU` 和 `GC,GC+RM` 执行，未测量的部分在程序用到时被拒绝：

- `run.accept`，因为两者的 `ACCEPT` 都在屏幕上：从控制台和 `SYSIN` 的 `ACCEPT` 会被拒绝并给出规则名称。
- `GC,GC+ACU` 还拒绝不带 `UPON` 的 `DISPLAY` 和 `DISPLAY UPON CONSOLE`，它们也在屏幕上（`acu-strict.conf` 中 `console-is-crt: yes`；探测程序是用 `-fno-console-is-crt` 运行的）。`DISPLAY UPON SYSOUT` 可以执行。`-std=rm` 是 `console-is-crt: no`。

其余的仍缺少所有程序都需要的规则。

为了测量布局，该工具接受 `--std`，并在它自己的一个配置中把它传给 cobc：该配置包含那个 `-std` 的配置，并写到控制台，因为 `acu` 和 `realia` 否则会在屏幕上显示 `DISPLAY`。它用 `BINARY-DOUBLE UNSIGNED` 和 `ADDRESS OF` 找出数据项的位置，对某些配置不保留的词使用 `-freserved`，并略去 cobc 在该 `-std` 下不能编译的用法。`cobol85` 和 `xopen` 没有 `ADDRESS OF`，所以对它们用 `--words default` 把 `default` 的保留字交给 cobc；它们自己的保留字只有标准的别名。对 `gcos` 这做不到，因为它的词改变了用法的含义。解析器得到的是规则的词。

没有测量 32 位，因为没有 32 位的 cobc。

程序在这些配置下如何执行，是之后用 `cobaltite probe` 的程序测量的（`crates/cobaltite-rules/tests/probe/cobc-3.2-*.txt`）。程序按 `GC+MVS` 执行，`bs2000` 的程序按 `GC+BS2000` 执行；对其他配置，有些规则无法测量，所以程序被拒绝（报错）。尚未做到只在程序需要时才检查这些规则。
