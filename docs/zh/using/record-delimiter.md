# `RECORD DELIMITER` 使程序停止时

Micro Focus 程序因 `UFI053` 被拒绝时，应了解的内容。

相关：[该点](../unspecified-behaviour.md) · [全部文档](../README.md)

**如果 `RECORD DELIMITER IS LINE-SEQUENTIAL` 或 `BINARY-SEQUENTIAL` 可能改变文件的种类，程序就会停止。** 旧版 Cobaltite 忽略该子句，不给出任何提示。

## 哪些程序受影响

- 方言：不带版本的 `MF`、`MF:VC-4.0` 及以后的所有版本，以及 `MF:LEVEL-19` 及以后。在 Visual COBOL 3.0 及更早的版本中该子句不起作用，因此没有变化。其他方言不受影响。
- 文件是顺序文件，`ORGANIZATION` 写的是 `SEQUENTIAL`，或没有写。
- 子句写的种类与文件的不同：记录顺序文件写了 `LINE-SEQUENTIAL`，或者因 `SEQUENTIAL"LINE"` 或 `RM` 指令而成为行顺序的文件写了 `BINARY-SEQUENTIAL`。

程序在运行之前被拒绝，即使它从不打开该文件。消息中有文件名：

```text
not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F
```

Micro Focus 从 4.0 起的页面互相矛盾。该子句的页面说它是指定文件组织的另一种方法（HRLHLHPDF209）。RM/COBOL 的该子句的页面说，只有使用 `DIALECT"RM"` 时才如此（GUID-C343BC7C）；8.0 和 11.0 中关于 RM/COBOL 程序的页面也说，没有该指令时它不指定文件组织（GUID-DE0AF376）。

## 示例

```cobol
       identification division.
       program-id. delim.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat"
             record delimiter is line-sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       procedure division.
       main-paragraph.
           open output f.
           move "ab" to r.
           write r.
           move "c" to r.
           write r.
           close f.
           stop run.
```

| 文件的子句 | UNIX 上的 `f.dat` |
| --- | --- |
| `record delimiter is line-sequential` | 因 `UFI053` 被拒绝 |
| 同上，并使用 `--unspecified UFI053=unguaranteed` | `ab  c   ` |
| `organization is line sequential` | `ab`、`c`，各占一行 |
| `organization is record sequential` | `ab  c   ` |

## 怎么办

- 用 `ORGANIZATION` 写明文件的种类，并去掉 `RECORD DELIMITER`。Micro Focus 也这样建议（GUID-DE0AF376）。从已有的文件可以看出应写哪一种：行顺序文件有换行符，记录顺序文件没有。
- 如果不改程序而要得到旧的结果，可以让该子句不起作用。这时程序会运行，并给出警告：

```sh
cobaltite run --dialect MF --unspecified UFI053=unguaranteed delim.cbl
```

## 相关的拒绝

`ORGANIZATION BINARY SEQUENTIAL` 与指令 `SEQUENTIAL"ADVANCING"` 同时使用时，因 `UFI054` 被拒绝，因为没有页面说明以哪一个为准。如果是记录顺序文件，请写 `ORGANIZATION RECORD SEQUENTIAL`，或使用 `--unspecified UFI054=unguaranteed`，这时文件为记录顺序文件。以前能运行的程序不受影响。
