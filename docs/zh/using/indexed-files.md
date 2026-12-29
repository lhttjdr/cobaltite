# 索引文件及其键（Micro Focus）

程序写的键与创建索引文件时的键不同时，`OPEN` 会怎样；以及怎样重新创建现有文件，使这种不一致能被发现。

相关：[兼容性](../dialects/compatibility/README.md) · [Java 写出的索引文件](java-files.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [所有文档](../README.md)

**Micro Focus 程序创建的索引文件，开头有一份键的记录。用其他键打开它的程序得到文件状态 39（HRLHLPDF613U907、HRCDRHCDIR3Z）。没有这份记录的文件照原样读取，只有当其中的记录与键矛盾时才能发现键不同。**

- 创建文件时写入这份记录：`OPEN OUTPUT`、带 `GIVING` 的 `SORT` 或 `MERGE`，以及对不存在的 `OPTIONAL` 文件的 `OPEN I-O` 或 `EXTEND`。
- **现有文件不会被改成带有键记录的文件**，`OPEN I-O` 或 `EXTEND` 也不会。所以在重新创建文件之前，下面所说的情况都不会发生。
- `run`、编译后的程序和转换为 Java 的程序写出并读取相同的文件。
- 其他方言的程序创建的文件没有这份记录。它们能读取带有记录的文件，并保留该记录。
- 如果文件的第一行是 `cobaltite indexed file 2`，或者在某个键有 [`SUPPRESS`](sparse-keys.md) 时是 `cobaltite indexed file 3`，在某个键由几部分组成时是 `cobaltite indexed file 4`，它就带有这份记录；用 `head -c 24 <文件>` 可以看到。

## 谁会受影响

下列程序对带有键记录的文件和不带键记录的文件有不同的结果。

| 程序 | 没有键记录的文件 | 有键记录的文件 | 怎么做 |
| --- | --- | --- | --- |
| 写的键较少或较多，键的位置或长度不同，或者某个键的 `DUPLICATES` 或 `SUPPRESS` 只在文件或程序一方有 | `OPEN` 得到 00；两个记录与键矛盾时得到 39 | 39 | 按文件写出全部键。键较少时也可以用 `NOKEYCHECK`；写了文件中没有的键时，结果因版本而异：见[下文](#nokeycheck) |
| 固定记录长度不同 | 文件长度是其倍数时得到 00 | 39 | 使用文件的记录长度 |
| 记录有多种长度，最短或最长的长度不同 | 00 | 拒绝：`UFI045` | 使用文件的长度，或接受该点 |
| Micro Focus、IBM 或 ISO 的程序以 `ORGANIZATION SEQUENTIAL` 或 `RELATIVE` 读取该文件 | `SEQUENTIAL`：各个记录 | 39 | 以 `INDEXED` 和 `ACCESS SEQUENTIAL` 打开 |
| 以 `LINE SEQUENTIAL` 读取 | 把内容当作行 | Micro Focus：拒绝，`UFI046`；IBM 和 ISO：39 | 同上 |
| 有 `NOKEYCHECK`，并且记录键不同 | 00；记录与键矛盾时拒绝 | 00，在第一个使用记录键而没有写出它的语句处拒绝：`URR055` | 写文件的记录键 |
| 有 `NOKEYCHECK`，并且有文件中没有的副键 | 00，用它 `READ` 能找到记录 | 在写出它的 `READ` 或 `START` 处得到 39；在 Object COBOL 4.1、Net Express 3 和 Server Express 2.0 中 `OPEN` 时得到 39 | 按文件写这个副键，或用带有该键的程序重新创建文件 |
| COBOL 3.2 的程序，`isam_open_key_check=FALSE`（默认值），并且键不同 | 00；记录与键矛盾时拒绝 | 拒绝：`URR054` | 写出全部键，或设为 `TRUE` 以得到 39 |
| IBM 或 ISO 的程序，键或记录长度不同 | 00；记录与键矛盾时得到 39 | 39 | 写文件的键 |
| GnuCOBOL 的程序，键或记录长度不同 | 同上 | 拒绝：`UFI047` | 同上 |
| GnuCOBOL 的程序以 `SEQUENTIAL` 或 `LINE SEQUENTIAL` 打开它 | 各个记录，或把内容当作行 | 拒绝：`UFI049`；`measured` 时读到各个字节，前面是文件头，与 cobc 3.2 相同 | 以 `INDEXED` 和 `ACCESS SEQUENTIAL` 打开 |
| GnuCOBOL 的程序以 `RELATIVE` 打开它 | 39 | 拒绝：`UFI047` | 同上 |
| 两个运行同时打开该文件，键不同 | 退出码 3，`the two do not describe its records in the same way` | 第二个得到 39 | 两个程序写相同的键 |

- 副键相同而顺序不同、名称不同、同一位置的键类别不同，都算相同的键：`OPEN` 得到 00。
- 没有 `FILE STATUS` 项时，39 使运行以 `opening F (f.dat) failed with the status 39` 结束。
- **直接读取文件字节的工具**，例如与预期文件的比较、其他产品的工具、`CBL_READ_FILE`，会在前面看到这份记录。请给这样的工具一份顺序文件的副本，由以索引文件方式读取该文件的程序写出。
- **旧版本的 Cobaltite 和它们转换出的类**不认识这份记录。作为索引文件打开时得到 39；作为顺序文件打开时，会把这份记录当作数据读取，并且没有任何消息。使用同一个文件的所有程序请采用同一个版本，并重新转换为 Java。
- 键的记录被截断或不可能正确时，Micro Focus 的程序得到 9/041，即 `X"3929"`，“索引文件损坏”。IBM 或 ISO 的程序得到 39，GnuCOBOL 的程序被拒绝：`UFI047`。请重新创建该文件，或使用备份。

如果程序或选项中写了 `KEYCHECK`，打开没有键记录的文件时会提示一次，说明无法进行所要求的检查：

```text
warning: the keys of F (f.dat) cannot be checked, as KEYCHECK asks (HRCDRHCDIR3Z): the file does not have the record of its keys, which one has that a program of Micro Focus makes here with OPEN OUTPUT: docs/using/indexed-files.md
```

## `NOKEYCHECK`

使用 `NOKEYCHECK` 时，程序可以写与文件不同的键。文件的键保持不变：`WRITE` 也会保持程序没有写出的键的顺序和唯一性。

- `READ` 或 `START` 用 `KEY` 写出文件中没有的键时，得到 39（HRCDRHCDIR3Z）。
- 在 Object COBOL 4.1、Net Express 3 和 Server Express 2.0 中，只有键的数量不检查：文件中没有的键在 `OPEN` 时就得到 39。所以键的位置或长度不同时，`NOKEYCHECK` 在这些版本中没有帮助：请按文件写这个键；如果是副键，也可以不写。

## 文件处理器配置文件

`extfh.cfg` 可以包含 `IDXFORMAT` 和 `KEYCHECK`，它们同时也是指令。在 Server Express 和 Net Express（包括级别 11 和 12）中，**文件优先于指令**；从 Enterprise Developer 2.1（级别 16）起，程序的 `IDXFORMAT` 优先。写出的 `KEYCHECK=ON` 与 `NOKEYCHECK` 哪个优先，只有前两者有定论。

| 程序 | 以前 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| Server Express、Net Express：带有 `IDXFORMAT"0"`、`IDXFORMAT"8"` 或 `FILETYPE"0"`，而 `extfh.cfg` 中是其他格式 | 程序按指令运行 | 开始时被拒绝，退出码 3 | 从 `extfh.cfg` 中去掉 `IDXFORMAT`，或设为 `0` 或 `8` |
| Object COBOL 4.1：同样的情况，指令为 `IDXFORMAT"0"` | 同上 | 开始时被拒绝 | 同上，或在程序中使用 `IDXFORMAT"8"` |
| COBOL 3.2 及更早、级别 13 到 15：同样的情况 | 同上 | 开始时被拒绝：`UFI050` | 同上，或使用 `--unspecified UFI050=unguaranteed`，这时以指令为准 |
| Server Express、Net Express：带有 `NOKEYCHECK`，而 `extfh.cfg` 的 `[XFH-DEFAULT]` 之下有 `KEYCHECK=ON` | 键不同：00 | 键不同：`OPEN` 返回 39 | 去掉这一行，或写出文件的键 |
| 同样的一行在某个文件或文件夹的标签之下 | 键不同：00 | 开始时被拒绝 | 同上 |
| 其他所有版本，包括 Visual COBOL 和 Enterprise Developer：带有 `NOKEYCHECK`，而 `extfh.cfg` 的任一标签之下有 `KEYCHECK=ON` | 键不同：00 | 开始时被拒绝：`UFI051` | 从 `extfh.cfg` 中去掉 `KEYCHECK`，因为 `ON` 就是默认值；或使用 `--unspecified UFI051=unguaranteed`，这时以指令为准 |

只涉及带有打开索引文件的语句的程序。`run`、编译的程序和 Java 的行为相同。

**由旧版本 Cobaltite 翻译成 Java 的程序**会忽略这些项，请重新翻译。之后，`extfh.cfg` 中有以下内容时，程序也会像 `run` 一样在开始时停止，由 Java 代码启动、不经过 `main` 时也是如此：

- `0` 和 `8` 以外的格式（程序没有指令时也一样）、`KEYCHECK=OFF`、无效的值：删除该行，或写成 `IDXFORMAT=8`、`KEYCHECK=ON`
- 第一个标签之前的选项：移到 `[XFH-DEFAULT]` 等标签之下
- 用小写字母书写的这两个名称：改用大写字母
- 缺少 `]` 的标签：写成 `[名称]`
- 既不是标签也不是选项的行（例如注释），以及不是 UTF-8 的文件：删除该行，并以 UTF-8 保存文件

例如，使用 `--dialect MF:SX-4.0-SP2` 时，带有 `$set idxformat"0"` 的程序遇到这个 `extfh.cfg`

```ini
[XFH-DEFAULT]
IDXFORMAT=3
```

会在第一条语句之前停止：`not supported: opening FA, an indexed file, as the file handler configuration file extfh.cfg has IDXFORMAT=3 under [XFH-DEFAULT]`。消息的结尾是 `the file wins over the directive IDXFORMAT, which the program has (mgdirs of Server Express). Take IDXFORMAT out of the file, or set it to 0 or 8`。

## `IDXFORMAT"21"` 和 `FILETYPE"21"`

从 2.2 Update 2 起，带有其中之一的程序可以运行。它的索引文件与没有该指令时相同，不是 RM/COBOL 的文件，错误输出对每个文件提示一次。带有 RM/COBOL 标记的文件被拒绝，并保持原样。使用 `FILETYPE"21"` 时，所有文件的状态都是 RM/COBOL 的状态：[面向 RM/COBOL 的文件](rm-files.md)。

## 重新创建现有文件

1. 用下面这样的程序复制文件。**两个文件都要写出您的程序的全部键，包括副键**：新文件记录的是这个程序写出的键。
2. 用新文件替换旧文件。

```cobol
       identification division.
       program-id. renew.
       environment division.
       input-output section.
       file-control.
           select old-file assign to "old.dat"
               organization indexed access dynamic
               record key old-key
               alternate record key old-name with duplicates.
           select new-file assign to "new.dat"
               organization indexed access dynamic
               record key new-key
               alternate record key new-name with duplicates.
       data division.
       file section.
       fd old-file.
       01 old-record.
          03 old-key      pic x(2).
          03 old-name     pic x(2).
          03 filler       pic x(2).
       fd new-file.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 at-end          pic x value "n".
       procedure division.
           open input old-file output new-file
           move low-values to old-name
           start old-file key >= old-name
               invalid key move "y" to at-end
           end-start
           if at-end = "n"
               read old-file next at end move "y" to at-end end-read
           end-if
           perform until at-end = "y"
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **没有副键**：去掉两处 `alternate record key`、`start` 语句，以及第一个 `read` 外面的 `if`。
- **一个带 `DUPLICATES` 的副键**：按该键（这里是 `old-name`）读取旧文件。这样键值相同的记录保持当初写入的顺序。
- **两个或更多带 `DUPLICATES` 的副键**：没有一种复制顺序能在所有情况下保持全部这些键的重复记录的顺序。请按顺序重要的那个键读取。如果不止一个键的顺序重要，就让文件保持没有键记录的状态。

## 有第二个名称的文件（硬链接）

在 UNIX 上，相对文件或索引文件的所有名称都得到 `CLOSE` 写入的内容（HRLHLHPDFA07：`OPEN` 的表针对文件）。

| | 旧 | 新 |
| --- | --- | --- |
| 程序通过一个名称修改文件 | 另一个名称保留旧记录 | 两个名称都有这一修改 |
| 两个运行用不同的名称打开它 | 两者都能打开，各自丢失对方的修改 | 第二个得到状态 9/065 |
| 同上，但两者都有 `LOCK MODE`、`SHARING` 或 `AUTOLOCK` | 同上 | 拒绝第二个 `OPEN`：请在两个程序中使用同一名称 |

怎么办：硬链接不是备份。请做真正的副本（用 `cp`，不要用 `ln` 或 `cp -l`）。详见[执行说明](../dialects/compatibility/execution.md)。

## 没有写完的文件

在两种情况下，`CLOSE` 在原处写入相对文件或索引文件，而不是写成新文件：文件有第二个名称（硬链接），或者程序无法在其文件夹中建立文件。如果运行在写入途中被终止，或者磁盘出错，文件中会混有旧内容和新内容。此后每个 `OPEN` 都会让程序停止，所有方言都如此：

```text
not supported: OPEN INPUT of the file F (data): a run was broken off while it wrote the file where it is, or is writing it now, so it can have parts of its old and its new content; the file was not opened. All of the new content is in /data/data.4711.whole. Copy that over the file (cp /data/data.4711.whole data, which keeps other names of the file), or delete /data/data.4711.whole to go on with the file as it is
```

- **采用那次运行的修改**：按消息所说，用 `cp` 把副本复制到文件上。不要用 `mv`：文件的其他名称会保留损坏的内容。下一次 `OPEN` 会删除副本。
- **按文件现状继续**：删除副本。文件可能已损坏。
- 副本在文件旁边；如果文件夹不允许程序写入，则在 `/var/tmp` 中。只有运行该程序的用户能读取它。
- 请尽快使用或删除 `/var/tmp` 中的副本。许多系统会自动删除那里的旧文件（systemd：30 天后）。副本消失后不再有这条消息，损坏的文件会被直接打开，没有任何提示。
- 其他用户可以用 `/var/tmp` 中的文件阻止 `OPEN`。这时消息会给出该用户，并说明 `not from that of this run, root or the owner of the file, and everybody can make files in /var/tmp`：在把任何内容复制到文件上之前，请先询问该用户。请把有多个名称的数据文件放在程序可以写入的文件夹中：这样副本就在文件旁边。

| | 旧 | 新 |
| --- | --- | --- |
| 不可写的文件夹中的文件，其 `CLOSE` 被中断 | 能打开，但记录缺失或混杂，或得到 9/041 | 以此消息拒绝 |

如果无法建立副本，写入文件之前会有警告：`is written where it is; if that is broken off, it has parts of its old and its new content`。

不同容器中的运行、使用 `PrivateTmp` 的服务，以及通过 NFS 共享文件的主机没有共同的 `/var/tmp`。它们无法通过文件的不同名称互相发现：在这些环境中请使用同一名称。
