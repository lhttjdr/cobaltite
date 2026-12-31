//! The calls of the X/Open interfaces XATMI and TX with `[opentp1]` (crates/cobaltite-description/src/opentp1/xatmi.rs and
//! tx.rs). PCBL… are pages of 3000-3-D55-A0, PROG… of プログラム作成の手引 3000-3-D51-A0, DEFI… of システム定義.

use super::*;

/// The areas of the calls, from the built-in copy files of PCBL0165 and PCBL0179. They are before [`AREAS`], whose SHORT
/// stays the last area.
const X_AREAS: &str = "\
01 SHOW PIC S9(3) SIGN LEADING SEPARATE.
01 SHOW-2 PIC S9(3) SIGN LEADING SEPARATE.
01 SHOW-3 PIC S9(3) SIGN LEADING SEPARATE.
01 SHOW-4 PIC 9.
01 SHOW-5 PIC S9(3) SIGN LEADING SEPARATE.
01 TX-RETURN-STATUS.
   COPY TXSTATUS.
01 TX-INFO-AREA.
   COPY TXINFDEF.
01 SVCDEF-REC.
   COPY TPSVCDEF.
01 IT-REC.
   COPY TPTYPE.
01 IN-REC PIC X(20) VALUE 'WORLD'.
01 OT-REC.
   COPY TPTYPE.
01 OUT-REC PIC X(10) VALUE SPACES.
01 STATUS-REC.
   COPY TPSTATUS.
01 SVCRET-REC.
   COPY TPSVCRET.
";

/// The areas have no VALUE in the copy files: all numbers 0, so the flags TPBLOCK, TPTRAN, TPTIME, TPNOSIGRSTRT and TPCHANGE.
pub(super) const CLEAR: &str = "    INITIALIZE TX-INFO-AREA SVCDEF-REC IT-REC OT-REC STATUS-REC\n        SVCRET-REC\n    MOVE ZERO TO TX-STATUS\n";

pub(super) fn with_x_areas(program: String) -> String {
    program.replacen("WORKING-STORAGE SECTION.\n", &format!("WORKING-STORAGE SECTION.\n{}", fixed(X_AREAS)), 1)
}

impl Place {
    /// As [`Place::run_programs`], with the areas of the X/Open calls in `main.cbl`, which are cleared first.
    fn run_x(&self, options: &[&str], description: &str, procedure: &str, others: &[String]) -> (i32, String, String) {
        let names: Vec<String> = (0..others.len()).map(|i| format!("p{i}.cbl")).collect();
        others.iter().zip(&names).for_each(|(text, name)| self.write(name, text));
        self.write("in.toml", description);
        self.write("main.cbl", &with_x_areas(program(&format!("{CLEAR}{procedure}"))));
        let arguments: Vec<&str> = RUN[..1].iter().chain(options).chain(&RUN[1..]).copied().chain(names.iter().map(String::as_str)).collect();
        shown(self.command(&arguments).output().unwrap())
    }

