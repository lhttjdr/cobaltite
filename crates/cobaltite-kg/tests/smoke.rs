use cobaltite_core::data::{Data, Position, Tag, Token};
use cobaltite_core::sources::ListSource;

/// A crude tokenizer, enough for a smoke test.
fn tokens(text: &str) -> Vec<Data> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let pos = |i: usize| Position::new(None, i as i32 + 1, 1, i as i32 + 1);
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let tags: Vec<Tag>;
        if c == ' ' || c == '\n' {
            while i < chars.len() && (chars[i] == ' ' || chars[i] == '\n') { i += 1; }
            tags = vec![Tag::SEPARATOR, Tag::WHITESPACE];
        } else if c.is_alphabetic() {
            while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '-') { i += 1; }
            tags = vec![Tag::WORD];
        } else if c.is_numeric() {
            while i < chars.len() && chars[i].is_numeric() { i += 1; }
            tags = vec![Tag::NUMBER];
        } else {
            i += 1;
            tags = vec![Tag::SEPARATOR];
        }
        let s: String = chars[start..i].iter().collect();
        let mut tags = tags;
        tags.push(Tag::PROGRAM_TEXT_AREA);
        out.push(Data::Token(Token::new(s, pos(start), pos(i - 1), &tags)));
    }
    out
}

#[test]
fn parses_and_generates_a_small_grammar() {
    let src = "grammar Demo extends DemoBase.\n\
               def top = ( alpha | beta ) [ GAMMA ] (delta)* eof end\n\
               def alpha = ALPHA x::y end\n\
               private def beta = BETA %not GAMMA inner where def inner = $( FOO => alpha | BAR => beta ) end end\n";
    let g = cobaltite_kg::kg_grammars();
    let tree = cobaltite_kg::parse_tokens(&g, Box::new(ListSource::new(tokens(src)))).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    println!("{}", code);
    assert!(code.contains("b.rule(g, \"beta$inner\", \"inner\""));
    assert!(code.contains("ext(\"x\", \"y\")"));
    assert!(code.contains("Visibility::Private"));
}

#[test]
fn marks_of_access() {
    let generate = |src: &str| {
        let tree = cobaltite_kg::parse_tokens(&cobaltite_kg::kg_grammars(), Box::new(ListSource::new(tokens(src)))).ok()?;
        let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).ok()?;
        Some(code.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let code = generate("grammar Demo extends DemoBase.\n def top = ALPHA (%readwrite x | %only(MF) %any y) end\n").unwrap();
    assert!(code.contains("access(Access::ReadWrite, r(") && code.contains("only(&[\"MF\"], access(Access::Any, r("), "{code}");
    assert_eq!(generate("grammar Demo extends DemoBase.\n def top = ALPHA (%reads x) end\n"), None);
}

#[test]
fn marks_of_dialects() {
    let src = "grammar Demo extends DemoBase.\n\
               def top = %only(MF GC) ALPHA [%except(IBM) BETA | x : GAMMA] end\n";
    let g = cobaltite_kg::kg_grammars();
    let tree = cobaltite_kg::parse_tokens(&g, Box::new(ListSource::new(tokens(src)))).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    // However it is laid out.
    let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(code.contains("only( &[\"MF\", \"GC\"]"), "{code}");
    assert!(code.contains("except(&[\"IBM\"], keyword(\"BETA\"))"), "{code}");
    let src = "grammar Demo extends DemoBase.\n def top = %only(ISO<2002 GC MF>=9 IBM<6.1) ALPHA end\n";
    let tree = cobaltite_kg::parse_tokens(&g, Box::new(ListSource::new(tokens(src)))).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    assert!(code.contains("only(&[\"ISO<2002\", \"GC\", \"MF>=9\", \"IBM<6.1\"]"), "{code}");
    // A product of Micro Focus, as 2.3 Update 1 of level 18 (Cobol.kg, OPERATOR-ID); what follows
    // after a space is the next dialect.
    let src = "grammar Demo extends DemoBase.\n def top = %except(MF<VC-2.3-U1 TANDEM MF<19 ICONMF) ALPHA end\n";
    let tree = cobaltite_kg::parse_tokens(&g, Box::new(ListSource::new(tokens(src)))).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    assert!(code.contains("except(&[\"MF<VC-2.3-U1\", \"TANDEM\", \"MF<19\", \"ICONMF\"]"), "{code}");
}

/// With the tokenizer which reads the .kg files: a mark has the whole name of a product, and what follows it.
#[test]
fn marks_name_a_whole_product() {
    let src = "grammar Demo extends DemoBase.\n def top = %only(MF<VC-2.3-U1 MF>=19 MF>=VC-2.3) %except(IBM<6.1) ALPHA end\n";
    let tree = cobaltite_kg::parse_tokens(&cobaltite_kg::kg_grammars(), cobaltite_kg::tokens("Demo.kg", src)).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    assert!(code.contains("only(&[\"MF<VC-2.3-U1\", \"MF>=19\", \"MF>=VC-2.3\"]") && code.contains("except(&[\"IBM<6.1\"]"), "{code}");
    // A name which starts with letters, as Net Express 5.0 and Server Express 4.0 SP2.
    let src = "grammar Demo extends DemoBase.\n def top = %except(MF<11 MF=NE-5.0 MF=SX-4.0-SP2 GC MF=13) ALPHA end\n";
    let tree = cobaltite_kg::parse_tokens(&cobaltite_kg::kg_grammars(), cobaltite_kg::tokens("Demo.kg", src)).expect("parses");
    let code = cobaltite_kg::generator::Generator { source_name: "Demo.kg".into() }.generate(&tree).unwrap();
    assert!(code.contains("except(&[\"MF<11\", \"MF=NE-5.0\", \"MF=SX-4.0-SP2\", \"GC\", \"MF=13\"]"), "{code}");
}
