//! Two SELECTs of one run on an indexed file of IBM and ISO 1985 have its records together: "the default" for one DD statement is one control block structure (z/OS DFSMS
//! Using Data Sets, SC23-6855-02, p. 194), and REWRITE "logically replaces a record existing in a mass storage file" (X3.23-1985, IX-33). No change of one is undone by
//! the CLOSE of the other. A second SELECT with other keys or another record length has 39 while one of the two can write (Enterprise COBOL 6.5 Programming Guide, p. 207,
//! and Language Reference, pp. 154 and 310; X3.23-1985, IX-6, IX-11, XVII-75, XVII-76).

use super::*;

const TOGETHER: [&str; 2] = ["IBM:6.4", "ISO:1985"];

/// Each kit of these dialects with each way.
fn each_way(place: &Place, work: impl Fn(&Kit, &Program, &str) + Sync) {
    let kits = kits(place, &TOGETHER, &[Org::Indexed]);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(&cases, || (), |_, (kit, program)| work(kit, program, &format!("{}: {:?}", kit.name(), program.way)));
}

/// Each of these programs, which describe F and G in another way, in each of the dialects and ways, in a folder of its own.
fn each_described(place: &Place, texts: &[(&str, String)], work: impl Fn(&str, &Program, &Path, &str) + Sync) {
    let ways = ways();
    let cases: Vec<(&str, &(&str, String), Way)> =
        TOGETHER.iter().flat_map(|d| texts.iter().map(move |t| (*d, t))).flat_map(|(d, t)| ways.iter().map(move |w| (d, t, *w))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (dialect, (name, text), way)| {
            let program = Program::new(name, text, dialect, *way);
            let folder = place.data(&format!("{}-{name}-{way:?}", dialect.replace(':', "-")), None);
            work(name, &program, &folder, &format!("{dialect}, {name}, {way:?}"));
        },
    );
}

/// [`steps`] of indexed files whose value has the parts A, one character, and B, two: `f` and `g` are the clauses of F and G for them. The step A reads by the key A
/// the value given, and B by B.
fn with_alternate_keys(f: &str, g: &str) -> String {
    let mut text = steps(Org::Indexed);
    for (file, clauses) in [('F', f), ('G', g)] {
        text = text
            .replace(&format!("RECORD KEY K{file} "), &format!("RECORD KEY K{file}\n{} ", clauses.replace('#', &file.to_string())))
            .replace(&format!(" 02 V{file} PIC X(3).\n"), &format!(" 02 V{file}.\n  03 A{file} PIC X.\n  03 B{file} PIC XX.\n"));
        for part in ['A', 'B'].into_iter().filter(|p| clauses.contains(&format!("{p}#"))) {
            let given = if part == 'A' { "MOVE A4 TO AF" } else { "MOVE A4 TO BF" }.replace('F', &file.to_string());
            let when = format!("WHEN \"{part}\" {given} READ {file} KEY IS {part}{file} MOVE R{file} TO SHOWN\nWHEN \"D\" DELETE {file}\n");
            text = text.replace(&format!("WHEN \"D\" DELETE {file}\n"), &when);
        }
    }
    // The status 02 is of a record whose value others have too.
    text.replace("IF S = \"00\" AND SHOWN", "IF S (1:1) = \"0\" AND SHOWN")
}

const A: &str = "ALTERNATE RECORD KEY A#";
const A_MANY: &str = "ALTERNATE RECORD KEY A# WITH DUPLICATES";
const A_AND_B: &str = "ALTERNATE RECORD KEY A# WITH DUPLICATES ALTERNATE RECORD KEY B# WITH DUPLICATES";
const B_AND_A: &str = "ALTERNATE RECORD KEY B# WITH DUPLICATES ALTERNATE RECORD KEY A# WITH DUPLICATES";

