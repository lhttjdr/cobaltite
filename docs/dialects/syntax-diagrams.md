# Syntax diagrams

Each syntax diagram of the Language References here is transcribed once into a specification, from which the tests make sentences: each level of the versions which have the diagram must take them, and the other levels and `FLAG` must report what they do not have.

Related: [compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [all docs](../README.md)

| Dialect | Versions | Transcribed (newest version) | Specifications |
| --- | --- | --- | --- |
| [Micro Focus](syntax-diagrams/mf.md) | 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 654/654 | 852 |
| [Micro Focus, level 12](syntax-diagrams/mf12.md) | 4.0SP2, 5.0, 5.1 | 9/9 | 11 |
| [IBM Enterprise COBOL](syntax-diagrams/ibm.md) | 4.2, 5.2, 6.1, 6.2, 6.3, 6.4 | 298/300 | 315 |
| [Fujitsu NetCOBOL](syntax-diagrams/fujitsu.md) | 10.2, 10.5, 11.0, 11.1, 12.2 | 575/575 | 598 |
| [RM/COBOL](syntax-diagrams/rm.md) | 12 | 335/335 | 328 |
| [Hitachi COBOL2002](syntax-diagrams/hitachi.md) | 04-70 | 348/348 | 348 |
| [ACUCOBOL-GT](syntax-diagrams/acucobol.md) | 8.1.3, 9.0, 9.1, 10.0, 10.1, 10.2 | 275/275 | 275 |
| [OpenESQL](syntax-diagrams/openesql.md) | 2.1, 2.2, 2.3, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 | 65/65 | 87 |

Transcribed counts the diagrams of the newest version which have a specification, of all which are syntax; the pages of the dialects add the older versions. The format of the specifications is in the [README of the diagrams](../../crates/cobaltite-parser/tests/diagrams/README.md); what strict mode does with them, in [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4).

Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
