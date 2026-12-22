//! What the settings of each file of a project of Micro Focus cost, with a rule file and a cobol.dir, with the
//! cache of rules, directives and syntax (src/cache.rs, T0219) and without it: the same settings. Only the times
//! are printed, not checked (a busy machine could fail it); that nothing is found again is checked by counting,
//! in the unit tests of src/cache.rs.
//! On the build machine:
//! `cargo test --locked --release -p cobaltite-project --test settings_cache -- --nocapture`.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use cobaltite_project::{outside_directives, rules_of, syntax_of, without_cache, Project};

const FILES: usize = 400;

fn project() -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-settings-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    // Written long ago: values found from files written in the last 2 seconds are not kept (src/cache.rs).
    let write = |name: &str, text: &str| {
        let file = std::fs::File::create(root.join(name)).unwrap();
        std::io::Write::write_all(&mut &file, text.as_bytes()).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
    };
    write(
        "cobaltite.toml",
        "[project]\nsources = [\"src\"]\n\n[source]\ndialect = \"mf\"\nrules = [\"mine.toml\"]\ndirectives = [\"OSVS\"]\n",
    );
    write("base.toml", "format = 1\nname = \"base\"\nextends = [\"MF\"]\n");
    write("mine.toml", "format = 1\nname = \"mine\"\nextends = [\"base.toml\"]\n");
    write("cobol.dir", "SOURCETABSTOP\"4\" USE\"more\"\n");
    write("more.dir", "COPYEXT\"cpy,cbl\"\n");
    for n in 0..FILES {
        write(&format!("src/P{n:04}.cbl"), &format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P{n:04}.\n"));
    }
    root
}

/// What is asked for each file when a project is indexed: its settings (which take the syntax for the tabs and
/// the directives for PREPROCESS), then the rules, syntax and directives the backend reads it with, several times.
fn settings_of_all(project: &Project, files: &[PathBuf]) -> (Duration, Vec<String>) {
    let started = Instant::now();
    let mut out = Vec::new();
    for file in files {
        let s = project.settings_for(file);
        let rules = rules_of(&s).unwrap();
        let mut syntax = None;
        for _ in 0..4 {
            syntax = Some(syntax_of(&s).unwrap());
        }
        let directives = outside_directives(&s).unwrap();
        out.push(format!("{s:?} {} {:?} {:?} {:?}", rules.name, rules.syntax, syntax, directives));
    }
    (started.elapsed(), out)
}

#[test]
fn settings_of_many_files_cached() {
    let root = project();
    let project = Project::open(&root).unwrap();
    let files: Vec<PathBuf> = project.files().into_iter().map(|f| PathBuf::from(f.path)).collect();
    assert_eq!(files.len(), FILES);
    let (uncached, without) = without_cache(|| settings_of_all(&project, &files));
    let (cached, with) = settings_of_all(&project, &files);
    assert_eq!(with, without);
    assert!(with[0].contains("SOURCETABSTOP") && with[0].contains("COPYEXT"), "{}", with[0]);
    println!(
        "settings of {FILES} files: {uncached:?} without the cache, {cached:?} with it ({:.1}x)",
        uncached.as_secs_f64() / cached.as_secs_f64().max(1e-9)
    );
    // A change is seen by the next file.
    std::fs::write(root.join("cobol.dir"), "SOURCETABSTOP\"3\"\n").unwrap();
    let s = project.settings_for(&files[0]);
    assert_eq!(syntax_of(&s).unwrap().own_tab_length().map(|(n, _)| n), Some(3));
    assert_eq!(s.tab_length, 3);
    std::fs::remove_dir_all(&root).unwrap();
}
