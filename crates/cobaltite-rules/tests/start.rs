//! The work of a start, by count: the rules of a dialect are read when they are first asked for, and those of the others are
//! not (`design/grammar-files.md`). In a test binary of its own, as `Rules::of` keeps them for the whole process.

use std::path::Path;

use cobaltite_rules::{files_read, Dialect, Rules};

#[test]
fn only_the_dialect_which_is_asked_for_is_read() {
    let read = |what: &dyn Fn()| {
        let before = files_read();
        what();
        files_read() - before
    };
    for d in Dialect::ALL {
        let alone = read(&|| drop(Rules::load(&[d.name().to_string()], Path::new("")).unwrap()));
        assert!(alone > 0);
        assert_eq!(read(&|| drop(Rules::of(d))), alone, "{}: its own files, and no others", d.name());
        assert_eq!(read(&|| drop(Rules::of(d))), 0, "{}: kept", d.name());
    }
}
