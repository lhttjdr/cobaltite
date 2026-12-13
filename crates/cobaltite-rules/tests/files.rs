//! Reading rule files, and what is wrong with them.

use std::path::{Path, PathBuf};

use cobaltite_rules::{built_in, Dialect, Rules, Sizes};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("cobaltite-rules-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn load(&self, names: &[&str]) -> Result<Rules, String> {
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        Rules::load(&names, &self.0).map_err(|e| {
            // Without the folder, which differs each time.
            let file = Path::new(&e.file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            format!("{file}:{}: {}", e.line.unwrap_or(0), e.message)
        })
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn built_in_rules_are_valid() {
    for (name, _) in built_in() {
        let rules = Rules::load(&[name.to_string()], Path::new("")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(rules.name, name);
    }
    for d in Dialect::ALL {
        let rules = Rules::of(d);
        assert_eq!(rules.name, d.name());
        let s = &rules.storage;
        assert!(rules.syntax.is_some() && s.placing.is_some() && s.address.is_some() && s.signed_binary.is_some(), "{}", d.name());
    }
}

#[test]
fn extending() {
    let f = Folder::new("extending");
    f.write("option.toml", "name = 'option'\n[storage.binary]\nsigned = { 4 = 2, 9 = 4 }\n");
    f.write("our.toml", "name = 'our'\nextends = ['MF', 'option.toml']\n[storage]\naddress = 8\nindex = 'unknown'\n");
    let r = f.load(&["our.toml"]).unwrap();
    assert_eq!((r.name.as_str(), r.syntax.as_deref()), ("our", Some("MF")));
    // As a whole: nothing of the sizes of MF is left.
    assert_eq!(r.storage.signed_binary, Some(Sizes::Table(vec![(4, 2), (9, 4)], None)));
    assert_eq!(r.storage.unsigned_binary, Rules::of(Dialect::MicroFocus).storage.unsigned_binary);
    assert_eq!((r.storage.address, r.storage.index, r.storage.procedure_pointer), (Some(8), None, Some(4)));
    // Later ones win.
    assert_eq!(f.load(&["our.toml", "ibm"]).unwrap().storage.signed_binary, Rules::of(Dialect::Ibm).storage.signed_binary);
}

#[test]
fn lists_of_names() {
    let f = Folder::new("names");
    f.write("our.toml", "name = 'our'\nextends = ['GC']\n[names]\ndevices = ['terminal']\nregisters = 'unknown'\n");
    let r = f.load(&["our.toml"]).unwrap();
    assert_eq!(r.provided.devices, ["TERMINAL"]);
    assert_eq!(r.provided.registers, Vec::<String>::new());
    assert_eq!(r.provided.alphabets, Rules::of(Dialect::GnuCobol).provided.alphabets);
    f.write("wrong.toml", "name = 'wrong'\n[names]\ndevices = 'TERMINAL'\n");
    assert_eq!(f.load(&["wrong.toml"]).unwrap_err(), "wrong.toml:3: names.devices must be a list of words");
}

#[test]
fn mistakes() {
    let f = Folder::new("mistakes");
    let wrong = |text: &str| {
        f.write("x.toml", text);
        f.load(&["x.toml"]).map(|_| ()).unwrap_err()
    };
    assert_eq!(wrong("[storage]\naddress = 4\n"), "x.toml:0: a rule file must have a name");
    assert_eq!(wrong("name = 'x'\n[storage]\nadress = 4\n"), "x.toml:3: storage.adress is not a rule");
    assert_eq!(wrong("name = 'x'\n[storage]\naddress = 'four'\n"), "x.toml:3: storage.address must be a number of bytes");
    assert!(wrong("name = 'x'\n[storage.binary]\nsigned = { a = 4 }\n").contains("neither a number nor"));
    assert!(wrong("name = 'x'\n[storage.sync]\naddress = 3\n").contains("a power of two"));
    assert!(wrong("name = 'x'\n[storage]\nplacing = 'left'\n").contains("\"slack-before-group\", \"slack-in-group\""));
    assert!(wrong("name = 'x'\n[storage.usage]\nCOMP-3 = 4\n").starts_with("x.toml:3: storage.usage.COMP-3 cannot be set here"));
    assert!(wrong("name = 'x'\n[run]\ninspect\n").starts_with("x.toml:3:"));
    assert_eq!(wrong("name = 'x'\n[run.files]\nstate = 1\n"), "x.toml:3: run.files.state is not a rule");
    assert!(wrong("name = 'x'\n[run]\nmax-digits = 99\n").contains("must be a number from 1 to 38"));
    assert!(wrong("name = 'x'\n[sizes]\na = 1\n").starts_with("x.toml:2: there is no section sizes"));
    assert!(wrong("name = 'x'\nextends = ['VAX']\n").starts_with("x.toml:2: there are no rules VAX"));
    assert!(wrong("name = 'x'\nextends = ['x.toml']\n").contains("extends itself"));
    assert!(f.load(&["missing.toml"]).unwrap_err().contains("missing.toml"));
}

#[test]
fn rules_for_executing() {
    let f = Folder::new("run");
    // The two agree in nothing, or it would not be a rule.
    let (ibm, gc) = (Rules::of(Dialect::Ibm).run.complete().unwrap(), Rules::of(Dialect::GnuCobol).run.complete().unwrap());
    let (ibm, gc) = (format!("{ibm:#?}"), format!("{gc:#?}"));
    let same: Vec<_> = ibm.lines().zip(gc.lines()).filter(|(a, b)| a == b && a.contains(':')).collect();
    assert!(same.is_empty() && ibm != gc, "{same:?}");

    assert_eq!(Rules::of(Dialect::MicroFocus).run.complete().unwrap_err().len(), 30);
    f.write("x.toml", "name = 'x'\nextends = ['GC']\n[run]\ninspect = 'by-position'\n[run.sort]\nrecords = 'unknown'\n");
    let run = f.load(&["x.toml"]).unwrap().run;
    assert_eq!((run.inspects_by_phrase, run.complete()), (Some(false), Err(vec!["run.sort.records"])));
}

/// What the documentation shows has to work.
#[test]
fn example_in_the_documentation() {
    let text = include_str!("../../../docs/semantic-rules.md").replace("\r\n", "\n");
    let f = Folder::new("documentation");
    let mut names = Vec::new();
    let blocks = text.split("```toml\n").skip(1).map(|b| b.split("```").next().unwrap());
    for block in blocks.filter(|b| b.starts_with("name = ")) {
        let name = format!("{}.toml", block.split('"').nth(1).unwrap());
        f.write(&name, block);
        names.push(name);
    }
    assert_eq!(names, ["our-mf.toml", "ibmcomp.toml", "our-run.toml"]);
    let r = f.load(&["our-mf.toml"]).unwrap();
    assert_eq!(r.storage.signed_binary.as_ref().unwrap().get(3), Some(2));
    assert_eq!(r.storage.address, Some(8));
    let run = f.load(&["our-run.toml"]).unwrap().run.complete().unwrap();
    assert!(run.names_have_case && !run.inspects_by_phrase);
}
