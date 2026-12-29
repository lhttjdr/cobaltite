//! [MF] Which procedure of filename mapping, and which run-time configuration file, a version has: the run-time system of
//! cobaltite-runtime does them. A level alone is here no release for which it stands: it can be any of its products, and what
//! these do differently is refused.

use crate::Rules;

/// Which procedure of filename mapping a version of Micro Focus has, by the pages of that version. They differ in
/// three ways:
///
/// - Every element of the name is mapped ("This procedure is then repeated for the next element in the filename":
///   fhname of Server Express 4.0 SP2, 5.0 and 5.1 WrapPack 2, of Net Express 5.0 and 5.1 WrapPack 1, and
///   BKFHFHNAMEU002 of Enterprise Developer 3.0 to 11.0), or only the first (fhname of Server Express 1.0 and 2.0,
///   of Net Express 3.0, 3.1 and 4.0, and the Japanese one of Server Express 2.2, which those of 4.0, 5.0 and 5.1 copy).
/// - `DD_` as well as `dd_` (mgfile of Server Express 4.0 SP2, BKFHFHNAMEU002), or only `dd_` (each fhname).
/// - `.` written `_` in the name of the variable ("you must replace the "." with the underscore character": fhname
///   of Server Express 1.0 and 2.0, and 2.3 of Object COBOL 4.1); not in those of Net Express, nor from Server
///   Express 4.0 SP2 on.
///
/// Object COBOL 4.1 has a procedure of its own (2.3 of fhname). A version whose pages do not tell which it has gets
/// all that it can have, and a name is refused where they give different files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MappingVersion {
    /// Every element, with `dd_` and `DD_`: the last version, level 13 on, Server Express 4.0 SP2 and 5.0, Net
    /// Express 5.0 and 5.1. Levels 16 to 18 too (Enterprise Developer and Visual COBOL 2.1 to 2.3 Update 2): the
    /// same procedure is on ファイル名マッピング (BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2, and `BKFHFHNAME` of
    /// Enterprise Developer 2.1 to 2.3 Update 1, for Windows); `DD_` is named for Windows (HRENRHENVV01 of 2.1 to 2.3
    /// Update 2), and its order after `dd_` is that of mgfile of Server Express 4.0 SP2.
    #[default]
    EveryElement,
    /// [`MappingVersion::EveryElement`], but COBDATA is "システムで使用するために予約されています" on Windows (HRENRHENVV01
    /// of 2.1 to 2.2 Update 2), see `reserved_cobdata` of cobaltite-runtime: Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2,
    /// and levels 16 to 18 without a product (18 is 2.2 Update 2 or 2.3).
    ReservedCobdata,
    /// Net Express 3.0, 3.1 and 4.0: the first element, `dd_`.
    NetExpress,
    /// Server Express 2.0 and 2.2: the first element, `dd_`, `.` written `_`.
    ServerExpress,
    /// Level 11 without its product: Net Express 3.0 and 3.1 on Windows, Server Express 2.0 and 2.2 on UNIX.
    Level11,
    /// Level 12 without its product: Net Express 4.0 and 5.0 and 5.1 on Windows, Server Express 4.0 SP1, 4.0 SP2
    /// and 5.0 on UNIX.
    Level12,
    /// Server Express 4.0 SP1, whose page is on no mirror: that of 2.2 or that of 4.0 SP2.
    ServerExpress40Sp1,
    /// Object COBOL 4.1, level 10 (2.3 of fhname).
    ObjectCobol,
    /// COBOL 3.2, level 10: its own procedure (ch 11, p. 51 of the System Reference Vol 1, B2433-90044, Issue 2 April
    /// 1994), see `cobol32_path`.
    Cobol32,
    /// Level 10 without its product: COBOL 3.2 or Object COBOL 4.1, refused where the two give different files.
    Level10,
    /// Levels 1 to 9, whose pages are not here: any of them.
    Older,
}

impl MappingVersion {
    /// That of `MF:<version>`: `version` is a level, as `LEVEL-12`, or a product, as `NE-4.0`; none is the last.
    pub fn of(version: Option<&str>) -> MappingVersion {
        let Some(version) = version else { return MappingVersion::EveryElement };
        match version.to_ascii_uppercase().as_str() {
            "OC-4.1" => MappingVersion::ObjectCobol,
            "COBOL-3.2" => MappingVersion::Cobol32,
            "NE-3.0" | "NE-3.1" | "NE-4.0" => MappingVersion::NetExpress,
            "SX-2.0" | "SX-2.2" => MappingVersion::ServerExpress,
            "SX-4.0-SP1" => MappingVersion::ServerExpress40Sp1,
            "SX-4.0-SP2" | "NE-5.0" | "SX-5.0" | "NE-5.1" => MappingVersion::EveryElement,
            "VC-2.3" | "VC-2.3-U1" | "VC-2.3-U2" => MappingVersion::EveryElement,
            _ => match crate::micro_focus_level(version) {
                Some(1..=9) => MappingVersion::Older,
                Some(10) => MappingVersion::Level10,
                Some(11) => MappingVersion::Level11,
                Some(12) => MappingVersion::Level12,
                Some(16..=18) => MappingVersion::ReservedCobdata,
                _ => MappingVersion::EveryElement,
            },
        }
    }

    /// Whether the pages of the version tell that OPEN looks at the other files of the same run unit: the Sharing Mode of Net
    /// Express 3.0 and Server Express 1.0 on (lrcpro; HRLHLHCPRO01U019). COBOL 3.2 and Object COBOL 4.1 do not look at them
    /// on UNIX (`same_proc_excl_detection`, FALSE by default), and of older levels no page is here. See
    /// `one_path` of cobaltite-runtime.
    pub fn looks_at_one_path(self) -> bool {
        !matches!(self, MappingVersion::ObjectCobol | MappingVersion::Cobol32 | MappingVersion::Level10 | MappingVersion::Older)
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
    /// That of `MF:<version>`, as [`MappingVersion::of`] tells it.
    pub fn of(version: Option<&str>) -> Edition {
        match MappingVersion::of(version) {
            MappingVersion::Cobol32 => Edition::Cobol32,
            MappingVersion::Level10 => Edition::Level10,
            _ if version.and_then(crate::micro_focus_level).is_some_and(|l| (16..=20).contains(&l)) => Edition::Underscored,
            _ => Edition::Later,
        }
    }
}

impl Rules {
    fn version_of_micro_focus(&self) -> Option<&str> {
        self.syntax.as_deref()?.strip_prefix("MF:")
    }

    /// [MF] How the name of a file is mapped.
    pub fn file_name_mapping(&self) -> MappingVersion {
        MappingVersion::of(self.version_of_micro_focus())
    }

    /// [MF] Whose run-time configuration file it is.
    pub fn configuration_edition(&self) -> Edition {
        Edition::of(self.version_of_micro_focus())
    }
}
