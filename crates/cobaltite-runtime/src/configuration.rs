//! The run-time configuration file of Micro Focus: run-time tuners and, on UNIX, environment variables (ランタイム
//! 構成チューナー - 概要, HRRTRHRTCF01 of Enterprise Developer 11.0). It is read when the run starts, for programs
//! whose rules have `run.configuration = "micro-focus"`.
//!
//! The file is the one which COBCONFIG names; without COBCONFIG, `$COBDIR/etc/cobconfig` on UNIX (14.2 of cyconf,
//! Server Express 4.0 SP2) and `$COBDIR\cobopt.cfg` on Windows (3.5.3 of fhname, Net Express 3.1), as the pages of
//! 11.0 name no other. One which is not there is no error (HRRTRHRTCF01; 14.2 of cyconf). COBOL 3.2 has
//! `$COBDIR/cobconfig` instead (see [`Edition`]), and its own 14 tunables (see [`COBOL_32`]); 2.1 to 5.0 name it by
//! COBCONFIG_ on Windows.
//!
//! Of the 53 tuners of 11.0 (ランタイム チューナーのリスト, HRRTRHRTCF02), those which tell what the run gives are
//! done: `cobconfig_error_report`, `environment_mapper`, the date and the time (`current_year` to `current_second`,
//! `datewarp_dynamic`, `timewarp_dynamic`), `device_name_detection`, `filename_quote_char`, `filename_escape_char`,
//! `command_line_accept` (see [`FirstInput`]) and `mainframe_floating_point`, with the environment variable
//! MAINFRAME_FLOATING_POINT which wins over it (see [`floating_point`]). Of the other 38, 27 change only the speed,
//! the memory, traces, dumps, a debugger or what is outside the program, and take any value which their pages allow;
//! `core_on_error` takes those which do not end the process with the files open; 10 are taken only with their
//! defaults, as their pages leave open what another value gives, or it is not done (see [`OTHERS`]).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::functions::Now;

/// What the configuration file sets, and what is taken without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// `environment_mapper` (HRRTRHRTCF06).
    pub mapper: bool,
    /// `filename_quote_char` (HRRTRHRTCF11).
    pub quote: char,
    /// `filename_escape_char` (HRRTRHRTCF12); none for the default, NUL.
    pub escape: Option<char>,
    pub warp: Warp,
    /// What `setenv` sets, in order: these win over the environment (HRRTRHRTCF01; 14.2 of cyconf).
    pub environment: Vec<(String, String)>,
    /// The names of `environment` which the environment of the run had already, with another value: `setenv` values
    /// "override values already set in the environment" (ch 26, p. 19 of the System Reference Vol 2 of COBOL 3.2,
    /// B2433-90046), while the file-name mapping of 3.2 looks at dd_ environment variables before those of cobconfig
    /// (ch 11, p. 51 of Vol 1, B2433-90044), so the mapping of 3.2 refuses such a name (`cobol32_path` of
    /// [`crate::files`]).
    pub overridden: Vec<String>,
    /// `device_name_detection` (HRRTRHRTCF1S): names of devices are devices, see [`crate::files::micro_focus_device`].
    pub device_names: bool,
    /// `mainframe_floating_point` (HRRTRHRTCF1I), which MAINFRAME_FLOATING_POINT overrides: see [`floating_point`].
    /// `command_line_accept` (HRRTRHRTCF0R): see [`FirstInput`].
    pub command_line_accept: bool,
    pub mainframe_floats: bool,
    /// `isam_open_key_check` of COBOL 3.2 (ch 26, p. 19 of the System Reference Vol 2, B2433-90046): whether OPEN of an
    /// indexed file by a program of 3.2, or of level 10 alone, checks its keys, see
    /// [`crate::connection::KeyedShape::unchecked`]. FALSE, the default; only the tunables of 3.2 set it.
    pub isam_open_key_check: bool,
    /// The run-time system by whose rules the run read its configuration when it started ([`load`]): that of the first
    /// program of the run. None before. A program of COBOL 3.2 in a run which later levels read it for does not know
    /// its `isam_open_key_check` (see [`crate::connection::KeyedShape::unchecked`]).
    pub read_by: Option<Edition>,
}

impl Default for Configuration {
    fn default() -> Configuration {
        Configuration { mapper: false, quote: '"', escape: None, warp: Warp::default(), environment: Vec::new(), overridden: Vec::new(), device_names: true, mainframe_floats: false, command_line_accept: false, isam_open_key_check: false, read_by: None }
    }
}

/// The date and the time which ACCEPT FROM DATE, DAY, DAY-OF-WEEK and TIME, CURRENT-DATE, FORMATTED-CURRENT-DATE
/// and SECONDS-PAST-MIDNIGHT get (`current_day`, HRRTRHRTCF0T, and the others): what is set takes the place of what
/// the clock has, and the rest is the clock's. With `datewarp_dynamic` (HRRTRHRTCF1D) or `timewarp_dynamic`
/// (HRRTRHRTCF1N) what is set is where a clock starts when the run does, which then goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Warp {
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub day: Option<u32>,
    pub hour: Option<u32>,
    pub minute: Option<u32>,
    pub second: Option<u32>,
    pub dates_go_on: bool,
    pub times_go_on: bool,
    /// How far the clock which goes on is from that of the computer, once the run has started.
    pub ahead: Option<i64>,
}

impl Warp {
    fn sets_date(&self) -> bool {
        self.year.is_some() || self.month.is_some() || self.day.is_some()
    }

    fn sets_time(&self) -> bool {
        self.hour.is_some() || self.minute.is_some() || self.second.is_some()
    }

    fn goes_on(&self) -> bool {
        self.dates_go_on && self.sets_date() || self.times_go_on && self.sets_time()
    }

    /// The moment, with what is set in place of what the computer has, if that is a date.
    fn set_in(&self, now: Now) -> Option<chrono::NaiveDateTime> {
        let date = chrono::NaiveDate::from_ymd_opt(self.year.unwrap_or(now.year), self.month.unwrap_or(now.month), self.day.unwrap_or(now.day))?;
        let time = chrono::NaiveTime::from_hms_opt(self.hour.unwrap_or(now.hour), self.minute.unwrap_or(now.minute), self.second.unwrap_or(now.second))?;
        Some(date.and_time(time))
    }

    /// Where the clock which goes on starts, from the computer's when the run starts. What is set and does not go on
    /// has to be a date whatever the computer's date is, as no page tells what the program gets otherwise, such as
    /// with `current_day` 31 alone in April.
    fn started(mut self, now: Now) -> Result<Warp, String> {
        let not_supported = |why: &str| Err(format!("not supported: the run-time tuners {why}"));
        if !self.goes_on() {
            // Every day of a leap year, of one which is not and of a century which is not.
            let days = [2000, 2001, 1900].into_iter().flat_map(|year| (1..=366).filter_map(move |d| chrono::NaiveDate::from_yo_opt(year, d)));
            for day in days {
                use chrono::Datelike;
                let clock = Now { year: day.year(), month: day.month(), day: day.day(), ..now };
                if self.set_in(clock).is_none() {
                    return not_supported(&format!(
                        "current_year, current_month and current_day give no date when the computer's is {day}, and no page \
                         tells what the program gets then (HRRTRHRTCF0T, HRRTRHRTCF0U, HRRTRHRTCF0V)"
                    ));
                }
            }
            return Ok(self);
        }
        if self.sets_date() && self.sets_time() && self.dates_go_on != self.times_go_on {
            return not_supported(
                "set the date and the time, and only one of them goes on (datewarp_dynamic, HRRTRHRTCF1D; timewarp_dynamic, \
                 HRRTRHRTCF1N): no page tells how a date which goes on and a time which does not, or the other way, go \
                 together",
            );
        }
        let Some(start) = self.set_in(now) else {
            return not_supported("current_year, current_month and current_day give no date (HRRTRHRTCF0T)");
        };
        self.ahead = Some((start - naive(now)).num_seconds());
        Ok(self)
    }

    /// The date and the time which the program gets, when the computer's are `now`.
    pub fn apply(&self, now: Now) -> Now {
        let moment = match self.ahead {
            Some(seconds) => naive(now) + chrono::Duration::seconds(seconds),
            // Checked when the run started.
            None => match self.set_in(now) {
                Some(moment) if self.sets_date() || self.sets_time() => moment,
                _ => return now,
            },
        };
        use chrono::{Datelike, Timelike};
        Now {
            year: moment.year(),
            month: moment.month(),
            day: moment.day(),
            hour: moment.hour(),
            minute: moment.minute(),
            second: moment.second(),
            ..now
        }
    }
}

fn naive(now: Now) -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(now.year, now.month, now.day)
        .and_then(|d| d.and_hms_opt(now.hour, now.minute, now.second))
        .unwrap_or_default()
}

/// The default of a tuner which is taken only with it (the pages of HRRTRHRTCF02).
#[derive(Clone, Copy)]
enum Default_ {
    Boolean(bool),
    /// By platform: Windows, then UNIX.
    BooleanOn(bool, bool),
    /// Its default is not a value which can be written, such as the width of the console.
    None,
}

