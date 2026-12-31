//! IBM MQ: the mode "ibm-mq" of `[mq]` in the description of the input, with which `cobaltite run`
//! passes `CALL 'MQCONN'` and the other calls of the MQI to a real queue manager through the C
//! client of IBM MQ (docs/execution/communication.md, "IBM MQ: the mode \"ibm-mq\"").
//!
//! The refusals run everywhere. The program against the queue manager needs the feature `mq` and
//! the queue manager of tools/mq-qm.sh, and is ignored without them; tools/mq-test.sh runs it
//! with `--features mq --include-ignored`. What the mode does with each argument is tested without
//! a queue manager in crates/cobaltite-description/tests/mq.rs.

mod native;

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-mq-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Place(PathBuf::from(&*cobaltite_core::sources::canonical_name(&folder)))
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args(arguments).current_dir(&self.0).stdin(Stdio::null());
        c
    }
}

/// The exit status, what is displayed, and the messages.
fn shown(out: Output) -> (i32, String, String) {
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
    (out.status.code().unwrap_or(-1), text(out.stdout), text(out.stderr))
}

/// Lines of the format FIXED, from column 8.
fn fixed(text: &str) -> String {
    text.lines().map(|l| format!("       {l}\n")).inspect(|l| assert!(l.trim_end().len() <= 72, "{l}")).collect()
}

const MQ: &str = "format = 1\n[mq]\nmode = \"ibm-mq\"\n";

const RUN: [&str; 5] = ["run", "--preprocess", "--dialect", "MF", "--input"];

/// The calls which the mode knows are those of the graph export (`cobaltite_graph::mq::CALLS`,
/// T0138), with the same page of IBM MQ 9.4.x and as many parameters, children of "Function
/// calls" (IBM MQ 9.4 q101640_).
#[test]
fn mq_calls_are_those_of_the_graph_q101640_() {
    for c in &cobaltite_graph::mq::CALLS {
        let m = cobaltite_description::mq::call(c.name).unwrap_or_else(|| panic!("{}", c.name));
        assert_eq!((m.page, m.parameters), (c.page, c.parameters.len()), "{}", c.name);
    }
}

/// A CALL of the MQI which the mode refuses, here MQSUB, whose MQSD has no usable COBOL
/// declaration (IBM MQ 9.4 q100010_), ends the run before it starts, with or without the C
/// client: the DISPLAY before it is not executed. Another number of arguments than MQCMIT has on
/// its page (IBM MQ 9.4 q101750_) as well.
#[test]
fn refused_calls_stop_the_run_before_it_starts_q100010_q101750_() {
    let p = Place::new("refused");
    p.write("in.toml", MQ);
    let program = |call: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. R.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC S9(9) BINARY.\n01 SDS PIC X(400).\n\
             01 CC PIC S9(9) BINARY.\n01 RC PIC S9(9) BINARY.\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n    {call}\n    STOP RUN.\n"
        ))
    };
    p.write("sub.cbl", &program("CALL 'MQSUB' USING H SDS H H CC RC"));
    p.write("cmit.cbl", &program("CALL 'MQCMIT' USING H CC"));
    let (code, out, messages) = shown(p.command(&[&RUN[..], &["in.toml", "sub.cbl"]].concat()).output().unwrap());
    assert!(code != 0 && out.is_empty(), "{code} {out} {messages}");
    assert!(messages.contains("not supported: CALL 'MQSUB' in the mode \"ibm-mq\" (IBM MQ 9.4 q101930_)") && messages.contains("q100010_"), "{messages}");
    let (code, out, messages) = shown(p.command(&[&RUN[..], &["in.toml", "cmit.cbl"]].concat()).output().unwrap());
    assert!(code != 0 && out.is_empty(), "{code} {out} {messages}");
    assert!(messages.contains("CALL 'MQCMIT' has 2 arguments, but IBM MQ 9.4 q101750_ gives it 3 parameters"), "{messages}");
}

/// Without a platform the size of the pointers in MQOD and MQPMO is not told (HRCDRHCDIR92). MQOPEN, MQPUT and MQPUT1 take version 1 of
/// each, which ends before the first pointer (168 bytes, IBM MQ 9.4 q098100_; 128, q098650_), and so do not need it. MQSUB,
/// which the mode refuses, ends the run before it starts, so what is told is that nothing else was refused. Run and compiled.
#[test]
fn structures_go_without_a_platform_q098100_q098650_hrcdrhcdir92() {
    let p = Place::new("untold");
    p.write("in.toml", MQ);
    for (i, call) in ["CALL 'MQOPEN' USING H OD H H CC RC", "CALL 'MQPUT' USING H H MD PMO H B CC RC", "CALL 'mqput1' USING BY REFERENCE H OD MD PMO H B CC RC"].iter().enumerate() {
        let file = format!("r{i}.cbl");
        p.write(&file, &with_structures(&format!("{call}\n    CALL 'MQSUB' USING H B H H CC RC")));
        let (code, out, messages) = run_both(&p, &[&file], &[]);
        assert!(code != 0 && out.is_empty() && messages.contains("CALL 'MQSUB' in the mode \"ibm-mq\"") && !messages.contains(UNTOLD), "{call}: {messages}");
    }
}

const UNTOLD: &str = "whose length or contents depend on the size of a pointer";

fn with_structures(procedure: &str) -> String {
    fixed(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. R.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC S9(9) BINARY.\n01 OD.\n    COPY CMQODV.\n01 PMO.\n    COPY CMQPMOV.\n\
         01 MD.\n    COPY CMQMDV.\n01 EARLY.\n    05 FILLER PIC X(164).\n    05 P POINTER.\n01 B PIC X(4).\n01 W PIC X(8) VALUE 'MQOPEN'.\n01 CC PIC S9(9) BINARY.\n\
         01 RC PIC S9(9) BINARY.\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n    {procedure}\n    STOP RUN.\n"
    ))
}