    /// [`Place::run_x`] and the same program compiled; compares as `run_both_programs`.
    pub(super) fn run_x_both(&self, options: &[&str], description: &str, procedure: &str, others: &[String]) -> (i32, String, String) {
        let interpreted = self.run_x(options, description, procedure, others);
        let names: Vec<String> = (0..others.len()).map(|i| format!("p{i}.cbl")).collect();
        let mut files = vec!["main.cbl"];
        files.extend(names.iter().map(String::as_str));
        let Some(_binary) = self.compile_both(options, &files) else { return interpreted };
        let compiled = self.run_compiled();
        assert_eq!((interpreted.0, &interpreted.1), (compiled.0, &compiled.1), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        assert_eq!(self.without_assumed(&interpreted.2), self.without_assumed(&compiled.2), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        interpreted
    }
}

/// A call of TX with the status only; displays the program and TX-STATUS.
pub(super) fn tx(name: &str) -> String {
    format!("    CALL '{name}' USING TX-RETURN-STATUS\n    MOVE TX-STATUS TO SHOW\n    DISPLAY '{name} ' SHOW\n")
}

/// TXSETTRANCTL and the others, with a value in an item of TX-INFO-AREA.
pub(super) fn tx_set(name: &str, item: &str, value: i32) -> String {
    format!("    MOVE {value} TO {item}\n    CALL '{name}' USING TX-INFO-AREA TX-RETURN-STATUS\n    MOVE TX-STATUS TO SHOW\n    DISPLAY '{name} {value} ' SHOW\n")
}

/// TXINFORM; displays TX-STATUS, FORMAT-ID, TRANSACTION-CONTROL, TRANSACTION-TIMEOUT and TRANSACTION-STATE.
pub(super) fn inform() -> String {
    "    CALL 'TXINFORM' USING TX-INFO-AREA TX-RETURN-STATUS\n    MOVE TX-STATUS TO SHOW\n    MOVE FORMAT-ID TO SHOW-2\n    MOVE TRANSACTION-CONTROL TO SHOW-3\n    MOVE TRANSACTION-TIMEOUT TO SHOW-5\n    MOVE TRANSACTION-STATE TO SHOW-4\n    DISPLAY 'TXINFORM ' SHOW ' ' SHOW-2 ' ' SHOW-3 ' ' SHOW-5 ' '\n        SHOW-4\n".into()
}

/// The record which TPCALL sends: its type, subtype and LEN.
pub(super) fn send(kind: &str, sub: &str, len: i32) -> String {
    format!("    MOVE {} TO REC-TYPE OF IT-REC\n    MOVE {} TO SUB-TYPE OF IT-REC\n    MOVE {len} TO LEN OF IT-REC\n", literal(kind), literal(sub))
}

/// TPCALL of a service with room for `room` bytes; displays TP-STATUS, APPL-RETURN-CODE, LEN, TPTYPE-STATUS, the record and
/// its type, which were 0, `room`, 0, `----------` and `kind`.
fn tpcall_as(service: &str, room: i32, kind: &str, label: &str) -> String {
    format!(
        "    MOVE '{service}' TO SERVICE-NAME\n    MOVE {room} TO LEN OF OT-REC\n    MOVE {} TO REC-TYPE OF OT-REC\n    MOVE SPACES TO SUB-TYPE OF OT-REC\n    MOVE ZERO TO TPTYPE-STATUS OF OT-REC APPL-RETURN-CODE\n    MOVE ALL '-' TO OUT-REC\n    CALL 'TPCALL' USING SVCDEF-REC IT-REC IN-REC\n        OT-REC OUT-REC STATUS-REC\n    MOVE TP-STATUS TO SHOW\n    MOVE APPL-RETURN-CODE TO SHOW-2\n    MOVE LEN OF OT-REC TO SHOW-3\n    MOVE TPTYPE-STATUS OF OT-REC TO SHOW-4\n    DISPLAY '{label} '\n        SHOW ' ' SHOW-2 ' ' SHOW-3 ' ' SHOW-4 ' ['\n        OUT-REC '] ' REC-TYPE OF OT-REC\n        SUB-TYPE OF OT-REC(1:4)\n",
        literal(kind)
    )
}

pub(super) fn tpcall(service: &str, label: &str) -> String {
    tpcall_as(service, 10, "", label)
}

/// What [`tpcall`] displays where OTPTYPE-REC and ODATA-REC did not change.
pub(super) fn unchanged(label: &str, status: i32) -> String {
    format!("{label} {status:+04} +000 +010 0 [----------]             \n")
}

/// A service program of XATMI: no parameters, and TPSVCSTART first, which displays what it gives.
fn x_service(name: &str, procedure: &str) -> String {
    x_service_with(name, "PROCEDURE DIVISION.\n", &format!("{START}{procedure}"))
}

fn x_service_with(name: &str, header: &str, procedure: &str) -> String {
    let linkage = "LINKAGE SECTION.\n01 L-IN PIC X(20).\n";
    with_x_areas(fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(4) VALUE 0.\n{AREAS}{linkage}{header}{CLEAR}{procedure}")))
}

/// TPSVCSTART with room for 8 bytes; displays TP-STATUS, LEN, TPTYPE-STATUS, the record, SERVICE-NAME, TPTRAN-FLAG and the type.
const START: &str = "\
    MOVE SPACES TO IN-REC
    MOVE 8 TO LEN OF IT-REC
    CALL 'TPSVCSTART' USING SVCDEF-REC IT-REC IN-REC STATUS-REC
    MOVE TP-STATUS TO SHOW
    MOVE LEN OF IT-REC TO SHOW-2
    MOVE TPTYPE-STATUS OF IT-REC TO SHOW-4
    MOVE TPTRAN-FLAG TO SHOW-3
    DISPLAY '  START ' SHOW ' ' SHOW-2 ' ' SHOW-4 ' ['
        IN-REC(1:8) '] ' SERVICE-NAME(1:6) ' ' SHOW-3 ' '
        REC-TYPE OF IT-REC SUB-TYPE OF IT-REC(1:4)
";

/// The copy file TPRETURN with the names of the areas here.
const COPY_RETURN: &str = "    COPY TPRETURN REPLACING TPSVCRET-REC BY SVCRET-REC\n        TPTYPE-REC BY OT-REC DATA-REC BY OUT-REC.\n";

/// Ends the service program with the copy file TPRETURN: TP-RETURN-VAL, APPL-CODE and the record `HELLO     ` of a type.
fn give(value: i32, code: i32, kind: &str, sub: &str, len: i32) -> String {
    format!(
        "    MOVE {value} TO TP-RETURN-VAL\n    MOVE {code} TO APPL-CODE\n    MOVE {} TO REC-TYPE OF OT-REC\n    MOVE {} TO SUB-TYPE OF OT-REC\n    MOVE {len} TO LEN OF OT-REC\n    MOVE 'HELLO' TO OUT-REC\n{COPY_RETURN}",
        literal(kind),
        literal(sub)
    )
}

/// TPSUCCESS with 5 bytes of X_OCTET.
fn hello() -> String {
    give(0, 7, "X_OCTET", "", 5)
}

/// `[[opentp1.xatmi-services]]` of the group XG.
fn x_services(all: &[(&str, &str)]) -> String {
    all.iter().map(|(name, rest)| format!("[[opentp1.xatmi-services]]\ngroup = \"XG\"\nname = \"{name}\"\n{rest}\n")).collect()
}

/// A record of X_COMMON with 10 bytes, and services with service programs which take X_OCTET.
fn x_programs(all: &[(&str, &str)]) -> String {
    let services: Vec<(&str, String)> = all.iter().map(|(name, program)| (*name, format!("accepts = [\"X_OCTET\"]\nprogram = \"{program}\""))).collect();
    let services: Vec<(&str, &str)> = services.iter().map(|(n, r)| (*n, r.as_str())).collect();
    format!("{TRANSACTIONS}{EXPIRES}{RECORD}{}", x_services(&services))
}

/// What XATMI needs of the system definition (PROG0190).
const EXPIRES: &str = "trn-expiration-time = 180\n";

const RECORD: &str = "[[opentp1.records]]\nsubtype = \"acct\"\nlength = 10\n";

/// The calls of TX and their TX-STATUS: TXOPEN before CBLDCRPC('OPEN    ') gives TX-ERROR (PROG0197). With
/// atomic_update=Y no TXOPEN is needed (PROG0196). TXBEGIN in a transaction, TXCLOSE in one, TXCOMMIT and TXROLLBACK outside
/// one give TX-PROTOCOL-ERROR (PCBL0180, PCBL0181, PCBL0182, PCBL0185), and so does every call but TXOPEN and TXCLOSE after
/// TXCLOSE. TXINFORM gives 1 in a transaction and 0 outside, with FORMAT-ID -1 (PCBL0183, PCBL0179). With TX-CHAINED
/// the end of a transaction begins the next one; 2 gives TX-EINVAL (PCBL0188). TXSETCOMMITRET takes 0; 1 gives
/// TX-NOT-SUPPORTED, 2 TX-EINVAL (PCBL0186). TXSETTIMEOUT takes 0 and more (PCBL0187). TXOPEN can be repeated (PCBL0184).
/// CBLDCLCK locks in such a transaction (PCBL0069).
pub(super) fn tx_calls_procedure() -> String {
    let get = || lck("GET", "LCK-GET", "GET");
    [
        tx("TXOPEN"),
        rpc1("OPEN", "OPEN"),
        inform(),
        tx("TXCOMMIT"),
        tx("TXROLLBACK"),
        tx("TXBEGIN"),
        tx("TXBEGIN"),
        tx("TXCLOSE"),
        get(),
        inform(),
        "    MOVE GTRID-LENGTH TO SHOW\n    MOVE BRANCH-LENGTH TO SHOW-2\n    DISPLAY SHOW ' ' SHOW-2 ' ' XID-DATA(1:33) '.'\n".into(),
        tx("TXCOMMIT"),
        get(),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 1),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 2),
        inform(),
        tx("TXBEGIN"),
        tx("TXCOMMIT"),
        inform(),
        "    DISPLAY XID-DATA(1:16)\n".into(),
        tx("TXROLLBACK"),
        inform(),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 0),
        tx("TXROLLBACK"),
        inform(),
        tx_set("TXSETCOMMITRET", "COMMIT-RETURN", 0),
        tx_set("TXSETCOMMITRET", "COMMIT-RETURN", 1),
        tx_set("TXSETCOMMITRET", "COMMIT-RETURN", 2),
        tx_set("TXSETTIMEOUT", "TRANSACTION-TIMEOUT", 30),
        tx_set("TXSETTIMEOUT", "TRANSACTION-TIMEOUT", -1),
        inform(),
        "    MOVE COMMIT-RETURN TO SHOW\n    DISPLAY 'COMMIT-RETURN ' SHOW\n".into(),
        tx("TXCLOSE"),
        tx("TXBEGIN"),
        "    CALL 'TXINFORM' USING TX-INFO-AREA TX-RETURN-STATUS\n    MOVE TX-STATUS TO SHOW\n    DISPLAY 'TXINFORM ' SHOW\n".into(),
        tx_set("TXSETTIMEOUT", "TRANSACTION-TIMEOUT", 5),
        tx("TXCLOSE"),
        tx("TXOPEN"),
        tx("TXOPEN"),
        tx("TXBEGIN"),
        tx("TXROLLBACK"),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat()
}

#[test]
fn tx_calls_pcbl0179_to_pcbl0188_prog0196_prog0197() {
    let p = Place::new("tx");
    let (code, out, messages) = p.run_x(&[], TRANSACTIONS, &tx_calls_procedure(), &[]);
    let expected = "TXOPEN -006\nOPEN 00000\nTXINFORM +000 -001 +000 +000 0\nTXCOMMIT -005\nTXROLLBACK -005\nTXBEGIN +000\nTXBEGIN -005\nTXCLOSE -005\nGET 00000\n\
                    TXINFORM +001 +000 +000 +000 0\n+016 +016 00000000000000010000000000000001 .\nTXCOMMIT +000\nGET 00455\n\
                    TXSETTRANCTL 1 +000\nTXSETTRANCTL 2 -008\nTXINFORM +000 -001 +001 +000 0\nTXBEGIN +000\nTXCOMMIT +000\nTXINFORM +001 +000 +001 +000 0\n0000000000000003\n\
                    TXROLLBACK +000\nTXINFORM +001 +000 +001 +000 0\nTXSETTRANCTL 0 +000\nTXROLLBACK +000\nTXINFORM +000 -001 +000 +000 0\n\
                    TXSETCOMMITRET 0 +000\nTXSETCOMMITRET 1 +001\nTXSETCOMMITRET 2 -008\nTXSETTIMEOUT 30 +000\nTXSETTIMEOUT -1 -008\nTXINFORM +000 -001 +000 +030 0\nCOMMIT-RETURN +000\n\
                    TXCLOSE +000\nTXBEGIN -005\nTXINFORM -005\nTXSETTIMEOUT 5 -005\nTXCLOSE +000\nTXOPEN +000\nTXOPEN +000\nTXBEGIN +000\nTXROLLBACK +000\nCLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// Without the transaction attribute the UAP has to call TXOPEN, and with it needs no attribute, also for CBLDCDAM
/// (PROG0196). The initial timeout is `trn-expiration-time` (PCBL0187). What a transaction of TX changes in a DAM file goes to
/// the file with TXCOMMIT, and not with TXROLLBACK (PCBL0048); one left open at the end is committed (PROG0060).
#[test]
fn txopen_without_the_attribute_prog0196_prog0060_pcbl0187_pcbl0048() {
    let p = Place::new("tx-attribute").with_files();
    let write = |c: char, block: u32| [fill(c), dam("WRIT", "", &[(block, 0)], "WRIT")].concat();
    let procedure = [
        rpc1("OPEN", "OPEN"),
        tx("TXBEGIN"),
        tx("TXOPEN"),
        inform(),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        tx("TXBEGIN"),
        write('x', 1),
        tx("TXCOMMIT"),
        tx("TXBEGIN"),
        write('y', 2),
        tx("TXROLLBACK"),
        tx("TXBEGIN"),
        write('z', 3),
    ]
    .concat();
    let description = files_with("atomic-update = false\ntrn-expiration-time = 180\n");
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &[]);
    let expected = "OPEN 00000\nTXBEGIN -005\nTXOPEN +000\nTXINFORM +000 -001 +000 +180 0\nDAM OPEN 00000\n\
                    TXBEGIN +000\nWRIT 00000\nTXCOMMIT +000\nTXBEGIN +000\nWRIT 00000\nTXROLLBACK +000\nTXBEGIN +000\nWRIT 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "0x2z456789");
}

/// TPCALL of services which the description answers (PCBL0168, PCBL0165). TPOK and TPESVCFAIL set the record, its type, LEN and
/// APPL-RETURN-CODE; an answer longer than LEN is cut, with TPTRUNCATE; one without data leaves ODATA-REC. X_COMMON has the
/// length of its record whatever LEN is. With the other statuses nothing changes. A wrong flag, no SERVICE-NAME, LEN 0 of
/// OTPTYPE-REC and a negative LEN give TPEINVAL. A type which the service does not take gives TPESYSTEM (note 4), also a type of
/// X_C_TYPE, or one which is LOW-VALUES or has a space before it: only SPACES is no type. A service with `void` takes no type, and X_OCTET also with LEN 0 (PCBL0017). With TPNOCHANGE another
/// type gives TPEOTYPE.
pub(super) fn tpcall_case() -> (String, String) {
    let status = |s: &str| format!("accepts = [\"ALL\"]\nstatus = \"{s}\"");
    let statuses = ["TPENOENT", "TPEOS", "TPEPROTO", "TPESVCERR", "TPETIME"].map(|s| (s, status(s)));
    let mut all: Vec<(&str, &str)> = vec![
        ("GREET", "accepts = [\"X_OCTET\"]\nanswer = \"HELLO\"\nappl-code = 7"),
        ("LONG", "accepts = [\"ALL\"]\nanswer-hex = \"4142434445464748494A4B4C\""),
        ("FAILS", "accepts = [\"X_OCTET\"]\nanswer = \"NO\"\nfail = true\nappl-code = -3"),
        ("EMPTY", "accepts = [\"X_OCTET\"]\nanswer = \"\"\nappl-code = 1"),
        ("ACCOUNT", "accepts = [\"X_COMMON acct\"]\nanswer = \"0123456789\"\ntype = \"X_COMMON acct\""),
        ("VOID", "accepts = []\nanswer = \"OK\""),
        ("SYSTEM", "accepts = [\"ALL\"]\nstatus = \"TPESYSTEM\"\nrollback-only = false"),
    ];
    all.extend(statuses.iter().map(|(n, r)| (*n, r.as_str())));
    let description = format!("format = 1\n[opentp1]\n{RECORD}{}", x_services(&all));
    let flag = |item: &str, value: i32, call: String| format!("    MOVE {value} TO {item}\n{call}    MOVE 0 TO {item}\n");
    let octet = send("X_OCTET", "", 5);
    let procedure = [
        rpc1("OPEN", "OPEN"),
        octet.clone(),
        tpcall("GREET", "GREET"),
        tpcall("LONG", "LONG"),
        tpcall_as("GREET", 3, "", "SHORT"),
        tpcall("FAILS", "FAILS"),
        tpcall("EMPTY", "EMPTY"),
        tpcall("SYSTEM", "SYSTEM"),
        ["TPENOENT", "TPEOS", "TPEPROTO", "TPESVCERR", "TPETIME"].map(|s| tpcall(s, s)).concat(),
        ["TPBLOCK-FLAG", "TPTRAN-FLAG", "TPTIME-FLAG", "TPSIGRSTRT-FLAG", "TPNOCHANGE-FLAG"].map(|f| flag(f, 2, tpcall("GREET", f))).concat(),
        flag("TPBLOCK-FLAG", 1, flag("TPTIME-FLAG", 1, flag("TPSIGRSTRT-FLAG", 1, tpcall("GREET", "IGNORED FLAGS")))),
        tpcall(" ", "NO NAME"),
        tpcall_as("GREET", 0, "", "LEN 0"),
        send("X_OCTET", "", -1),
        tpcall("GREET", "LEN -1"),
        octet.clone(),
        flag("TPNOCHANGE-FLAG", 1, tpcall_as("GREET", 10, "X_OCTET", "SAME TYPE") + &tpcall("GREET", "OTHER TYPE")),
        tpcall("ACCOUNT", "X_OCTET TO ACCOUNT"),
        send("X_COMMON", "acct", 0),
        tpcall("ACCOUNT", "ACCOUNT"),
        tpcall("GREET", "X_COMMON TO GREET"),
        tpcall("VOID", "X_COMMON TO VOID"),
        send("X_COMMON", "none", 0),
        tpcall("ACCOUNT", "OTHER SUBTYPE"),
        send("X_C_TYPE", "acct", 5),
        tpcall("LONG", "X_C_TYPE"),
        send(" X_OCTE", "", 5),
        tpcall("GREET", "SPACE BEFORE"),
        "    MOVE LOW-VALUES TO REC-TYPE OF IT-REC\n".into(),
        tpcall("GREET", "LOW-VALUES"),
        send("", "", 5),
        tpcall("GREET", "NO DATA"),
        tpcall("VOID", "NO DATA TO VOID"),
        send("X_OCTET", "", 0),
        tpcall("VOID", "LEN 0 TO VOID"),
    ]
    .concat();
    (description, procedure)
}

#[test]
fn tpcall_answered_by_the_description_pcbl0168_pcbl0165_pcbl0017() {
    let p = Place::new("tpcall");
    let (description, procedure) = tpcall_case();
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &[]);
    let octet = "X_OCTET     ";
    let greeted = |label: &str| format!("{label} +000 +007 +005 0 [HELLO-----] {octet}\n");
    let void = |label: &str| format!("{label} +000 +000 +002 0 [OK--------] {octet}\n");
    let expected = [
        "OPEN 00000\n".to_string(),
        greeted("GREET"),
        format!("LONG +000 +000 +010 1 [ABCDEFGHIJ] {octet}\nSHORT +000 +007 +003 1 [HEL-------] {octet}\nFAILS +011 -003 +002 0 [NO--------] {octet}\nEMPTY +000 +001 +000 0 [----------]             \n"),
        unchanged("SYSTEM", 12),
        unchanged("TPENOENT", 6),
        unchanged("TPEOS", 7),
        unchanged("TPEPROTO", 9),
        unchanged("TPESVCERR", 10),
        unchanged("TPETIME", 13),
        ["TPBLOCK-FLAG", "TPTRAN-FLAG", "TPTIME-FLAG", "TPSIGRSTRT-FLAG", "TPNOCHANGE-FLAG"].map(|f| unchanged(f, 4)).concat(),
        greeted("IGNORED FLAGS"),
        unchanged("NO NAME", 4),
        "LEN 0 +004 +000 +000 0 [----------]             \n".into(),
        unchanged("LEN -1", 4),
        greeted("SAME TYPE"),
        unchanged("OTHER TYPE", 18),
        unchanged("X_OCTET TO ACCOUNT", 12),
        "ACCOUNT +000 +000 +010 0 [0123456789] X_COMMONacct\n".into(),
        unchanged("X_COMMON TO GREET", 12),
        unchanged("X_COMMON TO VOID", 12),
        unchanged("OTHER SUBTYPE", 12),
        unchanged("X_C_TYPE", 12),
        unchanged("SPACE BEFORE", 12),
        unchanged("LOW-VALUES", 12),
        greeted("NO DATA"),
        void("NO DATA TO VOID"),
        void("LEN 0 TO VOID"),
    ]
    .concat();
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// Service programs of XATMI: TPSVCSTART gives the record, its type and length, cut with TPTRUNCATE, the service name and
/// TPNOTRAN outside a transaction; again, or in the main program, it gives TPEPROTO, and with LEN 0 TPEINVAL (PCBL0176). The
/// copy file TPRETURN ends the program and gives the answer, with another TP-RETURN-VAL than 0 and 1 as TPFAIL (PCBL0174); a
/// program which comes back without it, a wrong type or LEN in it, or TPSVCSTART not called gives TPESVCERR, and TPCALL before
/// TPSVCSTART TPEPROTO. In the main program TPRETURN does nothing. A service calls another one, of another group or by
/// CBLDCRPC (PROG0190). The process keeps its storage (PCBL0030).
#[test]
fn service_programs_of_xatmi_pcbl0176_pcbl0174_pcbl0206_prog0190_prog0192() {
    let p = Place::new("xatmi");
    let again = "    MOVE 8 TO LEN OF IT-REC\n    CALL 'TPSVCSTART' USING SVCDEF-REC IT-REC IN-REC STATUS-REC\n    MOVE TP-STATUS TO SHOW\n    DISPLAY '  AGAIN ' SHOW\n";
    let zero = again.replace("MOVE 8", "MOVE 0").replace("AGAIN", "LEN 0");
    let raw = |name: &str, body: String| x_service_with(name, "PROCEDURE DIVISION.\n", &body);
    let count = "    ADD 1 TO N\n    DISPLAY '  N ' N\n";
    let greet = x_service("GREETPGM", &format!("{again}{count}{}", hello()));
    let fails = x_service("FAILPGM", &give(5, -2, "X_COMMON", "acct", 0));
    let empty = x_service("EMPTYPGM", &give(0, 3, "", "", 9));
    let nothing = x_service("NOTHING", "    GOBACK.\n");
    let wrong = x_service("WRONGPGM", &give(0, 0, "X_OCTET", "", -5));
    let no_type = x_service("NOTYPE", &give(0, 0, "X_C_TYPE", "acct", 5));
    let not_started = raw("NOSTART", format!("{zero}{}", hello()));
    let early = raw("EARLY", format!("{}{START}{}", tpcall("OTHER", "  EARLY"), hello()));
    let outer = x_service("OUTERPGM", &format!("    MOVE 'WORLD' TO IN-REC\n{}{}{}{}", send("X_OCTET", "", 2), tpcall("OTHER", "  INNER"), call("RG", "RPC", 0, 10, "  RPC"), hello()));
    // TPRETURN in a paragraph which is performed, after which nothing but GOBACK comes.
    let performed = hello().replace(COPY_RETURN, "    CALL 'TPRETURN' USING SVCRET-REC OT-REC OUT-REC.\n");
    let other = x_service("OTHERPGM", &format!("    PERFORM P-RETURN\n    GOBACK.\nP-RETURN.\n{performed}"));
    let rpc_program = service("RPCPGM", OK);
    let names = [("GREET", "GREETPGM"), ("FAILS", "FAILPGM"), ("EMPTY", "EMPTYPGM"), ("NOTHING", "NOTHING"), ("WRONG", "WRONGPGM"), ("NOTYPE", "NOTYPE"), ("NOSTART", "NOSTART"), ("EARLY", "EARLY"), ("OUTER", "OUTERPGM")];
    let description = format!(
        "{}[[opentp1.xatmi-services]]\ngroup = \"XH\"\nname = \"OTHER\"\naccepts = [\"ALL\"]\nprogram = \"OTHERPGM\"\n[[opentp1.services]]\ngroup = \"RG\"\nname = \"RPC\"\nprogram = \"RPCPGM\"\n",
        x_programs(&names)
    );
    let procedure = [
        rpc1("OPEN", "OPEN"),
        send("X_OCTET", "", 5),
        tpcall("GREET", "GREET"),
        send("X_OCTET", "", 12),
        tpcall("GREET", "GREET"),
        send("", "", 0),
        names[1..].iter().map(|(n, _)| tpcall(n, n)).collect(),
        send("X_COMMON", "acct", 0),
        tpcall("OTHER", "OTHER"),
        again.replace("  AGAIN", "MAIN"),
        "    CALL 'TPRETURN' USING SVCRET-REC OT-REC OUT-REC\n    DISPLAY 'NO EFFECT'\n".into(),
    ]
    .concat();
    let others = [greet, fails, empty, nothing, wrong, no_type, not_started, early, outer, other, rpc_program];
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &others);
    let octet = "X_OCTET     ";
    let none = "            ";
    let start = |name: &str| format!("  START +000 +000 0 [        ] {name:<6} +001 {none}\n");
    let hello = |label: &str| format!("{label} +000 +007 +005 0 [HELLO-----] {octet}\n");
    let expected = [
        format!("OPEN 00000\n  START +000 +005 0 [WORLD   ] GREET  +001 {octet}\n  AGAIN +009\n  N 0001\n{}", hello("GREET")),
        format!("  START +000 +008 1 [WORLD   ] GREET  +001 {octet}\n  AGAIN +009\n  N 0002\n{}", hello("GREET")),
        format!("{}FAILS +011 -002 +010 0 [HELLO     ] X_COMMONacct\n", start("FAILS")),
        format!("{}EMPTY +000 +003 +000 0 [----------] {none}\n", start("EMPTY")),
        start("NOTHIN") + &unchanged("NOTHING", 10),
        start("WRONG") + &unchanged("WRONG", 10),
        start("NOTYPE") + &unchanged("NOTYPE", 10),
        "  LEN 0 +004\n".to_string() + &unchanged("NOSTART", 10),
        unchanged("  EARLY", 9) + &start("EARLY") + &hello("EARLY"),
        format!("{}  START +000 +002 0 [WO      ] OTHER  +001 {octet}\n{}  RPC 00000\n  0002 [OK        ]\n{}", start("OUTER"), hello("  INNER"), hello("OUTER")),
        format!("  START +000 +008 1 [WORLD   ] OTHER  +001 X_COMMONacct\n{}", hello("OTHER")),
        "MAIN +009\nNO EFFECT\n".into(),
    ]
    .concat();
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    assert!(messages.contains("OpenTP1: the process of the service group XG starts without its main program"), "{messages}");
}

