# Design principles

- **Fix the defect, not the symptom.** A fallback that only keeps errors from showing is not acceptable. Fix the gap at its source and add a test. Use a safety net only to find gaps, drive its hits to zero, and say openly what is still not handled.
- **Refuse what is unknown.** When the interpreter or a back end cannot do something exactly, it says so and executes nothing.
- **Java stays pure Java.** Where Java needs rules the Rust runtime has (first case: EXEC SQL), write a second implementation in Java, not JNI or a helper process. Cross-check tests run the same programs through both and compare byte for byte; a new interpreter test is picked up by Java or listed as not yet with a reason.
- **Pro*COBOL runs against a real Oracle database first** (ODPI-C / the `oracle` crate; JDBC in Java); the description-file mock stays for tests without a database. The PL/SQL interpreter is second and optional: `[database] kind = "oracle" | "oracle:23"`, `connect`, `plsql = "database" | "interpreter" | "mock"`; the interpreter needs a versioned kind. Its SQL goes to the database or the mock, no SQL engine of our own. Built from the PL/SQL Language Reference of each version; IvorySQL PL/iSQL and orafce only as structure hints.
- **Pro*COBOL strict mode and reserved words** come from Oracle's SQL Language Reference of each version.
- **Old names are not supported** (`koopa.toml`, `KOOPA_*` for settings). Koopa stays in the attribution, the licence, `KOOPA_JAVA`, `testdata/koopa` and the XML root `<koopa>`.