/// What does depend on the size of the pointers is refused before the run, as in every program (HRCDRHCDIR92): another use of
/// the group, a copy of it, another argument, a pointer within version 1, and a CALL whose name is in an item. With what the message
/// advises, `NOP64` or a platform, the program goes on.
#[test]
fn what_depends_on_the_size_of_a_structure_is_refused_q098100_q098650_hrcdrhcdir92() {
    let p = Place::new("sizes");
    p.write("in.toml", MQ);
    for platform in ["unix", "windows"] {
        p.write(&format!("{platform}.toml"), &format!("format = 1\nname = \"{platform}-mf\"\nextends = [\"MF\"]\nplatform = \"{platform}\"\n"));
    }
    let run = |options: &[&str]| shown(p.command(&[&["run", "--preprocess", "--dialect", "MF"][..], options, &["--input", "in.toml", "r.cbl"]].concat()).output().unwrap());
    for (what, statement) in [
        ("OD", "DISPLAY OD"),
        ("OD", "MOVE OD TO B"),
        ("OD", "DISPLAY LENGTH OF OD"),
        ("OD", "CALL 'MQOPEN' USING H BY CONTENT OD BY REFERENCE H H CC RC"),
        ("OD", "CALL 'MQPUT' USING H H OD PMO H B CC RC"),
        ("PMO", "CALL 'MQOPEN' USING H PMO H H CC RC"),
        ("EARLY", "CALL 'MQOPEN' USING H EARLY H H CC RC"),
        ("OD", "CALL W USING H OD H H CC RC"),
    ] {
        p.write("r.cbl", &with_structures(&format!("{statement}\n    CALL 'MQSUB' USING H B H H CC RC")));
        let (code, out, messages) = run(&[]);
        assert!(code != 0 && out.is_empty() && messages.contains(&format!("not supported: {what}, {UNTOLD}")), "{statement}: {messages}");
        assert!(messages.contains("give NOP64 for 4 bytes, or set `platform = 'windows'` or `'unix'`"), "{statement}: {messages}");
        for advice in [["--directives", "NOP64"], ["--rules", "unix.toml"], ["--rules", "windows.toml"]] {
            let (_, _, messages) = run(&advice);
            assert!(messages.contains("CALL 'MQSUB' in the mode \"ibm-mq\"") && !messages.contains(UNTOLD), "{statement} {advice:?}: {messages}");
        }
    }
}

/// A program or an entry point of the run with the name of the call gets the whole group, so that the size of the pointers shows
/// (HRCDRHCDIR92): refused before the run by run, compile and java. An answer of `[[calls]]` sets items by their names and
/// needs no size.
#[test]
fn structures_for_a_program_of_the_run_are_refused_q101870_hrcdrhcdir92() {
    let p = Place::new("own");
    p.write("main.cbl", &with_structures("CALL 'MQOPEN' USING H OD H H CC RC"));
    let of = |id: &str, entry: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 H PIC S9(9) BINARY.\n01 X PIC X(168).\nPROCEDURE DIVISION USING H X.\n    GOBACK.\n{entry}"
        ))
    };
    p.write("mqopen.cbl", &of("MQOPEN", ""));
    p.write("entry.cbl", &of("OTHER", "    ENTRY 'MQOPEN'\n    GOBACK.\n"));
    for called in ["mqopen.cbl", "entry.cbl"] {
        let mut ways = vec![vec!["run"], vec!["java", "-o", "j"]];
        let native = native::options();
        match &native {
            Ok(options) => ways.push(["compile", "-o", "h"].into_iter().chain(options.iter().map(|o| o.as_ref())).collect()),
            Err(why) => eprintln!("Skipped: {why}."),
        }
        for way in ways {
            let (code, out, messages) = shown(p.command(&way).args(["--preprocess", "--dialect", "MF", "main.cbl", called]).output().unwrap());
            assert!(code != 0 && !out.contains("BEFORE") && messages.contains(&format!("OD, {UNTOLD}")), "{way:?} {called}: {out} {messages}");
        }
    }
    p.write("in.toml", "format = 1\n[[calls]]\nprogram = \"MQOPEN\"\nsets = { \"MQOD-OBJECTNAME\" = \"Q1\" }\n");
    p.write("main.cbl", &with_structures("CALL 'MQOPEN' USING H OD H H CC RC\n    DISPLAY MQOD-OBJECTNAME(1:3)"));
    let (code, out, messages) = run_both(&p, &["main.cbl"], &[]);
    assert_eq!((code, out.as_str()), (0, "BEFORE\nQ1 \n"), "{messages}");
}