/// The kind of value of a tuner (the syntax on its page).
#[derive(Clone, Copy)]
enum Value {
    Boolean,
    /// From, to.
    Number(i64, i64),
    /// One of these numbers.
    Choice(&'static [i64]),
    /// A path or a command in double quotes.
    Text,
    /// The flags of `memory_strategy` (HRRTRHRTCF0O).
    MemoryStrategy,
}

/// What is done with a tuner of 11.0 which is not in [`DONE`].
#[derive(Clone, Copy)]
enum Taken {
    /// Any value which its page allows: by its page it changes only the speed, the memory, what is traced, logged or
    /// dumped, a debugger, or what is outside the program (the operating system, Java, a GUI window of runw, AMODE
    /// programs, which the directive AMODE makes and which are refused), not what the run gives.
    Any(Value),
    /// The values which change nothing that the run gives; the others are refused, with why.
    Some(Value, &'static [i64], &'static str),
    /// Only its default: another value changes what the run gives in a way which its page leaves open, or which is
    /// not done; why.
    Default(Default_, &'static str),
    /// Only its default: another value changes what the run gives in a way which its page leaves open, which is the
    /// point URR044 of behaviour no manual settles (docs/unspecified-behaviour.md); why. Only COBOL 3.2 has such.
    Unsettled(Default_, &'static str),
}

/// Each tuner of 11.0 which is not done, its page, and what is done with it. Decided on 2026-12-19 by its page in
/// Enterprise Developer 11.0.
const OTHERS: &[(&str, &str, Taken)] = &[
    ("acu_library", "GUID-DD639017", Taken::Default(Default_::Boolean(false), "TRUE loads aculibs, the ACUCOBOL-GT compatible library routines, C$RERR and the external items F-ERRNO, F-INT-ERRNO, F-INT2-ERRNO, F-ERRMSG, RETURN-CODE and A4GL-WHERE-CONSTRAINT with the extended error information of file operations, which are not done here")),
    ("ansi_input_mode", "HRRTRHRTCF03", Taken::Default(Default_::Boolean(false), "TRUE reads keystrokes in the ANSI character set of Windows instead of the OEM one, and reading keystrokes in either character set of Windows is not done here")),
    ("arguments_are_initial", "HRRTRHRTCF0P", Taken::Default(Default_::Boolean(false), "TRUE makes the arguments those which the operating system passes to the run unit, with a trigger (run, cobrun) as argument 0 and the main program as argument 1, and the page does not tell of a run which is neither by a trigger nor by an executable, as a run here is")),
    ("command_line_linkage", "HRRTRHRTCF05", Taken::Default(Default_::BooleanOn(false, true), "it works only in a linked executable, and the page does not tell what a run which is not one gets; the directive COMMAND-LINE-LINKAGE is done")),
    ("core_filename", "HRRTRHRTCF1U", Taken::Any(Value::Text)),
    // 1 and 2 (and 129, 130) end the process at once, without the run-time system closing the files: "データ ファイ
    // ルが破損されることがあります", which tells nothing of what is in them then. 3 and 131 go on.
    ("core_on_error", "HRRTRHRTCF0M", Taken::Some(Value::Choice(&[0, 1, 2, 3, 129, 130, 131]), &[0, 3, 131], "a core file at 1, 2, 129 or 130 ends the process without the files being closed, which the page says can damage them, without telling how")),
    ("dbcs_text_enable_clip", "GUID-348A29A9", Taken::Any(Value::Boolean)),
    ("debug_on_error", "HRRTRHRTCF0W", Taken::Any(Value::Number(0, 1))),
    ("debugger_command", "HRRTRHRTCF0X", Taken::Any(Value::Text)),
    // "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません".
    ("default_cancel_mode", "HRRTRHRTCF0Y", Taken::Any(Value::Number(0, 2))),
    ("dynamic_dictionary_limit", "HRRTRHRTCF10", Taken::Any(Value::Number(0, i64::MAX))),
    ("entry_point_mapper", "HRRTRHRTCF1E", Taken::Default(Default_::Boolean(false), "its page does not tell where the names which it maps come from")),
    // These two count only with the entry point mapper.
    ("entry_point_mapper_alias_exists_error", "HRRTRHRTCF1P", Taken::Any(Value::Boolean)),
    ("entry_point_mapper_search_order", "HRRTRHRTCF1F", Taken::Any(Value::Number(0, 1))),
    ("error_on_duplicate_entry_point", "HRRTRHRTCF1T", Taken::Default(Default_::Boolean(false), "RTS 119 comes when a program is loaded, and the page does not tell when that is in a run")),
    ("intra_process_record_locking", "HRRTRHRTCF0S", Taken::Default(Default_::Boolean(true), "the operating system then decides how a file which is open more than once in the process is shared and locked, which the page does not tell")),
    ("keisen_white", "GUID-16C13212", Taken::Any(Value::Boolean)),
    // How the locks are put in the files, for other processes; only with FILEMAXSIZE=4.
    ("lock_mode", "HRRTRHRTCF0C", Taken::Any(Value::Number(0, 3))),
    ("memory_free_check_size", "HRRTRHRTCF0N", Taken::Any(Value::Number(0, i64::MAX))),
    ("memory_strategy", "HRRTRHRTCF0O", Taken::Any(Value::MemoryStrategy)),
    ("mfpm_access_cancelled_data", "HRRTRHRTCF1J", Taken::Any(Value::Boolean)),
    ("mfpm_external_data31", "HRRTRHRTCF1K", Taken::Any(Value::Boolean)),
    // mfpm_logging(option) = TRUE or FALSE.
    ("mfpm_logging", "HRRTRHRTCF1L", Taken::Any(Value::Boolean)),
    ("no_mfredir", "HRRTRHRTCF1Q", Taken::Any(Value::Boolean)),
    ("os_error_log", "HRRTRHRTCF1R", Taken::Any(Value::Boolean)),
    // Through the spooler of Windows or to the port: where the lines go, not what they are.
    ("printer_redirection", "HRRTRHRTCF0E", Taken::Any(Value::Boolean)),
    ("profile_behavior", "HRRTRHRTCF16", Taken::Any(Value::Number(0, 3))),
    ("putenv_interface", "GUID-9725BA66", Taken::Any(Value::Boolean)),
    ("reduce_java_signals", "GUID-CB638058", Taken::Any(Value::Boolean)),
    ("remote_64bit_access", "GUID-ECF9AC56", Taken::Any(Value::Boolean)),
    ("screen_cols", "HRRTRHRTCF0F", Taken::Default(Default_::None, "the screen here is the terminal's, whose size the run does not set, or that of the description of the input, which is neither the console nor the Application Output window of the page, and the page does not tell what 0 is or what happens when the console cannot have that size")),
    ("screen_lines", "HRRTRHRTCF0G", Taken::Default(Default_::None, "the screen here is the terminal's, whose size the run does not set, or that of the description of the input, which is neither the console nor the Application Output window of the page, and the page does not tell what 0 is or what happens when the console cannot have that size")),
    ("shared_memory_segment_size", "HRRTRHRTCF18", Taken::Any(Value::Number(8192, i64::MAX))),
    // signal_regime(sig) = 0, 1 or 2, or signal_regime=1 for all.
    ("signal_regime", "HRRTRHRTCF0J", Taken::Any(Value::Number(0, 2))),
    ("stackdump_filename", "GUID-416FFB20", Taken::Any(Value::Text)),
    ("stackdump_on_error", "GUID-01F265AD", Taken::Any(Value::Number(0, 1))),
    ("strict_file_locking", "GUID-0DC41FD2", Taken::Default(Default_::Boolean(true), "the earlier locking and sharing which FALSE gives back are not told of")),
    // "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません".
    ("subsystem_cancel_mode", "GUID-F8CFC95F", Taken::Any(Value::Number(0, 2))),
];

/// The page of the run-time tunables of COBOL 3.2: "Run-time Tunables" in ch 26, Run-time Configuration, p. 19 of the
/// Micro Focus COBOL System Reference Vol 2 (HP B2433-90046, Issue 2 April 1994).
pub const PAGE_32: &str = "ch 26, p. 19 of the System Reference Vol 2 of COBOL 3.2, B2433-90046: BB243390046.15153/19";

/// The 14 run-time tunables of COBOL 3.2, all on [`PAGE_32`], each with what is done with it: none for those which are
/// done as the tuners of 11.0 of the same name, whose pages tell the same (`cobconfig_error_report`,
/// `command_line_accept`), or of 3.2 alone (`isam_open_key_check`, which [`Configuration`] keeps). A name which is not here is no tunable of 3.2 (URR043, see [`parse`]). Decided on
/// 2026-12-25 by that page; `isam_block_size` also by p. 54 of the same book.
const COBOL_32: &[(&str, Option<Taken>)] = &[
    ("cobconfig_error_report", None),
    ("command_line_accept", None),
    // "If TRUE, enables you to call a program and pass the command line to the main program as a paramter to be
    // accessed via the Linkage Section"; default TRUE.
    ("command_line_linkage", Some(Taken::Unsettled(Default_::Boolean(true), "the page tells only what TRUE does, which passes the command line to the Linkage Section of the main program, not what that program gets with FALSE"))),
    ("dynamic_dictionary_limit", Some(Taken::Any(Value::Number(0, i64::MAX)))),
    // "As far as your program is concerned, the behavior of logical and real CANCELs is identical."
    ("dynamic_memory_limit", Some(Taken::Any(Value::Number(0, i64::MAX)))),
    // The size of the nodes of indexed files which are created: what is on the disk, where the indexed files here have a
    // format of their own (`crate::handler`), not the records. p. 19 allows 512, 1024, 2048 and 4096; p. 54
    // (BB243390046.15153/54) names only 512, 1024 and 4096 for the node size. Any of them changes nothing here.
    ("isam_block_size", Some(Taken::Any(Value::Choice(&[512, 1024, 2048, 4096])))),
    // TRUE checks the keys of the program against those of the file when it is opened, and a conflict of these fixed
    // file attributes makes the OPEN unsuccessful with 39 (rule 6 of OPEN, p. 58, status 39, p. 80, and Fixed File
    // Attributes, p. 85, of the Language Reference, BB243390047.15064; "ISAM Key Check" in the release notes of 3.2),
    // which is what an OPEN of later levels does (`crate::keyed`). FALSE, the default, does not verify the keys at OPEN,
    // and no page of 3.2 tells what OPEN and other I/O then do with a file whose keys do not match: such an OPEN is
    // refused (`crate::connection::KeyedShape::unchecked`), as with NOKEYCHECK (HRCDRHCDIR3Z).
    ("isam_open_key_check", None),
    // 0 as V1.3.0 and before, 1 as DOS and OS/2, 2 "interlanguage locking": how the locks are put in the files, for
    // other processes.
    ("lock_mode", Some(Taken::Any(Value::Number(0, 2)))),
    // FALSE: p. 59 of Vol 1 (BB243390044.15145/59) tells only "a file status error" for an OPEN with FILE STATUS of
    // a name too long, and the fatal error 188 without, not which status.
    ("long_filenames", Some(Taken::Unsettled(Default_::Boolean(true), "names of more than 14 characters are then not allowed, and p. 59 of Vol 1 (BB243390044.15145/59) tells for a name too long only a file status error with FILE STATUS, and the fatal error 188 without, not which status"))),
    ("noretry_on_decl", Some(Taken::Default(Default_::Boolean(false), "TRUE stops the retrying of locked records for files with declaratives in programs compiled with RETRYLOCK, and retrying locked records is not done here"))),
    // Each of the three orders first looks for a program which is linked with the run-time system, which the programs
    // of a run here are, and they differ only in the folders searched then, of which the run here searches none.
    ("program_search_order", Some(Taken::Any(Value::Choice(&[1, 2, 3])))),
    // TRUE applies to OPENs of the same run unit the checks which OPENs of other run units get ("Detection of multiple
    // OPENs" in the release notes of 3.2; p. 35 of the User Guide, BB243390049.15066; p. 30 of Vol 1): an exclusive OPEN
    // of a file which is open, or any OPEN of one which is open exclusively, gets "file locked", 9/065 (p. 36 of the User
    // Guide). Settled, but these checks inside a run unit of 3.2 are not done here.
    ("same_proc_excl_detection", Some(Taken::Default(Default_::Boolean(false), "TRUE gives an exclusive OPEN of a file which the run unit has open, or an OPEN of one which it has open exclusively, the status 9/065 (file locked) which such OPENs of other run units get (Detection of multiple OPENs, release notes of 3.2; pp. 35 and 36 of the User Guide; p. 30 of Vol 1), and these checks inside the run unit are not done here"))),
    ("shared_memory_segment_size", Some(Taken::Any(Value::Number(8192, i64::MAX)))),
    ("skip_on_lock", Some(Taken::Default(Default_::Boolean(false), "TRUE changes what READ NEXT and READ PREVIOUS read after a READ WITH LOCK of a locked record in a program compiled with NODETECTLOCK, which is not done here"))),
];

/// The tuners of `edition`, COBOL 3.2 or another but level 10, which [`parse`] reads by both: the page of `name` and
/// what is done with it, none if it is done; none at all if it is no tuner there.
fn tuner_of(edition: Edition, name: &str) -> Option<(&'static str, Option<Taken>)> {
    match edition {
        Edition::Cobol32 => COBOL_32.iter().find(|(n, _)| *n == name).map(|(_, taken)| (PAGE_32, *taken)),
        _ => DONE
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, page)| (*page, None))
            .or_else(|| OTHERS.iter().find(|(n, _, _)| *n == name).map(|(_, page, taken)| (*page, Some(*taken)))),
    }
}

/// The names of the tuners of `edition`, as [`tuner_of`] has them.
fn tuner_names(edition: Edition) -> Vec<&'static str> {
    match edition {
        Edition::Cobol32 => COBOL_32.iter().map(|(n, _)| *n).collect(),
        _ => DONE.iter().map(|(n, _)| *n).chain(OTHERS.iter().map(|(n, _, _)| *n)).collect(),
    }
}

/// The refusal of a line at a point of behaviour no manual settles: the text of the place, `place`, with what the
/// registry adds. No point of the configuration file (URR043 to URR053) records a value which a level could take
/// (`unspecified/run.toml`), so each is refused at every level; a value recorded later is refused here too, with its
/// code, until the configuration takes it.
fn unsettled(decision: cobaltite_rules::unspecified::Decision<'_>, place: String) -> String {
    use cobaltite_rules::unspecified::Decision;
    match decision {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { value, notice } => format!("{place} ({}: {} takes {value}, which the run-time configuration of Cobaltite does not execute)", notice.code, notice.level),
    }
}

/// Whether `n` is a combination of the flags of `memory_strategy` which its page allows: byte check, free memory
/// check, reuse and validation freely, compatibility only with validation (HRRTRHRTCF0O).
fn memory_strategy(n: i64) -> Option<bool> {
    const VALIDATION: i64 = 0x8 | 0x10 | 0x2000_0000 | 0x8000_0000;
    const OTHERS: i64 = 0x1 | 0x2 | 0x4;
    const COMPATIBILITY: i64 = 0x4000_0000;
    if n < 0 || n & !(VALIDATION | OTHERS | COMPATIBILITY) != 0 {
        return None;
    }
    Some(n & COMPATIBILITY == 0 || n & OTHERS == 0)
}

/// The tuners which are done, each with its page.
const DONE: &[(&str, &str)] = &[
    ("cobconfig_error_report", "HRRTRHRTCF04"),
    ("command_line_accept", "HRRTRHRTCF0R"),
    ("current_day", "HRRTRHRTCF0T"),
    ("current_hour", "HRRTRHRTCF1A"),
    ("current_minute", "HRRTRHRTCF1B"),
    ("current_month", "HRRTRHRTCF0U"),
    ("current_second", "HRRTRHRTCF1C"),
    ("current_year", "HRRTRHRTCF0V"),
    ("datewarp_dynamic", "HRRTRHRTCF1D"),
    ("device_name_detection", "HRRTRHRTCF1S"),
    ("environment_mapper", "HRRTRHRTCF06"),
    ("filename_escape_char", "HRRTRHRTCF12"),
    ("filename_quote_char", "HRRTRHRTCF11"),
    ("mainframe_floating_point", "HRRTRHRTCF1I"),
    ("timewarp_dynamic", "HRRTRHRTCF1N"),
];

/// A number: with a 0 before it octal, with 0x hexadecimal (14.3 of cyconf).
fn number(value: &str) -> Option<i64> {
    match value {
        _ if value.starts_with("0x") || value.starts_with("0X") => i64::from_str_radix(&value[2..], 16).ok(),
        _ if value.len() > 1 && value.starts_with('0') => i64::from_str_radix(&value[1..], 8).ok(),
        _ => value.parse().ok(),
    }
}

fn boolean(value: &str) -> Option<bool> {
    match value {
        "TRUE" => Some(true),
        "FALSE" => Some(false),
        _ => None,
    }
}

/// A character in double or single quotes (HRRTRHRTCF11, HRRTRHRTCF12); `\0` is NUL, the default of the second.
fn character(value: &str) -> Option<char> {
    let inner = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))?;
    match inner {
        "\\0" => Some('\0'),
        _ => {
            let mut chars = inner.chars();
            chars.next().filter(|_| chars.next().is_none())
        }
    }
}

