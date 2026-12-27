//! What the bytes of a source say of its classes, so that not every source of a project is parsed to find one.

use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headings {
    /// It has a CLASS-ID, or can get one from a copybook, as it has no PROGRAM-ID; or it is in UTF-16.
    pub may_have_classes: bool,
    /// The words after CLASS-ID, in upper case.
    classes: Vec<String>,
}

impl Headings {
    /// Those of a file. One which cannot be read is told when it is parsed, so it may have classes.
    pub fn of(path: &Path) -> Headings {
        match std::fs::read(path) {
            Ok(bytes) => Headings::in_text(&bytes),
            Err(_) => Headings { may_have_classes: true, classes: Vec::new() },
        }
    }

    pub fn in_text(bytes: &[u8]) -> Headings {
        let text = String::from_utf8_lossy(bytes).to_ascii_uppercase();
        let word = |after: &str| -> String {
            let after = after.trim_start_matches(|c: char| c == '.' || c.is_whitespace());
            after.chars().take_while(|c| *c != '.' && !c.is_whitespace()).collect()
        };
        let classes: Vec<String> = text.split("CLASS-ID").skip(1).map(word).collect();
        Headings { may_have_classes: !classes.is_empty() || !text.contains("PROGRAM-ID") || bytes.contains(&0), classes }
    }

    /// Whether a CLASS-ID names this class, which is in upper case.
    pub fn names(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_by_their_headings() {
        let of = |text: &str| Headings::in_text(text.as_bytes());
        let class = of("       class-id. Account data is protected.\n");
        assert!(class.may_have_classes && class.names("ACCOUNT") && !class.names("BASE"));
        assert!(!of("       PROGRAM-ID. P.\n").may_have_classes);
        // The heading can come from a copybook.
        assert!(of("       COPY HEAD.\n").may_have_classes);
        assert!(Headings::in_text(b"P\0R\0").may_have_classes);
        assert!(Headings::of(Path::new("not/there.cbl")).may_have_classes);
    }
}