/// A file MQOPEN.cbl whose PROGRAM-ID is another one is no program of the name: a CALL 'MQOPEN' with a group whose length is not told is that of the
/// queue manager, as without the file (IBM MQ 9.4 q098100_; ours: a name of a routine is never that of a file). Run, compiled and Java.
#[test]
fn a_file_named_mqopen_leaves_the_call_to_the_queue_manager_q098100_() {
    let p = Place::new("file-mqopen");
    p.write("in.toml", MQ);
    p.write("MQOPEN.cbl", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. BAR.\nPROCEDURE DIVISION.\n    DISPLAY 'BAR'\n    GOBACK.\n"));
    p.write("main.cbl", &with_structures("CALL 'MQOPEN' USING H OD H H CC RC\n    CALL 'MQSUB' USING H B H H CC RC"));
    let without = run_both(&p, &["main.cbl"], &[]);
    let with = run_both(&p, &["main.cbl", "MQOPEN.cbl"], &[]);
    assert!(with.0 != 0 && with.1.is_empty() && with.2.contains("CALL 'MQSUB' in the mode \"ibm-mq\"") && !with.2.contains(UNTOLD), "{with:?}");
    assert_eq!(without, with);
    let [without, with] = [&["main.cbl"][..], &["main.cbl", "MQOPEN.cbl"]].map(|files| shown(p.command(&["java", "--preprocess", "--dialect", "MF", "--input", "in.toml", "-o", "j"]).args(files).output().unwrap()));
    assert!(!with.2.contains(UNTOLD), "{with:?}");
    assert_eq!(without, with);
}

const HELLO: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. H.\nPROCEDURE DIVISION.\n    DISPLAY 'HELLO'\n    STOP RUN.\n";

/// Without the feature mq, `[mq]` is refused before the program runs.
#[cfg(not(all(feature = "mq", target_os = "linux")))]
#[test]
fn the_mode_needs_the_feature_mq() {
    let p = Place::new("feature");
    p.write("in.toml", MQ);
    p.write("h.cbl", &fixed(HELLO));
    let (code, out, messages) = shown(p.command(&[&RUN[..], &["in.toml", "h.cbl"]].concat()).output().unwrap());
    assert!(code != 0 && out.is_empty(), "{code} {out} {messages}");
    assert!(messages.contains("needs cobaltite built with the feature mq"), "{messages}");
}

/// With the feature mq, but without the C client where the dynamic linker looks, the run does not
/// start.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
fn the_mode_needs_the_c_client() {
    let p = Place::new("client");
    p.write("in.toml", MQ);
    p.write("h.cbl", &fixed(HELLO));
    let (code, out, messages) = shown(p.command(&[&RUN[..], &["in.toml", "h.cbl"]].concat()).env("LD_LIBRARY_PATH", &p.0).output().unwrap());
    assert!(code != 0 && out.is_empty(), "{code} {out} {messages}");
    assert!(messages.contains("needs the C client of IBM MQ, libmqic_r.so, which could not be loaded"), "{messages}");
    let (_, _, messages) = shown(p.command(&[&RUN[..], &["in.toml", "h.cbl"]].concat()).env("COBALTITE_MQ_USER", "app").env_remove("COBALTITE_MQ_PASSWORD").output().unwrap());
    assert!(messages.contains("takes COBALTITE_MQ_USER and COBALTITE_MQ_PASSWORD together"), "{messages}");
}

/// Compiles the programs `files` of `p` into `h`, with the options of `RUN`; none where programs
/// cannot be compiled here.
fn compile(p: &Place, files: &[&str]) -> Option<PathBuf> {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => {
            eprintln!("Skipped: {why}.");
            return None;
        }
    };
    let compiled = p.command(&["compile", "--preprocess", "--dialect", "MF"]).args(options).args(files).args(["-o", "h"]).output().unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    Some(p.0.join("h"))
}

/// Runs `files` with `cobaltite run` and compiled, each with the description `in.toml` and the
/// environment `env`, and checks that both do the same: the exit status, what is displayed, and
/// the messages without the place they come from. Gives what `cobaltite run` did.
fn run_both(p: &Place, files: &[&str], env: &[(&str, &std::ffi::OsStr)]) -> (i32, String, String) {
    run_both_compiled(p, files, env).0
}

/// The interpreter needs cobaltite built with the feature mq, a compiled program its runtime: the
/// message names what is missing, and is otherwise the same.
const NEEDS_COBALTITE: &str = "needs cobaltite built with the feature mq";
const NEEDS_RUNTIME: &str = "needs the runtime of compiled programs, cobaltite-native, built with the feature mq (cargo build -p cobaltite-native --features mq)";

/// [`run_both`], and the messages of the compiled program, if programs can be compiled here.
fn run_both_compiled(p: &Place, files: &[&str], env: &[(&str, &std::ffi::OsStr)]) -> ((i32, String, String), Option<String>) {
    let mut run = p.command(&[&RUN[..], &["in.toml"], files].concat());
    run.envs(env.iter().copied());
    let interpreted = shown(run.output().unwrap());
    let Some(program) = compile(p, files) else { return (interpreted, None) };
    let mut compiled = Command::new(program);
    compiled.env("COBALTITE_INPUT", p.0.join("in.toml")).current_dir(&p.0).stdin(Stdio::null()).envs(env.iter().copied());
    let compiled = shown(compiled.output().unwrap());
    // The interpreter tells where a message comes from as the compiled program does, or not at
    // all for what ends the run before it starts; the text after it is the same. Which rules are
    // only assumed `cobaltite compile` tells, not the program; the program names the description
    // by its whole path.
    let folder = format!("{}{}", p.0.display(), std::path::MAIN_SEPARATOR);
    let text = |m: &str| {
        m.lines()
            .filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed"))
            .map(|l| l.find(": ").filter(|_| l.contains(".cbl:")).map_or(l, |i| &l[i + 2..]).replace(&folder, "").replace(NEEDS_RUNTIME, NEEDS_COBALTITE))
            .collect::<Vec<_>>()
    };
    assert_eq!((interpreted.0, &interpreted.1), (compiled.0, &compiled.1), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
    assert_eq!(text(&interpreted.2), text(&compiled.2));
    (interpreted, Some(compiled.2))
}

/// A compiled program makes the calls of the MQI with `[mq]` as `cobaltite run` does
/// (crates/cobaltite-native/src/mq.rs): the refusals before the run starts are the same, MQSUB
/// (IBM MQ 9.4 q101930_, q100010_) and MQCMIT with 2 arguments (q101750_).
#[test]
fn compiled_programs_refuse_as_run_q100010_q101750_() {
    let p = Place::new("compiled-refused");
    p.write("in.toml", MQ);
    let program = |call: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. R.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC S9(9) BINARY.\n01 SDS PIC X(400).\n\
             01 CC PIC S9(9) BINARY.\n01 RC PIC S9(9) BINARY.\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n    {call}\n    STOP RUN.\n"
        ))
    };
    p.write("sub.cbl", &program("CALL 'MQSUB' USING H SDS H H CC RC"));
    p.write("cmit.cbl", &program("CALL 'MQCMIT' USING H CC"));
    let (code, out, messages) = run_both(&p, &["sub.cbl"], &[]);
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: CALL 'MQSUB' in the mode \"ibm-mq\" (IBM MQ 9.4 q101930_)"), "{messages}");
    let (code, out, messages) = run_both(&p, &["cmit.cbl"], &[]);
    assert!(code != 0 && out.is_empty() && messages.contains("CALL 'MQCMIT' has 2 arguments, but IBM MQ 9.4 q101750_ gives it 3 parameters"), "{messages}");
}