/// F with the alternate key A and G without it; and G with a longer record.
fn other_attributes() -> [(&'static str, String); 2] {
    [("key", with_alternate_keys(A, "")), ("length", with_alternate_keys("", "").replace(" 03 BG PIC XX.", " 03 BG PIC X(5)."))]
}

/// FBR-151. Both changes are in the file, whichever is closed first.
#[test]
fn both_changes_are_kept_sc23_6855_02_ix_33() {
    let place = Place::new("together-changes");
    each_way(&place, |kit, program, what| {
        for (i, close) in ["FC GC", "GC FC"].into_iter().enumerate() {
            let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
            let steps = format!("FU GU FX1one GX2two {close} FI FR1 FR2 FC");
            assert_eq!(done(program, &folder, &steps), "00, 00, 00, 00, 00, 00, 00, 00 001one, 00 002two, 00", "{what}, {close}");
            assert_eq!(names(&folder), ["data"], "{what}");
        }
    });
}

/// FBR-152 and FBR-190. A SELECT which reads finds at once what the other one rewrote, or wrote into a file which it makes.
#[test]
fn a_reader_finds_the_new_record_sc23_6855_02_ix_33() {
    let place = Place::new("together-reads");
    each_way(&place, |kit, program, what| {
        for (i, opens) in ["FU GI", "GI FU"].into_iter().enumerate() {
            let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
            assert_eq!(done(program, &folder, &format!("{opens} GR1 FX1one GR1 FC GR1 GC")), "00, 00, 00 001old, 00, 00 001one, 00, 00 001one, 00", "{what}, {opens}");
        }
        let folder = kit.data(&place, &format!("{:?}-made", program.way));
        assert_eq!(done(program, &folder, "FO FW1one GI GR1 FC GC"), "00, 00, 00, 00 001one, 00, 00", "{what}");
    });
}

/// FBR-153. Records which the two write are all there, and one key is written once: 22 (IX-4).
#[test]
fn both_write_records_ix_4() {
    let place = Place::new("together-writes");
    each_way(&place, |kit, program, what| {
        let folder = kit.data(&place, &format!("{:?}", program.way));
        let steps = "FU GU FW3fff GW4ggg GW3ggg FC GC FI FR3 FR4 FC";
        assert_eq!(done(program, &folder, steps), "00, 00, 00, 00, 22, 00, 00, 00, 00 003fff, 00 004ggg, 00", "{what}");
    });
}

/// FBR-154. OPEN OUTPUT empties the file also for a SELECT which has it I-O: the CLOSE of that one puts no old record back, also where it changed one before.
#[test]
fn output_beside_one_which_can_write() {
    let place = Place::new("together-output");
    each_way(&place, |kit, program, what| {
        let folder = kit.data(&place, &format!("{:?}-1", program.way));
        let steps = "FU GO GW5new FR1 FV1bad GC FC FI FR1 FR2 FR5 FC";
        assert_eq!(done(program, &folder, steps), "00, 00, 00, 23, 23, 00, 00, 00, 23, 23, 00 005new, 00", "{what}");
        let folder = kit.data(&place, &format!("{:?}-2", program.way));
        assert_eq!(done(program, &folder, "FU FX1one GO GW5new FC GC FI FR1 FR5 FC"), "00, 00, 00, 00, 00, 00, 00, 23, 00 005new, 00", "{what}");
    });
}

/// FBR-155. After a second OPEN OUTPUT the next OPEN finds the same records again, as the file on the disk is that of both.
#[test]
fn output_twice_and_a_third_open() {
    let place = Place::new("together-output-twice");
    each_way(&place, |kit, program, what| {
        let folder = kit.data(&place, &format!("{:?}", program.way));
        let steps = "FO FW1one GO GW2two GC GU GW3thr FW4fou GC FC FI FR1 FR2 FR3 FR4 FC";
        assert_eq!(done(program, &folder, steps), "00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 23, 00 002two, 00 003thr, 00 004fou, 00", "{what}");
        // Without a CLOSE between: what is on the disk is empty then, and is not that which F made.
        let folder = kit.data(&place, &format!("{:?}-open", program.way));
        assert_eq!(done(program, &folder, "FO FW1one GO GW2two HI HN FC GC HC"), "00, 00, 00, 00, 00, 00 002two, 00, 00, 00", "{what}");
    });
}

/// FBR-181. A SELECT which only reads keeps the records which it had at its OPEN, so a program can read a file by one SELECT and write it anew by the other one.
#[test]
fn a_file_which_is_read_and_written_anew() {
    let place = Place::new("together-anew");
    let kits = kits(&place, &ALL, &[Org::Indexed]);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            for (i, close) in ["FC GC", "GC FC"].into_iter().enumerate() {
                let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
                let steps = format!("FI GO FN GW1new FN GW2new {close} FI FR1 FR2 FC");
                let what = format!("{}: {:?}, {close}", kit.name(), program.way);
                assert_eq!(done(program, &folder, &steps), "00, 00, 00 001old, 00, 00 002old, 00, 00, 00, 00, 00 001new, 00 002new, 00", "{what}");
            }
        },
    );
}

