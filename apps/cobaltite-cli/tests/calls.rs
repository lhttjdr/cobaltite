//! `cobaltite check` with several files: the calls between them.

use std::process::Command;

#[test]
fn calls_between_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-calls-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| {
        let file = folder.join(name);
        std::fs::write(&file, text).unwrap();
        file
    };
    let main = write(
        "main.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A PIC X(4) VALUE 'A'.\nPROCEDURE DIVISION.\nCALL 'SUB' USING A.\nSTOP RUN.\n",
    );
    let sub = write(
        "sub.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n\
         01 P PIC X(9).\nPROCEDURE DIVISION USING P.\nDISPLAY P.\nGOBACK.\n",
    );
    let run = |files: &[&std::path::Path]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--format", "FREE"]).args(files).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), out.status.code())
    };
    // On its own it is not known what SUB does.
    assert_eq!(run(&[&main]), (String::new(), Some(0)));
    let (text, code) = run(&[&main, &sub]);
    assert!(text.contains("main.cob:7") && text.contains("problem: SUB uses 9 bytes of P, but A has only 4 bytes"), "{text}");
    assert_eq!((text.lines().count(), code), (1, Some(1)));
    std::fs::remove_dir_all(&folder).unwrap();
}
