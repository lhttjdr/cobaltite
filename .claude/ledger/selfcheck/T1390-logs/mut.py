# Throwaway: each rule of T1390 behind a switch read at run time, MUT=<n>.
R="/home/demo/Workspaces/koopa-rs-t1390/crates/"
def sub(p,*prs):
    s=open(R+p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+p,"w").write(s)
M=lambda n:f'(std::env::var("MUT").as_deref() == Ok("{n}"))'
sub("cobaltite-grammars/src/base.rs",
("if is_marker || next_header(parse).is_some() {",f"if is_marker && !{M(1)} || !{M(2)} && next_header(parse).is_some() {{"),
("if is_area_a && !parse.comments().in_area_a {",f"if is_area_a && !parse.comments().in_area_a && !{M(3)} {{"),
("            std::mem::take(&mut begins_line)\n        } else {",f"            std::mem::take(&mut begins_line) && !{M(4)}\n        }} else {{"),
('number.is_some_and(|t| t.has_tag(Tag::NUMBER)',f'!{M(5)} && number.is_some_and(|t| t.has_tag(Tag::NUMBER)'),
("!is_free(&t) && t.start().column() > 11)",f"(!is_free(&t) || {M(7)}) && (t.start().column() > 11 || {M(6)}))"),
("    !begins_later\n",f"    !begins_later || {M(8)}\n"),
('if word == "PROGRAM-ID" {',f'if word == "PROGRAM-ID" && !{M(9)} {{'),
('if name == "END" && word == "PROGRAM" {',f'if name == "END" && word == "PROGRAM" && !{M(10)} {{'),
("if is_free(&token) { begins_line } else",f"if is_free(&token) {{ begins_line && !{M(11)} }} else"),
("|parse, _g| !parse.comments().behind_program_name",f"|parse, _g| !parse.comments().behind_program_name || {M(13)}"),
("&& !first;",f"&& !first && !{M(15)};"),
)
sub("cobaltite-grammars/src/headers.rs",
("self.division != IDENTIFICATION && word == self.division",f"(self.division != IDENTIFICATION || {M(16)}) && word == self.division && !{M(17)}"),
('Kind::Section => next == "SECTION",',f'Kind::Section => next == "SECTION" && !{M(18)},'),
('Kind::Paragraph => next == ".",',f'Kind::Paragraph => next == "." && !{M(19)},'),
('Kind::Section => word(1) == "SECTION" && word(2) == ".",',f'Kind::Section => word(1) == "SECTION" && (word(2) == "." || {M(20)}),'),
('Kind::Paragraph => word(1) == ".",',f'Kind::Paragraph => word(1) == "." || {M(21)},'),
('(word(2) == "." || h.name == PROCEDURE &&',f'(word(2) == "." || {M(22)} || h.name == PROCEDURE &&'),
)
sub("cobaltite-cobol/src/sources/places.rs",('(first || self.last.0 == ".") &&',f'(first || self.last.0 == "." && !{M(23)}) &&'))
sub("cobaltite-cobol/src/sources/source_format.rs",("SourceFormat::TANDEM => Some(2..=5),",f"SourceFormat::TANDEM if {M(24)} => Some(8..=11),\n            SourceFormat::TANDEM => Some(2..=5),"))
sub("cobaltite-grammars/src/dialects.rs",
('"MF" => set.osvs || set.dosvs,\n            "IBM"',f'"MF" => set.osvs && !{M(25)} || set.dosvs && !{M(26)},\n            "IBM"'),
('"ISO" => self.version != Some("1985"),\n            _ => true,',f'"ISO" => self.version != Some("1985") && !{M(27)},\n            _ => !{M(28)},'),
('if u.mark.rule.ends_with(OUTSIDE_AREA_A) {',f'if u.mark.rule.ends_with(OUTSIDE_AREA_A) && !{M(29)} {{'))
sub("cobaltite-core/src/parse.rs",("k.comments == self.comments &&",f"(k.comments == self.comments || {M(30)}) &&"))
S="cobaltite-semantics/src/source_units.rs"
sub(S,
("fn lost(p: &Program) -> Option<Lost> {\n    if !is_whole(p) {",f"fn lost(p: &Program) -> Option<Lost> {{\n    if !is_whole(p) && !{M(31)} {{"),
("filter(|h| h.kind != Kind::Paragraph && !has(p, h.node) && !has_division_header(p, h.division))",f"filter(|h| (h.kind != Kind::Paragraph || {M(32)}) && (!has(p, h.node) || {M(33)}) && (!has_division_header(p, h.division) || {M(34)}))"),
("            if is_of_statements(&header) {\n",f"            if is_of_statements(&header) && !{M(35)} {{\n"),
("if !(comment.is_behind_name() && p.settings.program_id_comment) {",f"if !(comment.is_behind_name() && p.settings.program_id_comment) || {M(36)} {{"),
("if !is_whole(p) || has(p, \"procedureDivision\") {",f"if !is_whole(p) || has(p, \"procedureDivision\") && !{M(37)} {{"),
("if format_of(paragraph) == SourceFormat::FREE {",f"if format_of(paragraph) == SourceFormat::FREE && !{M(38)} {{"),
(".filter(is_in_entry)",f".filter(|l| is_in_entry(l) || {M(39)})"),
("            // What else is told of the unit can come of it.\n",f"            // What else is told of the unit can come of it.\n            let goes_on = {M(40)};\n"),
("text);\n            }\n            continue;\n","text);\n            }\n            if !goes_on { continue; }\n"),
("lost_header(p).map(of_comment).or_else(nothing)",f"lost_header(p).filter(|_| !{M(41)}).map(of_comment).or_else(nothing)"),
)
sub("cobaltite-ir/src/lower.rs",("_ if !behind.is_empty() => behind,",f"_ if !behind.is_empty() && !{M(42)} => behind,"),("&& !n.is_told_by_itself()",f"&& (!n.is_told_by_itself() || {M(43)})"))
sub("cobaltite-grammars/kg/Cobol.kg",
("| %at copyStatement | %at replaceStatement )\nend","| mutCopy %at copyStatement | mutReplace %at replaceStatement )\nend"),
("      | ('AUTHOR' | 'INSTALLATION' | 'DATE-WRITTEN' |","      | mutEntry ('AUTHOR' | 'INSTALLATION' | 'DATE-WRITTEN' |"),
("    | replaceStatement\n    | (%not (anyPart","    | mutBetween replaceStatement\n    | (%not (anyPart"))
sub("cobaltite-grammars/src/base.rs",("    // A level number which begins no division",
 "".join(f'    b.rule(g, "{n}", "{n}", Visibility::Private, true, native("{n}", |_parse, _g| !{M(k)}));\n' for n,k in (("mutCopy",14),("mutReplace",12),("mutEntry",44),("mutBetween",45)))+"    // A level number which begins no division"))
