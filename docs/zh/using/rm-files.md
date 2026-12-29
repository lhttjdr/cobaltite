# 面向 RM/COBOL 的 Micro Focus 程序的文件

Micro Focus 程序在 `FILETYPE"21"` 下得到什么状态，以及 `INTEROP=RM`、`SELECT` 中的 `CODE-SET` 和 `CLOSE WITH NO REWIND` 的作用。

相关：[索引文件](indexed-files.md) · [手册没有定论的行为](../unspecified-behaviour.md) · [全部文档](../README.md)

## `FILETYPE"21"` 下的文件状态

**使用 `FILETYPE"21"` 时，所有文件的 `FILE STATUS` 项都得到 RM/COBOL 的状态**（BKCGCGRMSCS003），从 Enterprise Developer 2.3 起。单独的 `IDXFORMAT"21"` 不改变状态。

| 没有该指令 | 有该指令 | 情况 |
| --- | --- | --- |
| 9/065 | `93` | 文件被别处占用 |
| 9/068 | `99` | 记录被别处锁定 |
| 39、44 | `98` | 键或记录长度与文件的不同 |
| 35、37、38、41、42、43、46 到 49 | 相同 | |

`93`、`98` 和 `99` 是两个字符，因此程序可以与 `"93"` 比较。9/065 的第二个字节是一个数。

**Micro Focus 的列表并不包含所有状态。对于列表中没有的两位数字状态，例如 10、22、30 或 34，Cobaltite 保持没有该指令时的值。这是我们对该页面的理解：** RM/COBOL 自己也有这些状态，含义相同（User's Guide 12，附录 A）。文件得到 30 或 34 时，错误输出对该文件提示一次。

对于磁盘已满（9/007）、文件夹不存在（9/009）、文件末尾的记录不完整（9/018）、把文件夹当作文件打开（9/021）、对打开的文件执行 `DELETE FILE`（9/029）、索引文件损坏（9/041）、管道断开（9/042）和对相对记录 0 执行 `WRITE`（9/129），没有页面给出 RM/COBOL 的状态。运行在那里以 `UFI061` 结束。使用 `--unspecified UFI061=unguaranteed` 时，该项得到 RM/COBOL 自身的状态（User's Guide 12，附录 A）：

| 错误 | 没有该指令时 | `unguaranteed` |
| --- | --- | --- |
| 磁盘已满，顺序文件 | 9/007 | `34` |
| 磁盘已满，相对文件或索引文件 | 9/007 | `24` |
| 会创建文件的 `OPEN`，文件夹不存在 | 9/009 | `35` |
| 文件末尾的记录不完整 | 9/018 | `98` |
| 对文件夹执行 `OPEN OUTPUT` | 9/021 | `30`，我们的推断 |
| 对打开的文件执行 `DELETE FILE` | 9/029 | `41` |
| 索引文件损坏 | 9/041 | `98` |
| 管道断开 | 9/042 | `30`，我们的推断 |
| 对相对记录 0 执行 `WRITE` | 9/129 | `24` |

附录中没有管道断开，也没有以文件夹代替文件的情况；操作系统的错误在那里是 30。

### 示例

```cobol
       identification division.
       program-id. rmstat.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat" file status is s.
           select g assign to "f.dat" file status is t.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       fd g.
       01 q             pic x(4).
       working-storage section.
       01 s             pic xx.
       01 t             pic xx.
       procedure division.
       main-paragraph.
           open output f.
           open input g.
           display s "/" t.
           close f.
           stop run.
```

| 选项 | 显示 |
| --- | --- |
| 无 | `00/9A` |
| `--directives 'FILETYPE"21"'` | `00/93` |

`9A` 就是 9/065：编号为 65 的字节是字母 `A`。

### 以前能运行的程序

| 程序 | 旧 | 新 | 怎么办 |
| --- | --- | --- | --- |
| 有 `FILETYPE"21"`，但该文件既没有 `FILE STATUS` 也没有 `USE` 过程，因文件被占用而结束 | `failed with the status 9/065` | `failed with the status 9/051` | 只有消息不同。请修改查找旧文字的地方。记录被锁定时是 `9/057`，不再是 `9/068`；键或长度不同时是 `9/056`，不再是 `39` 和 `44` |
| 与另一个程序共用一个 `EXTERNAL` 文件；一个有 `FILETYPE"21"`，另一个没有，并且没有该指令的程序对该文件有 `FILE STATUS` | 运行 | 调用第二个程序时拒绝：`not supported: the option FILETYPE"21", by which the statuses are those of RM/COBOL is not the same for the EXTERNAL file …`；Java 在翻译时拒绝：`not supported in Java: the EXTERNAL file …, as its description is not the same in all programs` | 让使用该文件的所有程序都有该指令，或都没有 |

`9/051` 就是 `93`：消息把第二个字符写成其字节的编号（BKCGCGRMSCS003）。

### 仍然拒绝的情况

- 2.2 Update 2 中 `FILE STATUS` 与 `FILETYPE"21"` 同时使用：该版本的页面对这些状态只写了 `COBFSTATCONV`。
- 2.2 Update 2 及以前 `FILE STATUS` 与 `RM` 同时使用。
- `SELECT` 之后的 `FILETYPE` 是另一个值：请在 `SELECT` 之前设定。
- 带有 `FILE STATUS` 的 `EXTERNAL` 文件，而各程序的 `FILETYPE"21"` 不同：请让所有程序一致。

## `extfh.cfg` 中的 `INTEROP=RM`

使用 `INTEROP=RM` 时，文件由 RM/COBOL 的文件处理器处理（GUID-D5474B13）。它在任何标签之下都有效，并且优先于 `IDXFORMAT`。

| 程序打开的文件 | 结果 |
| --- | --- |
| 记录顺序，记录长度相同 | 运行；字节相同 |
| 行顺序，或用于打印机 | 运行开始时拒绝：`UFI062` |
| 记录长度可变的记录顺序文件、相对文件、索引文件 | 运行开始时拒绝 |

翻译成 Java 的程序以前不读取 `INTEROP`。现在它们与 `run` 和编译后的程序一样停止：

| `extfh.cfg` 中的行 | Java，旧 | Java，新 | 怎么办 |
| --- | --- | --- | --- |
| `INTEROP=ACU` | 忽略，程序运行 | 运行开始时拒绝：`what INTEROP=ACU does is not done here (GUID-D5474B13)` | 去掉这一行 |
| `INTEROP=RM`，并且程序打开上表中被拒绝的文件 | 忽略，程序运行 | 运行开始时拒绝：`not supported: opening F, a relative file, as the file handler configuration file …` | 去掉这一行 |

要让文件保持为 Micro Focus 的文件，请从 `extfh.cfg` 中去掉这一行。`INTEROP=ACU` 被拒绝。其他任何值（例如小写的 `rm`）都被忽略，与页面所述一致。

## `SELECT` 中的 `CODE-SET`

只有使用 `DIALECT"RM"` 时才有这个子句（GUID-B364669E）。没有该方言时，程序在运行前被拒绝：请把子句移到 `FD`。

## 行顺序文件的 `CLOSE ... WITH NO REWIND`

程序会运行，并关闭文件。Micro Focus 的编译器只对记录顺序文件提供该短语（HRLHLHPDF807），对行顺序文件只在 `DIALECT"RM"` 下接受（sjz1742952238557）。`check` 用警告 `FIL002` 说明这一点。请删除该短语。
