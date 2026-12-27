//! The grammar of Koopa grammar files (`koopa.dsl.kg.grammar.KGGrammar`),
//! written in the style of Java's `FluentGrammar`.

use cobaltite_core::data::Tag::{NUMBER, STRING, WORD};
use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::{BasicBehavior, Expr, Gid, GrammarsBuilder};

pub const NAMESPACE: &str = "kg";
pub const SCOPE_SEPARATOR: &str = "$";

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
            // Adds to a rule of the grammar which this one extends.
            optional(els!["extend"]),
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
    def("extend", els!["++extend++"]);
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
        els![one_of(els!["only", "except", "access", with("as", els!["identifier", "==:==", "sequence"]), one_or_more(els!["part"])])],
    );
    // `%only(MF GC) ...`: the rest of the sequence is not for all dialects.
    def(
        "only",
        els!["==%==", noskip(els!["==only==", "==(=="]), one_or_more(els!["dialect"]), "==)==", "sequence"],
    );
    // `%except(IBM) ...`: all dialects have it but these.
    def(
        "except",
        els!["==%==", noskip(els!["==except==", "==(=="]), one_or_more(els!["dialect"]), "==)==", "sequence"],
    );
    // `%read ...`: what the statement does with the items named in the rest of
    // the sequence.
    def(
        "access",
        els![
            "==%==",
            noskip(els![with(
                "mode",
                els![one_of(els!["==read==", "==write==", "==update==", "==readwrite==", "==length==", "==any=="])]
            )]),
            "sequence"
        ],
    );
    // `ISO`, or some of its versions: `ISO<2002`, `IBM>=6.1`, `MF=23` (that one alone), `MF<VC-2.3-U1` and
    // `MF=NE-5.0` (products of Micro Focus, of which a level has several).
    def(
        "dialect",
        els![
            all_uppercase(els!["word"]),
            optional(els![noskip(els![one_of(els!["==<==", all(els!["==>==", "====="]), "====="]), "version"])])
        ],
    );
    def(
        "version",
        els![one_of(els![
            all(els!["number", optional(els![noskip(els!["==.==", "number"])]), optional(els![noskip(els!["word"])])]),
            // `VC-2.3-U1`: the word has the first hyphen and number. The last word is for an old name with a service pack, whose message has the new one.
            all(els!["word", optional(els![noskip(els!["==.==", "number", optional(els!["==-==", "word"])])]), optional(els![noskip(els!["word"])])])
        ])],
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
    // Java defines `part` as
    //
    //   oneOf(with("star").as("repeatable", "==*=="),
    //         with("plus").as("repeatable", "==+==", not(noskip("==+=="))),
    //         "balancing", "before", "upto", "atom")
    //
    // which re-parses the leading atom up to five times, at every level of
    // nesting: exponential in the nesting depth (Cobol.kg took close to a
    // minute to parse). Here the atom is parsed once and followed by an
    // optional postfix operator; the result is a `postfix` node which the
    // loader maps onto star / plus / before / upto. The stand-alone rules
    // above still describe the Java tree shapes.
    helper(
        "part",
        one_of(els![
            "balancing",
            with(
                "postfix",
                els![
                    "atom",
                    optional(els![one_of(els![
                        with("star", els!["==*=="]),
                        with("plus", els!["==+==", not(els![noskip(els!["==+=="])])]),
                        with("before", els!["==%==", noskip(els!["==before=="]), "closure"]),
                        with("upto", els!["==%==", noskip(els!["==upto=="]), "closure"]),
                    ])])
                ]
            ),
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
