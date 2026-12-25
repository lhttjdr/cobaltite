// The probe of `jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246` (tests/oracle_sjis.rs): the ways to the bytes
// of CHAR data at a database in JA16SJIS through the JDBC thin driver, each with what it gets.
import java.lang.reflect.Field;
import java.sql.*;
import java.util.*;
import oracle.jdbc.*;

public class SjisRaw {
    static Connection c;

    static String hex(byte[] b) {
        if (b == null) return "null";
        StringBuilder s = new StringBuilder();
        for (byte x : b) s.append(String.format("%02X", x));
        return s.length() > 16 ? b.length + " bytes .." + s.substring(s.length() - 8) : s.toString();
    }

    interface Q { String run() throws Exception; }

    static void line(String what, Q q) {
        String r;
        try {
            r = q.run();
        } catch (SQLException e) {
            r = "ORA-" + String.format("%05d", e.getErrorCode()) + " " + String.valueOf(e.getMessage()).split("\n")[0].replaceFirst("^ORA-\\d+: ", "");
        } catch (Exception e) {
            r = e.getClass().getName();
        }
        System.out.println(what + ": " + r);
    }

    /** The first column of the first row of `sql`: its bytes, its text, or by the way `how`. */
    static String one(String sql, String how) throws Exception {
        try (Statement s = c.createStatement()) {
            switch (how) {
                case "define VARBINARY" -> ((OracleStatement) s).defineColumnType(1, Types.VARBINARY);
                case "define BINARY" -> ((OracleStatement) s).defineColumnType(1, Types.BINARY);
                case "define RAW" -> ((OracleStatement) s).defineColumnType(1, OracleTypes.RAW);
                default -> { }
            }
            try (ResultSet r = s.executeQuery(sql)) {
                r.next();
                return switch (how) {
                    case "getBinaryStream" -> hex(r.getBinaryStream(1) == null ? null : r.getBinaryStream(1).readAllBytes());
                    case "getAsciiStream" -> hex(r.getAsciiStream(1) == null ? null : r.getAsciiStream(1).readAllBytes());
                    case "text" -> r.getString(1);
                    default -> hex(r.getBytes(1));
                };
            }
        }
    }

