//! The commands of "Quotation marks on the command line" in docs/using/input/README.md (the same ones in the three languages), each
//! run by the shell for which the guide gives it: sh and bash on UNIX; cmd.exe, Windows PowerShell 5.1 and PowerShell 7 on Windows.

use std::path::{Path, PathBuf};
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/input/README.md"),
    include_str!("../../../docs/zh/using/input/README.md"),
    include_str!("../../../docs/ja/using/input/README.md"),
];

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";

/// The commands: with parentheses, of bash and PowerShell 7.3, of cmd.exe, of Windows PowerShell 5.1.
fn commands() -> [String; 4] {
    let of = |(page, heading): (&str, &str)| -> Vec<String> {
        let page = page.replace('\r', "");
        let section = page.split_once(heading).unwrap_or_else(|| panic!("{heading}")).1.split("\n### ").next().unwrap();
        assert!(section.contains("`PROTOTYPEREQUIRED`"), "{heading}");
        section.split("```").skip(1).step_by(2).map(|b| b.trim().to_string()).collect()
    };
    let [english, chinese, japanese] = [(PAGES[0], "\n### Quotation marks on the command line\n"), (PAGES[1], "\n### 命令行上的引号\n"), (PAGES[2], "\n### コマンドラインの引用符\n")].map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english.try_into().unwrap()
}

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-shells-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("PROG.cbl"), PROGRAM).unwrap();
    dir
}

fn told(out: &std::process::Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// Runs `command` as the script `script` of `shell`: its exit code and what it told (`check` tells of a directive on
/// the standard output and ends with 0); `None` where there is no such shell.
fn in_shell(dir: &Path, shell: &[&str], script: &str, command: &str) -> Option<(Option<i32>, String)> {
    let text = if script.ends_with(".cmd") {
        format!("@{command}\r\n")
    } else if script.ends_with(".ps1") {
        format!("{command}\r\nexit $LASTEXITCODE\r\n")
    } else {
        format!("{command}\n")
    };
    std::fs::write(dir.join(script), text).unwrap();
    let program = Path::new(env!("CARGO_BIN_EXE_cobaltite")).parent().unwrap().to_path_buf();
    let path = std::env::join_paths(std::iter::once(program).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    match Command::new(shell[0]).args(&shell[1..]).arg(script).current_dir(dir).env("PATH", path).output() {
        Ok(out) => Some((out.status.code(), told(&out))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => panic!("{shell:?}: {e}"),
    }
}

/// The command is taken; and with a word which PROTOTYPE does not have (HRCDRHCDIR7K) in it, the refusal shows the directive with
/// its quotation marks and its space, so the shell has passed them on.
fn passes(dir: &Path, shell: &[&str], script: &str, command: &str) {
    let Some((code, errors)) = in_shell(dir, shell, script, command) else {
        println!("Skipped: no {}", shell[0]);
        return;
    };
    assert_eq!((code, errors.as_str()), (Some(0), ""), "{shell:?}: {command}");
    for (value, other, told) in [("REQUIRED WARNING", "REQUIRED LAX", "PROTOTYPE\"REQUIRED LAX\""), ("LOWER", "MIDDLE", "FOLDCOPYNAME")] {
        if command.contains(value) {
            let (_, errors) = in_shell(dir, shell, script, &command.replace(value, other)).unwrap();
            assert!(errors.contains(told), "{shell:?}: {command}: {errors}");
        }
    }
}

/// A parameter in quotation marks or in parentheses is the same (HRCDRHCDIR0X), in parentheses without spaces (HHBUCHCOMP08).
#[test]
fn directives_by_shell_hrcdrhcdir0x_hhbuchcomp08() {
    let [parentheses, sh, cmd, powershell_5] = commands();
    let dir = folder("forms");
    if cfg!(windows) {
        let batch = ["cmd", "/d", "/c"];
        let windows_powershell = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File"];
        let powershell_7 = ["pwsh", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File"];
        for (shell, script, command) in [
            (&batch[..], ".\\t.cmd", &cmd),
            (&batch[..], ".\\t.cmd", &parentheses),
            (&windows_powershell[..], "t.ps1", &powershell_5),
            (&windows_powershell[..], "t.ps1", &parentheses),
            (&powershell_7[..], "t.ps1", &sh),
            (&powershell_7[..], "t.ps1", &parentheses),
        ] {
            passes(&dir, shell, script, command);
        }
    } else {
        for shell in [["sh"], ["bash"]] {
            passes(&dir, &shell, "t.sh", &sh);
            passes(&dir, &shell, "t.sh", &parentheses);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The form of bash in cmd.exe, whose single quotes are characters, and in Windows PowerShell 5.1, which drops the quotation marks:
/// a message with the word that the guide names. After `--%` a variable is not replaced.
#[cfg(windows)]
#[test]
fn the_form_of_bash_in_the_shells_of_windows() {
    let [_, sh, _, powershell_5] = commands();
    let dir = folder("lost");
    let windows_powershell = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File"];
    for (shell, script) in [(&["cmd", "/d", "/c"][..], ".\\t.cmd"), (&windows_powershell[..], "t.ps1")] {
        let (_, errors) = in_shell(&dir, shell, script, &sh).unwrap();
        assert!(errors.contains("PROTOTYPEREQUIRED"), "{shell:?}: {errors}");
    }
    let variable = format!("$dir = 'WARNING'\r\n{}", powershell_5.replace("REQUIRED WARNING", "REQUIRED $dir"));
    let (_, errors) = in_shell(&dir, &windows_powershell, "t.ps1", &variable).unwrap();
    assert!(errors.to_lowercase().contains("prototype\"required $dir\""), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// USE with its file in parentheses (HRCDRHCDIR0X), as the examples of the guide and of docs/dialects/compatibility/options.md have
/// it, reads the file: a directive in it which is refused is told. A value with a space in parentheses is refused (HHBUCHCOMP08).
#[test]
fn use_in_parentheses_hrcdrhcdir0x_hhbuchcomp08() {
    let options = [
        include_str!("../../../docs/dialects/compatibility/options.md"),
        include_str!("../../../docs/zh/dialects/compatibility/options.md"),
        include_str!("../../../docs/ja/dialects/compatibility/options.md"),
    ];
    let examples = ["DIALECT(OSVS) USE(proj)", "IBMCOMP USE(proj)"];
    assert!(PAGES.iter().all(|p| p.contains(&format!("cobaltite check --dialect MF --directives \"{}\" PROG.cbl", examples[0]))));
    assert!(options.iter().all(|p| p.contains(&format!("`--directives \"{}\"`", examples[1]))));
    let dir = folder("use");
    let check = |directives: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--dialect", "MF", "--directives", directives, "PROG.cbl"]).current_dir(&dir).output().unwrap();
        (out.status.code(), told(&out))
    };
    for directives in examples {
        std::fs::write(dir.join("proj.dir"), "PROTOTYPE\"REQUIRED WARNING\"\n").unwrap();
        let (code, errors) = check(directives);
        assert!(code == Some(0) && !errors.contains("PROTOTYPE"), "{directives}: {code:?} {errors}");
        std::fs::write(dir.join("proj.dir"), "PROTOTYPE\"REQUIRED LAX\"\n").unwrap();
        let (_, errors) = check(directives);
        assert!(errors.contains("PROTOTYPE\"REQUIRED LAX\""), "{directives}: {errors}");
    }
    let (_, errors) = check("PROTOTYPE(REQUIRED WARNING)");
    assert!(errors.contains("as a parameter in parentheses cannot have spaces (HHBUCHCOMP08"), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}
