//! Folders for tests of programs whose rules are those of UNIX, which also run on Windows.

/// The path of a folder `name` for the files of a test, which names of files and variables of UNIX can hold: without the
/// drive of Windows, whose `:` is there the separator of a list of paths. It is on the drive of the current folder, as
/// the folder of cargo for the files of tests is.
pub fn folder(name: &str) -> std::path::PathBuf {
    if cfg!(windows) {
        let all = env!("CARGO_TARGET_TMPDIR").replace('\\', "/");
        let below = all.split_once(':').map_or(all.as_str(), |(_, below)| below);
        format!("{below}/{name}").into()
    } else {
        std::env::temp_dir().join(name)
    }
}