/// TPCALL in a transaction. With TPTRAN the service is a branch of it: TPSVCSTART says TPTRAN, TXINFORM gives 1, TXCOMMIT and
/// TXBEGIN TX-PROTOCOL-ERROR; TXROLLBACK is TX-OK and makes the branch only roll back, so that TPSUCCESS gives the client
/// TPESVCERR (PCBL0174, PCBL0185). After TPFAIL, TPESVCERR, TPEOTYPE, a type which the service does not take, or TPESYSTEM with
/// `rollback-only`, the transaction only rolls back: TXINFORM says TX-ROLLBACK-ONLY and TXCOMMIT gives TX-ROLLBACK (PCBL0168,
/// PCBL0182). With TPNOTRAN the service is outside, can have a transaction of its own, and its failure changes nothing; a type
/// which it does not take starts no service, and makes the transaction only roll back too (note 4 of PCBL0168). A group
/// without the transaction attribute gives TPETRAN with TPTRAN.
#[test]
fn xatmi_in_transactions_pcbl0168_pcbl0174_pcbl0182_pcbl0185() {
    let p = Place::new("xatmi-tx");
    let ok = x_service("OKPGM", &format!("{}{}{}{}", inform(), tx("TXCOMMIT"), tx("TXBEGIN"), hello()));
    let rolls = x_service("ROLLPGM", &format!("{}{}", tx("TXROLLBACK"), hello()));
    let own = x_service("OWNPGM", &format!("{}{}{}", tx("TXBEGIN"), tx("TXCOMMIT"), give(1, 0, "", "", 0)));
    let nothing = x_service("NOTHING", "    GOBACK.\n");
    let description = [
        x_programs(&[("OK", "OKPGM"), ("ROLLS", "ROLLPGM"), ("OWN", "OWNPGM"), ("NOTHING", "NOTHING")]),
        x_services(&[
            ("FAILS", "accepts = [\"ALL\"]\nanswer = \"NO\"\nfail = true"),
            ("ERROR", "accepts = [\"ALL\"]\nstatus = \"TPESVCERR\""),
            ("SYSTEM", "accepts = [\"ALL\"]\nstatus = \"TPESYSTEM\"\nrollback-only = true"),
            ("SYSTEM2", "accepts = [\"ALL\"]\nstatus = \"TPESYSTEM\"\nrollback-only = false"),
        ]),
        "[[opentp1.xatmi-services]]\ngroup = \"XN\"\nname = \"NOATTR\"\naccepts = [\"ALL\"]\nanswer = \"OK\"\natomic-update = false\n".into(),
    ]
    .concat();
    // The state after a call, and what the commit gives; then the next transaction.
    let then = "    CALL 'TXINFORM' USING TX-INFO-AREA TX-RETURN-STATUS\n    MOVE TRANSACTION-STATE TO SHOW-4\n    CALL 'TXCOMMIT' USING TX-RETURN-STATUS\n    MOVE TX-STATUS TO SHOW\n    CALL 'TXBEGIN' USING TX-RETURN-STATUS\n    DISPLAY 'STATE ' SHOW-4 ' COMMIT ' SHOW\n";
    let no_tran = |call: String| format!("    MOVE 1 TO TPTRAN-FLAG\n{call}    MOVE 0 TO TPTRAN-FLAG\n");
    let procedure = [
        rpc1("OPEN", "OPEN"),
        tx("TXBEGIN"),
        send("X_OCTET", "", 5),
        tpcall("OK", "OK"),
        then.into(),
        tpcall("ROLLS", "ROLLS"),
        then.into(),
        tpcall("NOTHING", "NOTHING"),
        then.into(),
        no_tran(tpcall("OWN", "OWN")),
        then.into(),
        ["FAILS", "ERROR", "SYSTEM", "SYSTEM2", "NOATTR"].map(|s| tpcall(s, s) + then).concat(),
        no_tran(["FAILS", "ERROR", "NOATTR"].map(|s| tpcall(s, s)).concat()),
        then.into(),
        no_tran(tpcall("SYSTEM", "SYSTEM")),
        then.into(),
        send("X_C_TYPE", "", 5),
        no_tran(tpcall("OWN", "WRONG TYPE")),
        then.into(),
        send("X_OCTET", "", 5),
        "    MOVE 1 TO TPNOCHANGE-FLAG\n".into(),
        tpcall("NOATTR", "NOATTR"),
        tpcall_as("OK", 10, "X_COMMON", "OTHER TYPE"),
        "    MOVE 0 TO TPNOCHANGE-FLAG\n".into(),
        then.into(),
        send("X_COMMON", "acct", 0),
        tpcall("OK", "X_COMMON TO OK"),
        then.into(),
        tx("TXROLLBACK"),
    ]
    .concat();
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &[ok, rolls, own, nothing]);
    let octet = "X_OCTET     ";
    let start = |name: &str, tran: u32| format!("  START +000 +005 0 [WORLD   ] {name:<6} +00{tran} {octet}\n");
    let inside = "TXINFORM +001 +000 +000 +180 0\nTXCOMMIT -005\nTXBEGIN -005\n";
    let (active, rolled) = ("STATE 0 COMMIT +000\n", "STATE 2 COMMIT -002\n");
    let no = |label: &str| format!("{label} +011 +000 +002 0 [NO--------] {octet}\n");
    let yes = |label: &str| format!("{label} +000 +000 +002 0 [OK--------] {octet}\n");
    let expected = [
        "OPEN 00000\nTXBEGIN +000\n".to_string(),
        format!("{}{inside}OK +000 +007 +005 0 [HELLO-----] {octet}\n{active}", start("OK", 0)),
        format!("{}TXROLLBACK +000\n{}{rolled}", start("ROLLS", 0), unchanged("ROLLS", 10)),
        format!("{}{}{rolled}", start("NOTHIN", 0), unchanged("NOTHING", 10)),
        format!("{}TXBEGIN +000\nTXCOMMIT +000\nOWN +011 +000 +000 0 [----------]             \n{active}", start("OWN", 1)),
        format!("{}{rolled}", no("FAILS")),
        format!("{}{rolled}", unchanged("ERROR", 10)),
        format!("{}{rolled}", unchanged("SYSTEM", 12)),
        format!("{}{active}", unchanged("SYSTEM2", 12)),
        format!("{}{active}", unchanged("NOATTR", 14)),
        format!("{}{}{}{active}", no("FAILS"), unchanged("ERROR", 10), yes("NOATTR")),
        format!("{}{rolled}", unchanged("SYSTEM", 12)),
        format!("{}{rolled}", unchanged("WRONG TYPE", 12)),
        unchanged("NOATTR", 14),
        format!("{}{inside}OTHER TYPE +018 +000 +010 0 [----------] X_COMMON    \n{rolled}", start("OK", 0)),
        format!("{}{rolled}", unchanged("X_COMMON TO OK", 12)),
        "TXROLLBACK +000\n".into(),
    ]
    .concat();
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// TX in service programs which CBLDCRPC calls: outside the transaction of the client one of its own, inside it as a branch;
/// TPCALL from one is possible (PROG0190), TXROLLBACK with TX-CHAINED only from the root (PCBL0185).
#[test]
fn tx_in_service_programs_of_cbldcrpc_pcbl0185_prog0190_prog0196() {
    let p = Place::new("tx-rpc");
    let body = [
        CLEAR.to_string(),
        inform(),
        tx("TXBEGIN"),
        send("X_OCTET", "", 5),
        tpcall("GREET", "GREET"),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 1),
        tx("TXROLLBACK"),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 0),
        tx("TXROLLBACK"),
        OK.into(),
    ]
    .concat();
    let other = with_x_areas(service("SVPGM", &body));
    let description = programs(&[("G", "S", "SVPGM")]).replacen(TRANSACTIONS, &format!("{TRANSACTIONS}{EXPIRES}"), 1) + &x_services(&[("GREET", "accepts = [\"X_OCTET\"]\nanswer = \"HELLO\"")]);
    let procedure = [rpc1("OPEN", "OPEN"), call("G", "S", 0, 10, "OUTSIDE"), tx("TXBEGIN"), call("G", "S", 0, 10, "INSIDE"), tx("TXCOMMIT")].concat();
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &[other]);
    let greet = "GREET +000 +000 +005 0 [HELLO-----] X_OCTET     \n";
    let expected = format!(
        "OPEN 00000\nTXINFORM +000 -001 +000 +180 0\nTXBEGIN +000\n{greet}TXSETTRANCTL 1 +000\nTXROLLBACK +000\nTXSETTRANCTL 0 +000\nTXROLLBACK +000\nOUTSIDE 00000\n  0002 [OK        ]\n\
         TXBEGIN +000\nTXINFORM +001 +000 +000 +180 0\nTXBEGIN -005\n{greet}TXSETTRANCTL 1 +000\nTXROLLBACK -005\nTXSETTRANCTL 0 +000\nTXROLLBACK +000\nINSIDE 00000\n  0002 [OK        ]\nTXCOMMIT -002\n"
    );
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// TRANSACTION-STATE of TXINFORM is that of the transaction (PCBL0183). A branch which called TXROLLBACK has TX-ROLLBACK-ONLY
/// (PCBL0185), also in the next CALL of a chained RPC, which is the same branch (PROG0062). So has the root branch, which is told of it
/// (PROG0060), and after a status which makes the transaction only roll back (PCBL0114 (8)). A service outside the transaction has
/// none, and the transaction which TXCOMMIT begins with TX-CHAINED is a new one, TX-ACTIVE (PCBL0182, PCBL0188).
#[test]
fn transaction_state_in_branches_pcbl0183_pcbl0185_pcbl0182_pcbl0188_prog0060_prog0062() {
    let p = Place::new("tx-state");
    let branch = |name: &str, body: String| with_x_areas(service(name, &format!("{CLEAR}{body}{OK}")));
    let roll = branch("ROLLPGM", [inform(), tx("TXROLLBACK"), inform()].concat());
    let own = branch("OWNPGM", [tx("TXCOMMIT"), tx("TXROLLBACK"), inform()].concat());
    let state = branch("STATEPGM", inform());
    let description = programs(&[("H", "ROLL", "ROLLPGM"), ("G", "OWN", "OWNPGM"), ("G", "STATE", "STATEPGM")]) + "[[opentp1.services]]\ngroup = \"F\"\nname = \"FAILS\"\nstatus = \"00317\"\n";
    let ok = "  0002 [OK        ]\n";
    let inside = |state: u8| format!("TXINFORM +001 +000 +000 +000 {state}\n");
    let chained = |state: u8| format!("TXINFORM +001 +000 +001 +000 {state}\n");
    let none = "  0010 [          ]\n";
    let steps = [
        (rpc1("OPEN", "OPEN"), "OPEN 00000\n".to_string()),
        (tx("TXBEGIN"), "TXBEGIN +000\n".into()),
        (call("G", "STATE", 0, 10, "STATE"), format!("{}STATE 00000\n{ok}", inside(0))),
        (call("H", "ROLL", 4, 10, "ROLL"), format!("{}TXROLLBACK +000\n{}ROLL 00000\n{ok}", inside(0), inside(2))),
        (call("H", "ROLL", 4, 10, "ROLL"), format!("{}TXROLLBACK +000\n{}ROLL 00000\n{ok}", inside(2), inside(2))),
        (inform(), inside(2)),
        (call("G", "OWN", 0, 10, "OWN"), format!("TXCOMMIT -005\nTXROLLBACK +000\n{}OWN 00000\n{ok}", inside(2))),
        (call("G", "STATE", 32, 10, "OUTSIDE"), format!("TXINFORM +000 -001 +000 +000 0\nOUTSIDE 00000\n{ok}")),
        (tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 1), "TXSETTRANCTL 1 +000\n".into()),
        (tx("TXCOMMIT"), "TXCOMMIT -002\n".into()),
        (inform(), chained(0)),
        (call("G", "STATE", 0, 10, "STATE"), format!("{}STATE 00000\n{ok}", inside(0))),
        (tx("TXCOMMIT"), "TXCOMMIT +000\n".into()),
        (call("F", "FAILS", 0, 10, "FAILS"), format!("FAILS 00317\n{none}")),
        (inform(), chained(2)),
        (tx("TXROLLBACK"), "TXROLLBACK +000\n".into()),
        (inform(), chained(0)),
        (tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 0), "TXSETTRANCTL 0 +000\n".into()),
        (tx("TXCOMMIT"), "TXCOMMIT +000\n".into()),
    ];
    let (procedure, expected): (String, String) = steps.iter().map(|(p, e)| (p.as_str(), e.as_str())).unzip();
    let (code, out, messages) = p.run_x(&[], &description, &procedure, &[roll, own, state]);
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// UTP028, going on after TPRETURN (PROG0192), takes the policy of the source file of the service program, as the points of
/// `points_of_a_service_program_take_the_policy_of_its_file_pcbl0030`.
#[test]
fn going_on_after_tpreturn_takes_the_policy_of_its_file_prog0192() {
    let p = Place::new("x-policy");
    let body = "    MOVE SPACES TO REC-TYPE OF OT-REC\n    CALL 'TPRETURN' USING SVCRET-REC OT-REC OUT-REC\n    DISPLAY 'AFTER'\n    GOBACK.\n";
    let main = [CLEAR.to_string(), rpc1("OPEN", "OPEN"), send("X_OCTET", "", 5), tpcall("GREET", "GREET")].concat();
    p.write("in.toml", &x_programs(&[("GREET", "SVPGM")]));
    p.write("main.cbl", &with_x_areas(program(&main)));
    p.write("service.cbl", &x_service("SVPGM", body));
    for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        p.write("cobaltite.toml", &levels_of_two_files("UTP028", first, below));
        let (exit, _, messages) = shown(p.command(&["run", "--project", ".", "--input", "in.toml", "main.cbl", "service.cbl"]).output().unwrap());
        assert!(exit != 0 && messages.contains("goes on after TPRETURN") && messages.contains("(UTP028 "), "{first} {below}: {messages}");
        assert_eq!(messages.contains("unguaranteed was asked"), below == "unguaranteed", "{first} {below}: {messages}");
    }
}

