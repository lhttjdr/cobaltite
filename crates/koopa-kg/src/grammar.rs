//! The grammar of Koopa grammar files (`koopa.dsl.kg.grammar.KGGrammar`),
//! written in the style of Java's `FluentGrammar`.

use koopa_core::data::Tag::{NUMBER, STRING, WORD};
use koopa_core::grammar::{BasicBehavior, Expr, Gid, GrammarsBuilder, Opt};

pub const NAMESPACE: &str = "kg";
pub const SCOPE_SEPARATOR: &str = "$";

/// Fluent element: `"==x=="` is a token, `"++x++"` a keyword, anything else
/// a reference to a definition.
fn el(s: &str) -> Expr {
    if s.len() >= 4 && s.starts_with("==") && s.ends_with("==") {
        Expr::Token(s[2..s.len() - 2].into())
    } else if s.len() >= 4 && s.starts_with("++") && s.ends_with("++") {
        Expr::Keyword(s[2..s.len() - 2].into())
    } else {
        Expr::Ref(s.into())
    }
}

/// Things usable as fluent elements.
pub trait El {
    fn el(self) -> Expr;
}

impl El for &str {
    fn el(self) -> Expr {
        el(self)
    }
}

impl El for Expr {
    fn el(self) -> Expr {
        self
    }
}

macro_rules! els {
    ($($e:expr),* $(,)?) => { vec![$(El::el($e)),*] };
}

fn all(mut es: Vec<Expr>) -> Expr {
    if es.len() == 1 {
        es.pop().unwrap()
    } else {
        Expr::Seq(es)
    }
}

fn one_of(mut es: Vec<Expr>) -> Expr {
    if es.len() == 1 {
        es.pop().unwrap()
    } else {
        Expr::Choice(es)
    }
}

fn many(es: Vec<Expr>) -> Expr {
    Expr::Star(Box::new(all(es)))
}

fn one_or_more(es: Vec<Expr>) -> Expr {
    Expr::Plus(Box::new(all(es)))
}

fn optional(es: Vec<Expr>) -> Expr {
    Expr::Optional(Box::new(all(es)))
}

fn noskip(es: Vec<Expr>) -> Expr {
    Expr::WithOption(Opt::NoSkip, Box::new(all(es)))
}

fn not(es: Vec<Expr>) -> Expr {
    Expr::Not(Box::new(all(es)))
}

fn alternating(element: &str, separator: &str) -> Expr {
    all(vec![el(element), many(els![separator, element])])
}

fn with(name: &str, es: Vec<Expr>) -> Expr {
    Expr::Scoped { name: name.into(), body: Box::new(all(es)) }
}

fn not_a_keyword(es: Vec<Expr>) -> Expr {
    Expr::NotAKeyword(Box::new(all(es)))
}

fn all_uppercase(es: Vec<Expr>) -> Expr {
    Expr::TestForCase(true, true, Box::new(all(es)))
}

fn some_lowercase(es: Vec<Expr>) -> Expr {
    Expr::TestForCase(true, false, Box::new(all(es)))
}

fn tagged(t: koopa_core::data::Tag) -> Expr {
    Expr::Tagged(t)
}

fn any() -> Expr {
    Expr::Any
}