/// FBR-182. A relative file is emptied for all who have it, as with cobc 3.2, and FBR-193: one with another record length opens as well.
#[test]
fn a_relative_file_which_is_read_and_written_anew() {
    let place = Place::new("together-relative");
    let kits = kits(&place, &ALL, &[Org::Relative]);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            let what = format!("{}: {:?}", kit.name(), program.way);
            let folder = kit.data(&place, &format!("{:?}", program.way));
            assert_eq!(done(program, &folder, "FI GO FN GC FC"), "00, 00, 10, 00, 00", "{what}");
            let longer = Program::new("longer", &steps(Org::Relative).replace(" 02 VG PIC X(3).", " 02 VG PIC X(5)."), kit.dialect, program.way);
            let folder = kit.data(&place, &format!("{:?}-longer", program.way));
            assert_eq!(done(&longer, &folder, "FU GU GC FC"), "00, 00, 00, 00", "{what}");
        },
    );
}

/// FBR-156, FBR-191. Another key or another record length is 39 for the second SELECT where one of the two can write; with OPEN OUTPUT too, which does not empty the file.
#[test]
fn other_attributes_beside_an_open_file_ix_11_xvii_75() {
    let place = Place::new("together-attributes");
    each_described(&place, &other_attributes(), |_, program, folder, what| {
        assert_eq!(done(program, folder, "FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
        let before = fs::read(folder.join("data")).unwrap();
        for (steps, shown) in
            [("FI GU FR1 FC", "00, 39, 00 001one, 00"), ("FU GU FR1 FC", "00, 39, 00 001one, 00"), ("FU GI FC", "00, 39, 00"), ("FU GO FR1 FC", "00, 39, 00 001one, 00")]
        {
            assert_eq!(done(program, folder, steps), shown, "{what}, {steps}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{what}, {steps}");
        }
    });
}

/// FBR-195. A program converts a file: it reads it by F and writes it anew by G, which has other keys or a longer record. F keeps the records which it had, so there is no conflict: 00 for both.
#[test]
fn a_file_which_is_converted() {
    let place = Place::new("together-converted");
    each_described(&place, &other_attributes(), |_, program, folder, what| {
        for close in ["FC GC", "GC FC"] {
            let steps = format!("FO FW1one FW2two FC FI GO FN GW1ONE FN GW2TWO {close} GI GR1 GR2 GC");
            let shown = "00, 00, 00, 00, 00, 00, 00 001one, 00, 00 002two, 00, 00, 00, 00, 00 001ONE, 00 002TWO, 00";
            assert_eq!(done(program, folder, &steps), shown, "{what}, {close}");
        }
    });
}

/// FBR-196. A second OPEN which fails with 39 beside one which only reads gives the lock back: another run still reads the file, and does not write it.
#[test]
fn an_open_with_other_keys_keeps_no_reader_out_ix_11() {
    let place = Place::new("together-failed");
    let others: Vec<(&str, Option<&str>, Program)> = OTHERS[1..].iter().map(|(d, s)| (*d, *s, Program::new("steps", &steps(Org::Indexed), d, Way::Run))).collect();
    each_described(&place, &other_attributes()[..1], |_, program, folder, what| {
        let (_, status, other) = others.iter().find(|(d, ..)| what.starts_with(d)).unwrap();
        assert_eq!(done(program, folder, "FO FW1one FC"), "00, 00, 00", "{what}");
        let mut reads = Session::new(program, folder);
        assert_eq!(reads.all("FI GU"), "00, 39", "{what}");
        assert_eq!(done(other, folder, "FI FR1 FC"), "00, 00 001one, 00", "{what}");
        kept_out(other, folder, "FU", *status);
        assert_eq!(reads.all("FR1 FC"), "00 001one, 00", "{what}");
        reads.ends_well();
        assert_eq!(names(folder), ["data"], "{what}");
    });
}

/// FBR-198. F and G name one file by two hard links. The records are found by the file and not by its name, so both changes are kept, of a relative file in every dialect; GnuCOBOL has an indexed
/// one twice, as by one name (FBR-150).
#[cfg(unix)]
#[test]
fn two_hard_links_in_one_run_sc23_6855_02_ix_33() {
    let place = Place::new("together-links");
    let kits = kits(&place, &ALL, &ORGS);
    let ways = ways();
    let cases: Vec<(&Kit, Way)> = kits.iter().flat_map(|k| ways.iter().map(move |w| (k, *w))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way)| {
            let what = format!("{}: {way:?}", kit.name());
            let text = steps(kit.org).replace("SELECT G ASSIGN TO \"data\"", "SELECT G ASSIGN TO \"hard\"");
            let program = Program::new("links", &text, kit.dialect, *way);
            for (i, close) in ["FC GC", "GC FC"].into_iter().enumerate() {
                let folder = kit.data(&place, &format!("{way:?}-{i}"));
                fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
                let found = match (kit.dialect, kit.org, i) {
                    ("GC", Org::Indexed, 0) => "00 001old, 00 002two",
                    ("GC", Org::Indexed, _) => "00 001one, 00 002old",
                    _ => "00 001one, 00 002two",
                };
                let steps = format!("FU GU FX1one GX2two {close} FI FR1 FR2 FC GI GR1 GR2 GC");
                assert_eq!(done(&program, &folder, &steps), format!("00, 00, 00, 00, 00, 00, 00, {found}, 00, 00, {found}, 00"), "{what}, {close}");
                assert_eq!(names(&folder), ["data", "hard"], "{what}");
            }
        },
    );
}

/// FBR-203. A run which reads the file by one name does not get it for writing by another one, a hard link, while another run reads it too, as by one name (FBR-160). That both have the mark of
/// the first name does not hide the other run. Nothing which the other run writes afterwards is lost.
#[cfg(unix)]
#[test]
fn a_hard_link_to_write_beside_another_reader() {
    let place = Place::new("together-links-readers");
    let kits = kits(&place, &ALL, &ORGS);
    let ways = ways();
    let cases: Vec<(&Kit, &Program, Way)> = kits
        .iter()
        .flat_map(|k| {
            k.programs.iter().flat_map({
                let ways = &ways;
                move |other| ways.iter().map(move |w| (k, other, *w))
            })
        })
        .collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, other, way)| {
            let what = format!("{}: {way:?} beside {:?}", kit.name(), other.way);
            let text = steps(kit.org).replace("SELECT G ASSIGN TO \"data\"", "SELECT G ASSIGN TO \"hard\"");
            let program = Program::new("links", &text, kit.dialect, *way);
            let folder = kit.data(&place, &format!("{way:?}-{:?}", other.way));
            fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
            let mut reads = Session::new(other, &folder);
            assert_eq!(reads.does("FI"), "00", "{what}");
            let mut both = Session::new(&program, &folder).on("hard");
            assert_eq!(both.does("FI"), "00", "{what}");
            if let Some(mut both) = both.is_kept_out("GU", kit.status) {
                assert_eq!(both.all("FR1 FC"), "00 001old, 00", "{what}");
                both.ends_well();
            }
            // Alone it gets the file, though it has the mark of the first name itself.
            assert_eq!(reads.does("FC"), "00", "{what}");
            assert_eq!(done(&program, &folder, "FI GU GX1one GC FC"), "00, 00, 00, 00, 00", "{what}");
            assert_eq!(reads.all("GU GX2two GC FI FR1 FR2 FC"), "00, 00, 00, 00, 00 001one, 00 002two, 00", "{what}");
            reads.ends_well();
            assert_eq!(names(&folder), ["data", "hard"], "{what}");
        },
    );
}

