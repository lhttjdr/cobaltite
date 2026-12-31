//! The rules which go with the dialect of the syntax (`dialects/*.toml`, `Rules::dialect`), at every release: against
//! the questions for the name and the level which stand for them, each written out here. The pages are in the files.

use cobaltite_rules::of_dialect::*;
use cobaltite_rules::{micro_focus_level, releases, Dialect, Rules};

/// Every dialect, with each of its releases and each level of Micro Focus, and rules without a syntax.
fn syntaxes() -> Vec<Option<String>> {
    let mut all = vec![None];
    for name in ["IBM", "ILE", "MF", "GC", "FUJITSU", "HITACHI", "ACU", "RM", "TANDEM", "ISO"] {
        all.push(Some(name.to_string()));
        if let Some(vendor) = releases::vendor(name) {
            all.extend(vendor.versions().iter().map(|v| Some(format!("{name}:{v}"))));
        }
    }
    all.extend(releases::micro_focus().levels().iter().map(|l| Some(format!("MF:LEVEL-{l}"))));
    all
}

fn with(syntax: Option<&str>) -> Rules {
    Rules { syntax: syntax.map(str::to_string), ..Rules::default() }
}

#[test]
fn values_are_those_of_the_questions_for_the_dialect() {
    let all = syntaxes();
    assert!(all.len() > 60, "{}", all.len());
    for syntax in &all {
        let rules = with(syntax.as_deref());
        let (name, version) = syntax.as_deref().map_or(("", None), |s| s.split_once(':').map_or((s, None), |(n, v)| (n, Some(v))));
        assert_eq!(rules.dialect_for_texts(), (name, version));
        let is = |names: &[&str]| names.contains(&name);
        let mf = is(&["MF"]);
        // `None` without a version, which is the last.
        let level = version.filter(|_| mf).and_then(micro_focus_level);
        let up_to = |last: u32| level.is_some_and(|l| l <= last);
        let expected = OfDialect {
            entry_points: mf,
            call_conventions: mf,
            omitted_arguments: match name {
                "MF" => OmittedArguments::MicroFocus,
                "GC" => OmittedArguments::GnuCobol,
                _ => OmittedArguments::Refused,
            },
            elements_as_numbers: match name {
                "IBM" | "RM" => ElementsAsNumbers::Refused,
                "GC" => ElementsAsNumbers::WithoutSubscripts,
                "MF" => ElementsAsNumbers::FixedPlace,
                _ => ElementsAsNumbers::NotTold,
            },
            any_length: match name {
                "MF" if up_to(19) => AnyLength::Contained,
                "MF" => AnyLength::Programs,
                _ => AnyLength::NotTaken,
            },
            omitted_and_instance_conditions: !up_to(11),
            address_of_program: !up_to(11),
            pointers_in_move: match name {
                "MF" if up_to(15) => PointersInMove::NotAllowed,
                "MF" => PointersInMove::AsSet,
                _ => PointersInMove::ByRunRules,
            },
            commas_in_subscripts: if is(&["", "MF"]) { CommasInSubscripts::Separates } else { CommasInSubscripts::Decimal },
            concatenation: match name {
                "MF" => Concatenation::UpTo160,
                "GC" => Concatenation::SameCategory,
                _ => Concatenation::Any,
            },
            z_and_h_literals: mf,
            c_and_o_literals: mf,
            arith_extend_in_floating_point: is(&["IBM"]),
            currency_sign: match name {
                "MF" => CurrencySign::MicroFocus,
                "IBM" => CurrencySign::Ibm,
                "GC" => CurrencySign::GnuCobol,
                _ => CurrencySign::Other,
            },
            floating_pictures: is(&["MF", "IBM"]),
            level_78_lengths_and_dates: mf,
            open_esql_types: mf,
            ms_comp_0_digits: if up_to(18) { 4 } else { 5 },
            long_numbers_need_intlevel: level.is_some_and(|l| (11..=17).contains(&l)),
            colons: match name {
                "FUJITSU" => Colons::InLineMethods,
                // 8.0 has the level of 9.0, so the product tells it.
                "MF" if up_to(21) || version == Some("VC-8.0") => Colons::None,
                "MF" if up_to(22) => Colons::Names,
                _ => Colons::NamesAndPointers,
            },
            line_endings: match name {
                "MF" => Whose::MicroFocus,
                "GC" => Whose::GnuCobol,
                _ => Whose::Other,
            },
            dbcs_items: mf,
            quoted_nchar_literals: up_to(15),
            nchar_figurative_constants: up_to(18),
            // 2.2 Update 2 has the level of 2.3, so the product tells it.
            rm_file_statuses_told: !up_to(17) && version != Some("VC-2.2-U2"),
            unlock_statement: mf,
            exhibit_statement: mf,
            cics_options_of_enterprise_developer: mf,
            fill_character: is(&["RM"]),
            index_bytes_untold: is(&["RM"]),
            when_compiled_register: is(&["RM"]),
            picture_symbol_in_numval: match name {
                "MF" => PictureSymbol::String,
                "IBM" => PictureSymbol::Symbol,
                _ => PictureSymbol::NotTold,
            },
            length_of_dbcs: syntax.as_deref() != Some("MF:COBOL-3.2"),
            trim: if is(&["ACU"]) { Trim::Characters } else { Trim::Sides },
            condition_names_as_operands: if is(&["GC"]) { ConditionNames::GnuCobol } else { ConditionNames::Refused },
            operands_in_parentheses: match name {
                "MF" => InParentheses::Point,
                "GC" => InParentheses::Any,
                _ => InParentheses::Numeric,
            },
            json_and_xml_of_micro_focus: mf,
            string_receivers: match (name, version) {
                ("MF", _) => StringReceivers::Point,
                ("ISO", Some("1985")) => StringReceivers::Display,
                ("RM", _) => StringReceivers::Display,
                ("GC", _) => StringReceivers::Characters,
                ("ISO" | "IBM", _) => StringReceivers::DisplayOrNational,
                _ => StringReceivers::None,
            },
            file_forms_of_micro_focus: mf,
            unused_half: match name {
                "MF" => UnusedHalf::MicroFocus,
                "GC" => UnusedHalf::LeftOut,
                "RM" => UnusedHalf::Numeric,
                _ => UnusedHalf::NotTold,
            },
            repeated_parameters: match name {
                "MF" => RepeatedParameters::Point,
                "IBM" => RepeatedParameters::Last,
                _ => RepeatedParameters::NotExecuted,
            },
            most_parameters: mf.then_some(62),
            chain: if mf { Chain::MicroFocus } else { Chain::Refused },
            call_program: match name {
                "MF" => CallProgram::DataGeneral,
                "IBM" => CallProgram::NotInFormat,
                "GC" => CallProgram::Refused,
                _ => CallProgram::Chain,
            },
            user_functions: mf,
            // As for the colons: 8.0 has the level of 9.0.
            user_functions_with_entcobol: mf && !up_to(21) && version != Some("VC-8.0"),
            ssrange_2_checks_parts: mf && !up_to(18),
        };
        assert_eq!(rules.dialect(), &expected, "{syntax:?}");
    }
}