/// Which run-time system of Micro Focus reads the file, by the version of the syntax (`MF:<version>`): where the file
/// is without COBCONFIG is not the same in all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Edition {
    /// Object COBOL 4.1 and after: `$COBDIR/etc/cobconfig` on UNIX (14.2 of cyconf, Server Express 4.0 SP2) and
    /// `$COBDIR\cobopt.cfg` on Windows (3.5.3 of fhname, Net Express 3.1).
    #[default]
    Later,
    /// Enterprise Developer and Visual COBOL 2.1 to 5.0, levels 16 to 20: as [`Edition::Later`], but on Windows the file
    /// is named by COBCONFIG_ ("COBCONFIG_ (Windows) または COBCONFIG (UNIX)", HRRTRHRTCF01 of Visual COBOL 2.3 Update 2
    /// and Enterprise Developer 5.0; HRENRHENVV01 of 2.1 to 5.0), by COBCONFIG from 6.0 on (HRRTRHRTCF01 of 6.0 to
    /// 10.0). COBCONFIG set there as well is refused: no page tells which wins, while "COBCONFIG または COBCONFIG_ のど
    /// ちらかの環境変数が設定されている" can give a run-time error (HODD00COMP of Visual COBOL 2.3 Update 2).
    Underscored,
    /// COBOL 3.2: the file is "pointed to by the COBCONFIG environment variable, or called $COBDIR/cobconfig if
    /// COBCONFIG is undefined" (ch 26, p. 19 of the System Reference Vol 2, B2433-90046, Issue 2 April 1994). That
    /// book is of UNIX: of DOS, Windows and OS/2 no page is here.
    Cobol32,
    /// Level 10 without its product: COBOL 3.2 or Object COBOL 4.1, refused where the two read different files.
    Level10,
}

impl Edition {
    /// That of `MF:<version>`, as [`crate::files::MappingVersion::of`] tells it.
    pub fn of(version: Option<&str>) -> Edition {
        match crate::files::MappingVersion::of(version) {
            crate::files::MappingVersion::Cobol32 => Edition::Cobol32,
            crate::files::MappingVersion::Level10 => Edition::Level10,
            _ if version.and_then(cobaltite_rules::micro_focus_level).is_some_and(|l| (16..=20).contains(&l)) => Edition::Underscored,
            _ => Edition::Later,
        }
    }
}