/// What the pages of XATMI and TX forbid or leave open is refused by default and at the other levels:
/// - UTP001, UTP002, UTP004 and UTP005 as for the other programs: before OPEN (but TXOPEN) or after one which failed, after
///   CLOSE, another number of parameters, areas and records which are too short (PCBL0124, PCBL0115, PCBL0165, PCBL0179);
/// - UTP008, before the run: a service program of XATMI with parameters or RETURNING (PCBL0176);
/// - UTP011: a transaction which it leaves open (PCBL0176); UTP006: STOP RUN in it;
/// - UTP024: CBLDCTRN and TX in one process (PROG0197); UTP025: TXOPEN in a transaction (PCBL0163);
/// - UTP026: X_OCTET with LEN 0 (PCBL0168, PCBL0174); UTP027: TPSVCSTART and TPRETURN in a service program of CBLDCRPC (PCBL0215);
/// - UTP028: TPRETURN in a program which the service program called, and anything after it but the end of that (PCBL0174, PROG0192);
/// - UTP029: TPNOCHANGE and an answer of another type without data or with TPFAIL (PCBL0168).
/// - UTP033: TXINFORM in a branch of a transaction which another branch, or its client, made only roll back (PCBL0183,
///   PCBL0185): one which began later, one of such a one, one which called the other, and one of a chained RPC.
#[test]
fn points_of_xatmi_and_tx_are_refused_at_every_level_utp024_to_utp029_utp033_pcbl0163_pcbl0168_pcbl0174_pcbl0176_pcbl0215_prog0192_prog0197() {
    let p = Place::new("x-points");
    let open = rpc1("OPEN", "OPEN");
    let failed = format!("    MOVE 1 TO RPC-C\n{open}");
    let closed = format!("{open}{}", rpc1("CLOSE", "CLOSE"));
    let octet = send("X_OCTET", "", 5);
    let greet = [octet.clone(), tpcall("GREET", "GREET")].concat();
    let described = x_services(&[("GREET", "accepts = [\"X_OCTET\"]\nanswer = \"HELLO\""), ("EMPTY", "accepts = [\"X_OCTET\"]\nanswer = \"\""), ("FAILS", "accepts = [\"X_OCTET\"]\nanswer = \"NO\"\nfail = true")]);
    let described = format!("{TRANSACTIONS}{described}");
    let one = x_programs(&[("GREET", "SVPGM")]);
    let rpc_service = programs(&[("G", "S", "SVPGM")]);
    let s = |body: &str| vec![x_service("SVPGM", body)];
    let form = |header: &str| vec![x_service_with("SVPGM", header, &hello())];
    let direct = "    CALL 'TPRETURN' USING SVCRET-REC OT-REC OUT-REC\n";
    let returned = |after: &str| s(&format!("    MOVE SPACES TO REC-TYPE OF OT-REC\n{direct}{after}    GOBACK.\n"));
    let inner = with_x_areas(fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nPROCEDURE DIVISION.\n{CLEAR}{direct}    GOBACK.\n")));
    let after = "SVPGM goes on after TPRETURN, which ends the service program: only EXIT PROGRAM or GOBACK can come after it (PROG0192 of 3000-3-D51-A0)";
    let nested = vec![x_service("SVPGM", "    CALL 'INNER'\n    GOBACK.\n"), inner];
    let of_rpc = |body: &str| vec![with_x_areas(service("SVPGM", body))];
    let begin = tx("TXBEGIN");
    let no_change = |service: &str, kind: &str| format!("{octet}    MOVE 1 TO TPNOCHANGE-FLAG\n{}", tpcall_as(service, 10, kind, "CALL"));
    let without = "without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)";
    let none: Vec<String> = Vec::new();
    let branches = programs(&[("G", "STATE", "STATEPGM"), ("G", "OUTER", "OUTERPGM"), ("G", "LONG", "LONGPGM"), ("H", "ROLL", "ROLLPGM")])
        + "[[opentp1.services]]\ngroup = \"F\"\nname = \"FAILS\"\nstatus = \"00317\"\n";
    let branch = |name: &str, body: String| with_x_areas(service(name, &format!("{CLEAR}{body}{OK}")));
    let long = "    IF N = 0\n        MOVE 1 TO N\n        MOVE 11 TO D\n        EXIT PROGRAM\n    END-IF\n";
    let of_branches = vec![
        branch("STATEPGM", inform()),
        branch("OUTERPGM", call("H", "ROLL", 0, 10, "ROLL") + &inform()),
        branch("LONGPGM", format!("{long}{}", inform())),
        branch("ROLLPGM", tx("TXROLLBACK")),
        branch("NESTPGM", call("G", "STATE", 0, 10, "STATE")),
    ];
    let with_nest = format!("{branches}[[opentp1.services]]\ngroup = \"N\"\nname = \"NEST\"\nprogram = \"NESTPGM\"\n");
    let marked = |by: String| format!("{open}{begin}{by}");
    let (fails, rolls) = (marked(call("F", "FAILS", 0, 10, "FAILS")), marked(call("H", "ROLL", 0, 10, "ROLL")));
    let (begun, too_long) = (marked(String::new()), marked(call("G", "LONG", 4, 10, "LONG")));
    let other_branch = "CALL 'TXINFORM' (PCBL0183) in a branch of a transaction which another branch made only roll back";
    // The point, the description, what comes before, the call, the other programs, and what it says.
    let cases: Vec<(&str, &str, &str, String, Vec<String>, String)> = vec![
        ("UTP001", TRANSACTIONS, "", begin.clone(), none.clone(), format!("CALL 'TXBEGIN' (PCBL0180) {without}")),
        ("UTP001", TRANSACTIONS, "", inform(), none.clone(), format!("CALL 'TXINFORM' (PCBL0183) {without}")),
        ("UTP001", TRANSACTIONS, &failed, tx("TXOPEN"), none.clone(), format!("CALL 'TXOPEN' (PCBL0184) {without}")),
        ("UTP001", &described, "", greet.clone(), none.clone(), format!("CALL 'TPCALL' (PCBL0168) {without}")),
        ("UTP002", TRANSACTIONS, &closed, tx("TXCLOSE"), none.clone(), "CALL 'TXCLOSE' (PCBL0181) after CBLDCRPC('CLOSE   ') (PCBL0115)".into()),
        ("UTP002", &described, &closed, greet.clone(), none.clone(), "CALL 'TPCALL' (PCBL0168) after CBLDCRPC('CLOSE   ') (PCBL0115)".into()),
        ("UTP004", TRANSACTIONS, &open, "    CALL 'TXBEGIN' USING TX-INFO-AREA TX-RETURN-STATUS\n".into(), none.clone(), "CALL 'TXBEGIN' (PCBL0180) with 2 arguments, where its page has 1".into()),
        ("UTP004", TRANSACTIONS, &open, "    CALL 'TXINFORM' USING OMITTED TX-RETURN-STATUS\n".into(), none.clone(), "CALL 'TXINFORM' (PCBL0183) with 1 arguments, where its page has 2".into()),
        ("UTP004", &described, &open, "    CALL 'TPCALL' USING SVCDEF-REC IT-REC IN-REC STATUS-REC\n".into(), none.clone(), "CALL 'TPCALL' (PCBL0168) with 4 arguments, where its page has 6".into()),
        ("UTP005", TRANSACTIONS, &open, "    CALL 'TXINFORM' USING SHORT TX-RETURN-STATUS\n".into(), none.clone(), "SHORT has 4 bytes, but TX-INFO-AREA with the items of TXINFDEF (PCBL0179) needs 160".into()),
        ("UTP005", &described, &open, "    CALL 'TPCALL' USING SHORT IT-REC IN-REC OT-REC OUT-REC\n        STATUS-REC\n".into(), none.clone(), "SHORT has 4 bytes, but TPSVCDEF-REC with the items of TPSVCDEF (PCBL0165) needs 55".into()),
        (
            "UTP005",
            &described,
            &open,
            format!("{octet}    MOVE 'GREET' TO SERVICE-NAME\n    MOVE 10 TO LEN OF OT-REC\n    CALL 'TPCALL' USING SVCDEF-REC IT-REC SHORT\n        OT-REC OUT-REC STATUS-REC\n"),
            none.clone(),
            "SHORT has 4 bytes, but the record by its type and length (LEN, or the record of X_COMMON; PCBL0165) needs 5".into(),
        ),
        (
            "UTP005",
            &described,
            &open,
            format!("{octet}    MOVE 'GREET' TO SERVICE-NAME\n    MOVE 10 TO LEN OF OT-REC\n    CALL 'TPCALL' USING SVCDEF-REC IT-REC IN-REC\n        OT-REC SHORT STATUS-REC\n"),
            none.clone(),
            "SHORT has 4 bytes, but the record which it gets (LEN of TPTYPE-REC, PCBL0165) needs 5".into(),
        ),
        ("UTP006", &one, &open, greet.clone(), s("    STOP RUN.\n"), "SVPGM ends the run unit in a service program, which such a statement must not leave (PCBL0030)".into()),
        ("UTP008", &one, &open, greet.clone(), form("PROCEDURE DIVISION USING L-IN.\n"), "the service program SVPGM of XATMI has 1 parameters, where its example has none".into()),
        ("UTP008", &one, &open, greet.clone(), form("PROCEDURE DIVISION RETURNING L-IN.\n"), "the service program SVPGM of XATMI has RETURNING, where its example has none".into()),
        ("UTP011", &one, &open, greet.clone(), s(&format!("{begin}{}", hello())), "the service program of the service GREET of the group XG (PROGRAM-ID SVPGM) comes back with a transaction which it began with CBLDCTRN('BEGIN   ') or TXBEGIN and did not end".into()),
        ("UTP024", TRANSACTIONS, &open, format!("{begin}{}", trn("INFO", "INFO")), none.clone(), "CALL 'CBLDCTRN' with the request code 'INFO' (PCBL0142) in a process which has called TX, together with which it cannot be used (PROG0197 of 3000-3-D51-A0)".into()),
        ("UTP024", TRANSACTIONS, &open, format!("{}{}", trn("INFO", "INFO"), tx("TXOPEN")), none.clone(), "CALL 'TXOPEN' (PCBL0184) in a process which has called CBLDCTRN, together with which it cannot be used".into()),
        ("UTP024", TRANSACTIONS, &open, format!("{}{}", trn("INFO", "INFO"), tx("TXCLOSE")), none.clone(), "CALL 'TXCLOSE' (PCBL0181) in a process which has called CBLDCTRN, together with which it cannot be used".into()),
        ("UTP024", TRANSACTIONS, &open, format!("{}{}", trn("INFO", "INFO"), inform()), none.clone(), "CALL 'TXINFORM' (PCBL0183) in a process which has called CBLDCTRN, together with which it cannot be used".into()),
        ("UTP025", TRANSACTIONS, &open, format!("{begin}{}", tx("TXOPEN")), none.clone(), "CALL 'TXOPEN' (PCBL0184) in a transaction, where table 4-2 of the manual does not allow it (PCBL0163)".into()),
        ("UTP026", &described, &open, format!("{}{}", send("X_OCTET", "", 0), tpcall("GREET", "GREET")), none.clone(), "CALL 'TPCALL' (PCBL0168) with a record of X_OCTET whose LEN is 0".into()),
        ("UTP026", &one, &open, greet.clone(), s(&give(0, 0, "X_OCTET", "", 0)), "CALL 'TPRETURN' (PCBL0174) with a record of X_OCTET whose LEN is 0".into()),
        ("UTP027", &rpc_service, &open, call("G", "S", 0, 10, "CALL"), of_rpc(&format!("{CLEAR}{START}")), "CALL 'TPSVCSTART' (PCBL0176) in a service program which CBLDCRPC called".into()),
        ("UTP027", &rpc_service, &open, call("G", "S", 0, 10, "CALL"), of_rpc(&format!("{CLEAR}{direct}")), "CALL 'TPRETURN' (PCBL0174) in a service program which CBLDCRPC called".into()),
        ("UTP028", &one, &open, greet.clone(), nested, "CALL 'TPRETURN' (PCBL0174) in a program which the service program called, where it is not to be called".into()),
        ("UTP028", &one, &open, greet.clone(), returned(direct), after.into()),
        ("UTP028", &one, &open, greet.clone(), returned(LOG), after.into()),
        ("UTP028", &one, &open, greet.clone(), returned("    DISPLAY 'AFTER'\n"), after.into()),
        ("UTP028", &one, &open, greet.clone(), returned("    IF N = 0 GOBACK END-IF\n"), after.into()),
        ("UTP029", &described, &open, no_change("EMPTY", "X_OCTET"), none.clone(), "CALL 'TPCALL' (PCBL0168) with TPNOCHANGE, where the answer without data has another type than OTPTYPE-REC".into()),
        ("UTP029", &described, &open, no_change("FAILS", ""), none.clone(), "CALL 'TPCALL' (PCBL0168) with TPNOCHANGE, where the answer with TPFAIL has another type than OTPTYPE-REC".into()),
        ("UTP029", &one, &open, no_change("GREET", "X_OCTET"), s(&give(0, 0, "", "", 0)), "CALL 'TPCALL' (PCBL0168) with TPNOCHANGE, where the answer without data has another type than OTPTYPE-REC".into()),
        ("UTP033", &with_nest, &fails, call("G", "STATE", 0, 10, "STATE"), of_branches.clone(), other_branch.into()),
        ("UTP033", &with_nest, &rolls, call("G", "STATE", 0, 10, "STATE"), of_branches.clone(), other_branch.into()),
        ("UTP033", &with_nest, &rolls, call("N", "NEST", 0, 10, "NEST"), of_branches.clone(), other_branch.into()),
        ("UTP033", &with_nest, &begun, call("G", "OUTER", 0, 10, "OUTER"), of_branches.clone(), other_branch.into()),
        ("UTP033", &with_nest, &too_long, call("G", "LONG", 4, 10, "LONG"), of_branches, other_branch.into()),
    ];
    for (code, description, first, call, others, place) in &cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code}={level}");
            let options = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_x(&options, description, &format!("{first}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"), others);
            assert!(exit != 0 && !out.contains("AFTER") && out.contains("BEFORE\n") == (*code != "UTP008"), "{place} {level}:\n{exit} {out}\n{messages}");
            assert!(messages.contains(place.as_str()) && messages.contains(&format!("({code} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
        }
    }
}

/// What is refused at the call, before anything of it is executed: a service, or the length of a record, which the
/// description does not have; more than 500 KB (PROG0190); TPETIME in a transaction or with TPNOTIME (PCBL0168); the end of a
/// transaction in a run with EXEC SQL; TXINFORM with XATMI and no trn-expiration-time (PROG0190); TX without TXOPEN where the description does not tell the attribute, or in a process
/// without it whose main program is not executed (PROG0196).
#[test]
fn xatmi_and_tx_refused_at_the_call_pcbl0168_pcbl0182_prog0190_prog0196() {
    let p = Place::new("x-calls");
    let open = rpc1("OPEN", "OPEN");
    let octet = send("X_OCTET", "", 5);
    let time = format!("{TRANSACTIONS}{}", x_services(&[("SLOW", "accepts = [\"ALL\"]\nstatus = \"TPETIME\"")]));
    let program = |group: &str| format!("{TRANSACTIONS}[[opentp1.xatmi-services]]\ngroup = \"XG\"\nname = \"S\"\naccepts = [\"ALL\"]\nprogram = \"SVPGM\"\n{group}");
    let sql = "    IF RPC-C = 9\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n";
    let never = "CALL 'TPCALL' (PCBL0168) never gives TPETIME, which the description of the input has for the service SLOW, in a transaction or with TPNOTIME";
    let cases: Vec<(String, String, Vec<String>, &str)> = vec![
        (time.clone(), format!("{octet}{}", tpcall("NONE", "NONE")), vec![], "CALL 'TPCALL' (PCBL0168): the description of the input does not have the service NONE in [[opentp1.xatmi-services]]"),
        (time.clone(), format!("{}{}", send("X_COMMON", "acct", 0), tpcall("SLOW", "SLOW")), vec![], "CALL 'TPCALL' (PCBL0168) with a record of X_COMMON and the subtype acct, whose length the description of the input does not have in [[opentp1.records]]"),
        (time.clone(), format!("{}{}", send("X_OCTET", "", 500001), tpcall("SLOW", "SLOW")), vec![], "not supported: a record of 500001 bytes, as XATMI of OpenTP1 sends at most 500 KB (PROG0190 of 3000-3-D51-A0)"),
        (time.clone(), format!("{octet}{}{}", tx("TXBEGIN"), tpcall("SLOW", "SLOW")), vec![], never),
        (time, format!("{octet}    MOVE 1 TO TPTIME-FLAG\n{}", tpcall("SLOW", "SLOW")), vec![], never),
        (program(""), format!("{octet}{}", tpcall("S", "S")), vec![x_service("SVPGM", &give(0, 0, "X_COMMON", "none", 0))], "CALL 'TPRETURN' (PCBL0174) with a record of X_COMMON and the subtype none, whose length"),
        (program("atomic-update = false\n"), format!("{octet}{}", tpcall("S", "S")), vec![x_service("SVPGM", &tx("TXBEGIN"))], "not supported: CALL 'TXBEGIN' (PCBL0180) in the process of a service group without the transaction attribute (atomic-update = false) depends on whether its main program called TXOPEN"),
        ("format = 1\n[opentp1]\n".into(), inform(), vec![], "CALL 'TXINFORM' (PCBL0183) without TXOPEN before it depends on the transaction attribute of the UAP"),
        (program(""), inform(), vec![x_service("SVPGM", &hello())], "CALL 'TXINFORM' (PCBL0183) gives trn_expiration_time of the system definition, which the description of the input does not tell: with XATMI it has to be another value than 0"),
        (TRANSACTIONS.into(), format!("{}{}{sql}", tx("TXBEGIN"), tx("TXCOMMIT")), vec![], "not supported: CALL 'TXCOMMIT' (PCBL0182) in a run with EXEC SQL, whose database would be a resource manager of the transaction"),
        (TRANSACTIONS.into(), format!("{}{}{sql}", tx("TXBEGIN"), tx("TXROLLBACK")), vec![], "not supported: CALL 'TXROLLBACK' (PCBL0185) in a run with EXEC SQL"),
    ];
    for (description, call, others, text) in &cases {
        let (code, out, messages) = p.run_x(&[], description, &format!("{open}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"), others);
        assert!(code != 0 && out.contains("BEFORE\n") && !out.contains("AFTER") && messages.contains(text), "{text}:\n{code} {out}\n{messages}");
    }
    // An item after RETURNING gets nothing from them (UCA040): the forms have none (PCBL0164, PCBL0178).
    let (code, out, messages) = p.run_x(&[], TRANSACTIONS, "    DISPLAY 'BEFORE'\n    CALL 'TXOPEN' USING TX-RETURN-STATUS\n        RETURNING SHOW\n", &[]);
    assert!(code != 0 && !out.contains("AFTER") && messages.contains("(OpenTP1, 3000-3-D55-A0 PCBL0164, PCBL0178) (UCA040 "), "{code} {out}\n{messages}");
}

/// What is refused before anything is executed: a service program of XATMI which is not among the programs of the run or with
/// which the run starts (PCBL0176), and EXEC SQL in a run with one, as its process is another one (PCBL0114, (9)).
#[test]
fn service_programs_of_xatmi_are_checked_before_the_run_pcbl0176_pcbl0114() {
    let p = Place::new("x-before");
    let svc = |program: &str| x_programs(&[("S", program)]);
    let sql = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER.\nPROCEDURE DIVISION.\n    EXEC SQL COMMIT END-EXEC.\n    GOBACK.\n");
    for (description, others, text) in [
        (svc("NONE"), vec![], "[[opentp1.xatmi-services]] has the program NONE, which is not among the programs of the run"),
        (svc("MAIN"), vec![], "[[opentp1.xatmi-services]] has the program MAIN, with which the run starts, as a service program"),
        (svc("SVPGM"), vec![x_service("SVPGM", &hello()), sql], "not supported: the service S of the group XG is executed by a process of its own (PCBL0114, (9)), which a run with EXEC SQL does not have yet"),
    ] {
        let (code, out, messages) = p.run_x(&[], &description, "    DISPLAY 'BEFORE'\n", &others);
        assert!(code != 0 && out.is_empty() && messages.contains(text) && messages.contains("nothing was executed"), "{text}\n{code} {out}\n{messages}");
    }
}

/// What the description refuses of the services of XATMI, their records (PCBL0017, PCBL0165, PCBL0168, DEFI0138) and
/// `trn-expiration-time` (PCBL0187).
#[test]
fn the_description_of_xatmi_pcbl0017_pcbl0165_pcbl0168_pcbl0187() {
    let p = Place::new("x-description");
    let s = |name: &str, rest: &str| x_services(&[(name, rest)]);
    let octet = "accepts = [\"X_OCTET\"]\n";
    let answer = |rest: &str| s("S", &format!("{octet}answer = \"A\"\n{rest}"));
    let record = |sub: &str, length: i32| format!("[[opentp1.records]]\nsubtype = \"{sub}\"\nlength = {length}\n");
    let accepts = |list: &str| s("S", &format!("accepts = {list}\nanswer = \"A\""));
    let program = |name: &str, program: &str| s(name, &format!("{octet}program = \"{program}\""));
    let wrong_list = "accepts must be a list: [\"ALL\"], [] for void, or types";
    for (description, text) in [
        ("trn-expiration-time = 65536\n".to_string(), "trn-expiration-time must be 0 to 65535"),
        ("trn-expiration-time = -1\n".into(), "trn-expiration-time must be 0 to 65535"),
        ("trn-expiration-time = 0\n".to_string() + &answer(""), "trn-expiration-time cannot be 0 with xatmi-services: XATMI needs another value of trn_expiration_time (PROG0190"),
        (s("SIXTEEN-LETTERS-", &format!("{octet}answer = \"A\"")), "name must be 1 to 15 characters of ASCII without spaces"),
        (s("S", "answer = \"A\""), "a service of XATMI needs name, group, and accepts"),
        (s("S", octet), "the service S needs program, answer, answer-hex or status"),
        (answer("status = \"TPEOS\""), "a service of XATMI has one of program, answer, answer-hex and status"),
        (answer("kind = 1"), "kind is not something which a service of XATMI has"),
        (answer("type = \"X_C_TYPE acct\""), "type must be \"X_OCTET\", or \"X_COMMON\" with a space and its subtype"),
        (answer("type = \"X_COMMON acct\""), "the service S has X_COMMON acct, whose length [[opentp1.records]] does not have"),
        (answer("type = \"X_COMMON acct\"") + &record("acct", 2), "the answer of the service S has 1 bytes, but the record X_COMMON acct has 2"),
        (s("S", &format!("{octet}answer = \"\"\ntype = \"X_OCTET\"")), "the service S has a type for an answer without data"),
        (s("S", &format!("{octet}answer = \"{}\"", "A".repeat(500_001))), "the answer of the service S has more than 500000 bytes"),
        (accepts("\"X_OCTET\""), wrong_list),
        (accepts("[1]"), wrong_list),
        (accepts("[\"X_COMMON\"]"), wrong_list),
        (accepts("[\"X_COMMON txdata\"]"), wrong_list),
        (accepts("[\"X_COMMON acct\"]"), "the service S has X_COMMON acct, whose length [[opentp1.records]] does not have"),
        (s("S", &format!("{octet}status = \"TPEITYPE\"")), "status TPEITYPE is not one which the description of a service of XATMI can give"),
        (s("S", &format!("{octet}status = \"TPESYSTEM\"")), "the service S: rollback-only is needed with status = \"TPESYSTEM\", and only there"),
        (s("S", &format!("{octet}status = \"TPEOS\"\nrollback-only = true")), "the service S: rollback-only is needed with status = \"TPESYSTEM\", and only there"),
        (s("S", &format!("{octet}status = \"TPEOS\"\nappl-code = 1")), "the service S has type, appl-code or fail, which are only for answer and answer-hex"),
        (program("S", "TPPGM"), "program must be the PROGRAM-ID of a service program, 1 to 20 characters of ASCII without spaces, which do not start with dc, tx, tp or CBLDC"),
        (program("S", "P") + &program("T", "p"), "the services S and T of the group XG have the same program p"),
        (program("S", "P") + &program("S", "Q"), "xatmi-services has the service S more than once"),
        (answer("atomic-update = true") + &s("T", &format!("{octet}answer = \"A\"\natomic-update = false")), "the services S and T of the group XG have different atomic-update"),
        (answer("") + "[[opentp1.services]]\ngroup = \"XG\"\nname = \"R\"\nanswer = \"A\"\n", "services and xatmi-services both have the group XG"),
        (program("S", "P") + "[[opentp1.requests]]\ngroup = \"XG\"\nname = \"S\"\ninput = \"A\"\nanswer-length = 1\n", "not supported: requests has the service S of the group XG, one of XATMI"),
        (program("S", "P") + "[mq]\nmode = \"ibm-mq\"\n", "not supported: mq with the program of the service S of the group XG, which is executed by a process of its own"),
        (record("tpdata", 1), "subtype must be 1 to 16 characters of ASCII without spaces"),
        (record("acct", 0), "length must be 1 to 500000"),
        (record("acct", 500_001), "length must be 1 to 500000"),
        (record("acct", 1) + &record("acct", 1), "records has the subtype acct more than once"),
        (record("acct", 1) + "size = 1\n", "size is not something which a record of opentp1 has"),
        ("[[opentp1.records]]\nlength = 1\n".into(), "a record of opentp1 needs subtype and length"),
    ] {
        let (code, out, messages) = p.run(&format!("format = 1\n[opentp1]\n{description}"), "    DISPLAY 'BEFORE'\n");
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}:\n{messages}");
    }
}

