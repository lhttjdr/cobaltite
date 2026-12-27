//! Where a class is looked for whose data another one gets by WITH DATA ([MF OO COBOL] 11.3.2.1 and 15.2.1 of "OO Programming
//! with Object COBOL", Server Express 2.0): how many sources are parsed for it. See `cobaltite_semantics::with_data`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_core::class_headings::Headings;
use cobaltite_core::util::encode_with;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::with_data::{Classes, Sources};

fn class(name: &str, head: &str) -> String {
    let others: String = ["Account", "Savings", "Cheque"].iter().filter(|n| **n != name).map(|n| format!("           {n} IS CLASS \"{}\"\n", n.to_lowercase())).collect();
    format!(
        "      * \u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{3001}COPY \u{53e5}\u{306f}\u{306a}\u{3044}
       CLASS-ID. {name} {head}.
      * \u{6ce8}\u{8a18}
       OBJECT SECTION.
       CLASS-CONTROL.
      * \u{30af}\u{30e9}\u{30b9}\u{306e}\u{4e00}\u{89a7}
{others}           {name} IS CLASS \"{}\"
           Base IS CLASS \"base\".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Own-{name} PIC X.
       END OBJECT.
       END CLASS {name}.
",
        name.to_lowercase()
    )
}

/// Of 22 sources with Japanese comments, in Shift_JIS or in UTF-8, only the one which has the class by its CLASS-CONTROL
/// (HRLHLHOOXT04) is parsed, once for the two classes which get its data.
#[test]
fn only_the_source_of_the_class_is_parsed_hrlhlhooxt04() {
    let mut sources = vec![("acct-source.cbl".to_string(), class("Account", "DATA IS PROTECTED INHERITS FROM Base"))];
    sources.push(("Savings.cbl".to_string(), class("Savings", "INHERITS FROM Account WITH DATA")));
    sources.push(("Cheque.cbl".to_string(), class("Cheque", "INHERITS FROM Account WITH DATA")));
    sources.extend((1..20).map(|i| (format!("Other{i}.cbl"), class(&format!("Other-{i}"), "DATA IS PROTECTED INHERITS FROM Base"))));
    assert_eq!(sources.len(), 22);
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let parse = |text: &str| {
        let results = parser.parse_string(text);
        assert!(results.valid, "{:?}\n{text}", results.errors);
        results.tree.unwrap()
    };
    for is_sjis in [true, false] {
        let bytes = |text: &str| encode_with(text, is_sjis.then_some("Shift_JIS")).unwrap();
        let all = Sources::with_headings(sources.iter().map(|(file, text)| (PathBuf::from(file), Headings::in_text(&bytes(text)))));
        let mut classes = Classes::new(Arc::new(all));
        let mut parsed = Vec::new();
        for (file, text) in &sources[1..3] {
            let mut read = |path: &Path| {
                parsed.push(path.display().to_string());
                let (_, text) = sources.iter().find(|(f, _)| Path::new(f) == path)?;
                Some(parse(text))
            };
            let inherited = classes.inherit(Path::new(file), &parse(text), &mut read);
            assert!(inherited.lacks().is_empty(), "{file}: {:?}", inherited.lacks().iter().map(|i| i.text.clone()).collect::<Vec<_>>());
            assert_eq!(classes.used().collect::<Vec<_>>(), [Path::new("acct-source.cbl")], "{file}");
        }
        assert_eq!(parsed, ["acct-source.cbl"], "{is_sjis}");
    }
}
