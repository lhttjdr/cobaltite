# 構文図

ここにある言語リファレンスの構文図は、それぞれ一つの仕様に書き写してあり、テストはそこから文を作ります。その図を持つ版の各レベルはそれを受け付け、ほかのレベルと `FLAG` は持たない構文を報告しなければなりません。

関連：[compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [文書の目次](../README.md#文書の目次)

| 方言 | 版 | 転記済み（最新版） | 仕様 |
| --- | --- | --- | --- |
| [Micro Focus](syntax-diagrams/mf.md) | 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 654/654 | 852 |
| [Micro Focus, level 12](syntax-diagrams/mf12.md) | 4.0SP2, 5.0, 5.1 | 9/9 | 11 |
| [IBM Enterprise COBOL](syntax-diagrams/ibm.md) | 4.2, 5.2, 6.1, 6.2, 6.3, 6.4 | 298/300 | 315 |
| [Fujitsu NetCOBOL](syntax-diagrams/fujitsu.md) | 10.2, 10.5, 11.0, 11.1, 12.2 | 575/575 | 598 |
| [RM/COBOL](syntax-diagrams/rm.md) | 12 | 335/335 | 328 |
| [Hitachi COBOL2002](syntax-diagrams/hitachi.md) | 04-70 | 348/348 | 348 |
| [ACUCOBOL-GT](syntax-diagrams/acucobol.md) | 8.1.3, 9.0, 9.1, 10.0, 10.1, 10.2 | 275/275 | 275 |
| [OpenESQL](syntax-diagrams/openesql.md) | 2.1, 2.2, 2.3, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 65/65 | 87 |

「転記済み」は、構文である最新版の図のうち仕様を持つものの数です。各方言のページには古い版もあります。仕様の形式は[構文図の README](../../../crates/cobaltite-parser/tests/diagrams/README.md)に、厳格モードでの使い方は [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4) にあります。

`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください： `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
