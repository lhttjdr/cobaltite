# Micro Focus 各版本的名字

Micro Focus 的版本该怎么写；设置中是旧形式的名字（如 `MF:2.3U2`）时该改成什么。

相关：[版本之间的差别](../dialects/dialect-versions.md) · [规则文件](../execution/semantic-rules.md) · [全部文档](../README.md)

**设置中有旧名字时会被拒绝，不检查、不翻译、不执行任何程序。请换成消息中给出的名字。** 受影响的只有 `MF:` 后面带版本的名字：单独的 `MF` 表示最新版本，其他方言的名字不变。

| 名字在哪里 | 消息 |
| --- | --- |
| 命令行的 `--dialect` | `Unknown dialect: MF:2.3U2. It is now called MF:VC-2.3-U2.` |
| `cobaltite.toml` 中 `[source]` 或 `[[override]]` 下的 `dialect` | `unknown version in dialect = "MF:2.3U2", it is now called "MF:VC-2.3-U2"` |
| `cobaltite.toml` 中 `[source]` 或 `[[override]]` 下的 `syntax` | ``unknown syntax `MF:2.3U2`, it is now called `MF:VC-2.3-U2` `` |
| 规则文件中的 `syntax` | `syntax is MF:2.3U2, which is now called MF:VC-2.3-U2` |
| 自己编写的语法文件（`--grammars`，或 `cobaltite.toml` 中 `[parser]` 下的 `grammars`）中的标记 | ``unknown dialect `MF<2.3U1`, it is now called `MF<VC-2.3-U1` `` |

- 输出中的名字也是新形式。读取这些名字的程序要作同样的修改：
  - `detect` 和 `dialects` 的列表；
  - `export` 和索引的 JSON 中的 `storage_unknown`，它列出存储规则已知的版本；
  - 提到版本的消息，例如存储规则未知、某个版本没有某个函数。
- 自己编写的语法文件中，表示产品的标记使用新名字，如 `MF<VC-2.3-U1`；表示级别的标记仍是数字，如 `MF>=19`。

## 示例

在 `cobaltite.toml` 中：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2"
```

在命令行中：

```sh
cobaltite check --dialect MF:VC-2.3-U2 PROG.cbl
```

## 新旧名字对照

第一个连字符之前是产品：`OC` 是 Object COBOL，`NE` 是 Net Express，`SX` 是 Server Express，`VC` 是 Visual COBOL 和 Enterprise Developer。`LEVEL` 是指令 `MFLEVEL` 的级别，有产品具有该级别时，它代表其中最新的一个：`MF:LEVEL-18` 就是 `MF:VC-2.3-U2`。不区分大小写。

未列出的补丁，例如 `MF:NE-5.1-WP7` 或 `MF:VC-2.3-U2-HF07`，按它之前的发行版处理，并给出警告。如何添加补丁及其改变的内容，或添加自己的发行版，见[自己的规则文件](rule-files.md#未列出的补丁)。

| 产品 | 旧名字 | 新名字 |
| --- | --- | --- |
| COBOL 3.2 | `MF:3.2` | `MF:COBOL-3.2` |
| Object COBOL 4.1 | `MF:OC4.1` | `MF:OC-4.1` |
| Net Express 3.0 | `MF:NE3.0` | `MF:NE-3.0` |
| Net Express 3.1 | `MF:NE3.1` | `MF:NE-3.1` |
| Server Express 2.0 | `MF:SX2.0` | `MF:SX-2.0` |
| Server Express 2.2 | `MF:SX2.2` | `MF:SX-2.2` |
| Net Express 4.0 | `MF:NE4.0` | `MF:NE-4.0` |
| Server Express 4.0 SP1 | `MF:SX4.0SP1` | `MF:SX-4.0-SP1` |
| Server Express 4.0 SP2 | `MF:SX4.0SP2` | `MF:SX-4.0-SP2` |
| Net Express 5.0 | `MF:NE5.0` | `MF:NE-5.0` |
| Server Express 5.0 | `MF:SX5.0` | `MF:SX-5.0` |
| Net Express 5.1 | `MF:NE5.1` | `MF:NE-5.1` |
| Enterprise Developer 2.1 | `MF:2.1` | `MF:VC-2.1` |
| Visual COBOL 和 Enterprise Developer 2.2 | `MF:2.2` | `MF:VC-2.2` |
| Visual COBOL 和 Enterprise Developer 2.2 Update 1 | `MF:2.2U1` | `MF:VC-2.2-U1` |
| Visual COBOL 和 Enterprise Developer 2.2 Update 2 | `MF:2.2U2` | `MF:VC-2.2-U2` |
| Visual COBOL 和 Enterprise Developer 2.3 | `MF:2.3` | `MF:VC-2.3` |
| Visual COBOL 和 Enterprise Developer 2.3 Update 1 | `MF:2.3U1` | `MF:VC-2.3-U1` |
| Visual COBOL 和 Enterprise Developer 2.3 Update 2 | `MF:2.3U2` | `MF:VC-2.3-U2` |
| Visual COBOL 和 Enterprise Developer 3.0 | `MF:3.0` | `MF:VC-3.0` |
| Visual COBOL 和 Enterprise Developer 4.0 | `MF:4.0` | `MF:VC-4.0` |
| Visual COBOL 和 Enterprise Developer 5.0 | `MF:5.0` | `MF:VC-5.0` |
| Visual COBOL 和 Enterprise Developer 6.0 | `MF:6.0` | `MF:VC-6.0` |
| Visual COBOL 和 Enterprise Developer 7.0 | `MF:7.0` | `MF:VC-7.0` |
| Visual COBOL 和 Enterprise Developer 8.0 | `MF:8.0` | `MF:VC-8.0` |
| Visual COBOL 和 Enterprise Developer 9.0 | `MF:9.0` | `MF:VC-9.0` |
| Visual COBOL 和 Enterprise Developer 10.0 | `MF:10.0` | `MF:VC-10.0` |
| Visual COBOL 和 Enterprise Developer 11.0 | `MF:11.0` | `MF:VC-11.0` |
| Visual COBOL 和 Enterprise Developer 12.0 | `MF:12.0` | `MF:VC-12.0` |
| `MFLEVEL` 的级别 | `MF:1` 至 `MF:24` | `MF:LEVEL-1` 至 `MF:LEVEL-24` |