/// Without the feature mq, a compiled program refuses `[mq]` before it starts, as `cobaltite run`.
#[cfg(not(all(feature = "mq", target_os = "linux")))]
#[test]
fn compiled_programs_need_the_feature_mq() {
    let p = Place::new("compiled-feature");
    p.write("in.toml", MQ);
    p.write("h.cbl", &fixed(HELLO));
    let ((code, out, messages), compiled) = run_both_compiled(&p, &["h.cbl"], &[]);
    assert!(code != 0 && out.is_empty() && messages.contains(NEEDS_COBALTITE), "{messages}");
    // What is missing for a compiled program is its runtime built with the feature.
    if let Some(compiled) = compiled {
        assert!(compiled.contains(NEEDS_RUNTIME) && !compiled.contains(NEEDS_COBALTITE), "{compiled}");
    }
}

/// With the feature mq but without the C client, a compiled program does not start, as
/// `cobaltite run`.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
fn compiled_programs_need_the_c_client() {
    let p = Place::new("compiled-client");
    p.write("in.toml", MQ);
    p.write("h.cbl", &fixed(HELLO));
    let (code, out, messages) = run_both(&p, &["h.cbl"], &[("LD_LIBRARY_PATH", p.0.as_os_str())]);
    assert!(code != 0 && out.is_empty() && messages.contains("needs the C client of IBM MQ, libmqic_r.so, which could not be loaded"), "{messages}");
}

/// The program which tests/mq_mode.rs runs against the queue manager: MQCONN (IBM MQ 9.4
/// q101760_), MQOPEN (q101870_), MQPUT (q101880_), MQGET (q101830_) with a wait and again with
/// none, MQINQ (q101840_) of the current depth, MQCLOSE (q101740_) and MQDISC (q101800_), with the
/// copybooks which come with Cobaltite. MQENC-NATIVE has no value in them (IBM MQ 9.4 q091390_
/// gives none for Micro Focus COBOL on Linux), so the program sets MQMD-ENCODING itself.
#[cfg(all(feature = "mq", target_os = "linux"))]
const PUT_GET: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. MQPG.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  QM-NAME    PIC X(48) VALUE 'QMGR'.
01  HCONN      PIC S9(9) BINARY.
01  HOBJ       PIC S9(9) BINARY.
01  OPTS       PIC S9(9) BINARY.
01  CC         PIC S9(9) BINARY.
01  RC         PIC S9(9) BINARY.
01  BUFLEN     PIC S9(9) BINARY.
01  DATALEN    PIC S9(9) BINARY.
01  SELCOUNT   PIC S9(9) BINARY VALUE 1.
01  SELS       PIC S9(9) BINARY VALUE 3.
01  INTCOUNT   PIC S9(9) BINARY VALUE 1.
01  INTS       PIC S9(9) BINARY.
01  CHARLEN    PIC S9(9) BINARY VALUE 0.
01  CHRS       PIC X(1).
01  BUF        PIC X(40).
01  SHOWN.
    05 LBL     PIC X(6).
    05 CC-E    PIC -9.
    05 FILLER  PIC X VALUE SPACE.
    05 RC-E    PIC 9(4).
01  N-E        PIC -9(4).
01  OD.
    COPY CMQODV.
01  MD.
    COPY CMQMDV.
01  PMO.
    COPY CMQPMOV.
01  GMO.
    COPY CMQGMOV.
01  MQC.
    COPY CMQV.
PROCEDURE DIVISION.
    CALL 'MQCONN' USING QM-NAME HCONN CC RC
    MOVE 'CONN' TO LBL PERFORM SHOW-CODES
    MOVE 'CBL.MQPG.QUEUE' TO MQOD-OBJECTNAME
    COMPUTE OPTS = MQOO-OUTPUT + MQOO-INPUT-AS-Q-DEF
                 + MQOO-INQUIRE + MQOO-FAIL-IF-QUIESCING
    CALL 'MQOPEN' USING HCONN OD OPTS HOBJ CC RC
    MOVE 'OPEN' TO LBL PERFORM SHOW-CODES
    MOVE 546 TO MQMD-ENCODING
    MOVE 1208 TO MQMD-CODEDCHARSETID
    MOVE MQFMT-STRING TO MQMD-FORMAT
    MOVE 'HELLO FROM COBALTITE' TO BUF
    MOVE 20 TO BUFLEN
    COMPUTE MQPMO-OPTIONS = MQPMO-NO-SYNCPOINT + MQPMO-NEW-MSG-ID
    CALL 'MQPUT' USING HCONN HOBJ MD PMO BUFLEN BUF CC RC
    MOVE 'PUT' TO LBL PERFORM SHOW-CODES
    CALL 'MQINQ' USING HCONN HOBJ SELCOUNT SELS INTCOUNT INTS
                       CHARLEN CHRS CC RC
    MOVE 'INQ' TO LBL PERFORM SHOW-CODES
    MOVE INTS TO N-E DISPLAY 'DEPTH ' N-E
    MOVE SPACES TO BUF
    MOVE 0 TO MQMD-ENCODING
    MOVE SPACES TO MQMD-FORMAT
    COMPUTE MQGMO-OPTIONS = MQGMO-NO-SYNCPOINT + MQGMO-WAIT
    MOVE 2000 TO MQGMO-WAITINTERVAL
    MOVE 40 TO BUFLEN
    CALL 'MQGET' USING HCONN HOBJ MD GMO BUFLEN BUF DATALEN CC RC
    MOVE 'GET' TO LBL PERFORM SHOW-CODES
    MOVE DATALEN TO N-E
    DISPLAY 'DATA ' N-E ' ' BUF(1:DATALEN) '|' MQMD-FORMAT '|'
    MOVE MQMD-ENCODING TO N-E DISPLAY 'ENCODING ' N-E
    MOVE MQGMO-NO-WAIT TO MQGMO-OPTIONS
    MOVE MQMI-NONE TO MQMD-MSGID
    CALL 'MQGET' USING HCONN HOBJ MD GMO BUFLEN BUF DATALEN CC RC
    MOVE 'GET' TO LBL PERFORM SHOW-CODES
    CALL 'MQCLOSE' USING HCONN HOBJ MQCO-NONE CC RC
    MOVE 'CLOSE' TO LBL PERFORM SHOW-CODES
    CALL 'MQDISC' USING HCONN CC RC
    MOVE 'DISC' TO LBL PERFORM SHOW-CODES
    STOP RUN.
