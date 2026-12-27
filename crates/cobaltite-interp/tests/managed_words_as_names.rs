//! Items of a native program of Micro Focus with names which only managed COBOL and ISO2002 reserve
//! (columns MGD and I2 of HRLHLHARES01U005 of Enterprise Developer 2.3 Update 2): the program runs with
//! them (T0619).

use cobaltite_interp::run;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

#[test]
fn items_named_as_words_of_managed_cobol_hrlhlhares01u005() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 NEW PIC 9(3) VALUE 5.\n01 DECIMAL PIC 9(3) VALUE 6.\n01 RAISE PIC X VALUE 'R'.\n\
                  01 T.\n05 CREATE PIC X OCCURS 2.\nPROCEDURE DIVISION.\nMOVE 'AB' TO T.\nADD NEW TO DECIMAL.\n\
                  DISPLAY NEW CREATE (2) DECIMAL RAISE.\nIF RAISE = 'R' MOVE DECIMAL TO NEW.\nDISPLAY NEW.\nSTOP RUN.\n";
    for version in ["MF:SX-4.0-SP2", "MF:VC-2.3-U2", "MF:VC-9.0"] {
        let dialect = cobaltite_parser::Dialect::from_name(version);
        let config = ParserConfig { format: SourceFormat::FREE, dialect, strict: dialect, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(source);
        assert!(results.valid && results.warnings.is_empty(), "{version}: {:?} {:?}", results.errors, results.warnings);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "005B011R\n011\n", "{version}");
    }
}