/// The value of the variable which names the file for `edition` on the platform (see [`Edition::Underscored`]), or why
/// it is refused.
fn named_file(windows: Option<bool>, edition: Edition, found: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Result<Option<std::ffi::OsString>, String> {
    if edition != Edition::Underscored || windows == Some(false) {
        return Ok(found("COBCONFIG"));
    }
    let (underscored, plain) = (found("COBCONFIG_"), found("COBCONFIG"));
    match windows {
        Some(_) if plain.is_some() => Err(format!(
            "not supported: COBCONFIG is set, but on Windows Enterprise Developer and Visual COBOL 2.1 to 5.0 name the run-time \
             configuration file by COBCONFIG_ (\"COBCONFIG_ (Windows) または COBCONFIG (UNIX)\", HRRTRHRTCF01 of Visual COBOL 2.3 \
             Update 2), and no page tells what COBCONFIG does there, which can give a run-time error (HODD00COMP){}",
            if underscored.is_some() { ", while COBCONFIG_ is set too" } else { "" }
        )),
        Some(_) => Ok(underscored),
        None if underscored.is_some() || plain.is_some() => Err(format!(
            "not supported: {} is set, and Enterprise Developer and Visual COBOL 2.1 to 5.0 name the run-time configuration \
             file by COBCONFIG_ on Windows and by COBCONFIG on UNIX (HRRTRHRTCF01 of Visual COBOL 2.3 Update 2), and the \
             platform is not known: {}",
            if underscored.is_some() { "COBCONFIG_" } else { "COBCONFIG" },
            cobaltite_rules::Platform::HOW_TO_SET
        )),
        None => Ok(None),
    }
}

/// The file, and its text: `None` if there is none.
pub fn file(
    windows: Option<bool>,
    edition: Edition,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<Option<(PathBuf, String)>, String> {
    let named = named_file(windows, edition, found)?;
    let is_named = named.is_some();
    let path = match named {
        Some(path) => PathBuf::from(path),
        None => {
            let Some(folder) = found("COBDIR").map(|f| f.to_string_lossy().into_owned()) else { return Ok(None) };
            // Of several paths no page tells whether the file is looked for in each of them: refused where one has it.
            let folders = crate::handler::folders_of_cobdir(&folder, windows);
            if folders.len() > 1 {
                let names: &[&str] = match (edition, windows) {
                    (Edition::Later | Edition::Underscored, Some(true)) => &["\\cobopt.cfg"],
                    (Edition::Later | Edition::Underscored, Some(false)) => &["/etc/cobconfig"],
                    (Edition::Later | Edition::Underscored, None) => &["\\cobopt.cfg", "/etc/cobconfig"],
                    (Edition::Cobol32, Some(false)) => &["/cobconfig"],
                    (Edition::Cobol32, _) | (Edition::Level10, Some(true)) => &["\\cobopt.cfg", "/cobconfig"],
                    (Edition::Level10, Some(false)) => &["/etc/cobconfig", "/cobconfig"],
                    (Edition::Level10, None) => &["\\cobopt.cfg", "/etc/cobconfig", "/cobconfig"],
                };
                let mut files = folders.iter().flat_map(|f| names.iter().map(move |n| format!("{f}{n}")));
                return match files.find(|f| !read(Path::new(f)).is_err_and(|e| crate::handler::is_not_in_cobdir(&e))) {
                    None => Ok(None),
                    Some(file) => Err(format!(
                        "not supported: COBDIR has several paths, {folder}, and there is {file}, but no page tells whether the \
                         run-time configuration file is looked for in each of them (14.2 of cyconf, Server Express 4.0 SP2; \
                         3.5.3 of fhname, Net Express 3.1; p. 19 of B2433-90046): name it in {}",
                        match (edition, windows) {
                            (Edition::Underscored, Some(true)) => "COBCONFIG_",
                            (Edition::Underscored, None) => "COBCONFIG_ on Windows, COBCONFIG on UNIX",
                            _ => "COBCONFIG",
                        }
                    )),
                };
            }
            let folder = &folders[0];
            let (windows_file, unix_file) = (PathBuf::from(format!("{folder}\\cobopt.cfg")), PathBuf::from(format!("{folder}/etc/cobconfig")));
            let file_32 = PathBuf::from(format!("{folder}/cobconfig"));
            let missing = |f: &Path| read(f).is_err_and(|e| crate::handler::is_not_in_cobdir(&e));
            let there = |files: &[&PathBuf]| files.iter().find(|f| read(f).is_ok()).map(|f| f.display().to_string());
            match (edition, windows) {
                (Edition::Later | Edition::Underscored, Some(true)) => windows_file,
                (Edition::Later | Edition::Underscored, Some(false)) => unix_file,
                (Edition::Cobol32, Some(false)) => file_32,
                // Level 10 on UNIX: $COBDIR/cobconfig in 3.2, $COBDIR/etc/cobconfig in Object COBOL 4.1.
                (Edition::Level10, Some(false)) => match (missing(&file_32), missing(&unix_file)) {
                    (true, true) => return Ok(None),
                    _ if read(&file_32).ok() == read(&unix_file).ok() => unix_file,
                    _ => {
                        return Err(format!(
                            "not supported: COBCONFIG is not set, and the run-time configuration file is then \
                             $COBDIR/cobconfig in COBOL 3.2 (p. 19 of B2433-90046) and $COBDIR/etc/cobconfig in Object \
                             COBOL 4.1 and after (14.2 of cyconf): {} and {} are not the same, and level 10 does not tell \
                             which of them runs (name the product, as MF:COBOL-3.2 or MF:OC-4.1)",
                            file_32.display(),
                            unix_file.display()
                        ))
                    }
                },
                // COBOL 3.2 on DOS, Windows or OS/2, of which no page is here; level 10 there may be it.
                (Edition::Cobol32 | Edition::Level10, Some(true)) => match there(&[&windows_file, &file_32]) {
                    None => return Ok(None),
                    Some(f) => {
                        return Err(format!(
                            "not supported: COBCONFIG is not set, and there is {f}, but the System Reference of COBOL 3.2 \
                             here (p. 19 of B2433-90046) is that of UNIX, and no page tells which run-time configuration \
                             file 3.2 reads on DOS, Windows or OS/2{}",
                            match edition {
                                Edition::Level10 => " (level 10 is 3.2 or Object COBOL 4.1: name the product, as MF:OC-4.1)",
                                _ => "",
                            }
                        ))
                    }
                },
                // Only where there is one does the platform matter.
                (_, None) => {
                    let files = match edition {
                        Edition::Later | Edition::Underscored => vec![&windows_file, &unix_file],
                        Edition::Cobol32 => vec![&windows_file, &file_32],
                        Edition::Level10 => vec![&windows_file, &unix_file, &file_32],
                    };
                    match there(&files) {
                        None => return Ok(None),
                        Some(f) => {
                            return Err(format!(
                                "not supported: COBCONFIG is not set, and the run-time configuration file is then \
                                 $COBDIR/etc/cobconfig on UNIX (14.2 of cyconf, Server Express 4.0 SP2; $COBDIR/cobconfig in \
                                 COBOL 3.2, p. 19 of B2433-90046) and $COBDIR\\cobopt.cfg on Windows (3.5.3 of fhname, Net \
                                 Express 3.1); there is {f}, and the platform is not known: {}",
                                cobaltite_rules::Platform::HOW_TO_SET
                            ))
                        }
                    }
                }
            }
        }
    };
    match read(&path) {
        Ok(text) => Ok(Some((path, text))),
        Err(e) if crate::handler::is_not_there(&e) || !is_named && crate::handler::is_not_in_cobdir(&e) => Ok(None),
        Err(e) => Err(format!("the run-time configuration file {} cannot be read: {e}", path.display())),
    }
}

/// The configuration which the text of the file `path` sets. A line which is wrong stops the run (COBRT079,
/// HRERRHRERR1T), unless `cobconfig_error_report` was set to FALSE before it, when it is left out (HRRTRHRTCF04: "エラ
/// ーは報告しません"). A name which is no tuner is not told of either ("変数名が不明、または変数のつづりに誤りがある場合、
/// その実行時調整可能変数の名前は報告されません", cobconfig_error_report in 14.4 of cyconf).
///
/// COBOL 3.2 (`edition`) has its own 14 tunables ([`COBOL_32`]). Its page tells that "Any errors detected will be
/// reported and the RTS will terminate", with no number of the error, and nothing of a name which is no tunable of it:
/// such a line is the point URR043 of behaviour no manual settles, which `policy`, that of the first program of the
/// run, decides. Level 10 alone, 3.2 or Object COBOL 4.1, takes a line only where both read it alike.
pub fn parse(text: &str, path: &Path, windows: Option<bool>, edition: Edition, policy: &cobaltite_rules::unspecified::Policy) -> Result<Configuration, String> {
    let mut c = Configuration::default();
    let mut warp = Warp::default();
    let mut reports = true;
    for raw in text.split_inclusive('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            // "The maximum number of characters permitted in a comment line is 80, including any new-line or carriage
            // return characters that may be placed at the end of the line by some editors" (PAGE_32), which does not
            // tell what a longer one does. Later pages tell no such limit.
            let long = raw.trim_start().chars().count() > 80;
            let why = match edition {
                Edition::Cobol32 if long => unsettled(
                    cobaltite_rules::unspecified::registry().decide("URR043", policy),
                    format!(
                        "which is a comment of more than 80 characters with its line end, which COBOL 3.2 does not permit, \
                         and its page does not tell what is done with it ({PAGE_32})"
                    ),
                ),
                Edition::Level10 if long => format!(
                    "which is a comment of more than 80 characters with its line end, which COBOL 3.2 does not permit \
                     ({PAGE_32}), and Object COBOL 4.1 does (level 10 is 3.2 or Object COBOL 4.1: name the product, as \
                     MF:COBOL-3.2 or MF:OC-4.1)"
                ),
                _ => continue,
            };
            return Err(format!("not supported: the line {line:?} of {}, {why}", path.display()));
        }
        let wrong = |why: String| match edition {
            Edition::Cobol32 | Edition::Level10 => {
                format!("the line {line:?} of {} {why}, which is an error, which ends the run-time system ({PAGE_32})", path.display())
            }
            Edition::Later | Edition::Underscored => {
                format!("error 079 (COBRT079, HRERRHRERR1T): the line {line:?} of {} {why} (HRRTRHRTCF01S001)", path.display())
            }
        };
        let read = match edition {
            Edition::Level10 => {
                let (mut c32, mut warp32, mut reports32) = (c.clone(), warp, reports);
                let of_32 = parse_line(line, windows, Edition::Cobol32, policy, &mut c32, &mut warp32, &mut reports32);
                let of_41 = parse_line(line, windows, Edition::Later, policy, &mut c, &mut warp, &mut reports);
                // isam_open_key_check, which 4.1 does not have, is kept as 3.2 reads it: only an OPEN of an indexed file of
                // level 10 reads it, which with TRUE gives 39 where the keys do not match, as 4.1 does, and with FALSE is
                // refused there (`crate::connection::KeyedShape::unchecked`).
                c.isam_open_key_check = c32.isam_open_key_check;
                match (of_32, of_41) {
                    (Ok(()), Ok(())) if (&c32, warp32, reports32) == (&c, warp, reports) => Ok(()),
                    (Err(Line::Wrong(_)), Err(Line::Wrong(why))) => Err(Line::Wrong(why)),
                    // The book of 3.2 here is of UNIX, and every line is refused where the platform is not known: that is
                    // what is missing, not the product.
                    (Err(Line::Refused(why)), _) if windows.is_none() => {
                        Err(Line::Refused(format!("{why} (level 10 is 3.2 or Object COBOL 4.1, and 3.2 reads the file only on UNIX)")))
                    }
                    (Err(Line::Refused(_)), Err(Line::Refused(why))) => Err(Line::Refused(why)),
                    _ => Err(Line::Refused(format!(
                        "which COBOL 3.2 ({PAGE_32}) and Object COBOL 4.1 (HRRTRHRTCF02) do not read alike (level 10 is 3.2 or \
                         Object COBOL 4.1: name the product, as MF:COBOL-3.2 or MF:OC-4.1)"
                    ))),
                }
            }
            _ => parse_line(line, windows, edition, policy, &mut c, &mut warp, &mut reports),
        };
        match read {
            Ok(()) => {}
            Err(Line::Wrong(why)) if reports => return Err(wrong(why)),
            Err(Line::Wrong(_)) => {}
            Err(Line::Refused(why)) => return Err(format!("not supported: the line {line:?} of {}, {why}", path.display())),
        }
    }
    c.warp = warp;
    Ok(c)
}

enum Line {
    /// What COBRT079 tells of.
    Wrong(String),
    /// What is not done here.
    Refused(String),
}

/// A line of the file, by the tuners of `edition`, which is not level 10 (see [`parse`]).
fn parse_line(
    line: &str,
    windows: Option<bool>,
    edition: Edition,
    policy: &cobaltite_rules::unspecified::Policy,
    c: &mut Configuration,
    warp: &mut Warp,
    reports: &mut bool,
) -> Result<(), Line> {
    let wrong = |why: &str| Err(Line::Wrong(why.into()));
    let cobol_32 = edition == Edition::Cobol32;
    // The System Reference of COBOL 3.2 here is that of UNIX: of DOS, Windows or OS/2 it tells neither which file is
    // read (see `file`) nor how its lines are read, so every line, set as well as setenv, is refused there.
    if cobol_32 && windows != Some(false) {
        return Err(Line::Refused(match windows {
            Some(true) => format!(
                "and the System Reference of COBOL 3.2 here ({PAGE_32}) is that of UNIX: no page tells how 3.2 reads its \
                 run-time configuration file on DOS, Windows or OS/2"
            ),
            _ => format!(
                "and the System Reference of COBOL 3.2 here ({PAGE_32}) is that of UNIX, and the platform is not known: {}",
                cobaltite_rules::Platform::HOW_TO_SET
            ),
        }));
    }
    if line.chars().count() > 80 {
        // COBOL 3.2 tells the 80 characters only of comments (PAGE_32).
        if cobol_32 {
            return Err(Line::Refused(unsettled(
                cobaltite_rules::unspecified::registry().decide("URR043", policy),
                format!("which has more than 80 characters, and the page of COBOL 3.2 tells a length only of comments ({PAGE_32})"),
            )));
        }
        return wrong("is longer than 80 characters");
    }
    let (word, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(w, r)| (w, r.trim()));
    match word {
        "set" => {}
        "setenv" => {
            let Some((name, value)) = rest.split_once(char::is_whitespace) else { return wrong("has no value") };
            return match windows {
                Some(false) => {
                    c.environment.push((name.to_string(), value.trim().to_string()));
                    Ok(())
                }
                Some(true) => Err(Line::Refused(
                    "which sets an environment variable: the configuration file sets them only on UNIX (HRRTRHRTCF01)".into(),
                )),
                None => Err(Line::Refused(format!(
                    "which sets an environment variable: the configuration file sets them only on UNIX (HRRTRHRTCF01), and \
                     the platform is not known: {}",
                    cobaltite_rules::Platform::HOW_TO_SET
                ))),
            };
        }
        _ => return wrong("is neither set nor setenv"),
    }
    let Some((name, value)) = rest.split_once('=') else { return wrong("has no =") };
    let (name, value) = (name.trim(), value.trim());
    // signal_regime(sig) = integer, sig from 1 (HRRTRHRTCF0J); mfpm_logging(option) = TRUE or FALSE, option 0 to 2
    // (HRRTRHRTCF1L).
    let argument = |of: &str| name.strip_prefix(of).and_then(|a| a.strip_prefix('(')).and_then(|a| a.strip_suffix(')')).map(|a| number(a.trim()));
    let tuner = match (argument("signal_regime"), argument("mfpm_logging")) {
        // Neither is a tunable of COBOL 3.2.
        _ if cobol_32 => name,
        (Some(Some(sig)), _) if sig >= 1 => "signal_regime",
        (_, Some(Some(0..=2))) => "mfpm_logging",
        (Some(_), _) | (_, Some(_)) => return wrong(&format!("gives {name}, whose number in parentheses its page does not allow (HRRTRHRTCF0J, HRRTRHRTCF1L)")),
        // Without one, signal_regime=1 for all signals.
        _ if name == "signal_regime" && value != "1" => return wrong(&format!("gives signal_regime {value}, which without a signal can only be 1 (HRRTRHRTCF0J)")),
        _ if name == "mfpm_logging" => return wrong("gives mfpm_logging without its option in parentheses (HRRTRHRTCF1L)"),
        _ => name,
    };
    let Some((page, taken)) = tuner_of(edition, tuner) else {
        if tuner_names(edition).iter().any(|n| n.eq_ignore_ascii_case(tuner)) {
            return Err(Line::Refused(format!("which names the tuner {tuner} in other letters, and no page tells whether the case counts")));
        }
        // The page of 3.2 lists its tunables, and does not tell what a line with another name does: whether it is an
        // error, which ends the run-time system, or is left out, as later run-time systems do (14.4 of cyconf).
        if cobol_32 {
            return Err(Line::Refused(unsettled(
                cobaltite_rules::unspecified::registry().decide("URR043", policy),
                format!(
                    "which names {tuner}, which is no run-time tunable of COBOL 3.2, and its page does not tell whether such \
                     a line is an error ({PAGE_32})"
                ),
            )));
        }
        return Ok(());
    };
    // "integer" is all that the page of 3.2 tells of numbers; 14.3 of cyconf, which makes a leading 0 octal and 0x
    // hexadecimal, is of Server Express 4.0 SP2.
    if cobol_32 && value.len() > 1 && value.starts_with('0') && value.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(Line::Refused(unsettled(
            cobaltite_rules::unspecified::registry().decide("URR043", policy),
            format!("which gives {tuner} a number which begins with 0, and the page of COBOL 3.2 does not tell whether it is octal or hexadecimal then ({PAGE_32})"),
        )));
    }
    let flag = |value: &str| boolean(value).ok_or_else(|| Line::Wrong(format!("gives {tuner} neither TRUE nor FALSE ({page})")));
    let within = |low: i64, high: i64| match number(value) {
        Some(n) if (low..=high).contains(&n) => Ok(n),
        _ => Err(Line::Wrong(format!("gives {tuner} {value}, not a number from {low} to {high} ({page})"))),
    };
    match tuner {
        "cobconfig_error_report" => *reports = flag(value)?,
        "device_name_detection" => c.device_names = flag(value)?,
        "command_line_accept" => c.command_line_accept = flag(value)?,
        // Of COBOL 3.2 only (COBOL_32).
        "isam_open_key_check" => c.isam_open_key_check = flag(value)?,
        "mainframe_floating_point" => c.mainframe_floats = flag(value)?,
        "environment_mapper" => {
            c.mapper = flag(value)?;
            // "The External File Mapper is not available on UNIX systems" (fhname of Object COBOL 4.1, 2.2.3.2); MFEXTMAP
            // is only among the environment variables of Windows (HRENRHENVV01), not those of UNIX (BKCYCYAENV).
            match (c.mapper, windows) {
                (false, _) | (true, Some(true)) => {}
                (true, Some(false)) => {
                    return Err(Line::Refused("which turns on the external file mapper, which is not on UNIX (fhname of Object \
                                              COBOL 4.1, 2.2.3.2; HRENRHENVV01, BKCYCYAENV)"
                        .into()))
                }
                (true, None) => {
                    return Err(Line::Refused(format!(
                        "which turns on the external file mapper, which is only on Windows (fhname of Object COBOL 4.1, \
                         2.2.3.2; HRENRHENVV01), and the platform is not known: {}",
                        cobaltite_rules::Platform::HOW_TO_SET
                    )))
                }
            }
        }
        "datewarp_dynamic" => warp.dates_go_on = flag(value)?,
        "timewarp_dynamic" => warp.times_go_on = flag(value)?,
        "current_year" => warp.year = Some(within(1, 9999)? as i32),
        "current_month" => warp.month = Some(within(1, 12)? as u32),
        "current_day" => warp.day = Some(within(1, 31)? as u32),
        "current_hour" => warp.hour = Some(within(0, 23)? as u32),
        "current_minute" => warp.minute = Some(within(0, 59)? as u32),
        "current_second" => warp.second = Some(within(0, 59)? as u32),
        "filename_quote_char" | "filename_escape_char" => {
            let Some(ch) = character(value) else {
                return wrong(&format!("gives {tuner} {value}, not one character in quotes ({page})"));
            };
            if tuner == "filename_quote_char" {
                if ch == '\0' {
                    // A point of behaviour no manual settles (URR050, ledger T0528): \0 is told only as the default of
                    // filename_escape_char (HRRTRHRTCF12).
                    return Err(Line::Refused(unsettled(
                        cobaltite_rules::unspecified::registry().decide("URR050", policy),
                        format!("which makes NUL the quote of file names, which {page} does not tell of"),
                    )));
                }
                c.quote = ch;
            } else {
                c.escape = Some(ch).filter(|ch| *ch != '\0');
            }
        }
        _ => {
            let Some(taken) = taken else { unreachable!("{tuner} is done above") };
            // A value of the kind which the page gives: its number, if it is one.
            let checked = |kind: Value| -> Result<Option<i64>, Line> {
                match kind {
                    Value::Boolean => flag(value).map(|_| None),
                    Value::Number(low, high) => within(low, high).map(Some),
                    Value::Choice(all) => match number(value) {
                        Some(n) if all.contains(&n) => Ok(Some(n)),
                        _ => Err(Line::Wrong(format!("gives {tuner} {value}, which is none of {all:?} ({page})"))),
                    },
                    Value::Text if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') => Ok(None),
                    Value::Text => Err(Line::Wrong(format!("gives {tuner} {value}, which is not in double quotes ({page})"))),
                    Value::MemoryStrategy => match number(value).map(|n| (n, memory_strategy(n))) {
                        Some((n, Some(true))) => Ok(Some(n)),
                        Some((_, Some(false))) => Err(Line::Refused(format!(
                            "which combines the compatibility strategy of {tuner} with others than validation, which its page \
                             does not allow, and does not tell what the run does then ({page})"
                        ))),
                        _ => Err(Line::Wrong(format!("gives {tuner} {value}, which is not a combination of its flags ({page})"))),
                    },
                }
            };
            match taken {
                Taken::Any(kind) => {
                    checked(kind)?;
                }
                Taken::Some(kind, allowed, why) => {
                    let n = checked(kind)?;
                    if n.is_some_and(|n| !allowed.contains(&n)) {
                        return Err(Line::Refused(format!("which sets the run-time tuner {tuner} to {value}: {why} ({page})")));
                    }
                    // "パラメーター 129、130、および 131 は、Windows プラットフォームにのみ適用されます" (HRRTRHRTCF0M).
                    if tuner == "core_on_error" && n.is_some_and(|n| n > 128) && windows != Some(true) {
                        return Err(Line::Refused(format!("which sets {tuner} to {value}, which is only for Windows ({page})")));
                    }
                }
                // Of COBOL 3.2 only, whose defaults are the same on every platform.
                Taken::Unsettled(default, why) => {
                    let is_default = match default {
                        Default_::Boolean(d) => flag(value)? == d,
                        Default_::BooleanOn(..) | Default_::None => unreachable!("no tunable of COBOL 3.2 has such a default"),
                    };
                    if !is_default {
                        return Err(Line::Refused(unsettled(
                            cobaltite_rules::unspecified::registry().decide("URR044", policy),
                            format!("which sets the run-time tunable {tuner} to {value}: {why} ({page})"),
                        )));
                    }
                }
                Taken::Default(default, why) => {
                    let is_default = match (default, windows) {
                        (Default_::Boolean(d), _) => flag(value)? == d,
                        (Default_::BooleanOn(w, _), Some(true)) => flag(value)? == w,
                        (Default_::BooleanOn(_, u), Some(false)) => flag(value)? == u,
                        (Default_::BooleanOn(..), None) => {
                            return Err(Line::Refused(format!(
                                "which sets {tuner}, whose default is not the same on Windows and on UNIX ({page}), and the \
                                 platform is not known: {}",
                                cobaltite_rules::Platform::HOW_TO_SET
                            )))
                        }
                        (Default_::None, _) => false,
                    };
                    if !is_default {
                        let place = format!("which sets the run-time tuner {tuner} to other than its default: {why} ({page})");
                        // Points of behaviour no manual settles (ledgers T0528, T0543): their pages tell what the value is for,
                        // not what the run then gives. The others are not done here.
                        let registry = cobaltite_rules::unspecified::registry();
                        let point = match tuner {
                            "command_line_linkage" => Some(registry.decide("URR045", policy)),
                            "entry_point_mapper" => Some(registry.decide("URR046", policy)),
                            "error_on_duplicate_entry_point" => Some(registry.decide("URR047", policy)),
                            "intra_process_record_locking" => Some(registry.decide("URR048", policy)),
                            "strict_file_locking" => Some(registry.decide("URR049", policy)),
                            "arguments_are_initial" => Some(registry.decide("URR051", policy)),
                            "screen_cols" => Some(registry.decide("URR052", policy)),
                            "screen_lines" => Some(registry.decide("URR053", policy)),
                            _ => None,
                        };
                        return Err(Line::Refused(match point {
                            Some(decision) => unsettled(decision, place),
                            None => place,
                        }));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Which programs of the run were compiled with NATIVE-FLOATING-POINT of Micro Focus, which makes their COMP-1 and
/// COMP-2 IEEE whatever MAINFRAME_FLOATING_POINT and the tuner mainframe_floating_point say ("NATIVE-FLOATING-POINT を
/// 設定すると、MAINFRAME_FLOATING_POINT 環境変数の設定に関係なく、IEEE 形式の浮動小数点データ項目が使用されます",
/// HCOMCMFLTPS002; HCOMCMFLTPS007; HRCDRHCDIRBD).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFloats {
    None,
    Some,
    All,
}

impl NativeFloats {
    /// From whether each program of the run has it.
    pub fn of(programs: impl IntoIterator<Item = bool>) -> NativeFloats {
        let (mut with, mut without) = (false, false);
        for native in programs {
            *(if native { &mut with } else { &mut without }) = true;
        }
        match (with, without) {
            (true, false) => NativeFloats::All,
            (true, true) => NativeFloats::Some,
            _ => NativeFloats::None,
        }
    }
}

/// [`file`] and [`parse`], with what the run starts with: the date and the time of the computer then.
pub fn load(
    windows: Option<bool>,
    edition: Edition,
    native: NativeFloats,
    policy: &cobaltite_rules::unspecified::Policy,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
    now: Now,
) -> Result<Configuration, String> {
    let Some((path, text)) = file(windows, edition, found, read)? else {
        let c = Configuration { read_by: Some(edition), ..Configuration::default() };
        floating_point(&c, native, found)?;
        return Ok(c);
    };
    let mut c = parse(&text, &path, windows, edition, policy)?;
    c.read_by = Some(edition);
    c.warp = c.warp.started(now)?;
    // Those which `setenv` gives another value than the environment had (see `Configuration::overridden`).
    c.overridden = c.environment.iter().filter(|(n, v)| found(n).is_some_and(|e| e != std::ffi::OsStr::new(v))).map(|(n, _)| n.clone()).collect();
    floating_point(&c, native, found)?;
    Ok(c)
}

/// The format of COMP-1 and COMP-2: IEEE, which the rules of Micro Focus give them when the program is lowered
/// (NONATIVE-FLOATING-POINT, the default, HRCDRHCDIRBD), unless the environment variable MAINFRAME_FLOATING_POINT, or
/// without it the tuner `mainframe_floating_point`, asks for the hexadecimal format of IBM ("環境変数の設定はチューナ
/// ーの設定よりも優先されます", HRRTRHRTCF1I; HCOMCMFLTPRUNNING). The variable is `true` for that, and any other value
/// is IEEE ("MAINFRAME_FLOATING_POINT を「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります",
/// HCOMCMFLTPS007; HCOMCMFLTPS006; cyaenv of Server Express 4.0 SP2); what `setenv` of the file sets wins over the
/// environment (HRRTRHRTCF01). The hexadecimal format is refused: the pages give its range (HCOMCMFLTPS010) and that
/// the results are "IBMメインフレームと互換性のある" (cyaenv), but not how the run computes with it, nor what DISPLAY
/// shows of such an item, and here the format is fixed when the program is lowered. Programs compiled with
/// NATIVE-FLOATING-POINT are IEEE whatever the variable and the tuner say, so a run of only such programs is not
/// refused; one with others among them is, as those would be in the hexadecimal format.
fn floating_point(c: &Configuration, native: NativeFloats, found: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Result<(), String> {
    const NAME: &str = "MAINFRAME_FLOATING_POINT";
    if native == NativeFloats::All {
        return Ok(());
    }
    let others = match native {
        NativeFloats::Some => ", in the programs of the run which were compiled without NATIVE-FLOATING-POINT (HRCDRHCDIRBD)",
        _ => "",
    };
    let why = format!(
        "COMP-1 and COMP-2 would be in the hexadecimal format of IBM{others}, and no page tells how the run computes with \
         them then, nor what DISPLAY shows of them (HCOMCMFLTPEVAR, HCOMCMFLTPS010, cyaenv of Server Express 4.0 SP2)"
    );
    let set = c.environment.iter().rev().find(|(n, _)| n == NAME).map(|(_, v)| v.clone()).or_else(|| found(NAME).map(|v| v.to_string_lossy().into_owned()));
    match set.as_deref() {
        Some("true") => Err(format!("not supported: the environment variable {NAME} is true: {why}")),
        Some(v) if v.trim().eq_ignore_ascii_case("true") => Err(format!(
            "not supported: the environment variable {NAME} is {v:?}, and the pages tell only that true gives the \
             hexadecimal format and that any other value is false (HCOMCMFLTPS006, HCOMCMFLTPS007), not whether \
             other letters or spaces make another value"
        )),
        Some(_) => Ok(()),
        None if c.mainframe_floats => Err(format!(
            "not supported: the run-time tuner mainframe_floating_point is TRUE, and {NAME}, which would win over it, is \
             not set (HRRTRHRTCF1I): {why}"
        )),
        None => Ok(()),
    }
}

static STARTED: OnceLock<Configuration> = OnceLock::new();

/// Reads the configuration when the run starts, once, and sets the environment variables which it has; then the file
/// handler configuration file ([`crate::handler::start`]). A
/// configuration which is wrong, or not supported, stops the run before its first statement. `native` tells which
/// programs of the run were compiled with NATIVE-FLOATING-POINT, `edition` which run-time system reads the file.
pub fn start(windows: Option<bool>, edition: Edition, native: NativeFloats, policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    if STARTED.get().is_some() {
        return Ok(());
    }
    let found = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let c = load(windows, edition, native, policy, &found, &|p| std::fs::read_to_string(p), crate::functions::computer_now())?;
    for (name, value) in &c.environment {
        // SAFETY: the run has not started, so nothing else of it reads the environment yet.
        unsafe { std::env::set_var(name, value) };
    }
    // The file handler configuration file, which EXTFH, also by `setenv`, names (BKFHFHCNFGU002).
    crate::handler::start(windows)?;
    let _ = STARTED.set(c);
    Ok(())
}

/// The configuration which the run started with, or that without a file.
pub fn current() -> Configuration {
    STARTED.get().cloned().unwrap_or_default()
}

/// What takes the command line with `command_line_accept` TRUE (HRRTRHRTCF0R).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taker {
    /// ACCEPT from the console, the standard input, by this program of the run.
    Accept { program: usize },
    /// READ of this file, in this opening of it, on the standard input.
    Read { file: usize, opening: u64 },
}

/// `command_line_accept` (HRRTRHRTCF0R; command_line_accept in 14.4 of cyconf, Server Express 4.0 SP2): with TRUE
/// "最初の ACCEPT または READ from STDIN で、コマンド ラインからの入力が受け取られます", and those after it the input
/// (Server Express 4.0 SP2 adds that programs which convert3 or convert5 made want it). How is told by Passing the Command Line of the COBOL User Guide of Micro Focus COBOL for UNIX (MPE/iX
/// 5.0): "The first ACCEPT data-name [FROM CONSOLE] executed in a program behaves in the same way as ACCEPT data-name
/// FROM COMMAND-LINE. Subsequent ACCEPT...FROM CONSOLE statements read the standard input. A LINE SEQUENTIAL file
/// named :CI: or stdin reads standard input, except for the first read, which returns the command line into the input
/// buffer." The pages agree on the first which takes it, and on those after it of the same program or the same
/// opening of the file, which read the input. They do not agree, or do not tell, when an ACCEPT of another program,
/// or a READ, comes after an ACCEPT has taken it, or an ACCEPT or a READ of another opening after a READ: "executed in
/// a program" and "the first read" of the file give the command line again, "最初の ACCEPT または READ from STDIN" of
/// 11.0 does not. Those are refused, as is the first READ of a file on the standard input which is not line
/// sequential, of which only line sequential files are told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstInput {
    taken: Option<Taker>,
}

impl FirstInput {
    /// Whether the run started with `command_line_accept` TRUE.
    pub fn is_on() -> bool {
        STARTED.get().is_some_and(|c| c.command_line_accept)
    }

    /// Whether `who`, which would read the standard input, takes the command line in its place, with the tuner `on`.
    /// `lines`: a READ is of a line sequential file.
    pub fn takes_command_line(&mut self, on: bool, who: Taker, lines: bool) -> Result<bool, String> {
        if !on {
            return Ok(false);
        }
        let refused = |why: &str| {
            Err(format!(
                "not supported: with command_line_accept TRUE (HRRTRHRTCF0R), {why}, and the pages do not agree on whether \
                 it gets the command line or the standard input (\"executed in a program\", \"the first read\" in \
                 Passing the Command Line of Micro Focus COBOL for UNIX, MPE/iX 5.0; \"最初の ACCEPT または READ from STDIN\" in \
                 HRRTRHRTCF0R)"
            ))
        };
        match (self.taken, who) {
            (None, Taker::Read { .. }) if !lines => Err(
                "not supported: with command_line_accept TRUE (HRRTRHRTCF0R), the first READ of a file on the standard \
                 input which is not line sequential: the pages tell only of one which is (Passing the Command Line of \
                 Micro Focus COBOL for UNIX, MPE/iX 5.0)"
                    .into(),
            ),
            (None, _) => {
                self.taken = Some(who);
                Ok(true)
            }
            (Some(taken), _) if taken == who => Ok(false),
            (Some(Taker::Accept { .. }), Taker::Accept { .. }) => refused("an ACCEPT of another program than that whose ACCEPT took the command line"),
            (Some(Taker::Accept { .. }), Taker::Read { .. }) => refused("a READ of the standard input after an ACCEPT took the command line"),
            (Some(Taker::Read { .. }), Taker::Accept { .. }) => refused("an ACCEPT after a READ of the standard input took the command line"),
            (Some(Taker::Read { .. }), Taker::Read { .. }) => {
                refused("a READ of the standard input by another file, or another opening of it, than that whose READ took the command line")
            }
        }
    }
}

/// The first ACCEPT with `command_line_accept` TRUE "behaves in the same way as ACCEPT data-name FROM COMMAND-LINE"
/// (Passing the Command Line, Micro Focus COBOL for UNIX, MPE/iX 5.0), which takes only an alphanumeric item: why
/// one into `name`, which is not, is refused.
pub fn not_alphanumeric(name: &str) -> String {
    format!(
        "not supported: with command_line_accept TRUE (HRRTRHRTCF0R) the first ACCEPT behaves as ACCEPT FROM COMMAND-LINE, \
         which takes only an alphanumeric item, and {name} is not one"
    )
}

/// The warp of the date and the time of the run, if it has started with one.
pub fn warp() -> Option<Warp> {
    STARTED.get().map(|c| c.warp).filter(|w| *w != Warp::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::unspecified::{Level, Policy};

    /// [`super::parse`] by the tuners of 11.0, under the default policy.
    fn parse(text: &str, path: &Path, windows: Option<bool>) -> Result<Configuration, String> {
        super::parse(text, path, windows, Edition::Later, &Policy::default())
    }

    /// [`super::load`] under the default policy.
    fn load(
        windows: Option<bool>,
        edition: Edition,
        native: NativeFloats,
        found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
        read: &dyn Fn(&Path) -> std::io::Result<String>,
        now: Now,
    ) -> Result<Configuration, String> {
        super::load(windows, edition, native, &Policy::default(), found, read, now)
    }

    /// The 14 run-time tunables of COBOL 3.2 ("Run-time Tunables" in ch 26, p. 19 of the System Reference Vol 2,
    /// B2433-90046: BB243390046.15153/19), and not the 53 tuners of 11.0: each with its values, the names which are
    /// no tunable of 3.2 (URR043), and the values which the page leaves open (URR044), at the default level and at a
    /// level which would take a value, which neither point has. Level 10 alone, 3.2 or Object COBOL 4.1, takes a line
    /// only where both read it alike.
    #[test]
    fn tunables_of_cobol_3_2_bb243390046_15153_19() {
        let p = Path::new("cobconfig");
        let unix = Some(false);
        let of = |text: &str, edition, policy: &Policy| super::parse(text, p, unix, edition, policy);
        let read = |text: &str| of(text, Edition::Cobol32, &Policy::default());
        let refused = |text: &str, edition| match of(text, edition, &Policy::default()) {
            Err(r) if r.starts_with("not supported") => r,
            other => panic!("{text}: {other:?}"),
        };
        // Any value which the page allows: they change the memory, the disk or other processes (isam_block_size also
        // p. 54, BB243390046.15153/54), or the folders searched for programs, of which a run here searches none.
        for text in [
            "set dynamic_dictionary_limit=1000000", "set dynamic_memory_limit=0", "set isam_block_size=512", "set isam_block_size=4096",
            "set lock_mode=0", "set lock_mode=2", "set program_search_order=1", "set program_search_order=3",
            "set shared_memory_segment_size=8192",
            // The defaults of the others.
            "set command_line_linkage=TRUE", "set isam_open_key_check=FALSE", "set long_filenames=TRUE", "set noretry_on_decl=FALSE",
            "set same_proc_excl_detection=FALSE", "set skip_on_lock=FALSE", "set cobconfig_error_report=TRUE",
            // A comment of 80 characters with its line end.
            format!("#{}\nset lock_mode=1", "c".repeat(78)).as_str(),
        ] {
            assert!(read(text).is_ok(), "{text}: {:?}", read(text));
        }
        assert!(read("set command_line_accept=TRUE").is_ok_and(|c| c.command_line_accept));
        assert!(read("setenv dd_X /x").is_ok_and(|c| c.environment == [("dd_X".to_string(), "/x".to_string())]));
        // What the syntax of a tunable does not allow is an error, with no number, which ends the run.
        for text in ["set lock_mode=3", "set isam_block_size=2000", "set program_search_order=0", "set shared_memory_segment_size=8191", "set long_filenames=yes", "set x"] {
            let wrong = read(text).unwrap_err();
            assert!(wrong.contains("which ends the run-time system (ch 26, p. 19") && !wrong.contains("COBRT079"), "{wrong}");
        }
        // cobconfig_error_report FALSE leaves them out.
        assert!(read("set cobconfig_error_report=FALSE\nset lock_mode=3").is_ok());
        // Not done here: told by the page, but not what the run does.
        assert!(refused("set noretry_on_decl=TRUE", Edition::Cobol32).contains("retrying locked records is not done here"));
        assert!(refused("set skip_on_lock=TRUE", Edition::Cobol32).contains("NODETECTLOCK"));
        // Settled by the manuals of 3.2 (release notes "Detection of multiple OPENs"; User Guide pp. 35 and 36, Vol 1
        // p. 30), but not done here: the checks inside the run unit.
        assert!(refused("set same_proc_excl_detection=TRUE", Edition::Cobol32).contains("9/065"));
        // isam_open_key_check TRUE checks the keys at OPEN, 39 on a conflict (Language Reference pp. 58, 80, 85); FALSE,
        // the default, does not (T0527), which the configuration keeps for OPEN.
        assert!(read("set isam_open_key_check=TRUE").is_ok_and(|c| c.isam_open_key_check));
        assert!(read("set isam_open_key_check=FALSE").is_ok_and(|c| !c.isam_open_key_check));
        assert!(!read("set lock_mode=1").unwrap().isam_open_key_check && !Configuration::default().isam_open_key_check);
        // Off UNIX every line is refused, set as well as setenv: the book is of UNIX.
        for text in ["setenv dd_X /x", "set lock_mode=1"] {
            for windows in [Some(true), None] {
                assert!(matches!(super::parse(text, p, windows, Edition::Cobol32, &Policy::default()), Err(r) if r.contains("that of UNIX")), "{text}");
            }
        }
        // URR043: tuners of 11.0, which 3.2 does not have, other names, a line of more than 80 characters, a comment of
        // more than 80 with its line end, a number with a leading 0.
        for text in [
            "set environment_mapper=FALSE", "set current_year=2000", "set filename_quote_char='|'", "set device_name_detection=TRUE",
            "set mainframe_floating_point=FALSE", "set signal_regime(15)=0", "set mfpm_logging(2)=TRUE", "set core_on_error=0",
            "set no_such_tunable=1", format!("set lock_mode=1 {}", "#".repeat(80)).as_str(), format!("#{}", "c".repeat(80)).as_str(),
            "set lock_mode=01", "set dynamic_memory_limit=0x10",
        ] {
            let r = refused(text, Edition::Cobol32);
            assert!(r.contains("URR043") && r.contains("BB243390046.15153/19"), "{text}: {r}");
            for level in [Level::Measured, Level::Unguaranteed] {
                let r = of(text, Edition::Cobol32, &Policy::all(level)).unwrap_err();
                assert!(r.starts_with("not supported") && r.contains("URR043") && r.contains("no level accepts it"), "{text} {level:?}: {r}");
            }
        }
        // A tunable of 3.2 in other letters.
        assert!(refused("set Lock_Mode=1", Edition::Cobol32).contains("in other letters"));
        // URR044: a value whose effect the page does not tell.
        for text in ["set command_line_linkage=FALSE", "set long_filenames=FALSE"] {
            let r = refused(text, Edition::Cobol32);
            assert!(r.contains("URR044") && r.contains("BB243390046.15153/19"), "{text}: {r}");
            let r = of(text, Edition::Cobol32, &Policy::all(Level::Unguaranteed)).unwrap_err();
            assert!(r.contains("URR044") && r.contains("no level accepts it"), "{text}: {r}");
        }
        // Level 10: what both read alike is taken; what one of them reads otherwise is refused, asking for the product.
        assert!(of("set lock_mode=2\nset shared_memory_segment_size=9000", Edition::Level10, &Policy::default()).is_ok());
        // Neither changes what the run gives: a tunable of 3.2 for the disk, which 4.1 does not have, and leaves out.
        assert!(of("set isam_block_size=512", Edition::Level10, &Policy::default()).is_ok());
        assert!(of("set command_line_accept=TRUE", Edition::Level10, &Policy::default()).is_ok_and(|c| c.command_line_accept));
        // isam_open_key_check, which 4.1 does not have, as 3.2 reads it: only OPEN reads it (T0527).
        assert!(of("set isam_open_key_check=TRUE", Edition::Level10, &Policy::default()).is_ok_and(|c| c.isam_open_key_check));
        assert!(of("set isam_open_key_check=FALSE", Edition::Level10, &Policy::default()).is_ok_and(|c| !c.isam_open_key_check));
        // Where the platform is not known, what is missing is the platform, as 3.2 reads the file only on UNIX.
        for text in ["set lock_mode=2", "set current_year=2000", "setenv dd_X /x"] {
            let r = super::parse(text, p, None, Edition::Level10, &Policy::default()).unwrap_err();
            assert!(r.contains("the platform is not known") && !r.contains("name the product"), "{text}: {r}");
        }
        for text in ["set lock_mode=3", "set current_year=2000", "set noretry_on_decl=TRUE", "set no_such_tunable=1", "set lock_mode=010", format!("#{}", "c".repeat(80)).as_str()] {
            assert!(refused(text, Edition::Level10).contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1"), "{text}");
        }
        // Both refuse, or both find it wrong.
        assert!(refused("set screen_cols=80", Edition::Level10).contains("screen_cols to other than its default"));
        assert!(of("set lock_mode=9", Edition::Level10, &Policy::default()).unwrap_err().contains("ends the run-time system"));
    }

    fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Now {
        Now { year, month, day, hour, minute, second, hundredths: 42, offset_minutes: 0 }
    }

    /// The lines of the file (HRRTRHRTCF01S001; numbers as 14.3 of cyconf has them) and the tuners of HRRTRHRTCF02.
    #[test]
    fn tuners_of_the_configuration_file() {
        let p = Path::new("c.cfg");
        let unix = Some(false);
        let text = "# c\n\nset environment_mapper=FALSE\nset filename_quote_char='|'\nset  filename_escape_char = \"^\"\n\
                    setenv dd_X /tmp/x\nset bll_cell_address_check=TRUE\nset lock_mode=2\nset command_line_linkage=TRUE\n\
                    set memory_strategy=0x1\nset core_on_error=00\nset signal_regime(15)=0\n";
        let c = parse(text, p, unix).unwrap();
        assert_eq!((c.quote, c.escape, c.mapper), ('|', Some('^'), false));
        // device_name_detection, TRUE by default (HRRTRHRTCF1S).
        assert!(c.device_names);
        assert!(!parse("set device_name_detection=FALSE", p, unix).unwrap().device_names);
        // setenv, on UNIX (HRRTRHRTCF01; 14.3 of cyconf).
        assert_eq!(c.environment, vec![("dd_X".to_string(), "/tmp/x".to_string())]);
        let refused = |text: &str, windows| matches!(parse(text, p, windows), Err(r) if r.starts_with("not supported"));
        let wrong = |text: &str| matches!(parse(text, p, unix), Err(r) if r.contains("COBRT079"));
        // Tuners which change only the speed, memory, traces, dumps, a debugger or the environment: any value which
        // their pages allow.
        let ok = |text: &str| parse(text, p, unix).is_ok();
        for text in [
            "set lock_mode=1", "set lock_mode=3", "set signal_regime(15)=2", "set signal_regime=1", "set default_cancel_mode=0",
            "set subsystem_cancel_mode=2", "set dynamic_dictionary_limit=1000000", "set memory_free_check_size=5",
            "set memory_strategy=0x80000007", "set memory_strategy=0x40000008", "set shared_memory_segment_size=8192",
            "set mfpm_logging(2)=TRUE", "set no_mfredir=TRUE", "set os_error_log=TRUE", "set printer_redirection=TRUE",
            "set profile_behavior=3", "set putenv_interface=TRUE", "set reduce_java_signals=FALSE",
            "set remote_64bit_access=TRUE", "set debug_on_error=1", "set debugger_command=\"cobanim mixedlangdebug\"",
            "set core_filename=\"/tmp/core.%p\"", "set core_on_error=3", "set stackdump_on_error=1",
            "set stackdump_filename=\"s.%p\"", "set keisen_white=TRUE", "set dbcs_text_enable_clip=TRUE",
            "set entry_point_mapper_search_order=1",
            "set entry_point_mapper_alias_exists_error=FALSE", "set mfpm_access_cancelled_data=TRUE", "set mfpm_external_data31=TRUE",
        ] {
            assert!(ok(text), "{text}");
        }
        // Values which their pages do not allow (COBRT079), and what a page leaves open.
        for text in [
            "set signal_regime(0)=0", "set signal_regime=0", "set signal_regime(15)=3", "set mfpm_logging=TRUE", "set mfpm_logging(3)=TRUE",
            "set shared_memory_segment_size=8191", "set memory_strategy=0x100", "set core_on_error=4", "set debugger_command=cobanim",
            "set profile_behavior=4",
        ] {
            assert!(wrong(text), "{text}");
        }
        assert!(refused("set memory_strategy=0x40000001", unix));
        // core_on_error 1 and 2 end the process without closing the files; 129 to 131 are for Windows (HRRTRHRTCF0M).
        assert!(refused("set core_on_error=2", unix));
        assert!(refused("set core_on_error=131", unix));
        assert!(parse("set core_on_error=131", p, Some(true)).is_ok());
        assert!(refused("set core_on_error=130", Some(true)));
        // Only their defaults, by platform where it differs (HRRTRHRTCF05), or none with no default which can be written
        // (HRRTRHRTCF0F).
        assert!(refused("set command_line_linkage=TRUE", None));
        assert!(refused("set command_line_linkage=TRUE", Some(true)));
        assert!(ok("set strict_file_locking=TRUE"));
        for tuner in [
            "acu_library=TRUE", "ansi_input_mode=TRUE", "arguments_are_initial=TRUE", "entry_point_mapper=TRUE",
            "error_on_duplicate_entry_point=TRUE", "intra_process_record_locking=FALSE", "screen_cols=80",
            "screen_lines=25", "strict_file_locking=FALSE",
        ] {
            assert!(refused(&format!("set {tuner}"), unix), "{tuner}");
        }
        // COBRT079 (HRERRHRERR1T): the line, the value, the kind of value.
        assert!(wrong("set current_day=32"));
        assert!(wrong("set environment_mapper=yes"));
        assert!(wrong("set filename_quote_char=ab"));
        assert!(wrong("sett x=1"));
        assert!(wrong("set lock_mode"));
        assert!(wrong(&format!("set lock_mode=2 {}", "#".repeat(80))));
        assert!(wrong("set lock_mode=08"));
        // cobconfig_error_report FALSE leaves out what is wrong after it (HRRTRHRTCF04).
        assert!(wrong("set current_day=32\nset cobconfig_error_report=FALSE"));
        assert!(parse("set cobconfig_error_report=FALSE\nset current_day=32\nset current_day=5", p, unix).is_ok_and(|c| c.warp.day == Some(5)));
        // setenv only on UNIX; the mapper only on Windows; a tuner in other letters.
        assert!(refused("setenv a b", Some(true)));
        assert!(refused("setenv a b", None));
        assert!(refused("set environment_mapper=TRUE", unix));
        assert!(refused("set environment_mapper=TRUE", None));
        assert!(parse("set environment_mapper=TRUE", p, Some(true)).is_ok_and(|c| c.mapper));
        assert!(refused("set Environment_Mapper=TRUE", Some(true)));
    }

    /// The tuners of 11.0 whose other value their pages tell the purpose of, not what the run then gives: the points
    /// URR045 (command_line_linkage, HRRTRHRTCF05), URR046 (entry_point_mapper, HRRTRHRTCF1E), URR047
    /// (error_on_duplicate_entry_point, HRRTRHRTCF1T), URR048 (intra_process_record_locking, HRRTRHRTCF0S), URR049
    /// (strict_file_locking, GUID-0DC41FD2), URR050 (filename_quote_char NUL, HRRTRHRTCF11), URR051 (arguments_are_initial
    /// TRUE, HRRTRHRTCF0P), URR052 (screen_cols, HRRTRHRTCF0F) and URR053 (screen_lines, HRRTRHRTCF0G), refused with their
    /// codes at the default level and at one which would take a value, which none records (ledgers T0528, T0543). Their
    /// defaults are taken.
    #[test]
    fn points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11() {
        let p = Path::new("c.cfg");
        for (text, windows, code) in [
            ("set command_line_linkage=FALSE", Some(false), "URR045"),
            ("set command_line_linkage=TRUE", Some(true), "URR045"),
            ("set entry_point_mapper=TRUE", Some(false), "URR046"),
            ("set error_on_duplicate_entry_point=TRUE", Some(false), "URR047"),
            ("set intra_process_record_locking=FALSE", Some(false), "URR048"),
            ("set strict_file_locking=FALSE", Some(false), "URR049"),
            ("set filename_quote_char=\"\\0\"", Some(false), "URR050"),
            ("set arguments_are_initial=TRUE", Some(false), "URR051"),
            ("set screen_cols=80", Some(false), "URR052"),
            ("set screen_cols=0", Some(true), "URR052"),
            ("set screen_lines=25", Some(false), "URR053"),
            ("set screen_lines=0", Some(true), "URR053"),
        ] {
            for edition in [Edition::Later, Edition::Underscored] {
                let r = super::parse(text, p, windows, edition, &Policy::default()).unwrap_err();
                assert!(r.starts_with(&format!("not supported: the line {text:?}")) && r.contains(code) && !r.contains(" was asked, but "), "{text}: {r}");
                for level in [Level::Measured, Level::Unguaranteed] {
                    let r = super::parse(text, p, windows, edition, &Policy::all(level)).unwrap_err();
                    assert!(r.starts_with("not supported") && r.contains(code) && r.contains(match level {
                        Level::Measured => "measured was asked, but no source may be measured for MF; no level accepts it",
                        _ => "unguaranteed was asked, but no choice is recorded; no level accepts it",
                    }), "{text} {level:?}: {r}");
                }
            }
        }
        for text in [
            "set command_line_linkage=TRUE", "set entry_point_mapper=FALSE", "set error_on_duplicate_entry_point=FALSE",
            "set intra_process_record_locking=TRUE", "set strict_file_locking=TRUE", "set filename_quote_char='|'",
        ] {
            assert!(super::parse(text, p, Some(false), Edition::Later, &Policy::default()).is_ok(), "{text}");
        }
        // The others taken only with their defaults are not done here, and no points: acu_library (GUID-DD639017) and
        // ansi_input_mode (HRRTRHRTCF03), whose pages tell what TRUE does.
        for text in ["set acu_library=TRUE", "set ansi_input_mode=TRUE"] {
            let r = super::parse(text, p, Some(false), Edition::Later, &Policy::all(Level::Unguaranteed)).unwrap_err();
            assert!(r.starts_with(&format!("not supported: the line {text:?}")) && r.contains("not done here") && !r.contains("URR0"), "{r}");
        }
        for text in ["set acu_library=FALSE", "set ansi_input_mode=FALSE", "set arguments_are_initial=FALSE"] {
            assert!(super::parse(text, p, Some(false), Edition::Later, &Policy::default()).is_ok(), "{text}");
        }
    }

    /// command_line_accept (HRRTRHRTCF0R): the first ACCEPT or READ from the standard input takes the command line,
    /// those after it of the same program or opening the input (Passing the Command Line, Micro Focus COBOL for UNIX,
    /// MPE/iX 5.0); where the pages do not agree, refused.
    #[test]
    fn command_line_accept() {
        assert!(parse("set command_line_accept=TRUE", Path::new("c"), Some(false)).is_ok_and(|c| c.command_line_accept));
        assert!(!Configuration::default().command_line_accept);
        let (a, b) = (Taker::Accept { program: 0 }, Taker::Accept { program: 1 });
        let (r, r2, s) = (Taker::Read { file: 0, opening: 1 }, Taker::Read { file: 0, opening: 2 }, Taker::Read { file: 1, opening: 1 });
        let refused = |r: Result<bool, String>| matches!(r, Err(e) if e.starts_with("not supported") && e.contains("HRRTRHRTCF0R"));
        // FALSE, the default: the input.
        let mut first = FirstInput::default();
        assert_eq!(first.takes_command_line(false, a, false), Ok(false));
        assert_eq!(first.takes_command_line(false, r, false), Ok(false));
        // The first ACCEPT, then those of the same program.
        let mut first = FirstInput::default();
        assert_eq!(first.takes_command_line(true, a, false), Ok(true));
        assert_eq!(first.takes_command_line(true, a, false), Ok(false));
        assert!(refused(first.takes_command_line(true, b, false)));
        assert!(refused(first.takes_command_line(true, r, true)));
        // The first READ of a line sequential file, then those of the same opening.
        let mut first = FirstInput::default();
        assert_eq!(first.takes_command_line(true, r, true), Ok(true));
        assert_eq!(first.takes_command_line(true, r, true), Ok(false));
        assert!(refused(first.takes_command_line(true, r2, true)));
        assert!(refused(first.takes_command_line(true, s, true)));
        assert!(refused(first.takes_command_line(true, a, false)));
        // A file which is not line sequential.
        assert!(refused(FirstInput::default().takes_command_line(true, r, false)));
    }

    /// mainframe_floating_point (HRRTRHRTCF1I) and the environment variable MAINFRAME_FLOATING_POINT, which wins over it
    /// (HRRTRHRTCF1I, HCOMCMFLTPRUNNING): `true` asks for the hexadecimal format of IBM, which is refused, as no page
    /// tells how the run computes with it (HCOMCMFLTPEVAR, HCOMCMFLTPS010); any other value is IEEE (HCOMCMFLTPS006,
    /// HCOMCMFLTPS007), which the rules of Micro Focus give (HRCDRHCDIRBD); `setenv` of the file wins over the
    /// environment (HRRTRHRTCF01).
    #[test]
    fn mainframe_floating_point() {
        let read = |p: &Path| match p.to_str() {
            Some("on") => Ok("set mainframe_floating_point=TRUE".to_string()),
            Some("off") => Ok("set mainframe_floating_point=FALSE".to_string()),
            Some("setenv") => Ok("set mainframe_floating_point=TRUE\nsetenv MAINFRAME_FLOATING_POINT false".to_string()),
            Some("setenv-true") => Ok("setenv MAINFRAME_FLOATING_POINT true".to_string()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        };
        let run_of = |native: NativeFloats, file: Option<&'static str>, variable: Option<&'static str>| {
            let found = move |n: &str| match n {
                "COBCONFIG" => file.map(Into::into),
                "MAINFRAME_FLOATING_POINT" => variable.map(Into::into),
                _ => None,
            };
            load(Some(false), Edition::Later, native, &found, &read, at(2026, 12, 19, 10, 0, 0))
        };
        let run = |file: Option<&'static str>, variable: Option<&'static str>| run_of(NativeFloats::None, file, variable);
        let refused = |r: Result<Configuration, String>, page: &str| matches!(r, Err(e) if e.starts_with("not supported") && e.contains(page));
        assert!(parse("set mainframe_floating_point=TRUE", Path::new("c"), Some(false)).is_ok_and(|c| c.mainframe_floats));
        // The defaults: FALSE, and no variable.
        assert!(run(None, None).is_ok_and(|c| !c.mainframe_floats));
        assert!(run(Some("off"), None).is_ok());
        // The tuner TRUE, with no variable to win over it.
        assert!(refused(run(Some("on"), None), "HRRTRHRTCF1I"));
        // The variable wins over the tuner, either way.
        assert!(run(Some("on"), Some("false")).is_ok());
        assert!(run(Some("on"), Some("no")).is_ok());
        assert!(refused(run(Some("off"), Some("true")), "HCOMCMFLTPEVAR"));
        assert!(refused(run(None, Some("true")), "HCOMCMFLTPS010"));
        // true in other letters: no page tells whether it is true.
        assert!(refused(run(None, Some("TRUE")), "HCOMCMFLTPS007"));
        assert!(refused(run(None, Some("True")), "HCOMCMFLTPS006"));
        // setenv of the file wins over the environment.
        assert!(run(Some("setenv"), Some("true")).is_ok());
        assert!(refused(run(Some("setenv-true"), Some("false")), "HCOMCMFLTPEVAR"));
    }

    /// NATIVE-FLOATING-POINT (HRCDRHCDIRBD): programs compiled with it are IEEE "MAINFRAME_FLOATING_POINT 環境変数の設定に
    /// 関係なく" (HCOMCMFLTPS002), as the directive overrides the variable (HCOMCMFLTPS007), and so the tuner, which the
    /// variable wins over (HRRTRHRTCF1I). A run of only such programs is not refused for any value; one which has others
    /// too is, as those would be in the hexadecimal format, and the message says so.
    #[test]
    fn native_floating_point_hrcdrhcdirbd() {
        let read = |p: &Path| match p.to_str() {
            Some("on") => Ok("set mainframe_floating_point=TRUE".to_string()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        };
        let run = |native: NativeFloats, file: Option<&'static str>, variable: Option<&'static str>| {
            let found = move |n: &str| match n {
                "COBCONFIG" => file.map(Into::into),
                "MAINFRAME_FLOATING_POINT" => variable.map(Into::into),
                _ => None,
            };
            load(Some(false), Edition::Later, native, &found, &read, at(2026, 12, 19, 10, 0, 0))
        };
        assert_eq!(NativeFloats::of([true, true]), NativeFloats::All);
        assert_eq!(NativeFloats::of([true, false]), NativeFloats::Some);
        assert_eq!(NativeFloats::of([false]), NativeFloats::None);
        assert_eq!(NativeFloats::of([]), NativeFloats::None);
        // All programs with it: neither the variable nor the tuner matters, whatever their letters.
        for variable in [None, Some("true"), Some("TRUE"), Some("false")] {
            assert!(run(NativeFloats::All, Some("on"), variable).is_ok(), "{variable:?}");
            assert!(run(NativeFloats::All, None, variable).is_ok(), "{variable:?}");
        }
        // Some without it: refused as before, naming the directive.
        for r in [run(NativeFloats::Some, None, Some("true")), run(NativeFloats::Some, Some("on"), None)] {
            assert!(matches!(&r, Err(e) if e.starts_with("not supported") && e.contains("compiled without NATIVE-FLOATING-POINT (HRCDRHCDIRBD)")), "{r:?}");
        }
        assert!(matches!(run(NativeFloats::None, None, Some("true")), Err(e) if !e.contains("NATIVE-FLOATING-POINT")));
        // And IEEE asked for: no matter which programs have it.
        assert!(run(NativeFloats::Some, None, Some("false")).is_ok());
    }

    /// COBCONFIG, or else $COBDIR/etc/cobconfig on UNIX (14.2 of cyconf) and $COBDIR\cobopt.cfg on Windows (3.5.3 of
    /// fhname of Net Express 3.1); one which is not there is no error (HRRTRHRTCF01).
    #[test]
    fn where_the_file_is() {
        let read = |p: &Path| match p.to_str() {
            Some("/cob/etc/cobconfig" | "c:\\cob\\cobopt.cfg" | "mine") => Ok("set lock_mode=2".to_string()),
            Some("locked") => Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        };
        let env = |pairs: &'static [(&'static str, &'static str)]| move |n: &str| pairs.iter().find(|(k, _)| *k == n).map(|(_, v)| (*v).into());
        let path = |windows, pairs| file(windows, Edition::Later, &env(pairs), &read).map(|f| f.map(|(p, _)| p.display().to_string()));
        assert_eq!(path(Some(false), &[("COBCONFIG", "mine"), ("COBDIR", "/cob")]), Ok(Some("mine".into())));
        assert_eq!(path(Some(false), &[("COBCONFIG", "gone")]), Ok(None));
        assert!(path(Some(false), &[("COBCONFIG", "locked")]).is_err());
        assert_eq!(path(Some(false), &[("COBDIR", "/cob")]), Ok(Some("/cob/etc/cobconfig".into())));
        assert_eq!(path(Some(true), &[("COBDIR", "c:\\cob")]), Ok(Some("c:\\cob\\cobopt.cfg".into())));
        assert_eq!(path(None, &[("COBDIR", "/elsewhere")]), Ok(None));
        assert!(matches!(path(None, &[("COBDIR", "/cob")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert_eq!(path(Some(false), &[]), Ok(None));
    }

    /// A COBDIR with several paths: no page tells whether the file is looked for in each of them (14.2 of cyconf, Server
    /// Express 4.0 SP2; 3.5.3 of fhname, Net Express 3.1; p. 19 of B2433-90046), so the run is refused where one of them
    /// has it, and else it is as without the file.
    #[test]
    fn a_cobdir_with_several_paths_bb243390046_15153_19() {
        let path = |windows: Option<bool>, edition: Edition, list: &str, there: &str| {
            let read = |p: &Path| match p.to_str() {
                Some(p) if p == there || p == "mine" => Ok("set lock_mode=2".to_string()),
                _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
            };
            let env = |n: &str| (n == "COBDIR").then(|| list.into());
            let named = |n: &str| match n {
                "COBDIR" => Some(list.into()),
                "COBCONFIG" => Some("mine".into()),
                _ => None,
            };
            // The variable which names it comes first.
            if edition != Edition::Underscored {
                assert_eq!(file(windows, edition, &named, &read).map(|f| f.map(|(p, _)| p)), Ok(Some("mine".into())), "{list}");
            }
            file(windows, edition, &env, &read).map(|f| f.map(|(p, _)| p.display().to_string()))
        };
        use Edition::*;
        let refused = [
            (Some(true), Later, "c:\\a;c:\\cob", "c:\\cob\\cobopt.cfg", "COBCONFIG"),
            (Some(true), Underscored, "c:\\a;c:\\cob", "c:\\a\\cobopt.cfg", "COBCONFIG_"),
            (Some(false), Later, "/a:/cob", "/cob/etc/cobconfig", "COBCONFIG"),
            (Some(false), Underscored, "/a:/cob", "/a/etc/cobconfig", "COBCONFIG"),
            (Some(false), Cobol32, "/a:/cob", "/cob/cobconfig", "COBCONFIG"),
            (Some(true), Cobol32, "c:\\a;c:\\cob", "c:\\cob/cobconfig", "COBCONFIG"),
            (Some(false), Level10, "/a:/cob", "/cob/cobconfig", "COBCONFIG"),
            (Some(true), Level10, "c:\\a;c:\\cob", "c:\\cob/cobconfig", "COBCONFIG"),
            (None, Later, "/a:/cob", "/cob/etc/cobconfig", "COBCONFIG"),
            (None, Later, "c:\\a;c:\\cob", "c:\\cob\\cobopt.cfg", "COBCONFIG"),
            (None, Underscored, "/a:/cob", "/cob/etc/cobconfig", "COBCONFIG_ on Windows, COBCONFIG on UNIX"),
        ];
        for (windows, edition, list, there, variable) in refused {
            let told = path(windows, edition, list, there).unwrap_err();
            let begins = format!("not supported: COBDIR has several paths, {list}, and there is {there}, but no page tells");
            assert!(told.starts_with(&begins) && told.ends_with(&format!(": name it in {variable}")), "{told}");
            assert_eq!(path(windows, edition, list, "/elsewhere"), Ok(None), "{list}");
        }
        // Quotes around the paths of Windows.
        assert_eq!(path(Some(true), Later, "\"c:\\my a\";\"c:\\cob\"", "/elsewhere"), Ok(None));
        assert!(path(Some(true), Later, "\"c:\\my a\";\"c:\\cob\"", "c:\\cob\\cobopt.cfg").is_err());
        // One path alone in quotes: a file which is there counts.
        assert_eq!(path(Some(true), Later, "\"c:\\my a\"", "/elsewhere"), Ok(None));
        assert_eq!(path(Some(true), Later, "\"c:\\my a\"", "c:\\my a\\cobopt.cfg"), Ok(Some("c:\\my a\\cobopt.cfg".into())));
        // The file of another platform or version is none.
        assert_eq!(path(Some(false), Later, "/a:/cob", "/cob/cobconfig"), Ok(None));
        assert_eq!(path(Some(false), Cobol32, "/a:/cob", "/cob/etc/cobconfig"), Ok(None));
        assert_eq!(path(Some(true), Later, "c:\\a;c:\\cob", "c:\\cob/etc/cobconfig"), Ok(None));
    }

    /// Enterprise Developer and Visual COBOL 2.1 to 5.0 name the file by COBCONFIG_ on Windows and by COBCONFIG on UNIX
    /// ("COBCONFIG_ (Windows) または COBCONFIG (UNIX)", HRRTRHRTCF01 of Visual COBOL 2.3 Update 2 and of Enterprise
    /// Developer 5.0), 6.0 on by COBCONFIG on both (HRRTRHRTCF01 of Enterprise Developer 6.0); COBCONFIG on Windows at
    /// 2.1 to 5.0 is refused, as no page tells which wins and it can give an error (HODD00COMP).
    #[test]
    fn where_the_file_of_2_1_to_5_0_is_hrrtrhrtcf01() {
        let read = |p: &Path| match p.to_str() {
            Some("mine" | "/cob/etc/cobconfig" | "c:\\cob\\cobopt.cfg") => Ok("set lock_mode=2".to_string()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        };
        let env = |pairs: &'static [(&'static str, &'static str)]| move |n: &str| pairs.iter().find(|(k, _)| *k == n).map(|(_, v)| (*v).into());
        let path = |windows, version: &str, pairs| file(windows, Edition::of(Some(version)), &env(pairs), &read).map(|f| f.map(|(p, _)| p.display().to_string()));
        for version in ["VC-2.1", "VC-2.3", "VC-2.3-U2", "LEVEL-16", "LEVEL-18", "VC-3.0", "VC-5.0", "LEVEL-20"] {
            assert_eq!(Edition::of(Some(version)), Edition::Underscored, "{version}");
        }
        for version in ["VC-6.0", "LEVEL-21", "VC-11.0", "LEVEL-15", "SX-4.0-SP2", "NE-5.0"] {
            assert_eq!(Edition::of(Some(version)), Edition::Later, "{version}");
        }
        let windows = Some(true);
        assert_eq!(path(windows, "VC-2.3", &[("COBCONFIG_", "mine")]), Ok(Some("mine".into())));
        let both = path(windows, "VC-2.3", &[("COBCONFIG_", "mine"), ("COBCONFIG", "other")]);
        assert!(matches!(&both, Err(r) if r.contains("HRRTRHRTCF01") && r.contains("HODD00COMP") && r.ends_with("while COBCONFIG_ is set too")), "{both:?}");
        let plain = path(windows, "VC-2.3", &[("COBCONFIG", "mine")]);
        assert!(matches!(&plain, Err(r) if r.starts_with("not supported: COBCONFIG is set") && r.ends_with("(HODD00COMP)")), "{plain:?}");
        // Without it, where the later ones look; 6.0 reads COBCONFIG.
        assert_eq!(path(windows, "VC-2.3", &[("COBDIR", "c:\\cob")]), Ok(Some("c:\\cob\\cobopt.cfg".into())));
        assert_eq!(path(windows, "VC-6.0", &[("COBCONFIG", "mine")]), Ok(Some("mine".into())));
        assert_eq!(path(windows, "VC-6.0", &[("COBCONFIG_", "mine")]), Ok(None));
        // UNIX: COBCONFIG, else $COBDIR/etc/cobconfig.
        let unix = Some(false);
        assert_eq!(path(unix, "VC-2.3", &[("COBCONFIG", "mine"), ("COBCONFIG_", "other")]), Ok(Some("mine".into())));
        assert_eq!(path(unix, "VC-2.3", &[("COBDIR", "/cob")]), Ok(Some("/cob/etc/cobconfig".into())));
        // Where the platform is not known, either variable is refused.
        assert!(matches!(path(None, "VC-2.3", &[("COBCONFIG", "mine")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert!(matches!(path(None, "VC-2.3", &[("COBCONFIG_", "mine")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert_eq!(path(None, "VC-2.3", &[]), Ok(None));
    }

    /// COBOL 3.2 reads COBCONFIG, or else "$COBDIR/cobconfig if COBCONFIG is undefined" (ch 26, p. 19 of the System
    /// Reference Vol 2, B2433-90046, Issue 2 April 1994: BB243390046.15153/19), not $COBDIR/etc/cobconfig, which
    /// Object COBOL 4.1 and after read (14.2 of cyconf); its book is of UNIX, so on Windows a file there is refused.
    /// Level 10 alone (MF:LEVEL-10) is 3.2 or Object COBOL 4.1: refused where the two files are not the same.
    #[test]
    fn where_the_file_of_cobol_3_2_is_bb243390046_15153_19() {
        let read = |p: &Path| match p.to_str() {
            Some("/cob/cobconfig" | "/both/cobconfig" | "/both/etc/cobconfig" | "/old/etc/cobconfig" | "mine") => Ok("set lock_mode=2".to_string()),
            Some("c:\\win\\cobopt.cfg") => Ok("set lock_mode=2".to_string()),
            _ => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        };
        let env = |pairs: &'static [(&'static str, &'static str)]| move |n: &str| pairs.iter().find(|(k, _)| *k == n).map(|(_, v)| (*v).into());
        let path = |windows, edition, pairs| file(windows, edition, &env(pairs), &read).map(|f| f.map(|(p, _)| p.display().to_string()));
        assert_eq!(Edition::of(Some("COBOL-3.2")), Edition::Cobol32);
        assert_eq!(Edition::of(Some("LEVEL-10")), Edition::Level10);
        assert_eq!(Edition::of(Some("OC-4.1")), Edition::Later);
        assert_eq!(Edition::of(None), Edition::Later);
        let unix = Some(false);
        assert_eq!(path(unix, Edition::Cobol32, &[("COBDIR", "/cob")]), Ok(Some("/cob/cobconfig".into())));
        assert_eq!(path(unix, Edition::Later, &[("COBDIR", "/cob")]), Ok(None));
        assert_eq!(path(unix, Edition::Cobol32, &[("COBDIR", "/old")]), Ok(None));
        assert_eq!(path(unix, Edition::Cobol32, &[("COBCONFIG", "mine"), ("COBDIR", "/cob")]), Ok(Some("mine".into())));
        // Level 10: the same file, or none, in both places.
        assert_eq!(path(unix, Edition::Level10, &[("COBDIR", "/none")]), Ok(None));
        assert_eq!(path(unix, Edition::Level10, &[("COBDIR", "/both")]), Ok(Some("/both/etc/cobconfig".into())));
        for folder in ["/cob", "/old"] {
            let pairs: &'static [(&'static str, &'static str)] = if folder == "/cob" { &[("COBDIR", "/cob")] } else { &[("COBDIR", "/old")] };
            assert!(matches!(path(unix, Edition::Level10, pairs), Err(r) if r.contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1")), "{folder}");
        }
        // Not on UNIX.
        assert!(matches!(path(Some(true), Edition::Cobol32, &[("COBDIR", "c:\\win")]), Err(r) if r.contains("that of UNIX")));
        assert_eq!(path(Some(true), Edition::Cobol32, &[("COBDIR", "c:\\none")]), Ok(None));
        assert!(matches!(path(None, Edition::Cobol32, &[("COBDIR", "/cob")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        // Level 10 alone on Windows, where 3.2 is not told, and where the platform is not known.
        assert!(matches!(path(Some(true), Edition::Level10, &[("COBDIR", "c:\\win")]), Err(r) if r.contains("that of UNIX") && r.contains("level 10 is 3.2 or Object COBOL 4.1: name the product, as MF:OC-4.1")));
        assert_eq!(path(Some(true), Edition::Level10, &[("COBDIR", "c:\\none")]), Ok(None));
        assert!(matches!(path(None, Edition::Level10, &[("COBDIR", "/old")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert!(matches!(path(None, Edition::Level10, &[("COBDIR", "/cob")]), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert_eq!(path(None, Edition::Level10, &[("COBDIR", "/none")]), Ok(None));
    }

    /// `setenv` values "override values already set in the environment" (p. 19 of B2433-90046): those which had another
    /// value are kept, for the file-name mapping of 3.2, which looks at dd_ environment variables first (ch 11, p. 51 of
    /// B2433-90044: BB243390044.15145/51).
    #[test]
    fn overridden_by_setenv_bb243390044_15145_51() {
        let read = |_: &Path| -> std::io::Result<String> { Ok("setenv dd_A x\nsetenv dd_B y\nsetenv dd_C z\n".to_string()) };
        let found = |n: &str| -> Option<std::ffi::OsString> { match n {
            "COBCONFIG" => Some("c".into()),
            "dd_A" => Some("other".into()),
            "dd_B" => Some("y".into()),
            _ => None,
        } };
        let c = load(Some(false), Edition::Cobol32, NativeFloats::None, &found, &read, at(2026, 12, 25, 12, 0, 0)).unwrap();
        assert_eq!(c.overridden, ["dd_A"]);
    }

    /// current_year to current_second, datewarp_dynamic and timewarp_dynamic (HRRTRHRTCF0T, HRRTRHRTCF1A, HRRTRHRTCF1D,
    /// HRRTRHRTCF1N): what is set, with the rest from the clock, or a clock which starts there.
    #[test]
    fn date_and_time_of_the_configuration() {
        let p = Path::new("c.cfg");
        let warp = |text: &str, start: Now| parse(text, p, Some(false)).and_then(|c| c.warp.started(start));
        let start = at(2026, 12, 19, 10, 0, 0);
        let w = warp("set current_year=1999\nset current_month=12\nset current_day=31", start).unwrap();
        assert_eq!(w.apply(at(2026, 12, 20, 11, 5, 6)), at(1999, 12, 31, 11, 5, 6));
        let w = warp("set current_hour=23\nset current_minute=59\nset current_second=58", start).unwrap();
        assert_eq!(w.apply(at(2026, 12, 20, 11, 5, 6)), at(2026, 12, 20, 23, 59, 58));
        // Going on from where it is set, from when the run starts.
        let w = warp("set current_hour=23\nset current_minute=59\nset current_second=50\nset timewarp_dynamic=TRUE", start).unwrap();
        assert_eq!(w.apply(at(2026, 12, 19, 10, 0, 20)), at(2026, 12, 20, 0, 0, 10));
        let w = warp("set current_year=2000\nset current_month=2\nset current_day=28\nset datewarp_dynamic=TRUE", start).unwrap();
        assert_eq!(w.apply(at(2026, 12, 20, 10, 0, 0)), at(2000, 2, 29, 10, 0, 0));
        // Not a date with every clock; a date which goes on and a time which does not.
        assert!(matches!(warp("set current_day=31", start), Err(r) if r.contains("no date")));
        assert!(warp("set current_day=28", start).is_ok());
        assert!(matches!(warp("set current_month=2\nset current_day=29", start), Err(r) if r.contains("no date")));
        assert!(warp("set current_year=2000\nset current_month=2\nset current_day=29", start).is_ok());
        assert!(matches!(warp("set current_day=1\nset current_hour=1\nset datewarp_dynamic=TRUE", start), Err(r) if r.contains("HRRTRHRTCF1N")));
        // A clock which goes on, without what it starts from: none.
        assert_eq!(warp("set datewarp_dynamic=TRUE", start).unwrap().apply(start), start);
    }
}
