//! What the Java runtime reads of the arguments of the routines of the library: rows MLM-134 and MLM-135 of
//! design/cases/mf-library-memory.tsv.

mod common;
#[path = "../../cobaltite-runtime/tests/library_calls/mod.rs"]
mod library_calls;

use cobaltite_rules::libraries::{executed, Does, Executed, Library, Usage};
use library_calls::{calls, Call, Given};

const DRIVER: &str = r#"
import java.util.ArrayList;
import java.util.List;

public class ReadsProbe {
    interface Routine {
        void run();
    }

    static void call(int line, Routine routine) {
        List<String> asked = new ArrayList<>();
        CobolLibrary.Arguments.asked = asked;
        String refused = "";
        try {
            routine.run();
        } catch (IllegalStateException e) {
            refused = "!";
            System.err.println(line + ": " + e.getMessage());
        }
        String reads = String.join(", ", asked);
        System.out.println(line + "\t" + reads + (reads.isEmpty() || refused.isEmpty() ? "" : " ") + refused);
    }

    static CobolLibrary.Arguments at(String... bytes) {
        Cobol.Area[] areas = new Cobol.Area[bytes.length];
        String[] names = new String[bytes.length];
        for (int i = 0; i < bytes.length; i++) {
            areas[i] = new Cobol.Area(bytes[i].length(), bytes[i]);
            names[i] = "A" + i;
        }
        return new CobolLibrary.Arguments(areas, names);
    }

    static void file(String does, String name, CobolLibrary.Arguments at, int[] sizes, Number... values) {
        String[] shorter = new String[sizes.length];
        java.util.Arrays.fill(shorter, "shorter");
        String[] points = new String[9];
        java.util.Arrays.fill(points, "-a point");
        CobolFile names = CobolFile.fixed("of a CALL", "", 1).mappedByMicroFocus(false, Boolean.FALSE, false, CobolFile.MappingVersion.EveryElement, false);
        CobolByteFiles.call(does, name, "page", at, sizes, shorter, values, names, points);
    }

    public static void main(String[] args) {
@calls@        CobolByteFiles.closeAll();
    }
}
"#;

fn text(bytes: &[u8]) -> String {
    format!("\"{}\"", bytes.iter().map(|b| format!("\\{b:03o}")).collect::<String>())
}

/// The call as `call_library` and `byte_file_call` of the translator write it.
fn written(e: &Executed, call: &Call) -> String {
    let at = call.arguments.iter().filter_map(|g| if let Given::Bytes(b) = g { Some(text(b)) } else { None }).collect::<Vec<_>>().join(", ");
    let values: Vec<String> = call.arguments.iter().filter_map(|g| if let Given::Value(n) = g { Some(format!("{n}L")) } else { None }).collect();
    let name = format!("\"{}\"", e.routine.name.replace('"', "\\\""));
    let does = e.does;
    let line = match does {
        _ if does.is_file() => {
            let sizes = e.parameters.iter().filter(|p| p.usage != Usage::Length).map(|p| p.bytes.unwrap_or(0).to_string()).collect::<Vec<_>>().join(", ");
            let values: String = values.iter().map(|v| format!(", {v}")).collect();
            format!("file(\"{does:?}\", {name}, at({at}), new int[] {{{sizes}}}{values})")
        }
        Does::Upper | Does::Lower => format!("CobolLibrary.inCase({name}, \"page\", {}, at({at}), {}, null, \"-a point\")", does == Does::Upper, values[0]),
        Does::Not => format!("CobolLibrary.not({name}, \"page\", at({at}), {})", values[0]),
        Does::Pack => format!("CobolLibrary.pack(at({at}), \"byte\", \"array\", \"-a point\")"),
        Does::Unpack => format!("CobolLibrary.unpack(at({at}), \"byte\", \"array\", \"-a point\")"),
        _ => format!("CobolLibrary.logic({name}, \"page\", \"{does:?}\", at({at}), {}, \"-a point\")", values[0]),
    };
    format!("        call({}, () -> {line});\n", call.line)
}

/// MLM-134: the reads of the list are those of the Rust runtime (crates/cobaltite-runtime/tests/library_reads.rs), from the pages which it names:
/// HRCLRHCALL57 "the number of bytes to write", HRCLRHCALL53, HRCLRHCALL3K. Java asks for the same, in the same order.
#[test]
fn the_bytes_which_each_routine_asks_for_hrclrhcall57_hrclrhcall53_hrclrhcall3k() {
    let calls = calls();
    let lines: String = calls.iter().map(|c| written(executed(Some(Library::MicroFocus), &c.routine).unwrap(), c)).collect();
    let shown = common::probed("library-reads", "ReadsProbe", &DRIVER.replace("@calls@", &lines), &[], &[(&[], &[])]);
    let found: Vec<&str> = shown[0].lines().collect();
    assert_eq!(found.len(), calls.len(), "{}", shown[0]);
    let wrong: Vec<String> = calls
        .iter()
        .zip(found)
        .filter(|(c, found)| **found != format!("{}\t{}", c.line, c.reads))
        .map(|(c, found)| format!("{} asks for {found}, not {}", c.routine, c.reads))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// MLM-135: the routines of the Java runtime read their arguments only through the accessor, `CobolLibrary.Arguments` or `m.bytes`, so that it
/// asks for each read whether the bytes are known (HRCLRHCALL1B, "not initialized to any value") and the list of MLM-134 sees it. `rawBytes`
/// of SQLGLM and SQLGLS is asked for the size alone.
#[test]
fn no_argument_is_read_beside_the_accessor_hrclrhcall1b() {
    let source = |name: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(format!("{name}.java"))).unwrap().replace('\r', "");
    let without = |text: &str, from: &str, to: &str| {
        let start = text.find(from).unwrap_or_else(|| panic!("no {from}"));
        let end = start + text[start..].find(to).unwrap_or_else(|| panic!("no {to}"));
        (text[start..end].to_string(), format!("{}{}", &text[..start], &text[end..]))
    };
    let (accessor, library) = without(&source("CobolLibrary"), "static final class Arguments {", "/** `checked_sizes` of the Rust");
    let (sqllib, _) = without(&source("CobolSql"), "// -- the routines of SQLLIB ---", "// -- the run ---");
    let reads = [".text()", ".rawText()", ".characters", ".reaching(", ".rawBytes("];
    let found = |text: &str| -> Vec<String> {
        text.lines().map(str::trim).filter(|l| !l.starts_with("//") && !l.starts_with('*') && !l.starts_with("/*")).filter(|l| reads.iter().any(|r| l.contains(r))).map(str::to_string).collect()
    };
    // What the search is for is there, in the accessor.
    assert!(found(&accessor).len() >= 4, "{:?}", found(&accessor));
    for (name, text) in [("CobolLibrary", library), ("CobolByteFiles", source("CobolByteFiles")), ("CobolWholeFiles", source("CobolWholeFiles")), ("CobolUnit", source("CobolUnit"))] {
        assert_eq!(found(&text), Vec::<String>::new(), "{name}");
    }
    assert_eq!(found(&sqllib), ["int size = x.m.rawBytes(args.get(0)).length;"; 2]);
}
