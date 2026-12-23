//! What tests need to compile programs: clang, and the runtime which they are linked with.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The options of `cobaltite compile` for clang and the runtime, or why programs cannot be
/// compiled here. clang is that of COBALTITE_CLANG, or the one on the PATH. The runtime is built
/// first, as `cargo test` does not build static libraries.
pub fn options() -> Result<&'static [String], &'static str> {
    static OPTIONS: OnceLock<Result<Vec<String>, String>> = OnceLock::new();
    let options = OPTIONS.get_or_init(|| {
        let clang = std::env::var_os("COBALTITE_CLANG").map(PathBuf::from).or_else(|| {
            let path = std::env::var_os("PATH")?;
            std::env::split_paths(&path).map(|d| d.join(if cfg!(windows) { "clang.exe" } else { "clang" })).find(|p| p.is_file())
        });
        let Some(clang) = clang else { return Err("no clang: set COBALTITE_CLANG, or put clang on the PATH".into()) };
        let exe = Path::new(env!("CARGO_BIN_EXE_cobaltite"));
        let profile = exe.parent().unwrap();
        let mut build = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        // A build with features has a target folder of its own: cargo does not copy the archive of
        // a fresh build into the folder of the profile again, so that of another build of the
        // same folder could be taken.
        let features: Vec<&str> = [("oracle", cfg!(feature = "oracle")), ("mq", cfg!(feature = "mq"))].into_iter().filter(|f| f.1).map(|f| f.0).collect();
        let target = match features.is_empty() {
            true => profile.parent().unwrap().to_path_buf(),
            false => profile.parent().unwrap().join(format!("native-{}", features.join("-"))),
        };
        build.args(["build", "-p", "cobaltite-native", "--target-dir"]).arg(&target);
        // With the database of Pro*COBOL, as the programs of `tests/oracle` need it.
        if cfg!(feature = "oracle") {
            build.args(["--features", "oracle"]);
        }
        // With the C client of IBM MQ, as the programs of `tests/mq_mode.rs` need it.
        if cfg!(feature = "mq") {
            build.args(["--features", "mq"]);
        }
        if !cfg!(debug_assertions) {
            build.arg("--release");
        }
        let built = build.status().map_err(|e| format!("cargo: {e}"))?;
        if !built.success() {
            return Err("cargo could not build cobaltite-native".into());
        }
        let archive = target.join(profile.file_name().unwrap()).join(if cfg!(windows) { "cobaltite_native.lib" } else { "libcobaltite_native.a" });
        // On Linux the runtime is linked as a shared library, made once from the archive: linking
        // a program against it takes 0.1 s instead of 0.5 s, and the executable is 300 KB instead
        // of 10 MB. Each test binary makes it if it is not there yet, at a name of its own and
        // then renames it, as they run at the same time.
        // It is in a folder of the features of the runtime, made from the archive of those.
        let lib = if cfg!(target_os = "linux") {
            let folder = profile.join(["native"].into_iter().chain(features).collect::<Vec<_>>().join("-"));
            std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            let so = folder.join("libcobaltite_native.so");
            let newer = |a: &Path, b: &Path| match (std::fs::metadata(a).and_then(|m| m.modified()), std::fs::metadata(b).and_then(|m| m.modified())) {
                (Ok(a), Ok(b)) => a >= b,
                _ => false,
            };
            if !newer(&so, &archive) {
                let tmp = profile.join(format!("libcobaltite_native.so.{}.tmp", std::process::id()));
                let mut shared = Command::new(&clang);
                shared.args(["-shared", "-Wl,--whole-archive"]).arg(&archive).args(["-Wl,--no-whole-archive", "-Wl,-soname,libcobaltite_native.so", "-o"]).arg(&tmp);
                shared.args(cobaltite_cli::link::LIBRARIES.iter().map(|l| format!("-l{l}")));
                let made = shared.status().map_err(|e| format!("clang: {e}"))?;
                if !made.success() {
                    return Err("clang could not make the shared library of the runtime".into());
                }
                std::fs::rename(&tmp, &so).map_err(|e| format!("{}: {e}", so.display()))?;
            }
            so
        } else {
            archive
        };
        // The tests compile many programs and run them once each: without optimization (-O0)
        // clang compiles them two or three times faster, and they do the same.
        Ok(vec!["--clang".into(), clang.display().to_string(), "--native-lib".into(), lib.display().to_string(), "--optimize".into(), "0".into()])
    });
    options.as_deref().map_err(String::as_str)
}
