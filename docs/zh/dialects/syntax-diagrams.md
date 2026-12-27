# 语法图

这里各语言参考的每张语法图都转写成一个规格，测试据此造句：拥有该图的各版本的级别都必须接受这些句子，其他级别和 `FLAG` 必须报告它们没有的语法。

相关：[compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [文档目录](../README.md#文档目录)

| 方言 | 版本 | 已转写（最新版本） | 规格 |
| --- | --- | --- | --- |
| [Micro Focus](syntax-diagrams/mf.md) | 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 654/654 | 852 |
| [Micro Focus, level 12](syntax-diagrams/mf12.md) | 4.0SP2, 5.0, 5.1 | 9/9 | 11 |
| [IBM Enterprise COBOL](syntax-diagrams/ibm.md) | 4.2, 5.2, 6.1, 6.2, 6.3, 6.4 | 298/300 | 315 |
| [Fujitsu NetCOBOL](syntax-diagrams/fujitsu.md) | 10.2, 10.5, 11.0, 11.1, 12.2 | 575/575 | 598 |
| [RM/COBOL](syntax-diagrams/rm.md) | 12 | 335/335 | 328 |
| [Hitachi COBOL2002](syntax-diagrams/hitachi.md) | 04-70 | 348/348 | 348 |
| [ACUCOBOL-GT](syntax-diagrams/acucobol.md) | 8.1.3, 9.0, 9.1, 10.0, 10.1, 10.2 | 275/275 | 275 |
| [OpenESQL](syntax-diagrams/openesql.md) | 2.1, 2.2, 2.3, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 65/65 | 87 |

“已转写”是最新版本中有规格的语法图数，占全部语法图的比例；各方言的页面还列出旧版本。规格的格式见[语法图的 README](../../../crates/cobaltite-parser/tests/diagrams/README.md)；严格模式如何使用它们，见 [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4)。

由 `crates/cobaltite-parser/tests/diagrams.rs` 的测试 `syntax_diagram_overview_is_current` 生成，请勿手工编辑： `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
