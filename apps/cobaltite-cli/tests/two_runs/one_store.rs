//! Two SELECTs of one run on an indexed file of IBM and ISO 1985 have its records together: "the default" for one DD statement is one control block structure (z/OS DFSMS
//! Using Data Sets, SC23-6855-02, p. 194), and REWRITE "logically replaces a record existing in a mass storage file" (X3.23-1985, IX-33). No change of one is undone by
//! the CLOSE of the other. A second SELECT with other keys or another record length has 39 while one of the two can write (Enterprise COBOL 6.5 Programming Guide, p. 207,
//! and Language Reference, pp. 154 and 310; X3.23-1985, IX-5, IX-11, XVII-75, XVII-76).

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

/// FBR-182. A relative file is emptied for all who have it, as with cobc 3.2.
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

/// FBR-202. Each pair of INPUT, I-O and OUTPUT of F and then G in one run, with the same description and another one, by one name and by two hard links. A longer record is 39, or in
/// GnuCOBOL the end of the run, whatever the modes and the organization, but for OUTPUT beside INPUT (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, VIII-4, IX-5,
/// XVII-75). Another key is 39 for an indexed file of IBM and ISO 1985 where one of the two can write, but not for OUTPUT beside INPUT (IX-11).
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
            let is_longer = name.ends_with("-longer");
            let mut session = Session::new(&program, &folder);
            for f in ["I", "U", "O"] {
                for g in ["I", "U", "O"] {
                    assert_eq!(session.all("FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
                    let is_allowed = (f, g) == ("I", "O");
                    let is_conflict = !is_allowed && (is_longer || *is_other && *org == Org::Indexed && *dialect != "GC" && (f, g) != ("I", "I"));
                    if is_conflict && *dialect == "GC" {
                        assert_eq!(session.does(&format!("F{f}")), "00", "{what}: {f} and {g}");
                        assert_eq!(session.does(&format!("G{g}")), "", "{what}: {f} and {g}");
                        let (code, errors) = session.ends();
                        assert_eq!(code, Some(3), "{what}: {errors}");
                        assert!(errors.contains("while the run has it open"), "{what}: {errors}");
                        session = Session::new(&program, &folder);
                        continue;
                    }
                    let expected = if is_conflict { "00, 39, 00, 42" } else { "00, 00, 00, 00" };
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

/// [`steps`] where the records of F, G and H have so many characters, and `vary` tells which of them with RECORD VARYING.
fn of_lengths(org: Org, of: [usize; 3], vary: [bool; 3]) -> String {
    let mut text = steps(org);
    for (i, file) in ['F', 'G', 'H'].into_iter().enumerate() {
        text = text.replace(&format!(" 02 V{file} PIC X(3).\n"), &format!(" 02 V{file} PIC X({}).\n", of[i] - 3));
        if vary[i] {
            text = text.replace(&format!("FD {file}.\n"), &format!("FD {file} RECORD VARYING FROM 3 TO {}.\n", of[i]));
        }
    }
    text
}

/// The same where `two` tells which of them have a second record description, of 6 characters: records of several lengths without RECORD VARYING.
fn with_two_descriptions(org: Org, of: [usize; 3], two: [bool; 3]) -> String {
    let mut text = of_lengths(org, of, [false; 3]);
    for (i, file) in ['F', 'G', 'H'].into_iter().enumerate() {
        if two[i] {
            let value = format!(" 02 V{file} PIC X({}).\n", of[i] - 3);
            text = text.replace(&value, &format!("{value}01 SHORT-{file} PIC X(6).\n"));
        }
    }
    text
}

/// The message of GnuCOBOL: the OPEN of `file` in `mode`, described by `new`, while the run has it by the description `theirs` of the file `by`, which made it anew where `is_made`.
/// A description is the longest record and whether the records have several lengths.
#[allow(clippy::too_many_arguments)]
fn other_length(org: Org, mode: &str, file: &str, name: &str, new: (usize, bool), by: &str, theirs: (usize, bool), is_made: bool) -> String {
    let is_relative = org == Org::Relative;
    let with = |(largest, is_varying): (usize, bool)| match () {
        _ if is_relative => format!("with a longest record of {largest} characters"),
        _ if is_varying => format!("with records of several lengths, up to {largest} characters"),
        _ => format!("with records of {largest} characters"),
    };
    let has = if is_made { format!(", made anew by the file {by}") } else { format!(" by the file {by}") };
    let what = match is_relative {
        true => "cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one",
        false => "cobc 3.2 opens it too, as its file has the length of each record, which the file here does not have for records of one length",
    };
    let records = if is_relative { "longest record" } else { "records" };
    let remedy = match is_made {
        true => format!("Open it by a description with the {records} of the file {by}"),
        false => format!(
            "Give both files the {records} with which the data file was made. To use {}, copy the records into a new file first",
            if is_relative { "another one" } else { "others" }
        ),
    };
    format!(
        "not supported: OPEN {mode} of the file {file} ({name}) {}, while the run has it open{has} {}: {what}. The file was not opened. {remedy}",
        with(new),
        with(theirs)
    )
}

/// An OPEN which the other length keeps out: 39, or with GnuCOBOL the end of the run with `words`. The session is given back if the run goes on.
fn unfit(mut session: Session, step: &str, dialect: &str, words: &str, what: &str) -> Option<Session> {
    let line = session.does(step);
    if dialect != "GC" {
        assert_eq!(line, "39", "{what}: {step}");
        return Some(session);
    }
    assert_eq!(line, "", "{what}: {step}");
    let (code, errors) = session.ends();
    assert_eq!(code, Some(3), "{what}: {step}: {errors}");
    assert!(errors.contains(words), "{what}: {step}: {errors}");
    None
}

fn mode_word(mode: &str) -> &'static str {
    match mode {
        "I" => "INPUT",
        "U" => "I-O",
        "O" => "OUTPUT",
        _ => "EXTEND",
    }
}

/// The dialects, organizations and ways for one case each.
fn each_of<'a>(dialects: &[&'a str]) -> Vec<(&'a str, Org, Way)> {
    let ways = ways();
    let mut all = Vec::new();
    for d in dialects {
        for o in ORGS {
            all.extend(ways.iter().map(|w| (*d, o, *w)));
        }
    }
    all
}

/// FBR-193, FBR-208, FBR-210, FBR-214, FBR-222 and FBR-223. A second SELECT whose record has another length, whatever the two modes are and whatever the size of the file is, by one
/// name or two hard links: 39, or the message of GnuCOBOL; nothing is changed but what F changed before (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, VIII-4, IX-5,
/// XVII-75).
#[cfg(unix)]
#[test]
fn another_record_length_beside_an_open_file_pg_p207_xvii_75() {
    let place = Place::new("together-lengths");
    // The records of F and G, how many the file has, and the name by which G opens it.
    let variants = [(8, 12, 3, "data"), (12, 8, 3, "data"), (8, 12, 3, "hard"), (8, 12, 2, "data"), (12, 8, 2, "data")];
    let cases: Vec<((&str, Org, Way), usize)> = each_of(&ALL).into_iter().flat_map(|c| (0..variants.len()).map(move |i| (c, i))).collect();
    parallel::each(
        &cases,
        || (),
        |_, &((dialect, org, way), i)| {
            let (of_f, of_g, count, name_of_g) = variants[i];
            let text = of_lengths(org, [of_f, of_g, of_f], [false; 3]).replace("SELECT G ASSIGN TO \"data\"", &format!("SELECT G ASSIGN TO \"{name_of_g}\""));
            let program = Program::new("lengths", &text, dialect, way);
            // F by the other name.
            let by_hard = (name_of_g == "hard").then(|| Program::new("lengths-hard", &text.replace("SELECT F ASSIGN TO \"data\"", "SELECT F ASSIGN TO \"hard\""), dialect, way));
            let pairs: &[(&str, &str)] = match i {
                2 => &[("I", "I"), ("U", "U")],
                _ => &[("I", "I"), ("I", "U"), ("U", "I"), ("U", "U"), ("U", "O"), ("O", "I"), ("O", "U"), ("O", "O")],
            };
            for &(f, g) in pairs {
                let what = format!("{dialect}, {org:?}, {way:?}, {of_f}/{of_g}, {count} records, {name_of_g}, {f} and {g}");
                let folder = place.data(&what.replace([',', ' ', ':', '/'], "-"), Some(b""));
                fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
                let third = if count == 3 { " FW3thr" } else { "" };
                let made = format!("FO FW1one FW2two{third} FC");
                let mut session = Session::new(&program, &folder);
                assert!(session.all(&made).split(", ").all(|line| line == "00"), "{what}");
                assert_eq!(session.does(&format!("F{f}")), "00", "{what}");
                match f {
                    "U" => assert_eq!(session.does("FX1new"), "00", "{what}"),
                    "O" => assert_eq!(session.does("FW1new"), "00", "{what}"),
                    _ => {}
                }
                let words = other_length(org, mode_word(g), "G", name_of_g, (of_g, false), "F", (of_f, false), f == "O");
                if let Some(mut session) = unfit(session, &format!("G{g}"), dialect, &words, &what) {
                    assert_eq!(session.does("FC"), "00", "{what}");
                    session.ends_well();
                }
                let first = if f == "I" { "00 001one" } else { "00 001new" };
                let second = if f == "O" { "23" } else { "00 002two" };
                let third = if count == 3 && f != "O" { "00 003thr" } else { "23" };
                for reads in [Some(&program), by_hard.as_ref()].into_iter().flatten() {
                    assert_eq!(done(reads, &folder, "FI FR1 FR2 FR3 FC"), format!("00, {first}, {second}, {third}, 00"), "{what}");
                }
                assert_eq!(names(&folder), ["data", "hard"], "{what}");
            }
        },
    );
}

/// FBR-219 and FBR-220. Records of one length and of several lengths, and two which both have several lengths, up to another one: 39, or the message of GnuCOBOL; F reads its
/// records afterwards. Where both have records of several lengths, the record with which the file was made, that of F, in both is opened (Enterprise COBOL 6.5 Programming Guide, p. 207, "Record type"; X3.23-1985, VIII-4, IX-5, XVII-75).
#[test]
fn another_record_type_beside_an_open_file_pg_p207() {
    let place = Place::new("together-types");
    // The organization, the dialects, F and G (the longest record, and whether the records have several lengths), and whether that is by two record descriptions.
    let types: [(Org, &[&str], (usize, bool), (usize, bool), bool); 6] = [
        (Org::Indexed, &ALL, (12, false), (12, true), false),
        (Org::Indexed, &ALL, (12, true), (12, false), false),
        (Org::Relative, &ALL, (8, true), (12, true), false),
        (Org::Indexed, &TOGETHER, (8, true), (12, true), false),
        (Org::Relative, &ALL, (8, true), (12, true), true),
        (Org::Indexed, &TOGETHER, (8, true), (12, true), true),
    ];
    let ways = ways();
    let mut cases = Vec::new();
    for (i, (_, dialects, ..)) in types.iter().enumerate() {
        for d in dialects.iter() {
            cases.extend(ways.iter().map(|w| (i, *d, *w)));
        }
    }
    parallel::each(
        &cases,
        || (),
        |_, &(i, dialect, way)| {
            let (org, _, f, g, is_by_descriptions) = types[i];
            let text = |f: (usize, bool), g: (usize, bool)| match is_by_descriptions {
                true => with_two_descriptions(org, [f.0, g.0, f.0], [f.1, g.1, f.1]),
                false => of_lengths(org, [f.0, g.0, f.0], [f.1, g.1, f.1]),
            };
            let program = Program::new("types", &text(f, g), dialect, way);
            // The record with which the file was made in both.
            let same = (f.1 && g.1).then(|| Program::new("types-same", &text(f, f), dialect, way));
            for mode in ["I", "U"] {
                let what = format!("{dialect}, {org:?}, {way:?}, {f:?}/{g:?}, {is_by_descriptions}, {mode}");
                let folder = place.data(&what.replace([',', ' ', ':', '/', '(', ')'], "-"), None);
                let mut session = Session::new(&program, &folder);
                assert_eq!(session.all("FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
                assert_eq!(session.does(&format!("F{mode}")), "00", "{what}");
                let words = other_length(org, mode_word(mode), "G", "data", g, "F", f, false);
                if let Some(mut session) = unfit(session, &format!("G{mode}"), dialect, &words, &what) {
                    assert_eq!(session.does("FC"), "00", "{what}");
                    session.ends_well();
                }
                assert_eq!(done(&program, &folder, "FI FR1 FR2 FC"), "00, 00 001one, 00 002two, 00", "{what}");
                if let Some(same) = &same {
                    assert_eq!(done(same, &folder, "FI GI FR1 GR2 FC GC"), "00, 00, 00 001one, 00 002two, 00, 00", "{what}");
                }
            }
        },
    );
}

/// FBR-209. GnuCOBOL: two SELECTs of an indexed file which both have records of several lengths go on, as with cobc 3.2, and each reads whole records; the change of the one which
/// is closed last is in the file (measured: docs/evidence/README.md).
#[test]
fn several_lengths_of_gnucobol_go_on() {
    let place = Place::new("together-several");
    let texts = [("varying", of_lengths(Org::Indexed, [8, 12, 8], [true; 3])), ("two", with_two_descriptions(Org::Indexed, [8, 12, 8], [true; 3]))];
    for (name, text, way) in texts.iter().flat_map(|(name, text)| ways().into_iter().map(move |way| (*name, text, way))) {
        let program = Program::new(name, text, "GC", way);
        for (close, shown) in [("FC GC", ("00 001one", "00 002def")), ("GC FC", ("00 001abc", "00 002two"))] {
            let what = format!("{name}, {way:?}, {close}");
            let folder = place.data(&what.replace([',', ' '], "-"), None);
            assert_eq!(done(&program, &folder, "FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
            assert_eq!(done(&program, &folder, "FI GI FR1 GR1 FC GC"), "00, 00, 00 001one, 00 001one, 00, 00", "{what}");
            assert_eq!(done(&program, &folder, &format!("FU GU FX1abc GX2def {close}")), "00, 00, 00, 00, 00, 00", "{what}");
            let by = if close == "FC GC" { "G" } else { "F" };
            let steps = format!("{by}I {by}R1 {by}R2 {by}C");
            assert_eq!(done(&program, &folder, &steps), format!("00, {}, {}, 00", shown.0, shown.1), "{what}");
        }
    }
}

/// FBR-211 and FBR-212. F reads while G, with a longer record, makes the file anew: 00 for G, which finds its records again. The file has the length of G from then on: H or F
/// with the record of F is 39, or ends the run with a message which names G; H with that of G is opened (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, XVII-75).
#[test]
fn a_file_made_anew_with_a_longer_record_pg_p207() {
    let place = Place::new("together-anew-longer");
    let cases = each_of(&ALL);
    parallel::each(
        &cases,
        || (),
        |_, &(dialect, org, way)| {
            let program = Program::new("anew", &of_lengths(org, [8, 12, 8], [false; 3]), dialect, way);
            let like_g = Program::new("anew-g", &of_lengths(org, [8, 12, 12], [false; 3]), dialect, way);
            let folder = |name: &str, program: &Program| {
                let folder = place.data(&format!("{}-{org:?}-{way:?}-{name}", dialect.replace(':', "-")), None);
                assert_eq!(done(program, &folder, "FO FW1one FW2two FC"), "00, 00, 00, 00", "{name}");
                folder
            };
            let what = format!("{dialect}, {org:?}, {way:?}");
            let of_f = match () {
                _ if org == Org::Indexed => "00 001one",
                _ if dialect == "GC" => "00 001abc",
                _ => "04",
            };
            for close in ["FC GC", "GC FC"] {
                let data = folder(&format!("own-{}", &close[..2]), &program);
                let steps = format!("FI GO GW1abc GW2def FR1 GC GU GR1 GX2new {close}");
                assert_eq!(done(&program, &data, &steps), format!("00, 00, 00, 00, {of_f}, 00, 00, 00 001abc, 00, 00, 00"), "{what}, {close}");
                assert_eq!(done(&program, &data, "GI GR1 GR2 GC"), "00, 00 001abc, 00 002new, 00", "{what}, {close}");
            }
            for (name, before, step, file) in [("h", "FI GO GW1abc GC", "HU", "H"), ("f", "FI GO GW1abc FC", "FI", "F")] {
                let data = folder(name, &program);
                let mut session = Session::new(&program, &data);
                assert_eq!(session.all(before), "00, 00, 00, 00", "{what}");
                let words = other_length(org, mode_word(&step[1..]), file, "data", (8, false), "G", (12, false), true);
                if let Some(mut session) = unfit(session, step, dialect, &words, &what) {
                    let close = if file == "H" { "FC" } else { "GC" };
                    assert_eq!(session.does(close), "00", "{what}");
                    session.ends_well();
                }
                assert_eq!(done(&program, &data, "GI GR1 GC"), "00, 00 001abc, 00", "{what}");
            }
            // With the record of G, while F still reads.
            let data = folder("like-g", &like_g);
            assert_eq!(done(&like_g, &data, "FI GO GW1abc GC HI HC HU HC FC"), "00, 00, 00, 00, 00, 00, 00, 00, 00", "{what}");
        },
    );
}

/// FBR-213. H with a longer record beside F, in either order, H opened EXTEND (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, VIII-4, IX-5, XVII-75).
#[test]
fn extend_with_another_record_length_pg_p207() {
    let place = Place::new("together-extend");
    let cases = each_of(&ALL);
    parallel::each(
        &cases,
        || (),
        |_, &(dialect, org, way)| {
            let program = Program::new("extend", &of_lengths(org, [8, 8, 12], [false; 3]), dialect, way);
            let what = format!("{dialect}, {org:?}, {way:?}");
            let folder = |name: &str| place.data(&format!("{}-{org:?}-{way:?}-{name}", dialect.replace(':', "-")), None);
            let data = folder("f-first");
            let mut session = Session::new(&program, &data);
            assert_eq!(session.all("FO FW1one FW2two FC FI"), "00, 00, 00, 00, 00", "{what}");
            let words = other_length(org, "EXTEND", "H", "data", (12, false), "F", (8, false), false);
            if let Some(mut session) = unfit(session, "HE", dialect, &words, &what) {
                assert_eq!(session.does("FC"), "00", "{what}");
                session.ends_well();
            }
            assert_eq!(done(&program, &data, "FI FR1 FR2 FC"), "00, 00 001one, 00 002two, 00", "{what}");
            let data = folder("h-first");
            let mut session = Session::new(&program, &data);
            assert_eq!(session.all("HO HW1one HW2two HC HE"), "00, 00, 00, 00, 00", "{what}");
            let words = other_length(org, "INPUT", "F", "data", (8, false), "H", (12, false), false);
            if let Some(mut session) = unfit(session, "FI", dialect, &words, &what) {
                assert_eq!(session.all("HW9xyz HC"), "00, 00", "{what}");
                session.ends_well();
                assert_eq!(done(&program, &data, "HI HN HN HN HN HC"), "00, 00 001one, 00 002two, 00 009xyz, 10, 00", "{what}");
            } else {
                assert_eq!(done(&program, &data, "HI HN HN HN HC"), "00, 00 001one, 00 002two, 10, 00", "{what}");
            }
        },
    );
}

/// FBR-215 and FBR-218. Another run: what it has says nothing of the length, so it is opened as the SELECT alone would be, or kept out by the lock. An OPEN which failed for the
/// length gives back what it took of the lock (z/OS DFSMS Using Data Sets, SC23-6855-02, p. 199).
#[test]
fn another_run_beside_another_record_length_sc23_6855_02() {
    let place = Place::new("together-other-run");
    let ways = ways();
    let mut cases = Vec::new();
    for (d, s) in OTHERS {
        for o in ORGS {
            cases.extend(ways.iter().map(|w| (d, s, o, *w)));
        }
    }
    parallel::each(
        &cases,
        || (),
        |_, &(dialect, status, org, way)| {
            let what = format!("{dialect}, {org:?}, {way:?}");
            let program = Program::new("other-run", &of_lengths(org, [8, 12, 8], [false; 3]), dialect, way);
            let folder = place.data(&what.replace([',', ' ', ':'], "-"), None);
            assert_eq!(done(&program, &folder, "FO FW1one FW2two FC"), "00, 00, 00, 00", "{what}");
            let before = fs::read(folder.join("data")).unwrap();
            let mut first = Session::new(&program, &folder);
            assert_eq!(first.does("FI"), "00", "{what}");
            assert_eq!(done(&program, &folder, "GI"), "39", "{what}");
            if let Some(second) = Session::new(&program, &folder).is_kept_out("GU", status) {
                second.ends_well();
            }
            // The same run: 39 for G, and the lock is given back.
            if dialect != "GC" {
                assert_eq!(first.does("GU"), "39", "{what}");
                assert_eq!(done(&program, &folder, "FI FC"), "00, 00", "{what}");
                if let Some(second) = Session::new(&program, &folder).is_kept_out("FU", status) {
                    second.ends_well();
                }
            }
            assert_eq!(first.all("FR1 FC"), "00 001one, 00", "{what}");
            first.ends_well();
            assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{what}");
            // With a size of the file which fits the record of G, G gets 00 as it would alone (Known limits of the design).
            let folder = place.data(&format!("{}-fits", what.replace([',', ' ', ':'], "-")), None);
            let made = if org == Org::Indexed { "FO FW1one FW2two FW3thr FC" } else { "FO FW1one FC" };
            assert!(done(&program, &folder, made).split(", ").all(|line| line == "00"), "{what}");
            let before = fs::read(folder.join("data")).unwrap();
            let mut first = Session::new(&program, &folder);
            assert_eq!(first.does("FI"), "00", "{what}");
            assert_eq!(done(&program, &folder, "GI GC"), "00, 00", "{what}");
            if let Some(second) = Session::new(&program, &folder).is_kept_out("GU", status) {
                second.ends_well();
            }
            assert_eq!(first.all("FR1 FC"), "00 001one, 00", "{what}");
            first.ends_well();
            assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{what}");
        },
    );
}

/// FBR-216. A file which a program of Micro Focus left open in the run, opened by a longer record of another dialect: 39, or the message; the change of the program of Micro
/// Focus is in the file.
#[test]
fn another_record_length_beside_a_program_of_micro_focus_pg_p207() {
    let place = Place::new("together-mixed-lengths");
    for kit in kits(&place, &ALL, &[Org::Relative]) {
        let main = plain("T", Org::Relative, "", "", "P. ACCEPT W. CALL \"SUB1\". OPEN I-O F. DISPLAY S. ACCEPT W. STOP RUN.").replace(" 02 V PIC X(3).", " 02 V PIC X(7).");
        let sub = sub_of_micro_focus(Org::Relative, "P. OPEN I-O F. READ F. MOVE \"one\" TO V. REWRITE R. GOBACK.");
        for way in mixed_ways(kit.dialect) {
            let what = format!("{}: {way:?}", kit.name());
            let program = Mixed::new(kit.dialect, &main, &sub, way);
            let folder = kit.data(&place, &format!("{way:?}"));
            let session = program.session(&folder);
            let words = other_length(Org::Relative, "I-O", "F", "data", (10, false), "F", (6, false), false);
            if let Some(mut session) = unfit(session, "x", kit.dialect, &words, &what) {
                session.does("x");
                session.ends_well();
            }
            assert_eq!(done(kit.run(), &folder, "FI FR1 FC"), "00, 00 001one, 00", "{what}");
        }
    }
}

/// FBR-217. SORT and MERGE open the files of USING and GIVING: a longer record beside the file which the program has open is 39, or the message, and nothing is given out;
/// GIVING beside a file which is only read makes it anew (Enterprise COBOL 6.5 Programming Guide, p. 207).
#[test]
fn sort_and_merge_with_another_record_length_pg_p207() {
    let place = Place::new("together-sort");
    let cases = each_of(&ALL);
    parallel::each(
        &cases,
        || (),
        |_, &(dialect, org, way)| {
            let what = format!("{dialect}, {org:?}, {way:?}");
            // With FILE STATUS of GnuCOBOL only: in the others the end of the run tells the status.
            let text = |sorts: &str| {
                let mut text = of_lengths(org, [6, 10, 6], [false; 3])
                    .replace("DATA DIVISION.", "SELECT D ASSIGN TO \"work\".\nSELECT O ASSIGN TO \"other\" ORGANIZATION SEQUENTIAL.\nSELECT X ASSIGN TO \"more\" ORGANIZATION SEQUENTIAL.\nDATA DIVISION.")
                    .replace("WORKING-STORAGE", "SD D.\n01 DR.\n 02 DK PIC X(3).\n 02 DV PIC X(7).\nFD O.\n01 Q PIC X(10).\nFD X.\n01 Y PIC X(10).\nWORKING-STORAGE");
                if dialect != "GC" {
                    let line = text.lines().find(|l| l.starts_with("SELECT G ")).unwrap().to_string();
                    text = text.replace(&line, &line.replace(" FILE STATUS S.", "."));
                }
                let procedure = format!("IF A1 = \"S\" {sorts} DISPLAY \"goes on\".\nGO TO MAIN-P.\n");
                text.replace("GO TO MAIN-P.\n", &procedure)
            };
            let using = text("SORT D ON ASCENDING KEY DK USING G GIVING O");
            let merge = text("MERGE D ON ASCENDING KEY DK USING G X GIVING O");
            let giving = text("SORT D ON ASCENDING KEY DK USING O GIVING G");
            for (name, text) in [("using", using), ("merge", merge)] {
                let program = Program::new(name, &text, dialect, way);
                let folder = place.data(&format!("{}-{org:?}-{way:?}-{name}", dialect.replace(':', "-")), None);
                fs::write(folder.join("more"), "").unwrap();
                let mut session = Session::new(&program, &folder);
                assert_eq!(session.all("FO FW1one FW2two FC FU"), "00, 00, 00, 00, 00", "{what}");
                assert_eq!(session.does("S"), "", "{what}");
                let (code, errors) = session.ends();
                assert_eq!(code, Some(3), "{what}: {errors}");
                if dialect == "GC" {
                    let words = other_length(org, "INPUT", "G", "data", (10, false), "F", (6, false), false);
                    assert!(errors.contains(&words), "{what}: {errors}");
                } else {
                    assert!(errors.contains("opening G (data) failed with the status 39"), "{name}, {what}: {errors}");
                }
                assert!(!folder.join("other").exists() || fs::read(folder.join("other")).unwrap().is_empty(), "{what}");
                assert_eq!(done(&program, &folder, "FI FR1 FR2 FC"), "00, 00 001one, 00 002two, 00", "{what}");
            }
            let program = Program::new("giving", &giving, dialect, way);
            let folder = place.data(&format!("{}-{org:?}-{way:?}-giving", dialect.replace(':', "-")), None);
            fs::write(folder.join("other"), "005fivexyz001onexyzw").unwrap();
            let mut session = Session::new(&program, &folder);
            assert_eq!(session.all("FO FW1old FC FI"), "00, 00, 00, 00", "{what}");
            assert_eq!(session.does("S"), "goes on", "{what}");
            assert_eq!(session.does("FC"), "00", "{what}");
            session.ends_well();
            // G of this one has a FILE STATUS in each dialect.
            let reads = Program::new("reads", &of_lengths(org, [6, 10, 6], [false; 3]), dialect, way);
            let second = if org == Org::Indexed { "GR5" } else { "GR2" };
            assert_eq!(done(&reads, &folder, &format!("GI GR1 {second} GC")), "00, 00 001one, 00 005fiv, 00", "{what}");
        },
    );
}

/// The guide: the message, the program which copies the records into a new file with a longer record, and the advice of the message on the file (FBR-221).
#[test]
fn the_program_of_the_guide_for_other_record_lengths() {
    let parts = parts_of_the_guide(["Two SELECTs with other record lengths", "记录长度不同的两个 SELECT", "レコード長の違う 2 つの SELECT"]);
    let (source, message) = (block(&parts, "cobol"), block(&parts, "text"));
    let message = message.trim_end();
    let source = source.lines().map(str::trim_start).collect::<Vec<_>>().join("\n").replace("PROGRAM-ID. LENGTHEN.", "PROGRAM-ID. T.");
    let indexed = source
        .replace("ORGANIZATION IS RELATIVE ACCESS MODE IS SEQUENTIAL\nRELATIVE KEY IS RECORD-NUMBER", "ORGANIZATION IS INDEXED ACCESS MODE IS SEQUENTIAL\nRECORD KEY IS OLD-KEY")
        .replace("ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM\nRELATIVE KEY IS RECORD-NUMBER", "ORGANIZATION IS INDEXED ACCESS MODE IS RANDOM\nRECORD KEY IS NEW-KEY");
    assert_ne!(indexed, source);
    let place = Place::new("together-guide-lengths");
    let cases = each_of(&ALL);
    parallel::each(
        &cases,
        || (),
        |_, &(dialect, org, way)| {
            let what = format!("{dialect}, {org:?}, {way:?}");
            let folder = place.data(&what.replace([',', ' ', ':'], "-"), None);
            // [`steps`] with keys of 4 digits, as those of the program of the guide, and records of so many characters.
            let of = |f: usize, g: usize| {
                let mut text = steps(org).replace("01 N PIC 9(3).", "01 N PIC 9(4).").replace("\"data\"", "\"stock.dat\"");
                for (file, len) in [('F', f), ('G', g), ('H', f)] {
                    text = text.replace(&format!(" 02 K{file} PIC X(3).\n 02 V{file} PIC X(3).\n"), &format!(" 02 K{file} PIC X(4).\n 02 V{file} PIC X({}).\n", len - 4));
                }
                text
            };
            let old = Program::new("old", &of(8, 8), dialect, way);
            assert_eq!(done(&old, &folder, "FO FW1one FW3thr FC FU GU FX1new GX3new FC GC"), "00, 00, 00, 00, 00, 00, 00, 00, 00, 00", "{what}");
            // GnuCOBOL has an indexed file for each SELECT, and the CLOSE which comes last wins.
            let first = if dialect == "GC" && org == Org::Indexed { "0001on" } else { "0001ne" };
            assert_eq!(done(&old, &folder, "FI FR1 FR3 FC"), format!("00, 00 {first}, 00 0003ne, 00"), "{what}");
            if dialect == "GC" && org == Org::Relative {
                let both = Program::new("both", &of(8, 12), dialect, way);
                let mut session = Session::new(&both, &folder);
                assert_eq!(session.does("FU"), "00", "{what}");
                assert_eq!(session.does("GU"), "", "{what}");
                let (code, errors) = session.ends();
                assert_eq!(code, Some(3), "{what}: {errors}");
                assert!(errors.contains(message), "{what}: {errors}");
            }
            let text = if org == Org::Relative { &source } else { &indexed };
            let copy = Program::new("copy", text, dialect, way);
            assert_eq!(copy.shown(&folder), "END 10\n", "{what}");
            fs::rename(folder.join("stock.new"), folder.join("stock.dat")).unwrap();
            let new = Program::new("new", &of(12, 12), dialect, way);
            // GnuCOBOL has an indexed file for each SELECT, and the CLOSE which comes last wins.
            let first = if dialect == "GC" && org == Org::Indexed { "0001on" } else { "0001tw" };
            let shown = format!("00, 00, 00, 00, 00, 00, 00, 00 {first}, 23, 00 0003tw, 00");
            assert_eq!(done(&new, &folder, "FU GU FX1two GX3two FC GC FI FR1 FR2 FR3 FC"), shown, "{what}");
        },
    );
}