/// The rules follow the syntax, not the file from which the others are: a program for one compiler which is executed as
/// by another one keeps those of the first.
#[test]
fn rules_of_the_dialect_follow_the_syntax_and_not_the_rule_files() {
    let mut rules = (*Rules::of(Dialect::Ibm)).clone();
    assert_eq!(rules.dialect().currency_sign, CurrencySign::Ibm);
    rules.syntax = Some("MF:VC-8.0".into());
    assert_eq!((rules.dialect().currency_sign, rules.dialect().colons), (CurrencySign::MicroFocus, Colons::None));
    rules.syntax = Some("MF:VC-9.0".into());
    assert_eq!(rules.dialect().colons, Colons::Names);
    rules.syntax = Some("ISO:1985".into());
    assert_eq!(rules.dialect().string_receivers, StringReceivers::Display);
}

/// CHAIN executes only for Micro Focus; the other dialects which take it in the grammar refuse it, as they did.
#[test]
fn chain_is_only_micro_focus() {
    for syntax in ["MF", "MF:COBOL-3.2", "MF:LEVEL-30", "MF:VC-4.1"] {
        assert_eq!(with(Some(syntax)).dialect().chain, Chain::MicroFocus, "{syntax}");
    }
    for syntax in ["GC", "ACU", "IBM", "RM", "ISO", "FLAGOSVS", "FLAGDOSVS", "FLAGVSC2", "ICONMF"] {
        assert_eq!(with(Some(syntax)).dialect().chain, Chain::Refused, "{syntax}");
    }
    assert_eq!(with(None).dialect().chain, Chain::Refused);
}