/// Registers the KG grammar. Its entry rule is `grammar`.
pub fn define(b: &mut GrammarsBuilder) -> Gid {
    let g = b.grammar(NAMESPACE, Box::new(BasicBehavior { namespace: NAMESPACE.into(), case_sensitive: true }));
    let mut def = |name: &str, es: Vec<Expr>| b.simple_rule(g, name, all(es));

    def("grammar", els!["header", many(els!["rule"]), Expr::Eof]);
    def("header", els!["grammar_name", optional(els!["extends"]), "==.=="]);
    def("grammar_name", els!["++grammar++", "name"]);
    def("extends", els!["++extends++", "name"]);
    def(
        "rule",
        els![
            optional(els!["modifier"]),
            "++def++",
            optional(els!["nokeywords"]),
            "identifier",
            "=====",
            "sequence",
            many(els!["nested_rule"]),
            "++end++"
        ],
    );
    def(
        "nested_rule",
        els![
            "++where++",
            optional(els!["modifier"]),
            "++def++",
            optional(els!["nokeywords"]),
            "identifier",
            "=====",
            "sequence",
            many(els!["nested_rule"]),
            "++end++"
        ],
    );
    def(
        "modifier",
        els![one_of(els![
            with("public", els!["++public++"]),
            with("private", els!["++private++"]),
            with("hiding", els!["++hiding++"]),
        ])],
    );
    def(
        "sequence",
        els![one_of(els![with("as", els!["identifier", "==:==", "sequence"]), one_or_more(els!["part"])])],
    );
    def("nested", els!["==(==", alternating("sequence", "==|=="), "==)=="]);
    def("optional", els!["==[==", with("nested", els![alternating("sequence", "==|==")]), "==]=="]);
    def("permutation", els!["==!==", noskip(els!["==(=="]), alternating("sequence", "==|=="), "==)=="]);
    def("dispatched", els!["==$==", noskip(els!["==(=="]), alternating("dispatch", "==|=="), "==)=="]);
    def("dispatch", els!["literal", "=====", noskip(els!["==>=="]), "sequence"]);
    def("skipping", els!["==-==", noskip(els!["==-==", "==>=="]), "part"]);
    def("negation", els!["==%==", noskip(els!["==not=="]), "part"]);
    def("lookahead", els!["==%==", noskip(els!["==at=="]), "part"]);
    def("noskip", els![one_or_more(els!["==+==", noskip(els!["==+=="]), "part"])]);
    def("nokeywords", els!["==%==", noskip(els!["==nokeywords=="])]);
    def("tagged", els!["==@==", noskip(els!["name"])]);
    def(
        "ranged",
        els![
            "==<==",
            noskip(els![
                with("begin", els![one_of(els!["==_==", "number"])]),
                "==.==",
                "==.==",
                with("end", els![one_of(els!["==_==", "number"])]),
                "==>=="
            ])
        ],
    );
    def("name", els![not_a_keyword(els!["word"])]);
    def("type", els![not_a_keyword(els!["word"])]);
    def(
        "identifier",
        els![one_of(els![
            all(els!["==`==", noskip(els![some_lowercase(els!["word"])])]),
            not_a_keyword(els![some_lowercase(els!["word"])]),
        ])],
    );
    def("literal", els![all_uppercase(els!["word"])]);
    def("scoped_identifier", els!["identifier", noskip(els!["==:==", "==:==", "identifier"])]);
    def("quoted_literal", els![tagged(STRING), any()]);
    def("number", els![tagged(NUMBER), any()]);
    def("before", els!["atom", "==%==", noskip(els!["==before=="]), "closure"]);
    def("upto", els!["atom", "==%==", noskip(els!["==upto=="]), "closure"]);
    def("closure", els!["=={==", "sequence", "==}=="]);
    def("balancing", els!["==%==", noskip(els!["==balancing=="]), one_or_more(els!["pair"]), "atom"]);
    def("pair", els!["==<==", "closure", "closure", "==>=="]);
    def("balanced", els!["==%==", noskip(els!["==nested=="]), "atom"]);
    def("unbalanced", els!["==%==", noskip(els!["==notnested=="]), "atom"]);
    def("notempty", els!["==%==", noskip(els!["==notempty=="]), "atom"]);
    def(
        "tree",
        els![one_of(els![
            all(els!["==<==", noskip(els![optional(els!["namespace", "==:=="]), "word", "==/==", "==>=="])]),
            all(els![
                "==<==",
                noskip(els![optional(els!["namespace", "==:=="]), "word", "==>=="]),
                many(els!["part"]),
                "==<==",
                noskip(els!["==/==", "==>=="])
            ]),
        ])],
    );
    def("todo", els!["==.==", noskip(els!["==.==", "==.=="])]);

    let mut helper = |name: &str, e: Expr| b.helper(g, name, e);
    helper(
        "part",
        one_of(els![
            with("star", els!["repeatable", "==*=="]),
            with("plus", els!["repeatable", "==+==", not(els![noskip(els!["==+=="])])]),
            "balancing",
            "before",
            "upto",
            "atom",
        ]),
    );
    helper(
        "atom",
        one_of(els![
            "permutation",
            "optional-permutation",
            "dispatched",
            "nested",
            "optional",
            "skipping",
            "negation",
            "lookahead",
            "noskip",
            "tagged",
            "ranged",
            "balanced",
            "unbalanced",
            "notempty",
            "todo",
            "tree",
            "rvalue",
        ]),
    );
    helper(
        "repeatable",
        one_of(els!["permutation", "optional-permutation", "dispatched", "nested", "optional", "rvalue"]),
    );
    helper(
        "rvalue",
        one_of(els![
            "scoped_identifier",
            "identifier",
            "literal",
            "number",
            "quoted_literal",
            with("any", els!["==_=="]),
            with("dot", els!["==.=="]),
        ]),
    );
    // defineHelper("optional-permutation").with("optional").with("permutation").as(...)
    helper(
        "optional-permutation",
        with(
            "optional",
            els![with(
                "permutation",
                els!["==!==", noskip(els!["==[=="]), alternating("sequence", "==|=="), "==]=="]
            )],
        ),
    );
    helper("namespace", el("word"));
    helper(
        "word",
        all(els![
            tagged(WORD),
            any(),
            noskip(els![many(els![one_of(els![
                "==-==",
                "==_==",
                Expr::Token(SCOPE_SEPARATOR.into()),
                all(els![tagged(WORD), any()]),
                all(els![tagged(NUMBER), any()]),
            ])])])
        ]),
    );
    g
}