SHOW-CODES.
    MOVE CC TO CC-E MOVE RC TO RC-E DISPLAY SHOWN.
";

/// The queue manager of tools/mq-qm.sh: where it listens, for MQSERVER of the C client, and its
/// name.
#[cfg(all(feature = "mq", target_os = "linux"))]
fn queue_manager() -> (String, String, PathBuf) {
    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is set by tools/mq-qm.sh, see tools/mq-test.sh"));
    // host(port)/channel/queue manager
    let mq = variable("COBALTITE_MQ");
    let parts: Vec<&str> = mq.split('/').collect();
    assert_eq!(parts.len(), 3, "{mq}");
    (format!("{}/TCP/{}", parts[1], parts[0]), parts[2].to_string(), PathBuf::from(variable("COBALTITE_MQ_REDIST")).join("lib64"))
}

/// The environment of the C client for the queue manager: MQSERVER and where the library is.
#[cfg(all(feature = "mq", target_os = "linux"))]
fn qm_env<'a>(server: &'a str, lib: &'a std::path::Path) -> [(&'static str, &'a std::ffi::OsStr); 2] {
    [("MQSERVER", std::ffi::OsStr::new(server)), ("LD_LIBRARY_PATH", lib.as_os_str())]
}

/// The program above against the queue manager: a message put and got back through the C client,
/// with the codes of each call, and MQRC_NO_MSG_AVAILABLE (2033) when the queue is empty.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn put_and_get_against_the_queue_manager_q101760_q101880_q101830_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("put-get");
    p.write("in.toml", MQ);
    p.write("mqpg.cbl", &fixed(&PUT_GET.replace("'QMGR'", &format!("'{name}'"))));
    let (code, out, messages) = run_both(&p, &["mqpg.cbl"], &qm_env(&server, &lib));
    assert_eq!(code, 0, "{out}\n{messages}");
    let expected = [
        "CONN   0 0000",
        "OPEN   0 0000",
        "PUT    0 0000",
        "INQ    0 0000",
        "DEPTH  0001",
        "GET    0 0000",
        "DATA  0020 HELLO FROM COBALTITE|MQSTR   |",
        "ENCODING  0546",
        "GET    2 2033",
        "CLOSE  0 0000",
        "DISC   0 0000",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), expected, "{messages}");
}

/// A message whose MQMD-ENCODING is MQENC-NATIVE of the copybooks of Cobaltite, which have no value
/// for it (IBM MQ 9.4 q091390_), is not put: the run ends at the MQPUT with the page, after MQCONN
/// and MQOPEN were made.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn encoding_without_a_value_is_not_put_q091390_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("native");
    p.write("in.toml", MQ);
    let program = PUT_GET.replace("'QMGR'", &format!("'{name}'")).replace("    MOVE 546 TO MQMD-ENCODING\n", "    MOVE MQENC-NATIVE TO MQMD-ENCODING\n").replace("CBL.MQPG.QUEUE", "CBL.MQPN.QUEUE");
    p.write("mqpg.cbl", &fixed(&program));
    let (code, out, messages) = run_both(&p, &["mqpg.cbl"], &qm_env(&server, &lib));
    assert!(code != 0, "{out}\n{messages}");
    assert_eq!(out.lines().collect::<Vec<_>>(), ["CONN   0 0000", "OPEN   0 0000"], "{messages}");
    assert!(messages.contains("is no encoding") && messages.contains("q091390_"), "{messages}");
}

/// UCA040: no parameter of the MQI comes back as the value of the call (IBM MQ 9.4 Developing Applications Reference,
/// p. 201), so an item after RETURNING (HRLHLHPDF804) is refused before MQCONN is made, compiled too. Its text at each level is
/// tested without the C client in crates/cobaltite-description/tests/mq.rs.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn returning_of_a_call_uca040_hrlhlhpdf804_p201() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("returning");
    p.write("in.toml", MQ);
    let program = PUT_GET.replace("'QMGR'", &format!("'{name}'")).replace("HCONN CC RC\n    MOVE 'CONN'", "HCONN CC RC\n        RETURNING INTS\n    MOVE 'CONN'");
    assert!(program.contains("RETURNING INTS"));
    p.write("mqpg.cbl", &fixed(&program));
    let (code, out, messages) = run_both(&p, &["mqpg.cbl"], &qm_env(&server, &lib));
    assert!(code != 0 && out.is_empty(), "{out}\n{messages}");
    assert!(messages.contains("not supported: INTS after RETURNING of CALL \"MQCONN\", a routine of the run-time system") && messages.contains("(UCA040 unspecified.calls."), "{messages}");
}

/// [IBM] MQ answers a CALL whose argument is a part of a record which READ gave shorter: how much of the rest it uses is not known here, so the
/// CALL ends the run where that is undefined (Language Reference of Enterprise COBOL 6.4, pp. 320, 429). With the rest filled, as
/// docs/using/other-results.md has it, the CALL is made (MQCONN, IBM MQ 9.4 q101760_).
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn rest_of_a_shorter_record_p320_q101760_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("shorter");
    p.write("in.toml", &format!("other-files = 'environment'\n{MQ}"));
    let program = |fill: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'f.out' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F RECORD VARYING FROM 48 TO 60.\n01 R.\n    05 R1 PIC X(48).\n    05 R2 PIC X(12).\n01 QM PIC X(48).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 H PIC S9(9) BINARY.\n\
             01 CC PIC S9(9) BINARY.\n01 RC PIC S9(9) BINARY.\nPROCEDURE DIVISION.\n    OPEN OUTPUT F\n    MOVE '{name}' TO QM WRITE QM CLOSE F\n    OPEN INPUT F READ F\n    {fill}\n\
             \x20   CALL 'MQCONN' USING QM H CC RC\n    IF CC = 0 DISPLAY 'CONNECTED' END-IF\n    CALL 'MQDISC' USING H CC RC\n    GOBACK.\n"
        ))
    };
    let env = qm_env(&server, &lib);
    for (fill, expected) in [("CONTINUE", ""), ("MOVE SPACES TO R2", "CONNECTED\n")] {
        p.write("t.cbl", &program(fill));
        let mut all = vec![p.command(&["run", "--dialect", "IBM", "--input", "in.toml", "t.cbl"]).envs(env.iter().copied()).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = p.command(&["compile", "--dialect", "IBM"]).args(options).args(["t.cbl", "-o", "h"]).output().unwrap();
            assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
            all.push(Command::new(p.0.join("h")).env("COBALTITE_INPUT", p.0.join("in.toml")).current_dir(&p.0).stdin(Stdio::null()).envs(env.iter().copied()).output().unwrap());
        }
        for (code, out, messages) in all.into_iter().map(shown) {
            assert_eq!((code == 0, out.as_str()), (!expected.is_empty(), expected), "{messages}");
            assert!(code == 0 || messages.contains("what is after QM in its record can be used by \"MQCONN\", which is no program of the run"), "{messages}");
        }
    }
}

