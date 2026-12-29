//! [MF] CALL of the routines of the run-time library which are executed, in Java, with the checks of the interpreter in their
//! order (`cobaltite_runtime::library`; design/mf-library-text-logic.md). `CobolLibrary` executes them: here is what is known
//! when the program is translated.

use cobaltite_ir::{Argument, Expression, Operand, Passing, Returning};
use cobaltite_rules::libraries::{leads, shown, Does, Executed, Usage};
use cobaltite_rules::unspecified::{registry, Decision};
use cobaltite_runtime::{byte_files, whole_files};
use cobaltite_runtime::library::{in_character, place, OVERLAP};
use cobaltite_runtime::Kind;
use cobaltite_semantics::ItemId;

use crate::areas::assigned;
use crate::calls::Call;
use crate::numbers::{Num, Type, PRIMARY};
use crate::syntax::Result;
use crate::texts::quoted;
use crate::Translator;

/// The fields beside `returnCode` and `systemArea()` which have the marks of a status that is not told.
pub(crate) const CODE_MARKS: &str = "codeMarks";
pub(crate) const AREA_MARKS: &str = "areaMarks";

/// The items which these routines read and change by their bytes, by the records which they are in.
pub(crate) fn records(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<ItemId> {
    let mut out = Vec::new();
    for b in &ir.blocks {
        let cobaltite_ir::End::Call { program: Operand::Text(name), arguments, returning, .. } = &b.end else { continue };
        let Some(e) = ir.called_name(name).ok().and_then(|n| cobaltite_rules::libraries::executed(ir.library, &n)) else { continue };
        let by_reference = e.parameters.iter().zip(arguments).filter(|(p, a)| p.usage != Usage::Length && !a.is_copy);
        // Only an area has marks of a status which is not told.
        let status = match returning {
            Some(Returning::Item(to)) if e.does.is_file() => to.item,
            _ => None,
        };
        out.extend(by_reference.filter_map(|(_, a)| a.place.item).chain(status).map(|mut item| {
            while let Some(p) = program.items[item].parent {
                item = p;
            }
            item
        }));
    }
    out
}

impl<'a> Translator<'a> {
    /// A CALL of a routine by a literal, which no program has.
    pub(crate) fn call_library(&mut self, e: &Executed, call: &Call<'a>) -> Result<()> {
        if let Some(text) = cobaltite_ir::library::refused_call(self.ir, e, call.arguments, call.returning) {
            return self.no(text.strip_prefix("not supported: ").unwrap_or(&text));
        }
        if e.does.is_file() {
            return self.byte_file_call(e, call);
        }
        let mut areas = Vec::new();
        let mut length = None;
        for (p, a) in e.parameters.iter().zip(call.arguments) {
            if p.usage == Usage::Length {
                length = Some(self.length_of_library(e, a)?);
            } else {
                areas.push(self.area_for_library(e, call, a)?);
            }
        }
        if let Some((code, constant)) = &length {
            // A parameter can have a copy of the argument here, so that what comes after it is not there.
            for a in call.arguments.iter().filter(|a| a.end.is_none() && !a.is_copy) {
                let text = format!("CALL {} with a length which goes over the end of {}, an item of the LINKAGE SECTION", shown(e.routine.name), a.place.name);
                match constant {
                    Some(n) if *n > a.place.size as i128 => return self.no(text),
                    Some(_) => {}
                    None => {
                        let text = crate::encoded::quoted_text(&format!("not supported in Java: {text}"));
                        self.method.line(format!("if (new BigDecimal({code} + \"\").compareTo(BigDecimal.valueOf({})) > 0) throw new IllegalStateException({text});", a.place.size));
                    }
                }
            }
        }
        let (name, page) = (crate::encoded::quoted_text(&shown(e.routine.name)), crate::encoded::quoted_text(e.routine.page));
        let length = length.map_or(String::new(), |(code, _)| code);
        let first = &areas[0];
        let line = match e.does {
            Does::Upper | Does::Lower => {
                let leads = leads(self.ir.source_encoding.as_deref());
                let inside = self.point_of_library(e, "UCA042", in_character(leads.is_some()));
                let leads = leads.map_or("null".to_string(), |l| quoted(&l));
                format!("CobolLibrary.inCase({name}, {page}, {}, {first}, {length}, {leads}, {inside});", e.does == Does::Upper)
            }
            Does::Not => format!("CobolLibrary.not({name}, {page}, {first}, {length});"),
            does => {
                let overlap = self.point_of_library(e, "UCA044", OVERLAP);
                let second = &areas[1];
                match does {
                    Does::Pack | Does::Unpack => {
                        // Of a part of an item, whose length is known when the program runs.
                        let shorter = |i: usize| crate::encoded::quoted_text(&format!("not supported: {}", e.shorter(&e.parameters[i])));
                        let method = if does == Does::Pack { "pack" } else { "unpack" };
                        format!("CobolLibrary.{method}({first}, {second}, {}, {}, {overlap});", shorter(0), shorter(1))
                    }
                    _ => format!("CobolLibrary.logic({name}, {page}, \"{does:?}\", {first}, {second}, {length}, {overlap});"),
                }
            }
        };
        self.method.line(line);
        // The status, which is always 0 (HRCLRHCALL18).
        match call.returning {
            Some(Returning::Item(to)) => {
                let target = self.path(to)?;
                let zero = Num::new("0".into(), PRIMARY, Type::Int, 1, 0, true);
                let value = self.stored_any(zero, to, false)?;
                self.method.line(assigned(&target, &value) + ";");
            }
            None if e.sets_return_code && self.world.uses_return_code => {
                self.uses_return_code = true;
                self.method.line("returnCode = 0;");
            }
            _ => {}
        }
        Ok(())
    }

    /// The routines for files (design/mf-library-byte-streams.md, design/mf-library-files.md), which `CobolByteFiles` and `CobolWholeFiles`
    /// execute.
    fn byte_file_call(&mut self, e: &Executed, call: &Call<'a>) -> Result<()> {
        use cobaltite_runtime::files::{Mapping, MappingVersion as V};
        let Mapping::MicroFocus { external, windows, item, version, subpaths } = self.ir.name_mapping else { unreachable!("it is that of Micro Focus") };
        if matches!(version, V::Cobol32 | V::Level10) {
            let name = shown(e.routine.name);
            return self.no(format!("CALL {name} with the file-name mapping of COBOL 3.2 (ch 11, p. 51 of the System Reference Vol 1, B2433-90044)"));
        }
        let quoted_text = crate::encoded::quoted_text;
        let (mut areas, mut values) = (Vec::new(), Vec::new());
        for (p, a) in e.parameters.iter().zip(call.arguments) {
            if p.usage == Usage::Length {
                values.push(self.length_of_library(e, a)?.0);
            } else {
                areas.push(self.area_for_library(e, call, a)?);
            }
        }
        let of_areas = || e.parameters.iter().filter(|p| p.usage != Usage::Length);
        let sizes: Vec<String> = of_areas().map(|p| p.bytes.unwrap_or(0).to_string()).collect();
        let shorter: Vec<String> = of_areas().map(|p| if p.bytes.is_some() { quoted_text(&format!("not supported: {}", e.shorter(p))) } else { "\"\"".into() }).collect();
        // In the order in which the class has their places.
        let whats: &[(&str, &str)] = if e.does.is_byte_stream() {
            &[
                ("UCA051", byte_files::OVER_THE_END),
                ("UCA052", byte_files::SIZE_ONLY),
                ("UCA053", byte_files::FAILED),
                ("UCA054", byte_files::GAP),
                ("UCA055", "@what@"),
                ("UCA056", byte_files::COBOL_OPEN),
            ]
        } else {
            &[
                ("UCA057", whole_files::FAILED),
                ("UCA058", whole_files::FAILED),
                ("UCA059", whole_files::DETAILS),
                ("UCA060", "@what@"),
                ("UCA061", "@what@"),
                ("UCA062", whole_files::ROOT),
                ("UCA063", whole_files::OF_WINDOWS),
                ("UCA064", whole_files::DRIVE),
                ("UCA065", whole_files::SHORT_GROUP),
            ]
        };
        let points: Vec<String> = whats.iter().map(|(code, what)| self.point_of_library(e, code, what)).collect();
        let windows = windows.map_or("null".to_string(), |w| format!("Boolean.{}", if w { "TRUE" } else { "FALSE" }));
        let encoding = crate::encoded::encoding_arguments(self.ir);
        let names = if encoding.is_empty() { String::new() } else { format!(".namesIn({})", encoding.join(", ")) };
        let mapping = format!("CobolFile.fixed(\"of a CALL\", \"\", 1).mappedByMicroFocus({external}, {windows}, {item}, CobolFile.MappingVersion.{version:?}, {subpaths}){names}");
        let done = self.method.names.add("done");
        self.method.line(format!(
            "CobolByteFiles {done} = CobolByteFiles.call(\"{:?}\", {}, {}, new Cobol.Area[] {{{}}}, new int[] {{{}}}, new String[] {{{}}}, new Number[] {{{}}}, {mapping}, new String[] {{{}}});",
            e.does,
            quoted_text(&shown(e.routine.name)),
            quoted_text(e.routine.page),
            areas.join(", "),
            sizes.join(", "),
            shorter.join(", "),
            values.join(", "),
            points.join(", "),
        ));
        let of_status = match call.returning {
            Some(Returning::Nothing) => None,
            Some(Returning::Item(to)) => {
                let target = self.path(to)?;
                let status = Num::new(format!("{done}.status()"), PRIMARY, Type::Int, 0xFFFF, 0, false);
                let value = self.stored_any(status, to, false)?;
                self.method.line(assigned(&target, &value) + ";");
                Some(self.watched_area(to)?)
            }
            None => {
                self.uses_return_code = true;
                self.method.line(format!("returnCode = {done}.status();"));
                let marks = self.ir.follows_statuses.then(|| CODE_MARKS.to_string());
                if let Some(marks) = &marks {
                    self.method.line(format!("Cobol.defines({marks});"));
                }
                Some(marks)
            }
        };
        let buffer = cobaltite_ir::library::untold_buffer(e, call.arguments);
        let of_buffer = match buffer {
            Some(p) => self.watched_area(p)?,
            None => None,
        };
        let or_null = |area: Option<String>| area.unwrap_or_else(|| "null".into());
        self.method.line(format!("{done}.leaves({}, {}, {}, {});", of_status.is_some(), or_null(of_status.flatten()), buffer.is_some(), or_null(of_buffer)));
        Ok(())
    }

    /// What `CobolLibrary` does at a point which no manual settles: `-` and the refusal, or `+` and the warning.
    fn point_of_library(&self, e: &Executed, code: &str, what: &str) -> String {
        crate::encoded::quoted_text(&match registry().decide(code, &self.ir.unspecified) {
            Decision::Refuse(r) => format!("-{}", r.with(&place(e, what))),
            Decision::Accept { notice, .. } => format!("+{}", notice.text),
        })
    }

    /// The length as a number of Java, in a variable if it is not a constant, and the constant.
    fn length_of_library(&mut self, e: &Executed, a: &Argument) -> Result<(String, Option<i128>)> {
        let Passing::Value(length) = &a.passing else { unreachable!("another one is refused") };
        match length {
            Operand::Number(n, _) => {
                let n = n.to_integer().expect("it is passed as an integer");
                Ok((format!("{n}L"), Some(n)))
            }
            Operand::Item(p) => {
                let n = self.number(&Expression::Item(p.clone()))?;
                let name = self.method.names.add("length");
                self.method.line(format!("{} {name} = {};", n.kind.name(), n.code));
                Ok((name, None))
            }
            _ => self.no(format!("CALL {} with a length which is not a number", shown(e.routine.name))),
        }
    }

    /// The bytes of an argument: those of the item, or a copy of a literal or of an item BY CONTENT.
    fn area_for_library(&mut self, e: &Executed, call: &Call<'a>, a: &Argument) -> Result<String> {
        let place = &a.place;
        let name = shown(e.routine.name);
        let varies = |p: &cobaltite_ir::Place| p.cut.is_some() || p.slides.is_some() || p.part.as_ref().is_some_and(|part| part.may_be_empty);
        let copied = call.copy_of(place);
        if varies(place) || matches!(copied, Some(Operand::Item(p)) if varies(p)) {
            return self.no(format!("CALL {name} with {}, whose place or length depends on an OCCURS DEPENDING ON or can be none", place.name));
        }
        let text = match copied {
            Some(Operand::Item(p)) => self.bytes_of(p)?.full,
            Some(Operand::Number(n, _)) => {
                let Kind::Number(kind) = &*place.kind else { return self.no(format!("CALL {name} with {}", place.name)) };
                let mut bytes = vec![0; place.size];
                kind.put(&mut bytes, *n, false, true);
                quoted(&bytes)
            }
            Some(literal) => self.text(literal, place.size)?.full,
            None => {
                let Some(item) = place.item.filter(|_| !a.is_copy) else { return self.no(format!("CALL {name} with {}", place.name)) };
                return self.area_of(item, place);
            }
        };
        Ok(format!("new Cobol.Area({}, {text})", place.size))
    }
}
