use std::hash::{DefaultHasher, Hasher};
use std::{fs, path};

fn main() {
    if !path::Path::new("odpi/include/dpi.h").exists() {
        println!("The odpi submodule isn't initialized. Run the following commands.");
        println!("  git submodule init");
        println!("  git submodule update");
        std::process::exit(1);
    }

    // Cobaltite: cc tells cargo which environment variables count, and then cargo no longer looks at the sources by itself.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=odpi");
    // Cobaltite: sccache does not look at the C library when it takes this crate, or one which is linked with it, from its cache. So the crate has
    // a constant of what is in the sources (`src/lib.rs`), which makes it another one, and all which use it.
    let mut hasher = DefaultHasher::new();
    let mut folders = vec![path::PathBuf::from("odpi")];
    while let Some(folder) = folders.pop() {
        let mut all: Vec<path::PathBuf> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect();
        all.sort();
        for p in all {
            if p.is_dir() {
                folders.push(p);
            } else {
                hasher.write(&fs::read(&p).unwrap());
            }
        }
    }
    println!("cargo:rustc-env=ODPI_SOURCES={:016x}", hasher.finish());

    cc::Build::new()
        .file("odpi/embed/dpi.c")
        .include("odpi/include")
        .flag_if_supported("-Wno-unused-parameter")
        .compile("libodpic.a");
}