/// Hconn is PIC S9(9) BINARY in the COBOL invocation of MQCONN (IBM MQ 9.4 q101760_): the MQI
/// writes the 4 bytes of an MQLONG there. An item of another usage is refused before the call is
/// made.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn handle_of_another_usage_is_refused_q101760_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("display");
    p.write("in.toml", MQ);
    let program = PUT_GET.replace("'QMGR'", &format!("'{name}'")).replace("01  HCONN      PIC S9(9) BINARY.", "01  HCONN      PIC 9(9).");
    p.write("mqpg.cbl", &fixed(&program));
    let (code, out, messages) = run_both(&p, &["mqpg.cbl"], &qm_env(&server, &lib));
    assert!(code != 0 && out.is_empty(), "{out}\n{messages}");
    assert!(messages.contains("CALL 'MQCONN': HCONN is no binary item of 4 bytes, as an MQLONG is PIC S9(9) BINARY (IBM MQ 9.4 q101760_)"), "{messages}");
}

/// The program for the other calls the mode makes: MQCONNX with an MQCNO of version 1 (IBM MQ 9.4
/// q101770_, q095410_), MQPUT1 (q101890_) under syncpoint, MQBACK (q101690_) and MQCMIT
/// (q101750_), shown by the depth of the queue (MQINQ, q101840_), and MQSET (q101900_) of
/// InhibitPut, after which MQPUT1 gets MQRC_PUT_INHIBITED (2051).
#[cfg(all(feature = "mq", target_os = "linux"))]
const UNITS: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. MQX2.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  QM-NAME    PIC X(48) VALUE 'QMGR'.
01  CNO.
    05 CNO-STRUCID PIC X(4) VALUE 'CNO '.
    05 CNO-VERSION PIC S9(9) BINARY VALUE 1.
    05 CNO-OPTIONS PIC S9(9) BINARY VALUE 0.
01  HCONN      PIC S9(9) BINARY.
01  HOBJ       PIC S9(9) BINARY.
01  OPTS       PIC S9(9) BINARY.
01  CC         PIC S9(9) BINARY.
01  RC         PIC S9(9) BINARY.
01  BUFLEN     PIC S9(9) BINARY.
01  DATALEN    PIC S9(9) BINARY.
01  SELCOUNT   PIC S9(9) BINARY VALUE 1.
01  SELS       PIC S9(9) BINARY.
01  INTCOUNT   PIC S9(9) BINARY VALUE 1.
01  INTS       PIC S9(9) BINARY.
01  CHARLEN    PIC S9(9) BINARY VALUE 0.
01  CHRS       PIC X(1).
01  BUF        PIC X(40).
01  SHOWN.
    05 LBL     PIC X(6).
    05 CC-E    PIC -9.
    05 FILLER  PIC X VALUE SPACE.
    05 RC-E    PIC 9(4).
01  N-E        PIC -9(4).
01  OD.
    COPY CMQODV.
01  MD.
    COPY CMQMDV.
01  PMO.
    COPY CMQPMOV.
01  GMO.
    COPY CMQGMOV.
01  MQC.
    COPY CMQV.
PROCEDURE DIVISION.
    CALL 'MQCONNX' USING QM-NAME CNO HCONN CC RC
    MOVE 'CONNX' TO LBL PERFORM SHOW-CODES
    MOVE 'CBL.MQX2.QUEUE' TO MQOD-OBJECTNAME
    MOVE 546 TO MQMD-ENCODING
    MOVE 1208 TO MQMD-CODEDCHARSETID
    MOVE MQFMT-STRING TO MQMD-FORMAT
    MOVE MQPMO-SYNCPOINT TO MQPMO-OPTIONS
    MOVE 'BACKED OUT' TO BUF
    MOVE 10 TO BUFLEN
    PERFORM PUT1
    CALL 'MQBACK' USING HCONN CC RC
    MOVE 'BACK' TO LBL PERFORM SHOW-CODES
    COMPUTE OPTS = MQOO-INPUT-AS-Q-DEF + MQOO-INQUIRE + MQOO-SET
                 + MQOO-FAIL-IF-QUIESCING
    CALL 'MQOPEN' USING HCONN OD OPTS HOBJ CC RC
    MOVE 'OPEN' TO LBL PERFORM SHOW-CODES
    MOVE MQIA-CURRENT-Q-DEPTH TO SELS PERFORM INQ
    MOVE 'COMMITTED' TO BUF
    MOVE 9 TO BUFLEN
    PERFORM PUT1
    CALL 'MQCMIT' USING HCONN CC RC
    MOVE 'CMIT' TO LBL PERFORM SHOW-CODES
    PERFORM INQ
    MOVE MQIA-INHIBIT-PUT TO SELS
    MOVE MQQA-PUT-INHIBITED TO INTS
    PERFORM SET-ATTRIBUTE
    PERFORM INQ
    MOVE MQPMO-NO-SYNCPOINT TO MQPMO-OPTIONS
    PERFORM PUT1
    MOVE MQQA-PUT-ALLOWED TO INTS
    PERFORM SET-ATTRIBUTE
    PERFORM INQ
    MOVE SPACES TO BUF
    MOVE 40 TO BUFLEN
    MOVE MQMI-NONE TO MQMD-MSGID
    MOVE MQGMO-NO-SYNCPOINT TO MQGMO-OPTIONS
    CALL 'MQGET' USING HCONN HOBJ MD GMO BUFLEN BUF DATALEN CC RC
    MOVE 'GET' TO LBL PERFORM SHOW-CODES
    DISPLAY 'DATA ' BUF(1:DATALEN)
    CALL 'MQCLOSE' USING HCONN HOBJ MQCO-NONE CC RC
    MOVE 'CLOSE' TO LBL PERFORM SHOW-CODES
    CALL 'MQDISC' USING HCONN CC RC
    MOVE 'DISC' TO LBL PERFORM SHOW-CODES
    STOP RUN.
