//! Texts of a query for numeric host variables of Pro*COBOL (Programmer's Guide 10.2, 4-31): the Java runtime (`columnOfNoNumber`, `numberOfColumn`) and
//! cobaltite-description (`column_of_no_number`, `number_of_column`) have the same for each line of texts-into-numbers.tsv.

use std::process::Command;

mod common;

const TABLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../cobaltite-description/src/sql/texts-into-numbers.tsv");

/// Prints a line for each line of the table, in the form of its last column.
const PROBE: &str = r#"
import java.nio.file.*;

public class TextsProbe {
    public static void main(String[] names) throws Exception {
        for (String line : Files.readAllLines(Paths.get(names[0]))) {
            if (line.charAt(0) == '#') {
                continue;
            }
            String[] w = line.split("\t");
            CobolDescription.Value value;
            String shown;
            if (w[3].charAt(0) == '|') {
                shown = w[3].substring(1, w[3].length() - 1);
                value = CobolDescription.Value.text(shown);
            } else {
                // Bytes as the database gives them.
                String[] b = w[3].split(" ");
                byte[] bytes = new byte[b.length - 1];
                for (int i = 0; i < bytes.length; i++) {
                    bytes[i] = (byte) Integer.parseInt(b[i + 1], 16);
                }
                shown = new String(bytes, b[0].equals("JA16SJIS") ? "Shift_JIS" : "UTF-8");
                value = CobolDescription.Value.chars(bytes);
            }
            CobolDescription.Cell cell = CobolDescription.Cell.value(value).of(w[0]);
            String got;
            try {
                String message = CobolSql.Executing.columnOfNoNumber(() -> Integer.parseInt(w[1]), w[0], ":N", "SELECT");
                if (message != null) {
                    System.out.println("ORA 932 " + message.replace("ORA-00932: expression is of data type ", "").replace(", which is incompatible with expected data type NUMBER", ""));
                    continue;
                }
                CobolDescription.Pair<CobolDescription.Cell, CobolDescription.Ending> p =
                        CobolSql.Executing.numberOfColumn(cell, shown, () -> Integer.parseInt(w[1]), () -> w[2], ":N", "SELECT");
                if (p.first != null) {
                    got = "= " + CobolDescription.written(p.first.value.number);
                } else {
                    got = "ORA " + -p.second.code + (p.second.messageNotKnown == null ? " with a message" : "");
                }
            } catch (CobolSql.Wrong e) {
                String part = w[4].replaceFirst("^refused: ", "");
                got = e.getMessage().contains(part) ? "refused: " + part : e.getMessage();
            }
            System.out.println(got);
        }
    }
}
"#;

#[test]
fn texts_into_numbers_as_in_rust_4_31() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("texts-into-numbers-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("TextsProbe.java"), PROBE).unwrap();
    let classes = std::env::join_paths([common::runtime_classes(), folder.as_path()]).unwrap();
    let made = Command::new("javac").args(common::JAVAC_FLAGS).args(["-encoding", "UTF-8", "-cp"]).arg(&classes).arg("TextsProbe.java").current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let run = Command::new("java").args(common::JAVA_FLAGS).arg("-Dstdout.encoding=UTF-8").arg("-Dfile.encoding=UTF-8").arg("-cp").arg(&classes).args(["TextsProbe", TABLE]).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let table = std::fs::read_to_string(TABLE).unwrap();
    let expected: Vec<&str> = table.lines().filter(|l| !l.starts_with('#')).map(|l| l.rsplit('\t').next().unwrap()).collect();
    assert_eq!(String::from_utf8(run.stdout).unwrap().lines().collect::<Vec<_>>(), expected);
    std::fs::remove_dir_all(&folder).unwrap();
}
