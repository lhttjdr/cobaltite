//! Reading XML documents.

use cobaltite_runtime::json::Dialect;
use cobaltite_runtime::xml::{escaped, EventKind, Stop, Xml};

fn shown(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

/// One line for each event.
fn events(segments: &[&str]) -> Result<Vec<String>, String> {
    let mut x = Xml::new(segments[0].as_bytes(), true);
    let mut next = 1;
    let mut out = Vec::new();
    let told = |s: Stop| match s {
        Stop::NotWellFormed(t) => format!("wrong: {t}"),
        Stop::NotSupported(t) => format!("unsupported: {t}"),
    };
    while let Some(e) = x.next_event().map_err(told)? {
        let mut line = format!("{} {{{}}}", e.kind.name(), shown(&e.text));
        if !e.prefix.is_empty() || !e.namespace.is_empty() {
            line += &format!(" {}={}", shown(&e.prefix), shown(&e.namespace));
        }
        if e.is_complete == Some(false) {
            line += " ...";
        }
        if let Some((code, _)) = e.exception {
            line += &format!(" {code}");
        }
        out.push(line);
        if e.kind == EventKind::EndOfInput {
            match segments.get(next) {
                Some(s) => x.more(s.as_bytes()),
                None => x.finish(),
            }
            next += 1;
        }
    }
    Ok(out)
}

#[track_caller]
fn check(document: &str, expected: &[&str]) {
    let all = events(&[document]).unwrap();
    assert_eq!(all[1..all.len() - 1], *expected);
    assert_eq!((all[0].as_str(), all[all.len() - 1].as_str()), ("START-OF-DOCUMENT {}", "END-OF-DOCUMENT {}"));
}

/// The first example for the parser in the Programming Guide of IBM.
#[test]
fn simple_document() {
    check("<?xml version=\"1.0\"?><msg type=\"short\">Hello, World!</msg>", &[
        "VERSION-INFORMATION {1.0}", "START-OF-ELEMENT {msg}", "ATTRIBUTE-NAME {type}", "ATTRIBUTE-CHARACTERS {short}",
        "CONTENT-CHARACTERS {Hello, World!}", "END-OF-ELEMENT {msg}",
    ]);
}

#[test]
fn all_kinds() {
    check(
        "<?xml version='1.0' encoding=\"UTF-8\" standalone='no' ?>\n<!DOCTYPE a SYSTEM \"a'b.dtd\">\r\n<!-- c\r\nd --><?pi some  data ?><a\n b = 'x&#x41;&amp;\ty'>\
         Ham &amp; turkey&lt;<![CDATA[<&]]]>x&who;y<c/><?t?></a >\n<!--e-->  ",
        &[
            "VERSION-INFORMATION {1.0}", "ENCODING-DECLARATION {UTF-8}", "STANDALONE-DECLARATION {no}",
            "DOCUMENT-TYPE-DECLARATION {a}", "COMMENT { c\nd }", "PROCESSING-INSTRUCTION-TARGET {pi}",
            "PROCESSING-INSTRUCTION-DATA {some  data }", "START-OF-ELEMENT {a}", "ATTRIBUTE-NAME {b}",
            "ATTRIBUTE-CHARACTERS {xA& y}", "CONTENT-CHARACTERS {Ham & turkey<}", "START-OF-CDATA-SECTION {}",
            "CONTENT-CHARACTERS {<&]}", "END-OF-CDATA-SECTION {}", "CONTENT-CHARACTERS {x}", "UNRESOLVED-REFERENCE {who}",
            "CONTENT-CHARACTERS {y}", "START-OF-ELEMENT {c}", "END-OF-ELEMENT {c}", "PROCESSING-INSTRUCTION-TARGET {t}",
            "END-OF-ELEMENT {a}", "COMMENT {e}",
        ],
    );
    check("  <a>é\u{1D11E}&#233;</a>", &["START-OF-ELEMENT {a}", "CONTENT-CHARACTERS {é\u{1D11E}é}", "END-OF-ELEMENT {a}"]);
    check("<!DOCTYPE a PUBLIC \"-//b\" 'c'><a>\r\n ]] </a>", &[
        "DOCUMENT-TYPE-DECLARATION {a}", "START-OF-ELEMENT {a}", "CONTENT-CHARACTERS {\n ]] }", "END-OF-ELEMENT {a}",
    ]);
}

#[test]
fn namespaces() {
    check("<a xmlns='u' xmlns:p='v' p:x='1' x='2'><p:b xmlns=''><c/></p:b><d xml:lang='e'/></a>", &[
        "START-OF-ELEMENT {a} =u", "NAMESPACE-DECLARATION {} =u", "NAMESPACE-DECLARATION {} p=v", "ATTRIBUTE-NAME {x} p=v",
        "ATTRIBUTE-CHARACTERS {1}", "ATTRIBUTE-NAME {x}", "ATTRIBUTE-CHARACTERS {2}", "START-OF-ELEMENT {b} p=v",
        "NAMESPACE-DECLARATION {}", "START-OF-ELEMENT {c}", "END-OF-ELEMENT {c}", "END-OF-ELEMENT {b} p=v", "START-OF-ELEMENT {d} =u",
        "ATTRIBUTE-NAME {lang} xml=http://www.w3.org/XML/1998/namespace", "ATTRIBUTE-CHARACTERS {e}", "END-OF-ELEMENT {d} =u", "END-OF-ELEMENT {a} =u",
    ]);
    check("<p:a q:b='1'/>", &[
        "EXCEPTION {p:a} 264193", "START-OF-ELEMENT {a} p=", "EXCEPTION {q:b} 264192", "ATTRIBUTE-NAME {b} q=",
        "ATTRIBUTE-CHARACTERS {1}", "END-OF-ELEMENT {a} p=",
    ]);
}

/// The program PARSESEG in the Programming Guide of IBM, and the example about what is
/// after the root element.
#[test]
fn segments() {
    let all = events(&["<?xml version='1.0'?>", "<Tagline>", "COBOL is the language of the future!", "</Tagline>"]).unwrap();
    assert_eq!(all, [
        "START-OF-DOCUMENT {}", "VERSION-INFORMATION {1.0}", "END-OF-INPUT {}", "START-OF-ELEMENT {Tagline}", "END-OF-INPUT {}",
        "CONTENT-CHARACTERS {COBOL is the language of the future!} ...", "END-OF-INPUT {}", "CONTENT-CHARACTERS {}",
        "END-OF-ELEMENT {Tagline}", "END-OF-DOCUMENT {}",
    ]);
    let all = events(&["<T>x</T> <", "!--First comment--", "> <?pi data?> <!-", "-This comment ends this segment-->", "<!--no-->"]).unwrap();
    assert_eq!(all[3..], [
        "END-OF-ELEMENT {T}", "END-OF-INPUT {}", "END-OF-INPUT {}", "COMMENT {First comment}", "PROCESSING-INSTRUCTION-TARGET {pi}",
        "PROCESSING-INSTRUCTION-DATA {data}", "END-OF-INPUT {}", "COMMENT {This comment ends this segment}", "END-OF-DOCUMENT {}",
    ]);
    let all = events(&["<?x", "ml version='1.0'?><a ", "b='1'>x<![CDA", "TA[y", "z]]></", "a>"]).unwrap();
    assert_eq!(all, [
        "START-OF-DOCUMENT {}", "END-OF-INPUT {}", "VERSION-INFORMATION {1.0}", "END-OF-INPUT {}", "START-OF-ELEMENT {a}",
        "ATTRIBUTE-NAME {b}", "ATTRIBUTE-CHARACTERS {1}", "CONTENT-CHARACTERS {x}", "END-OF-INPUT {}",
        "START-OF-CDATA-SECTION {}", "CONTENT-CHARACTERS {y} ...", "END-OF-INPUT {}", "CONTENT-CHARACTERS {z}", "END-OF-CDATA-SECTION {}",
        "END-OF-INPUT {}", "END-OF-ELEMENT {a}", "END-OF-DOCUMENT {}",
    ]);
    // A character in two segments comes in one event.
    let mut x = Xml::new(b"<a>b\xC3", true);
    let mut next = || x.next_event().unwrap().unwrap();
    assert_eq!([next().kind, next().kind, next().kind, next().kind], [EventKind::StartOfDocument, EventKind::StartOfElement, EventKind::ContentCharacters, EventKind::EndOfInput]);
    x.more(b"\xA9</a>");
    assert_eq!(x.next_event().unwrap().unwrap().text, b"\xC3\xA9");
    for (segments, why) in [
        (["<a b='c", "d'/>"], "within the value"),
        (["<a>b&am", "p;</a>"], "after a &"),
        (["<a><!-- b", "--></a>"], "within a comment"),
        (["<a><?b c", "?></a>"], "within a processing instruction"),
        (["<a><![CDATA[b]", "]></a>"], "after a ]"),
        (["<a>b\r", "\n</a>"], "after a carriage return"),
    ] {
        let e = events(&segments).unwrap_err();
        assert!(e.starts_with("unsupported: the end of a segment") && e.contains(why), "{e}");
    }
    assert!(events(&["<a>b]]", "></a>"]).unwrap_err().contains("]]>"));
}

#[test]
fn mismatch() {
    let all = events(&["<msg>Hello</mmsg>"]).unwrap();
    assert_eq!(all[3..], ["EXCEPTION {<msg>Hello</mmsg>} 798773"]);
}

#[test]
fn not_well_formed() {
    for s in [
        "", "x", "<a>", "<a></a><b/>", "<a/>x", "</a>", "<a", "<a>b", " <?xml version='1.0'?><a/>", "<?xml encoding='UTF-8'?><a/>",
        "<?xml version='1.0' standalone='maybe'?><a/>", "<?xml version='1.0' standalone='no' encoding='x'?><a/>", "<?xml version='1.0' a='b'?><a/>",
        "<?xml version='1.0'encoding='x'?><a/>", "<a b/>", "<a b=c/>", "<a b='1' b='2'/>", "<a b='1'c='2'/>", "<a b='<'/>", "<a b='&c;'/>", "<a b='&'/>",
        "<1a/>", "< a/>", "<a>&b;</a>", "<a>&#0;</a>", "<a>&#xD800;</a>", "<a>&#;</a>", "<a>&#X41;</a>", "<a>&#99999999999;</a>", "<a>& b;</a>",
        "<a>b]]>c</a>", "<a>\u{1}</a>", "<a><!-- -- --></a>", "<a><!-- ---></a>", "<a><?xml version='1.0'?></a>", "<a><!b></a>",
        "<a><![CDATA[b</a>", "<![CDATA[b]]><a/>", "<a/><!DOCTYPE a>", "<!DOCTYPE a><!DOCTYPE a><a/>", "<!DOCTYPE a FOO 'b'><a/>", "<!DOCTYPE a PUBLIC 'b'><a/>",
        "<a:b:c/>", "<:a/>", "<a:/>", "<a xmlns:b=''/>", "<a xmlns:xmlns='b'/>", "<a xmlns:xml='b'/>", "<xmlns:a/>", "<a><b></a></b>x",
        "<a xmlns:b='x' xmlns:c='x' b:d='' c:d=''/>", "<a></ a>", "<a></a b>", "<a / >", "<?b:c?><a/>", "<?b!c?><a/>", "<?>?><a/>", "<a>\u{FFFF}</a>",
    ] {
        let e = events(&[s]);
        let is_known = s.contains("</a></b>");
        assert!(if is_known { e.is_ok() } else { e.as_ref().is_err_and(|e| e.starts_with("wrong:")) }, "{s}: {e:?}");
    }
    for s in ["<?xml version='1.1'?><a/>", "<!DOCTYPE a [<!ENTITY b 'c'>]><a/>", "<é/>", "\u{FEFF}<a/>"] {
        assert!(events(&[s]).unwrap_err().starts_with("unsupported:"), "{s}");
    }
    let stop = |text: &[u8], is_unicode| {
        let mut x = Xml::new(text, is_unicode);
        loop {
            match x.next_event() {
                Err(e) => return e,
                Ok(e) => assert_ne!(e.unwrap().kind, EventKind::EndOfElement),
            }
        }
    };
    assert!(matches!(stop(b"<a>\xFF</a>", true), Stop::NotWellFormed(_)));
    assert!(matches!(stop("<a>é</a>".as_bytes(), false), Stop::NotSupported(_)));
    assert!(matches!(stop(b"<a>&#233;</a>", false), Stop::NotSupported(_)));
}

#[test]
fn writes() {
    let both = |is_attribute, gnucobol: &str, ibm: &str| {
        let text = b"a&<>\"'\t\r\nb";
        assert_eq!(shown(&escaped(text, is_attribute, Dialect::GnuCobol)), gnucobol);
        assert_eq!(shown(&escaped(text, is_attribute, Dialect::Ibm)), ibm);
    };
    both(false, "a&amp;&lt;&gt;&quot;'\t&#13;\nb", "a&amp;&lt;&gt;&quot;&apos;\t\r\nb");
    both(true, "a&amp;&lt;&gt;&quot;'&#9;&#13;&#10;b", "a&amp;&lt;&gt;&quot;&apos;\t\r\nb");
}
