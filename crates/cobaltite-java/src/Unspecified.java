// Generated from crates/cobaltite-rules/unspecified/*.toml by crates/cobaltite-java/tests/unspecified.rs
// (COBALTITE_WRITE_UNSPECIFIED=1). Do not edit. See docs/unspecified-behaviour.md.

/**
 * Behaviour no manual settles: the decision at each point of the registry for each level, with the
 * texts of cobaltite_rules::unspecified. A translated program resolves the policy when it is
 * translated and asks {@link #decide} with the level of the point.
 */
final class Unspecified {
    private Unspecified() {}

    /** What was decided: accepted, with the value and the text of the warning, or refused with its text. */
    static final class Decision {
        final String code, name, kind, level, value, source, version, text;
        final boolean accepted;

        private Decision(String[] d) {
            code = d[0];
            name = d[1];
            kind = d[2];
            level = d[3];
            accepted = d[4].equals("accept");
            value = d[5];
            source = d[6];
            version = d[7];
            text = d[8];
        }
    }

    /** Code, name, class, level, decision, value, source, version of the source, text. */
    private static final String[][] DECISIONS = {
        {"UDI006", "unspecified.directives.dbspace-mixed-ebcdic", "undefined", "refuse", "refuse", null, null, null, "UDI006 unspecified.directives.dbspace-mixed-ebcdic, undefined: a program compiled with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\" is not settled by the manuals (searched: HRCDRHCDIR2J of Visual COBOL, which calls its behaviour undefined); no level accepts it"},
        {"UDI006", "unspecified.directives.dbspace-mixed-ebcdic", "undefined", "measured", "refuse", null, null, null, "UDI006 unspecified.directives.dbspace-mixed-ebcdic, undefined: a program compiled with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\" is not settled by the manuals (searched: HRCDRHCDIR2J of Visual COBOL, which calls its behaviour undefined); measured was asked, but no source may be measured for MF; no level accepts it"},
        {"UDI006", "unspecified.directives.dbspace-mixed-ebcdic", "undefined", "unguaranteed", "refuse", null, null, null, "UDI006 unspecified.directives.dbspace-mixed-ebcdic, undefined: a program compiled with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\" is not settled by the manuals (searched: HRCDRHCDIR2J of Visual COBOL, which calls its behaviour undefined); unguaranteed was asked, but no choice is recorded; no level accepts it"},
        {"UMQ001", "unspecified.mq.mqlong-byte-order", "unknown", "refuse", "refuse", null, null, null, "UMQ001 unspecified.mq.mqlong-byte-order, unknown: an MQLONG field of an MQI structure where the program declares no binary item of its size is not settled by the manuals (searched: evidence.md, IBM MQ: structures and the Encoding field (ledger T0150): no page states the byte order the MQI takes from COBOL); no level accepts it"},
        {"UMQ001", "unspecified.mq.mqlong-byte-order", "unknown", "measured", "refuse", null, null, null, "UMQ001 unspecified.mq.mqlong-byte-order, unknown: an MQLONG field of an MQI structure where the program declares no binary item of its size is not settled by the manuals (searched: evidence.md, IBM MQ: structures and the Encoding field (ledger T0150): no page states the byte order the MQI takes from COBOL); measured was asked, but no value measured on ibm-mq is recorded; no level accepts it"},
        {"UMQ001", "unspecified.mq.mqlong-byte-order", "unknown", "unguaranteed", "refuse", null, null, null, "UMQ001 unspecified.mq.mqlong-byte-order, unknown: an MQLONG field of an MQI structure where the program declares no binary item of its size is not settled by the manuals (searched: evidence.md, IBM MQ: structures and the Encoding field (ledger T0150): no page states the byte order the MQI takes from COBOL); unguaranteed was asked, but no choice is recorded; no level accepts it"},
        {"URR035", "unspecified.run.byte-order-mf", "unknown", "refuse", "refuse", null, null, null, "URR035 unspecified.run.byte-order-mf, unknown: the byte order of COMP-5 and of the other items in the order of the machine, for Micro Focus is not settled by the manuals (searched: MF-run.toml, byte-order: the order of the machine (HRLHLHCLANU944; pracmp and prwrit of Server Express 4.0 SP2), which no setting of a project names); [unspecified] in cobaltite.toml or --unspecified URR035=<level> accepts it with unguaranteed"},
        {"URR035", "unspecified.run.byte-order-mf", "unknown", "measured", "refuse", null, null, null, "URR035 unspecified.run.byte-order-mf, unknown: the byte order of COMP-5 and of the other items in the order of the machine, for Micro Focus is not settled by the manuals (searched: MF-run.toml, byte-order: the order of the machine (HRLHLHCLANU944; pracmp and prwrit of Server Express 4.0 SP2), which no setting of a project names); measured was asked, but no source may be measured for MF; [unspecified] in cobaltite.toml or --unspecified URR035=<level> accepts it with unguaranteed"},
        {"URR035", "unspecified.run.byte-order-mf", "unknown", "unguaranteed", "accept", "little-endian", null, null, "URR035 unspecified.run.byte-order-mf, unknown: the byte order of COMP-5 and of the other items in the order of the machine, for Micro Focus: little-endian is used, which no manual guarantees (Windows on Intel, which MF-run.toml assumes)"},
    };

    /** The decision at {@code code} for {@code level}: refuse, measured or unguaranteed. */
    static Decision decide(String code, String level) {
        for (String[] d : DECISIONS) {
            if (d[0].equals(code) && d[3].equals(level)) {
                return new Decision(d);
            }
        }
        throw new IllegalStateException(code + " is not in the registry of behaviour no manual settles, which is a defect of Cobaltite");
    }

    /** Prints each decision, one field a line, for the test which compares them with those of Rust. */
    public static void main(String[] args) {
        for (String[] d : DECISIONS) {
            Decision x = decide(d[0], d[3]);
            System.out.println(x.code + "|" + x.name + "|" + x.kind + "|" + x.level + "|" + (x.accepted ? "accept" : "refuse") + "|" + x.value + "|" + x.source + "|" + x.version + "|" + x.text);
        }
    }
}