PUT1.
    CALL 'MQPUT1' USING HCONN OD MD PMO BUFLEN BUF CC RC
    MOVE 'PUT1' TO LBL PERFORM SHOW-CODES.
INQ.
    CALL 'MQINQ' USING HCONN HOBJ SELCOUNT SELS INTCOUNT INTS
                       CHARLEN CHRS CC RC
    MOVE 'INQ' TO LBL PERFORM SHOW-CODES
    MOVE INTS TO N-E DISPLAY 'VALUE ' N-E.
SET-ATTRIBUTE.
    CALL 'MQSET' USING HCONN HOBJ SELCOUNT SELS INTCOUNT INTS
                       CHARLEN CHRS CC RC
    MOVE 'SET' TO LBL PERFORM SHOW-CODES.
SHOW-CODES.
    MOVE CC TO CC-E MOVE RC TO RC-E DISPLAY SHOWN.
";

/// The program above against the queue manager: what MQBACK took back is not on the queue, what
/// MQCMIT committed is, and InhibitPut set by MQSET stops MQPUT1 until it is set back.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn connx_put1_units_and_set_q101770_q101890_q101690_q101750_q101900_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("units");
    p.write("in.toml", MQ);
    p.write("mqx2.cbl", &fixed(&UNITS.replace("'QMGR'", &format!("'{name}'"))));
    let (code, out, messages) = run_both(&p, &["mqx2.cbl"], &qm_env(&server, &lib));
    assert_eq!(code, 0, "{out}\n{messages}");
    let expected = [
        "CONNX  0 0000",
        "PUT1   0 0000",
        "BACK   0 0000",
        "OPEN   0 0000",
        "INQ    0 0000",
        "VALUE  0000",
        "PUT1   0 0000",
        "CMIT   0 0000",
        "INQ    0 0000",
        "VALUE  0001",
        "SET    0 0000",
        "INQ    0 0000",
        "VALUE  0001",
        "PUT1   2 2051",
        "SET    0 0000",
        "INQ    0 0000",
        "VALUE  0000",
        "GET    0 0000",
        "DATA COMMITTED",
        "CLOSE  0 0000",
        "DISC   0 0000",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), expected, "{messages}");
}

/// MQINQ (IBM MQ 9.4 q101840_) with Selectors and IntAttrs declared COMP-5, in the order of the
/// machine: the depth is read and given back in that order, not as BINARY.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn comp5_arrays_of_mqinq_q101840_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("comp5");
    p.write("in.toml", MQ);
    let program = PUT_GET
        .replace("'QMGR'", &format!("'{name}'"))
        .replace("CBL.MQPG.QUEUE", "CBL.MQPC.QUEUE")
        .replace("01  SELS       PIC S9(9) BINARY VALUE 3.", "01  SELS       PIC S9(9) COMP-5 VALUE 3.")
        .replace("01  INTS       PIC S9(9) BINARY.", "01  INTS       PIC S9(9) COMP-5.");
    assert!(program.contains("SELS       PIC S9(9) COMP-5") && program.contains("INTS       PIC S9(9) COMP-5"));
    p.write("mqpc.cbl", &fixed(&program));
    let (code, out, messages) = run_both(&p, &["mqpc.cbl"], &qm_env(&server, &lib));
    assert_eq!(code, 0, "{out}\n{messages}");
    assert_eq!(out.lines().nth(4), Some("DEPTH  0001"), "{out}\n{messages}");
}

/// A CALL of a name of the MQI which `[[calls]]` of the description answers, or which finds a
/// program of the run, is no call of the MQI: MQBEGIN (refused by the mode, IBM MQ 9.4 q101700_) and
/// MQSUB (q101930_) here, also with another number of arguments than the pages give.
fn mq_names_which_are_programs(p: &Place) -> [&'static str; 2] {
    p.write("in.toml", &format!("{MQ}[[calls]]\nprogram = \"MQBEGIN\"\nreturn-code = 0\n"));
    p.write(
        "main.cbl",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL 'MQBEGIN'\n    CALL 'MQSUB' USING 'X'\n    DISPLAY 'DONE'\n    STOP RUN.\n"),
    );
    p.write(
        "mqsub.cbl",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. MQSUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION USING X.\n    DISPLAY 'IN MQSUB ' X\n    GOBACK.\n"),
    );
    ["main.cbl", "mqsub.cbl"]
}

/// Compiled programs as `cobaltite run` (`run_both`).
#[cfg(not(all(feature = "mq", target_os = "linux")))]
#[test]
fn mq_names_of_programs_are_not_refused_q101700_q101930_() {
    let p = Place::new("programs");
    let (code, out, messages) = run_both(&p, &mq_names_which_are_programs(&p), &[]);
    // The run stops only because the mode needs the feature, not at MQBEGIN or MQSUB.
    assert!(code != 0 && out.is_empty() && messages.contains("needs cobaltite built with the feature mq") && !messages.contains("CALL 'MQ"), "{messages}");
}

#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn mq_names_of_programs_are_not_refused_q101700_q101930_() {
    let (server, _, lib) = queue_manager();
    let p = Place::new("programs");
    let (code, out, messages) = run_both(&p, &mq_names_which_are_programs(&p), &qm_env(&server, &lib));
    assert_eq!((code, out.as_str()), (0, "IN MQSUB X\nDONE\n"), "{messages}");
}