/// FBR-202. Each pair of INPUT, I-O and OUTPUT of F and then G in one run, with the same description and another one, by one name and by two hard links: 39 only for an indexed file of IBM
/// and ISO 1985 with other keys or another record length where one of the two can write, and not for OUTPUT beside one which only reads. A longer record does not fit the
/// records of an indexed file which has records of one length, so G has 39 for it as alone, unless one of the two empties the file.
#[cfg(unix)]
#[test]
fn every_pair_of_opens_in_one_run_ix_11_xvii_75() {
    let place = Place::new("together-pairs");
    let relative = steps(Org::Relative);
    let descriptions: Vec<(&str, Org, bool, String)> = vec![
        ("relative", Org::Relative, false, relative.clone()),
        ("relative-longer", Org::Relative, true, relative.replace(" 02 VG PIC X(3).", " 02 VG PIC X(5).")),
        ("indexed", Org::Indexed, false, with_alternate_keys(A, A)),
        ("indexed-key", Org::Indexed, true, other_attributes()[0].1.clone()),
        ("indexed-longer", Org::Indexed, true, other_attributes()[1].1.clone()),
    ];
    let names_of_g = ["data", "hard"];
    let ways = ways();
    let cases: Vec<(&str, &(&str, Org, bool, String), &str, Way)> = ALL
        .iter()
        .flat_map(|d| descriptions.iter().map(move |x| (*d, x)))
        .flat_map(|(d, x)| names_of_g.map(|n| (d, x, n)))
        .flat_map(|(d, x, n)| ways.iter().map(move |w| (d, x, n, *w)))
        .collect();
    parallel::each(
        &cases,
        || (),
        |_, (dialect, (name, org, is_other, text), name_of_g, way)| {
            let what = format!("{dialect}, {name}, {name_of_g}, {way:?}");
            let text = text.replace("SELECT G ASSIGN TO \"data\"", &format!("SELECT G ASSIGN TO \"{name_of_g}\""));
            let program = Program::new(name, &text, dialect, *way);
            let folder = place.data(&what.replace([',', ' ', ':'], "-"), Some(b""));
            fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
            let mut session = Session::new(&program, &folder);
            let is_longer = *name == "indexed-longer";
            if is_longer {
                // G alone, on a file with records.
                assert_eq!(session.all("FO FW1one FW2two FC GI GC"), "00, 00, 00, 00, 39, 42", "{what}");
            }
            for f in ["I", "U", "O"] {
                for g in ["I", "U", "O"] {
                    assert_eq!(session.all("FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
                    let is_conflict = *is_other && *org == Org::Indexed && *dialect != "GC" && (f, g) != ("I", "I") && (f, g) != ("I", "O");
                    let is_unfit = is_longer && f != "O" && g != "O";
                    let expected = if is_conflict || is_unfit { "00, 39, 00, 42" } else { "00, 00, 00, 00" };
                    assert_eq!(session.all(&format!("F{f} G{g} FC GC")), expected, "{what}: {f} and {g}");
                }
            }
            session.ends_well();
            assert_eq!(names(&folder), ["data", "hard"], "{what}");
        },
    );
}

/// FBR-201. G reads in sequence what F wrote and not what it deleted, before and after the CLOSE of F.
#[test]
fn a_reader_in_sequence_finds_the_changes_ix_33() {
    let place = Place::new("together-sequence");
    each_way(&place, |kit, program, what| {
        let folder = kit.data(&place, &format!("{:?}", program.way));
        let steps = "FU GI FD1 FW3new GN GN FW4aft FC GN GN GC";
        assert_eq!(done(program, &folder, steps), "00, 00, 00, 00, 00 002old, 00 003new, 00, 00, 00 004aft, 10, 00", "{what}");
    });
}

/// FBR-157, FBR-185, FBR-186 and FBR-187. While all only read, or the other one is closed, each opens the file by its own description, also where the run made it by the other one; then
/// it is the second which has 39, also where the first is the one which does not fit.
#[test]
fn other_attributes_of_a_file_which_is_closed() {
    let place = Place::new("together-closed");
    each_described(&place, &[("key", with_alternate_keys(A, ""))], |_, program, folder, what| {
        let made = "FO FW1one FW2two FC";
        assert_eq!(done(program, folder, &format!("{made} FI GI GR1 FR1 GC FC")), "00, 00, 00, 00, 00, 00, 00 001one, 00 001one, 00, 00", "{what}");
        assert_eq!(done(program, folder, &format!("{made} GI GR1 GC GU GR1 GC")), "00, 00, 00, 00, 00, 00 001one, 00, 00, 00 001one, 00", "{what}");
        assert_eq!(done(program, folder, &format!("{made} GU FU GX1new GC FI FR1 FC")), "00, 00, 00, 00, 00, 39, 00, 00, 00, 00 001new, 00", "{what}");
        // Another run made it.
        assert_eq!(done(program, folder, "GI GC GU GC FU GU FC GU FU GC"), "00, 00, 00, 00, 00, 39, 00, 00, 39, 00", "{what}");
    });
}

/// FBR-158. REWRITE after a READ in sequence of a record which the other SELECT deleted meanwhile: the point UFI028, whose value is 23.
#[test]
fn a_record_which_the_other_select_deleted_ufi028() {
    let place = Place::new("together-deleted");
    each_way(&place, |kit, program, what| {
        let folder = kit.data(&place, &format!("{:?}", program.way));
        let mut session = Session::new(program, &folder);
        assert_eq!(session.all("FU HU HN FD1"), "00, 00, 00 001old, 00", "{what}");
        assert_eq!(session.does("HV1new"), "", "{what}");
        let (code, errors) = session.ends();
        assert_eq!(code, Some(3), "{what}: {errors}");
        assert!(
            errors.contains("UFI028") && errors.contains("not supported: REWRITE of the record of the file H which was read last, as another file deleted it meanwhile"),
            "{what}: {errors}"
        );
    });
    let kits = kits(&place, &TOGETHER, &[Org::Indexed]);
    for kit in &kits {
        for way in ways() {
            let accepts = Program::by("accepts", &steps(Org::Indexed), kit.dialect, way, &["UFI028=unguaranteed"]);
            let folder = kit.data(&place, &format!("{way:?}-accepted"));
            let mut session = Session::new(&accepts, &folder);
            assert_eq!(session.all("FU HU HN FD1 HV1new HC FC FI FR1 FR2 FC"), "00, 00, 00 001old, 00, 23, 00, 00, 00, 23, 00 002old, 00", "{}: {way:?}", kit.name());
            let (code, errors) = session.ends();
            assert!(code == Some(0) && errors.contains("UFI028"), "{}: {way:?}: {errors}", kit.name());
        }
    }
}

/// FBR-183, FBR-184 and FBR-192. The order in which the alternate keys are written is no attribute of the file: the two SELECTs have it open together, and each reads by its own keys. Records
/// with one value come in the order in which they got it, also where the file has those orders in front, which are by the keys of the SELECT which made it.
#[test]
fn alternate_keys_in_another_order_ix_11_xvii_76() {
    let place = Place::new("together-order");
    each_described(&place, &[("order", with_alternate_keys(A_AND_B, B_AND_A))], |_, program, folder, what| {
        // By A the records 1 and 2, and by B 2 and 1: no order of the records in the file is right for both.
        let made = |f: &str| format!("{f}O {f}W1aB9 {f}W2aB1 {f}C {f}U {f}X1aB1 {f}C");
        let reads = |f: &str| format!("{f}A0a {f}N {f}B0B1 {f}N");
        let found = "02 001aB1, 00 002aB1, 02 002aB1, 00 001aB1";
        let has = |steps: &str, shown: &str| {
            let out = done(program, folder, steps);
            // Whether 02 or 00 comes with a record depends on those after it: the records count here.
            let bare = |s: &str| s.split(", ").map(|l| l.split_once(' ').map_or(l, |(_, record)| record).to_string()).collect::<Vec<_>>().join(", ");
            assert_eq!(bare(&out), bare(shown), "{what}: {steps}: {out}");
        };
        let ready = "00, 00, 02, 00, 00, 02, 00";
        assert_eq!(done(program, folder, &made("F")), ready, "{what}");
        for opens in ["FI GI", "FI GU", "FU GI", "FU GU", "GU FU", "GI FU"] {
            has(&format!("{} {opens} {} {} FC GC", made("F"), reads("F"), reads("G")), &format!("{ready}, 00, 00, {found}, {found}, 00, 00"));
        }
        has(
            &format!("{} FU GU FX1cC1 GX2dD1 GA0c GB0D1 FC GC FI FR1 FR2 FC", made("F")),
            &format!("{ready}, 00, 00, 00, 00, 00 001cC1, 00 002dD1, 00, 00, 00, 00 001cC1, 00 002dD1, 00"),
        );
        // G alone, which writes the file too, and then F.
        has(
            &format!("{} GI {} GC GU GW3eE1 {} GC FI {} FC", made("F"), reads("G"), reads("G"), reads("F")),
            &format!("{ready}, 00, {found}, 00, 00, 00, {found}, 00, 00, {found}, 00"),
        );
        // Another run makes the file anew by G meanwhile: its orders are by the keys of G then.
        let mut session = Session::new(program, folder);
        assert_eq!(session.all(&made("F")), ready, "{what}");
        assert_eq!(done(program, folder, &made("G")), ready, "{what}");
        let shown = session.all(&format!("GI {} GC", reads("G")));
        session.ends_well();
        let records: Vec<&str> = shown.split(", ").filter_map(|l| l.split_once(' ')).map(|(_, record)| record).collect();
        assert_eq!(records, ["001aB1", "002aB1", "002aB1", "001aB1"], "{what}: {shown}");
    });
}

/// FBR-188. Only WITH DUPLICATES differs: no conflict, and each WRITE goes by the clause of its own SELECT (IX-3, IX-4).
#[test]
fn only_duplicates_differ_ix_11_ix_4() {
    let place = Place::new("together-duplicates");
    each_described(&place, &[("duplicates", with_alternate_keys(A_MANY, A))], |_, program, folder, what| {
        let steps = "FO FW1one FC FU GU GW2oth FW2oth GC FC FI FR1 FR2 FC";
        assert_eq!(done(program, folder, steps), "00, 00, 00, 00, 00, 22, 02, 00, 00, 00, 00 001one, 00 002oth, 00", "{what}");
    });
}

/// FBR-194. A file which a program of Micro Focus left open in the run, opened by one of IBM or ISO 1985: the records are one store too. GnuCOBOL has its own, and the CLOSE which comes
/// last wins, as in FBR-150.
#[test]
fn an_indexed_file_which_micro_focus_left_open_sc23_6855_02_ix_33() {
    let place = Place::new("together-mixed");
    for kit in kits(&place, &ALL, &[Org::Indexed]) {
        for way in mixed_ways(kit.dialect) {
            let found = if kit.dialect == "GC" { "00 00, 001one, 002old" } else { "00 00, 001one, 002two" };
            assert_eq!(left_open(&place, &kit, way), found, "{}: {way:?}", kit.name());
        }
    }
}

/// The example of the guide, TWICE, whose two SELECTs change a record each: both changes are there.
#[test]
fn the_program_of_the_guide_for_two_selects() {
    let parts = parts_of_the_guide(["Two SELECTs on one indexed file", "一个索引文件的两个 SELECT", "1 つの索引ファイルの 2 つの SELECT"]);
    let (source, shown) = (block(&parts, "cobol"), block(&parts, "text"));
    let source = source.lines().map(str::trim_start).collect::<Vec<_>>().join("\n").replace("PROGRAM-ID. TWICE.", "PROGRAM-ID. T.");
    let place = Place::new("together-guide");
    for dialect in TOGETHER {
        for program in in_ways("twice", &source, dialect, &ways()) {
            let folder = place.data(&format!("{}-{:?}", dialect.replace(':', "-"), program.way), None);
            assert_eq!(program.shown(&folder), shown, "{dialect}, {:?}", program.way);
        }
    }
}
