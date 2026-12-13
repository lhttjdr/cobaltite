//! The grammar of `.stage` files (`koopa.dsl.stage.grammar.StageGrammar`).

use cobaltite_core::data::Tag::{NUMBER, WORD};
use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::{BasicBehavior, Expr, Gid, GrammarsBuilder};

pub const NAMESPACE: &str = "stage";

pub fn define(b: &mut GrammarsBuilder) -> Gid {
    let g = b.grammar(NAMESPACE, Box::new(BasicBehavior { namespace: NAMESPACE.into(), case_sensitive: true }));
    let mut def = |name: &str, es: Vec<Expr>| b.simple_rule(g, name, all(es));
    def("stage", els![one_or_more(els!["target"]), eof()]);
    def("target", els!["==target==", "identifier", "==;==", many(els!["test"])]);
    def("test", els![one_of(els!["accept", "reject"]), "sample"]);
    def("accept", els!["==+=="]);
    def("reject", els!["==-=="]);
    def(
        "sample",
        els![
            one_or_more(els![one_of(els!["fragment", "reference"])]),
            optional(els!["mark", one_or_more(els![one_of(els!["fragment", "reference"])])])
        ],
    );
    def("fragment", els!["bracketed"]);
    def("reference", els![one_of(els![all(els!["stageName", noskip(els!["==:==", "targetName"])]), "targetName"])]);
    def("mark", els!["==<==", noskip(els!["==>=="])]);
    def("stageName", els!["identifier"]);
    def("targetName", els!["identifier"]);
    def(
        "identifier",
        els![not_a_keyword(els![
            tagged(WORD),
            any(),
            optional(els![noskip(els![one_or_more(els![one_of(els![
                "==_==",
                "==$==",
                all(els![tagged(WORD), any()]),
                all(els![tagged(NUMBER), any()]),
            ])])])])
        ])],
    );
    b.helper(
        g,
        "bracketed",
        all(els!["==[==", many(els![one_of(els!["bracketed", all(els![not(els!["==]=="]), any()])])]), "==]=="]),
    );
    g
}