/// `program` of `[[calls]]` is compared without the spaces around it, by `cobaltite run` and by a
/// compiled program alike: with `"MQBEGIN "` CALL 'MQBEGIN' (IBM MQ 9.4 q101700_) is no call of the MQI,
/// so it is not refused; the description, which takes the name as written, then does not answer
/// it, and both end at the CALL in the same way.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn calls_names_are_trimmed_q101700_() {
    let (server, _, lib) = queue_manager();
    let p = Place::new("trimmed");
    let files = mq_names_which_are_programs(&p);
    p.write("in.toml", &format!("{MQ}[[calls]]\nprogram = \"MQBEGIN \"\nreturn-code = 0\n"));
    let (code, out, messages) = run_both(&p, &files, &qm_env(&server, &lib));
    assert!(code != 0 && out.is_empty() && messages.contains("there is no program \"MQBEGIN\"") && !messages.contains("not supported: CALL 'MQBEGIN'"), "{messages}");
}

/// A nested program passes the GLOBAL items of the program around it (IBM MQ 9.4 q101760_,
/// q101870_, q101740_, q101800_). The byte order of the fields of MQOD is told by the items which
/// the calling program declares, and the nested program does not declare those of the program
/// around it: `cobaltite run` and a compiled program both refuse MQOPEN, after MQCONN.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn global_items_of_an_outer_program_q101870_() {
    let (server, name, lib) = queue_manager();
    let p = Place::new("global");
    p.write("in.toml", MQ);
    let program = "IDENTIFICATION DIVISION.
PROGRAM-ID. OUTER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  QM-NAME    PIC X(48) GLOBAL VALUE 'QMGR'.
01  HCONN      PIC S9(9) BINARY GLOBAL.
01  HOBJ       PIC S9(9) BINARY GLOBAL.
01  OPTS       PIC S9(9) BINARY GLOBAL.
01  CC         PIC S9(9) BINARY GLOBAL.
01  RC         PIC S9(9) BINARY GLOBAL.
01  OD GLOBAL.
    COPY CMQODV.
01  MQC GLOBAL.
    COPY CMQV.
PROCEDURE DIVISION.
    CALL 'INNER'
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  SHOWN.
    05 LBL     PIC X(6).
    05 CC-E    PIC -9.
    05 FILLER  PIC X VALUE SPACE.
    05 RC-E    PIC 9(4).
PROCEDURE DIVISION.
    CALL 'MQCONN' USING QM-NAME HCONN CC RC
    MOVE 'CONN' TO LBL PERFORM SHOW-CODES
    MOVE 'CBL.MQPG.QUEUE' TO MQOD-OBJECTNAME
    COMPUTE OPTS = MQOO-INQUIRE + MQOO-FAIL-IF-QUIESCING
    CALL 'MQOPEN' USING HCONN OD OPTS HOBJ CC RC
    MOVE 'OPEN' TO LBL PERFORM SHOW-CODES
    CALL 'MQCLOSE' USING HCONN HOBJ MQCO-NONE CC RC
    MOVE 'CLOSE' TO LBL PERFORM SHOW-CODES
    CALL 'MQDISC' USING HCONN CC RC
    MOVE 'DISC' TO LBL PERFORM SHOW-CODES
    GOBACK.
SHOW-CODES.
    MOVE CC TO CC-E MOVE RC TO RC-E DISPLAY SHOWN.
END PROGRAM INNER.
END PROGRAM OUTER.
";
    p.write("outer.cbl", &fixed(&program.replace("'QMGR'", &format!("'{name}'"))));
    let (code, out, messages) = run_both(&p, &["outer.cbl"], &qm_env(&server, &lib));
    assert!(code != 0, "{out}\n{messages}");
    assert_eq!(out.lines().collect::<Vec<_>>(), ["CONN   0 0000"], "{messages}");
    assert!(messages.contains("OD of CALL 'MQOPEN': no binary item of 4 bytes is declared at byte 4 of OD (IBM MQ 9.4 q098100_)"), "{messages}");
}

/// CHK-149: MQGET tells of an argument which is not there itself, with its name and its page. While some bytes of new memory are not known
/// each argument is looked for before the call, as one which it fills can move another one. No queue manager is asked in either.
#[cfg(all(feature = "mq", target_os = "linux"))]
#[test]
#[ignore = "needs the C client of IBM MQ: set COBALTITE_MQ, see tools/mq-test.sh"]
fn arguments_are_looked_for_only_while_some_bytes_are_not_known_q101830_() {
    let (server, _, lib) = queue_manager();
    let p = Place::new("arguments");
    p.write("in.toml", MQ);
    for (before, is_of_the_call) in [("", true), ("    CALL 'CBL_ALLOC_MEM' USING PT BY VALUE 100 0 RETURNING S4\n", false)] {
        p.write(
            "get.cbl",
            &fixed(&format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. G.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\n01 PT POINTER.\n01 S4 PIC 9(9) COMP-5.\n01 H PIC S9(9) BINARY VALUE 0.\n\
                 01 L PIC S9(9) BINARY VALUE 4.\n01 B PIC X(400).\n01 CC PIC S9(9) BINARY.\n01 RCG.\n    05 RCS PIC S9(9) BINARY OCCURS 3.\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n{before}\
                 \u{20}   CALL 'MQGET' USING H H B B L B L CC RCS(K)\n    DISPLAY 'AFTER'\n    STOP RUN.\n"
            )),
        );
        let mut c = p.command(&[&RUN[..], &["in.toml", "get.cbl"]].concat());
        qm_env(&server, &lib).iter().for_each(|(name, value)| {
            c.env(name, value);
        });
        let (code, out, messages) = shown(c.output().unwrap());
        assert!(code != 0 && out == "BEFORE\n" && messages.contains("a subscript of RCS is 0"), "{code} {out} {messages}");
        assert_eq!(messages.contains("CALL 'MQGET': a subscript"), is_of_the_call, "{messages}");
    }
}
