//! `cobaltite compile`: makes a native program, with LLVM. docs/translation/native.md tells how.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::json::Sink;
use crate::run::{lowered, report_assumed, warn_as_first, warn_of_library, Lowered};
use crate::targets::{self, Made};
use crate::terminal::complain;
use crate::Options;

/// The name of the runtime which each program is linked with.
const NATIVE_LIB: &str = if cfg!(windows) { "cobaltite_native.lib" } else { "libcobaltite_native.a" };

pub fn cmd_compile(o: &Options) -> ExitCode {
    compile(o).unwrap_or_else(|code| code)
}

fn compile(o: &Options) -> Result<ExitCode, ExitCode> {
    let wrong = |e: String| {
        eprintln!("{e}");
        ExitCode::from(2)
    };
    let Some(output) = &o.output else { return Err(wrong("compile needs -o <program>, the file to write.".into())) };
    if !o.arguments.is_empty() || o.debugging {
        return Err(wrong("--debugging and arguments are for run. A compiled program gets its arguments when it is executed, and the switch for USE FOR DEBUGGING from COBALTITE_DEBUGGING=1.".into()));
    }
    if !o.inputs.is_empty() || o.mcs.is_some() {
        return Err(wrong("--input and --mcs are for run; compiled programs do not have them.".into()));
    }
    let all = lowered(o)?;
    warn_as_first(&all, &mut Sink::Text);
    warn_of_library(&all, None, &mut Sink::Text);
    report_assumed(&all, &mut Sink::Text);
    build(o, &all, output).map(|()| ExitCode::SUCCESS)
}

/// Whether these programs can be compiled, whichever of them starts the run; what is refused is told to `sink`. Neither
/// clang nor the runtime is needed for that.
pub fn accepts(all: &Lowered, sink: &mut Sink) -> bool {
    let sources: Vec<String> = (0..all.programs.len()).map(|i| all.file(i)).collect();
    let errors = cobaltite_llvm::refused(&all.programs, &sources);
    for e in &errors {
        // The file of the program, also for a place in a copybook, as the outermost COPY statement has it.
        let outermost = std::iter::successors(Some(&e.position), |p| p.copied_at.as_deref()).last().and_then(|p| p.file.as_deref());
        let program = sources.iter().position(|s| Some(s.as_str()) == outermost).unwrap_or(0);
        let refusal = cobaltite_ir::Error { position: e.position.clone(), text: e.text.clone() };
        crate::refusals::tell(sink, &told(all, e), &refusal, Path::new(&sources[program]), &all.programs[program].unspecified);
    }
    errors.is_empty()
}

fn told(all: &Lowered, e: &cobaltite_llvm::Error) -> String {
    format!("{}:{}:{}: {}", all.file_of(&e.position, ""), e.position.line, e.position.column, e.text)
}

/// Compiles the programs to the native program `output`, or to its LLVM IR with --emit-llvm.
pub fn build(o: &Options, all: &Lowered, output: &Path) -> Result<(), ExitCode> {
    let wrong = |e: String| {
        eprintln!("{e}");
        ExitCode::from(2)
    };
    let sources: Vec<String> = (0..all.programs.len()).map(|i| all.file(i)).collect();
    let coverage = if o.coverage.is_some() { crate::coverage::templates(&all.programs, &all.sources, &all.texts, &all.ids) } else { Vec::new() };
    let ll = match cobaltite_llvm::compile(&all.programs, &sources, o.switches.as_deref().unwrap_or_default(), &coverage) {
        Ok(ll) => ll,
        Err(errors) => {
            for e in errors {
                complain(&told(all, &e));
            }
            return Err(ExitCode::from(1));
        }
    };
    if o.emit_llvm {
        let ll_file = output.with_extension("ll");
        targets::checked(&[(ll_file.clone(), Made::Shape("; Compiled by cobaltite from COBOL.".into(), ""))], &all.sources).map_err(wrong)?;
        return write(&ll_file, &ll);
    }
    targets::checked(&[(output.to_path_buf(), Made::Program)], &all.sources).map_err(wrong)?;
    let clang = clang(o).map_err(wrong)?;
    let native = native_lib(o).map_err(wrong)?;
    // A name of its own, as `<program>.ll` can be a file of the user, or that of an earlier --emit-llvm.
    let mut name = output.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.ll", std::process::id()));
    let ll_file = output.with_file_name(name);
    write(&ll_file, &ll)?;
    let mut command = Command::new(&clang);
    let level = o.optimize.as_deref().unwrap_or("2");
    command.arg(format!("-O{level}")).arg("-Wno-override-module").arg(&ll_file);
    // A shared library of the runtime (`libcobaltite_native.so`) is linked as such: the program
    // finds it at run time by the rpath of its folder.
    let is_shared = matches!(native.extension().and_then(|e| e.to_str()), Some("so" | "dylib" | "dll"));
    if is_shared && !cfg!(windows) {
        if let Some(dir) = native.parent().filter(|d| !d.as_os_str().is_empty()) {
            command.arg(format!("-Wl,-rpath,{}", dir.display()));
        }
    }
    command.arg(&native).arg("-o").arg(output);
    // The MSVC linker does not strip.
    if !cfg!(windows) {
        command.arg("-s");
    }
    command.args(cobaltite_cli::link::LIBRARIES.iter().map(|l| format!("-l{l}")));
    for framework in cobaltite_cli::link::FRAMEWORKS {
        command.arg("-framework").arg(framework);
    }
    let status = command.status();
    let _ = std::fs::remove_file(&ll_file);
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => {
            complain(&format!("{} failed ({s}).", clang.display()));
            Err(ExitCode::from(3))
        }
        Err(e) => {
            complain(&format!("{}: {e}", clang.display()));
            Err(ExitCode::from(3))
        }
    }
}

fn write(file: &Path, text: &str) -> Result<(), ExitCode> {
    std::fs::write(file, text).map_err(|e| {
        complain(&format!("{}: {e}", file.display()));
        ExitCode::from(3)
    })
}

/// clang as --clang or COBALTITE_CLANG tell, or else the one on the PATH.
fn clang(o: &Options) -> Result<PathBuf, String> {
    if let Some(c) = o.clang.clone().or_else(|| std::env::var_os("COBALTITE_CLANG").map(PathBuf::from)) {
        return Ok(c);
    }
    let name = if cfg!(windows) { "clang.exe" } else { "clang" };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file()).ok_or_else(|| {
        "clang was not found. compile needs clang of LLVM to make the native program: put it on the PATH, or tell where it is with --clang or COBALTITE_CLANG.".to_string()
    })
}

/// The runtime as --native-lib tells, or else the one next to cobaltite.
fn native_lib(o: &Options) -> Result<PathBuf, String> {
    let lib = match &o.native_lib {
        Some(l) => l.clone(),
        None => {
            let exe = std::env::current_exe().map_err(|e| format!("Where cobaltite is cannot be told: {e}"))?;
            exe.parent().unwrap_or(Path::new(".")).join(NATIVE_LIB)
        }
    };
    if lib.is_file() {
        Ok(lib)
    } else {
        Err(format!("{} was not found. It is the runtime of compiled programs, which is built with cobaltite (cargo build -p cobaltite-native); tell where it is with --native-lib.", lib.display()))
    }
}