    /** All rows of `sql`, each column by getBytes, or getString for a NUMBER. */
    static String rows(String sql) throws Exception {
        StringBuilder b = new StringBuilder();
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery(sql)) {
            while (r.next()) {
                for (int j = 1; j <= r.getMetaData().getColumnCount(); j++) {
                    b.append(j == 1 ? "" : " ").append(r.getMetaData().getColumnType(j) == Types.NUMERIC ? r.getString(j) : hex(r.getBytes(j)));
                }
                b.append(";");
            }
        }
        return b.toString();
    }

    public static void main(String[] a) throws Exception {
        c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2]);
        String[] codes = {"4182", "82", "418241", "8220", "8790", "ED40"};
        try (Statement s = c.createStatement()) {
            try { s.execute("DROP TABLE CBL_SJIS_RAW"); } catch (SQLException e) { }
            s.execute("CREATE TABLE CBL_SJIS_RAW (K NUMBER, V VARCHAR2(4000), C CHAR(4))");
            for (int k = 0; k < codes.length; k++) {
                String v = "UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('" + codes[k] + "'))";
                s.execute("INSERT INTO CBL_SJIS_RAW VALUES (" + k + ", " + v + ", " + v + ")");
            }
            // 1999 bytes A, X'8790' across the byte 2000, B; and 3999 bytes A and X'82'.
            s.execute("DECLARE r RAW(32767); BEGIN "
                    + "r := UTL_RAW.CONCAT(UTL_RAW.COPIES(HEXTORAW('41'), 1999), HEXTORAW('8790'), HEXTORAW('42')); INSERT INTO CBL_SJIS_RAW VALUES (10, UTL_RAW.CAST_TO_VARCHAR2(r), NULL); "
                    + "r := UTL_RAW.CONCAT(UTL_RAW.COPIES(HEXTORAW('41'), 3999), HEXTORAW('82')); INSERT INTO CBL_SJIS_RAW VALUES (11, UTL_RAW.CAST_TO_VARCHAR2(r), NULL); "
                    + "INSERT INTO CBL_SJIS_RAW VALUES (12, NULL, NULL); END;");
        }
        // The driver: what it gets for the column itself.
        for (int k = 0; k < 2; k++) {
            String q = "SELECT V FROM CBL_SJIS_RAW WHERE K = " + k;
            for (String how : new String[] {"getBytes", "define VARBINARY", "define BINARY", "define RAW", "getBinaryStream", "getAsciiStream"}) {
                line(codes[k] + " " + how, () -> one(q, how));
            }
        }
        List<String> names = new ArrayList<>();
        for (Field f : OracleConnection.class.getFields()) {
            String n = f.getName();
            if (n.startsWith("CONNECTION_PROPERTY_") && !n.endsWith("_DEFAULT") && f.getType() == String.class && (n.contains("CHAR") || n.contains("NLS") || n.contains("CONVER"))) {
                names.add(String.valueOf(f.get(null)));
            }
        }
        Collections.sort(names);
        System.out.println("properties: " + names);
        line("JDBCDriverCharSetId 832", () -> {
            Properties p = new Properties();
            p.setProperty("user", a[1]);
            p.setProperty("password", a[2]);
            p.setProperty("JDBCDriverCharSetId", "832");
            try (Connection d = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], p); Statement s = d.createStatement();
                    ResultSet r = s.executeQuery("SELECT V FROM CBL_SJIS_RAW WHERE K = 0")) {
                r.next();
                return hex(r.getBytes(1));
            }
        });
        // The server: the bytes as a RAW, or as the text of DUMP.
        for (int k = 0; k < codes.length; k++) {
            String w = " FROM CBL_SJIS_RAW WHERE K = " + k;
            line(codes[k] + " CAST_TO_RAW", () -> one("SELECT UTL_RAW.CAST_TO_RAW(V)" + w, "getBytes"));
            line(codes[k] + " CHAR(4) CAST_TO_RAW", () -> one("SELECT UTL_RAW.CAST_TO_RAW(C)" + w, "getBytes"));
            line(codes[k] + " STRING_TO_RAW", () -> one("SELECT UTL_I18N.STRING_TO_RAW(V)" + w, "getBytes"));
            line(codes[k] + " DUMP", () -> one("SELECT DUMP(V, 16)" + w, "text"));
        }
        line("NULL CAST_TO_RAW", () -> one("SELECT UTL_RAW.CAST_TO_RAW(V) FROM CBL_SJIS_RAW WHERE K = 12", "getBytes"));
        line("NUMBER CAST_TO_RAW", () -> one("SELECT UTL_RAW.CAST_TO_RAW(12.5) FROM DUAL", "getBytes"));
        // More than 2000 bytes: RAW has 2000 in SQL; SUBSTRB makes the half of a character a blank; DUMP takes bytes.
        String l = " FROM CBL_SJIS_RAW WHERE K = ";
        line("2002 LENGTHB", () -> one("SELECT LENGTHB(V)" + l + 10, "text"));
        line("2002 CAST_TO_RAW", () -> one("SELECT UTL_RAW.CAST_TO_RAW(V)" + l + 10, "getBytes"));
        line("2002 UTL_RAW.SUBSTR", () -> one("SELECT UTL_RAW.SUBSTR(UTL_RAW.CAST_TO_RAW(V), 1999, 4)" + l + 10, "getBytes"));
        line("2002 SUBSTRB to 2000", () -> one("SELECT UTL_RAW.CAST_TO_RAW(SUBSTRB(SUBSTRB(V, 1, 2000), 1999))" + l + 10, "getBytes"));
        line("2002 SUBSTRB from 2001", () -> one("SELECT UTL_RAW.CAST_TO_RAW(SUBSTRB(V, 2001))" + l + 10, "getBytes"));
        line("2002 DUMP 1999 4", () -> one("SELECT DUMP(V, 16, 1999, 4)" + l + 10, "text"));
        line("2002 DUMP 2002 1000", () -> one("SELECT DUMP(V, 16, 2002, 1000)" + l + 10, "text"));
        line("2002 DUMP 2003 1000", () -> one("SELECT DUMP(V, 16, 2003, 1000)" + l + 10, "text"));
        line("4000 getBytes", () -> one("SELECT V" + l + 11, "getBytes"));
        line("4000 DUMP 3999 1000", () -> one("SELECT DUMP(V, 16, 3999, 1000)" + l + 11, "text"));
        line("4000 DUMP 1 1300 length", () -> one("SELECT LENGTH(DUMP(V, 16, 1, 1300))" + l + 11, "text"));
        line("4000 DUMP 1 1400 length", () -> one("SELECT LENGTH(DUMP(V, 16, 1, 1400))" + l + 11, "text"));
        // A query in a WITH whose column aliases name its columns, so that the outer query has each as a RAW.
        String[] wrapped = {
            "WITH W (C1, C2, C3) AS (SELECT V, V, K FROM CBL_SJIS_RAW WHERE K = 0) SELECT UTL_RAW.CAST_TO_RAW(C1), UTL_RAW.CAST_TO_RAW(C2), C3 FROM W",
            "WITH W (C1) AS (SELECT V FROM CBL_SJIS_RAW WHERE K < 3 ORDER BY K DESC) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W",
            "WITH W (C1) AS (WITH X AS (SELECT V FROM CBL_SJIS_RAW WHERE K = 1) SELECT V FROM X) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W",
            "WITH W (C1) AS (SELECT V FROM CBL_SJIS_RAW WHERE K = 0 UNION ALL SELECT V FROM CBL_SJIS_RAW WHERE K = 1) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W",
            "WITH W (C1, C2, C3) AS (SELECT * FROM CBL_SJIS_RAW WHERE K = 4) SELECT C1, UTL_RAW.CAST_TO_RAW(C2), UTL_RAW.CAST_TO_RAW(C3) FROM W",
            "WITH W (C1) AS (SELECT V FROM CBL_SJIS_RAW WHERE K < 3 ORDER BY K FETCH FIRST 2 ROWS ONLY) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W",
            "WITH W (C1) AS (SELECT V FROM CBL_SJIS_RAW WHERE K = 0 FOR UPDATE) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W",
            "WITH W (C1) AS (SELECT V FROM CBL_SJIS_RAW WHERE K = 0) SELECT UTL_RAW.CAST_TO_RAW(C1) FROM W FOR UPDATE",
        };
        for (int i = 0; i < wrapped.length; i++) {
            String q = wrapped[i];
            line("WITH " + i, () -> rows(q));
        }
        line("described", () -> {
            try (PreparedStatement p = c.prepareStatement("SELECT * FROM CBL_SJIS_RAW WHERE K = ?")) {
                ResultSetMetaData m = p.getMetaData();
                StringBuilder b = new StringBuilder();
                for (int j = 1; j <= m.getColumnCount(); j++) b.append(j == 1 ? "" : " ").append(m.getColumnTypeName(j)).append("(").append(m.getPrecision(j)).append(")");
                return b.toString();
            }
        });
        line("WITH bound", () -> {
            try (PreparedStatement p = c.prepareStatement("WITH W (C1, C2) AS (SELECT V, K FROM CBL_SJIS_RAW WHERE K = ?) SELECT UTL_RAW.CAST_TO_RAW(C1), C2 FROM W")) {
                p.setInt(1, 1);
                try (ResultSet r = p.executeQuery()) {
                    r.next();
                    return hex(r.getBytes(1)) + " " + r.getInt(2);
                }
            }
        });
        // Blocks and RETURNING: an OUT VARCHAR2 is no RAW; UTL_RAW.CAST_TO_RAW in the block, or in RETURNING, gives the bytes.
        line("block CAST_TO_RAW", () -> {
            try (CallableStatement p = c.prepareCall("DECLARE v VARCHAR2(4000); BEGIN SELECT V INTO v FROM CBL_SJIS_RAW WHERE K = 0; ? := UTL_RAW.CAST_TO_RAW(v); END;")) {
                p.registerOutParameter(1, Types.VARBINARY);
                p.execute();
                return hex(p.getBytes(1));
            }
        });
        line("block VARCHAR2 as VARBINARY", () -> {
            try (CallableStatement p = c.prepareCall("BEGIN SELECT V INTO ? FROM CBL_SJIS_RAW WHERE K = 0; END;")) {
                p.registerOutParameter(1, Types.VARBINARY);
                p.execute();
                return hex(p.getBytes(1));
            }
        });
        line("RETURNING CAST_TO_RAW", () -> {
            try (OraclePreparedStatement p = (OraclePreparedStatement) c.prepareStatement("UPDATE CBL_SJIS_RAW SET K = 20 WHERE K = 1 RETURNING UTL_RAW.CAST_TO_RAW(V) INTO ?")) {
                p.registerReturnParameter(1, Types.VARBINARY);
                p.executeUpdate();
                try (ResultSet r = p.getReturnResultSet()) {
                    r.next();
                    return hex(r.getBytes(1));
                }
            }
        });
        // The other way: bytes sent as a RAW and made a VARCHAR2 by the server.
        line("sent CAST_TO_VARCHAR2", () -> {
            StringBuilder b = new StringBuilder();
            byte[][] sent = {{(byte) 0x87, (byte) 0x90}, {0x41, (byte) 0x82}, {(byte) 0x82}};
            for (int k = 0; k < sent.length; k++) {
                try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_SJIS_RAW (K, V) VALUES (?, UTL_RAW.CAST_TO_VARCHAR2(?))")) {
                    p.setInt(1, 30 + k);
                    p.setBytes(2, sent[k]);
                    p.execute();
                }
                b.append(k == 0 ? "" : " ").append(one("SELECT UTL_RAW.CAST_TO_RAW(V) FROM CBL_SJIS_RAW WHERE K = " + (30 + k), "getBytes"));
            }
            return b.toString();
        });
        try (Statement s = c.createStatement()) {
            s.execute("DROP TABLE CBL_SJIS_RAW");
        }
        c.close();
    }
}