/// The example of the user guide, "XATMI and TX" (docs/using/input/README.md and its translations), runs as it says: the
/// description, the two programs, the command and what it displays (PCBL0168, PCBL0174, PCBL0176, PCBL0180, PCBL0182).
#[test]
fn the_example_of_the_guide_runs_pcbl0168_pcbl0174_pcbl0176_pcbl0180_pcbl0182() {
    for (language, name) in [("", "guide"), ("zh/", "guide-zh"), ("ja/", "guide-ja")] {
        let path = format!("{}/../../docs/{language}using/input/README.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let after = guide.split_once("<a id=\"opentp1-xatmi\"></a>").unwrap_or_else(|| panic!("{path} has no example")).1;
        let blocks: Vec<&str> = after.split("```").skip(1).step_by(2).take(5).map(|b| b.split_once('\n').unwrap().1).collect();
        let [description, client, server, command, shows] = blocks[..] else { panic!("{path}: {blocks:?}") };
        let p = Place::new(name);
        p.write("orders.toml", description);
        p.write("CLIENT.cbl", client);
        p.write("STOCKPGM.cbl", server);
        let arguments: Vec<&str> = command.split_whitespace().skip(1).collect();
        let (code, out, messages) = shown(p.command(&arguments).output().unwrap());
        assert_eq!((code, out.as_str()), (0, shows), "{path}\n{messages}");
    }
}
