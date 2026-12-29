//! Every directive of the alphabetical list of Visual COBOL 11.0 (HRCDRHCDIR0W), 277 pages of the Japanese
//! manual, as `cobaltite check --dialect MF --directives` took it on 2026-12-19: its bare form, its NO form,
//! a value which its page names and every value which a list of its parameters names. Each line is a
//! directive and the ID of its page: whether it is refused whole (all but its NO form), partly (some values or its NO form),
//! or accepted, with the forms which are refused and those which are accepted. Every refused form has a reason;
//! what the reasons are is in the tests of `options.rs` and in docs/dialects/compatibility/options.md ("Options in the source").

use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::{Dialect, Rules};
use Verdict::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Whole,
    Partly,
    Accepted,
}

#[rustfmt::skip]
const DIRECTIVES: &[(&str, &str, Verdict, &[&str], &[&str])] = &[
    ("HRCDRHCDIR0Z", "LINKALIAS", Partly, &["LINKALIAS", r#"LINKALIAS"PARAMDISJOINT""#, r#"LINKALIAS"NONE""#], &[r#"LINKALIAS"ALL""#]),
    ("HRCDRHCDIR10", "ACCEPTREFRESH", Accepted, &[], &["ACCEPTREFRESH", "NOACCEPTREFRESH"]),
    ("HRCDRHCDIR11", "ACTUAL-PARAMS", Whole, &["ACTUAL-PARAMS", r#"ACTUAL-PARAMS"X""#], &["NOACTUAL-PARAMS"]),
    ("HRCDRHCDIR12", "ADDRSV", Accepted, &[], &[r#"ADDRSV"HALT""#]),
    ("HRCDRHCDIR13", "ADDSYN", Accepted, &[], &[r#"ADDSYN"STOP" = "HALT""#]),
    ("HRCDRHCDIR14", "ALIGN", Accepted, &[], &["ALIGN", r#"ALIGN"8 OPT""#, r#"ALIGN"OPT""#]),
    ("HRCDRHCDIR15", "ALPHASTART", Partly, &["ALPHASTART", r#"ALPHASTART"256""#], &[r#"ALPHASTART"1""#, r#"ALPHASTART"0""#, r#"ALPHASTART"2""#]),
    ("HRCDRHCDIR16", "ALTER", Accepted, &[], &["ALTER", "NOALTER"]),
    ("HRCDRHCDIR17", "ANIM", Accepted, &[], &["ANIM", "NOANIM"]),
    ("HRCDRHCDIR18", "ANS85", Partly, &["NOANS85", r#"ANS85"SYNTAX""#], &["ANS85"]),
    ("HRCDRHCDIR19", "APOST", Accepted, &[], &["APOST"]),
    ("HRCDRHCDIR1A", "ARITHMETIC", Accepted, &[], &[r#"ARITHMETIC"MF""#, r#"ARITHMETIC"OSVS""#, r#"ARITHMETIC"ENTCOBOL""#, r#"ARITHMETIC"OS390""#, r#"ARITHMETIC"VSC2""#]),
    ("HRCDRHCDIR1D", "ASSIGN", Accepted, &[], &[r#"ASSIGN"DYNAMIC""#, r#"ASSIGN"EXTERNAL""#]),
    ("HRCDRHCDIR1E", "ASSIGN-PRINTER", Partly, &["ASSIGN-PRINTER"], &["NOASSIGN-PRINTER", "ASSIGN-PRINTER()", r#"ASSIGN-PRINTER"""#, r#"ASSIGN-PRINTER"LPT1""#]),
    ("HRCDRHCDIR1F", "AUTOLOCK", Accepted, &[], &["AUTOLOCK", "NOAUTOLOCK"]),
    ("HRCDRHCDIR1G", "BELL", Accepted, &[], &["BELL", "NOBELL"]),
    ("HRCDRHCDIR1H", "BOUND", Accepted, &[], &["BOUND", "NOBOUND"]),
    ("HRCDRHCDIR1I", "BOUNDOPT", Accepted, &[], &["BOUNDOPT", "NOBOUNDOPT"]),
    ("HRCDRHCDIR1J", "BRIEF", Accepted, &[], &["BRIEF", "NOBRIEF"]),
    ("HRCDRHCDIR1K", "BS2000", Whole, &["BS2000"], &["NOBS2000"]),
    ("HRCDRHCDIR1L", "BWZSTAR", Accepted, &[], &["BWZSTAR", "NOBWZSTAR"]),
    ("HRCDRHCDIR1M", "CALL-RECOVERY", Whole, &["CALL-RECOVERY", r#"CALL-RECOVERY"1""#, r#"CALL-RECOVERY"2""#], &["NOCALL-RECOVERY"]),
    ("HRCDRHCDIR1N", "CALLFH", Partly, &[r#"CALLFH"ACUFH""#, r#"CALLFH"FHREDIR""#, r#"CALLFH"USERFH""#], &["CALLFH", r#"CALLFH"EXTFH""#]),
    ("HRCDRHCDIR1P", "CALLSORT", Partly, &["CALLSORT"], &[r#"CALLSORT"EXTSM""#]),
    ("HRCDRHCDIR1Q", "CANCELLBR", Accepted, &[], &["CANCELLBR", "NOCANCELLBR"]),
    ("HRCDRHCDIR1R", "CASE", Accepted, &[], &["CASE", "NOCASE"]),
    ("HRCDRHCDIR1S", "CHANGE-MESSAGE", Accepted, &[], &["CHANGE-MESSAGE", r#"CHANGE-MESSAGE"1 W""#, r#"CHANGE-MESSAGE"S""#, r#"CHANGE-MESSAGE"E""#, r#"CHANGE-MESSAGE"W""#, r#"CHANGE-MESSAGE"I""#, r#"CHANGE-MESSAGE"N""#, r#"CHANGE-MESSAGE"R""#]),
    ("HRCDRHCDIR1T", "CHARSET", Accepted, &[], &[r#"CHARSET"ASCII""#]),
    ("HRCDRHCDIR1U", "CHECKDIV", Partly, &[r#"CHECKDIV"ILZERO""#], &["CHECKDIV", "NOCHECKDIV", r#"CHECKDIV"ANSI""#, r#"CHECKDIV"ACOS""#]),
    ("HRCDRHCDIR1V", "CHECKNUM", Accepted, &[], &["CHECKNUM", "NOCHECKNUM"]),
    ("HRCDRHCDIR1W", "COBFSTATCONV", Accepted, &[], &["COBFSTATCONV", "NOCOBFSTATCONV"]),
    ("HRCDRHCDIR1X", "COBIDY", Accepted, &[], &["COBIDY", "NOCOBIDY", r#"COBIDY"IDY""#]),
    ("HRCDRHCDIR1Y", "COBOLDIR", Accepted, &[], &["COBOLDIR", "NOCOBOLDIR"]),
    ("HRCDRHCDIR1Z", "COMP", Accepted, &[], &["COMP", "NOCOMP", r#"COMP"BINARY""#, r#"COMP"DISPLAY""#, r#"COMP"PACKED""#, r#"COMP"UNPACKED""#]),
    ("HRCDRHCDIR20", "COMP-5", Accepted, &[], &[r#"COMP-5"2""#, r#"COMP-5"1""#]),
    ("HRCDRHCDIR21", "COMP-6", Accepted, &[], &[r#"COMP-6"2""#, r#"COMP-6"1""#, r#"COMP-6"3""#]),
    ("HRCDRHCDIR23", "CONFIRM", Accepted, &[], &["CONFIRM", "NOCONFIRM"]),
    ("HRCDRHCDIR24", "CONSTANT", Accepted, &[], &["CONSTANT C1 (1)"]),
    ("HRCDRHCDIR26", "CONVSPACE", Accepted, &[], &["CONVSPACE", "NOCONVSPACE"]),
    ("HRCDRHCDIR27", "COPYEXT", Accepted, &[], &[r#"COPYEXT"cbl,CPY""#]),
    ("HRCDRHCDIR28", "COPYLBR", Accepted, &[], &["COPYLBR", "NOCOPYLBR"]),
    ("HRCDRHCDIR29", "COPYLIST", Accepted, &[], &["COPYLIST", "NOCOPYLIST"]),
    ("HRCDRHCDIR2A", "CSI", Partly, &["NOCSI"], &["CSI"]),
    ("HRCDRHCDIR2B", "CURRENCY-SIGN", Accepted, &[], &[r#"CURRENCY-SIGN"36""#, r#"CURRENCY-SIGN"37""#, r#"CURRENCY-SIGN"92""#]),
    ("HRCDRHCDIR2C", "CURRENT-DATE", Partly, &["CURRENT-DATE", r#"CURRENT-DATE"DDMMYY""#], &[r#"CURRENT-DATE"MMDDYY""#]),
    ("HRCDRHCDIR2D", "DATA-CONTEXT", Whole, &["DATA-CONTEXT"], &["NODATA-CONTEXT"]),
    ("HRCDRHCDIR2E", "DATACOMPRESS", Partly, &[r#"DATACOMPRESS"1""#, r#"DATACOMPRESS"3""#], &[r#"DATACOMPRESS"0""#]),
    ("HRCDRHCDIR2F", "DATAMAP", Accepted, &[], &["DATAMAP", "NODATAMAP", r#"DATAMAP"ADDR""#, r#"DATAMAP"OFFSET""#]),
    ("HRCDRHCDIR2G", "DATE", Accepted, &[], &["DATE", "NODATE", r#"DATE"TODAY""#]),
    ("HRCDRHCDIR2H", "DBCHECK", Accepted, &[], &["DBCHECK", "NODBCHECK"]),
    ("HRCDRHCDIR2I", "DBCS", Partly, &["DBCS"], &["NODBCS", r#"DBCS"3""#, r#"DBCS"2""#, r#"DBCS"1""#]),
    ("HRCDRHCDIR2J", "DBSPACE", Accepted, &[], &["DBSPACE", "NODBSPACE", r#"DBSPACE"MIXED""#]),
    ("HRCDRHCDIR2K", "DE-EDIT", Partly, &["DE-EDIT", r#"DE-EDIT"3""#], &[r#"DE-EDIT"1""#, r#"DE-EDIT"2""#]),
    ("HRCDRHCDIR2L", "DEFAULTBYTE", Accepted, &[], &[r#"DEFAULTBYTE"32""#, r#"DEFAULTBYTE"33""#]),
    ("HRCDRHCDIR2M", "DEFAULTCALLS", Partly, &[r#"DEFAULTCALLS"1""#, r#"DEFAULTCALLS"2""#], &["DEFAULTCALLS", "NODEFAULTCALLS", r#"DEFAULTCALLS"0""#, r#"DEFAULTCALLS"1024""#]),
    ("HRCDRHCDIR2N", "DETECT-LOCK", Accepted, &[], &["DETECT-LOCK", "NODETECT-LOCK"]),
    ("HRCDRHCDIR2O", "DG", Whole, &["DG"], &["NODG"]),
    ("HRCDRHCDIR2P", "DIALECT", Accepted, &[], &[r#"DIALECT"MF""#]),
    ("HRCDRHCDIR2S", "DIRECTIVES-IN-COMMENTS", Accepted, &[], &["DIRECTIVES-IN-COMMENTS", "NODIRECTIVES-IN-COMMENTS"]),
    ("HRCDRHCDIR2U", "ECHO", Accepted, &[], &["ECHO", "NOECHO"]),
    ("HRCDRHCDIR2V", "ECHOALL", Accepted, &[], &["ECHOALL", "NOECHOALL"]),
    ("HRCDRHCDIR2Y", "ERRLIST", Accepted, &[], &["ERRLIST", "NOERRLIST", r#"ERRLIST"EMBED""#, r#"ERRLIST"TERSE""#, r#"ERRLIST"END""#, r#"ERRLIST"VERBOSE""#]),
    ("HRCDRHCDIR2Z", "ERRQ", Accepted, &[], &["ERRQ", "NOERRQ"]),
    ("HRCDRHCDIR30", "FASTCALL", Whole, &["FASTCALL"], &["NOFASTCALL"]),
    ("HRCDRHCDIR31", "FASTLINK", Accepted, &[], &["FASTLINK", "NOFASTLINK"]),
    ("HRCDRHCDIR32", "FASTSORT", Partly, &["NOFASTSORT"], &["FASTSORT"]),
    ("HRCDRHCDIR34", "FCDREG", Whole, &["FCDREG"], &["NOFCDREG"]),
    ("HRCDRHCDIR35", "FDCLEAR", Partly, &[r#"FDCLEAR"2""#, r#"FDCLEAR"3""#], &["FDCLEAR", "NOFDCLEAR", r#"FDCLEAR"1""#]),
    ("HRCDRHCDIR36", "FILESHARE", Accepted, &[], &["FILESHARE", "NOFILESHARE"]),
    ("HRCDRHCDIR37", "FILETYPE", Partly, &[r#"FILETYPE"1""#, r#"FILETYPE"3""#, r#"FILETYPE"4""#, r#"FILETYPE"5""#, r#"FILETYPE"6""#, r#"FILETYPE"8""#, r#"FILETYPE"9""#, r#"FILETYPE"10""#, r#"FILETYPE"11""#, r#"FILETYPE"12""#, r#"FILETYPE"13""#, r#"FILETYPE"14""#, r#"FILETYPE"15""#, r#"FILETYPE"16""#, r#"FILETYPE"17""#, r#"FILETYPE"18""#, r#"FILETYPE"19""#, r#"FILETYPE"20""#], &[r#"FILETYPE"0""#, r#"FILETYPE"21""#]),
    ("HRCDRHCDIR38", "FIXOPT", Accepted, &[], &["FIXOPT", "NOFIXOPT"]),
    ("HRCDRHCDIR39", "FLAG", Accepted, &[], &[r#"FLAG"ANS85""#, r#"FLAG"ANS74""#]),
    ("HRCDRHCDIR3A", "FLAGAS", Accepted, &[], &[r#"FLAGAS"S""#, r#"FLAGAS"E""#, r#"FLAGAS"W""#]),
    ("HRCDRHCDIR3C", "FLAGQ", Accepted, &[], &["FLAGQ", "NOFLAGQ"]),
    ("HRCDRHCDIR3D", "FLAGSINEDIT", Accepted, &[], &["FLAGSINEDIT", "NOFLAGSINEDIT"]),
    ("HRCDRHCDIR3E", "FLAGSTD", Accepted, &[], &[r#"FLAGSTD"H""#]),
    ("HRCDRHCDIR3F", "FOLD-CALL-NAME", Partly, &["FOLD-CALL-NAME", r#"FOLD-CALL-NAME"MIXED""#], &["NOFOLD-CALL-NAME", r#"FOLD-CALL-NAME"UPPER""#, r#"FOLD-CALL-NAME"LOWER""#]),
    ("HRCDRHCDIR3G", "FOLD-COPY-NAME", Partly, &["FOLD-COPY-NAME", "FOLDCOPYNAME", r#"FOLD-COPY-NAME"MIXED""#], &["NOFOLD-COPY-NAME", r#"FOLD-COPY-NAME"UPPER""#, r#"FOLD-COPY-NAME"LOWER""#, "FOLDCOPYNAME(LOWER)"]),
    ("HRCDRHCDIR3H", "FORM", Accepted, &[], &["FORM", r#"FORM"60""#, r#"FORM"61""#]),
    ("HRCDRHCDIR3I", "GNT", Accepted, &[], &["GNT", "NOGNT", r#"GNT" source-name .gnt""#]),
    ("HRCDRHCDIR3J", "HIDE-MESSAGE", Accepted, &[], &["HIDE-MESSAGE", r#"HIDE-MESSAGE"1""#]),
    ("HRCDRHCDIR3L", "IBM-MS", Accepted, &[], &["IBM-MS", "NOIBM-MS"]),
    ("HRCDRHCDIR3M", "IBMCOMP", Accepted, &[], &["IBMCOMP", "NOIBMCOMP"]),
    ("HRCDRHCDIR3N", "IDXFORMAT", Partly, &["IDXFORMAT"], &[r#"IDXFORMAT"0""#, r#"IDXFORMAT"1""#, r#"IDXFORMAT"3""#, r#"IDXFORMAT"4""#, r#"IDXFORMAT"5""#, r#"IDXFORMAT"6""#, r#"IDXFORMAT"8""#, r#"IDXFORMAT"9""#, r#"IDXFORMAT"10""#, r#"IDXFORMAT"11""#, r#"IDXFORMAT"12""#, r#"IDXFORMAT"13""#, r#"IDXFORMAT"14""#, r#"IDXFORMAT"15""#, r#"IDXFORMAT"16""#, r#"IDXFORMAT"17""#, r#"IDXFORMAT"18""#, r#"IDXFORMAT"19""#, r#"IDXFORMAT"20""#, r#"IDXFORMAT"21""#]),
    ("HRCDRHCDIR3O", "INDD", Accepted, &[], &["INDD", r#"INDD"SYSIN 80 R""#, r#"INDD"SYSIN""#, "NOINDD"]),
    ("HRCDRHCDIR3P", "INFORETURN", Accepted, &[], &["INFORETURN", r#"INFORETURN"0""#, r#"INFORETURN"1""#]),
    ("HRCDRHCDIR3Q", "INITCALL", Whole, &["INITCALL", r#"INITCALL"MOD1""#, r#"INITCALL"H""#, r#"INITCALL"L""#], &[]),
    ("HRCDRHCDIR3R", "INT", Accepted, &[], &["INT"]),
    ("HRCDRHCDIR3S", "INTDATE", Accepted, &[], &[r#"INTDATE"ANSI""#, r#"INTDATE"LILIAN""#]),
    ("HRCDRHCDIR3T", "INTLEVEL", Accepted, &[], &["INTLEVEL"]),
    ("HRCDRHCDIR3U", "IOCONV", Accepted, &[], &["IOCONV", "NOIOCONV"]),
    ("HRCDRHCDIR3V", "ISO2002", Whole, &["ISO2002", r#"ISO2002"1""#, r#"ISO2002"2""#], &["NOISO2002"]),
    ("HRCDRHCDIR3W", "IXNLSKEY", Whole, &["IXNLSKEY"], &["NOIXNLSKEY"]),
    ("HRCDRHCDIR3X", "IXNUMKEY", Whole, &["IXNUMKEY"], &["NOIXNUMKEY"]),
    ("HRCDRHCDIR3Z", "KEYCHECK", Accepted, &[], &["KEYCHECK", "NOKEYCHECK"]),
    ("HRCDRHCDIR40", "KEYCOMPRESS", Partly, &[r#"KEYCOMPRESS"1""#, r#"KEYCOMPRESS"2""#, r#"KEYCOMPRESS"4""#], &[r#"KEYCOMPRESS"0""#]),
    ("HRCDRHCDIR41", "LINE-COUNT", Accepted, &[], &["LINE-COUNT", "NOLINE-COUNT", r#"LINE-COUNT"1""#, r#"LINE-COUNT"60""#, r#"LINE-COUNT"2""#]),
    ("HRCDRHCDIR42", "LINKCHECK", Accepted, &[], &["LINKCHECK", "NOLINKCHECK"]),
    ("HRCDRHCDIR43", "LIST", Accepted, &[], &["LIST", "NOLIST"]),
    ("HRCDRHCDIR44", "LISTPATH", Accepted, &[], &["LISTPATH", "NOLISTPATH", r#"LISTPATH"LST""#]),
    ("HRCDRHCDIR46", "LITLINK", Accepted, &[], &["LITLINK", "NOLITLINK", r#"LITLINK"1""#, r#"LITLINK"2""#]),
    ("HRCDRHCDIR47", "LITVAL-SIZE", Partly, &[r#"LITVAL-SIZE"8""#, r#"LITVAL-SIZE"5""#], &[r#"LITVAL-SIZE"4""#, r#"LITVAL-SIZE"1""#, r#"LITVAL-SIZE"2""#, r#"LITVAL-SIZE"3""#]),
    ("HRCDRHCDIR48", "LNKALIGN", Whole, &["LNKALIGN"], &["NOLNKALIGN"]),
    ("HRCDRHCDIR49", "LOCALCOUNT", Accepted, &[], &["LOCALCOUNT", r#"LOCALCOUNT"0""#, r#"LOCALCOUNT"1""#]),
    ("HRCDRHCDIR4A", "LOCKTYPE", Partly, &["LOCKTYPE", r#"LOCKTYPE"1""#], &[r#"LOCKTYPE"0""#]),
    ("HRCDRHCDIR4C", "MAKESYN", Accepted, &[], &[r#"MAKESYN"COMP" = "COMP-5""#]),
    ("HRCDRHCDIR4D", "MAX-ERROR", Accepted, &[], &["MAX-ERROR", "NOMAX-ERROR", r#"MAX-ERROR"100""#, r#"MAX-ERROR"101""#, r#"MAX-ERROR"F""#, r#"MAX-ERROR"I""#, r#"MAX-ERROR"W""#, r#"MAX-ERROR"E""#, r#"MAX-ERROR"S""#]),
    ("HRCDRHCDIR4E", "LANGLEVEL", Accepted, &[], &["LANGLEVEL", "NOLANGLEVEL", r#"LANGLEVEL"1""#, r#"LANGLEVEL"2""#, r#"LANGLEVEL"3""#, r#"LANGLEVEL"4""#, r#"LANGLEVEL"5""#, r#"LANGLEVEL"6""#, r#"LANGLEVEL"7""#, r#"LANGLEVEL"8""#, r#"LANGLEVEL"9""#, r#"LANGLEVEL"10""#, r#"LANGLEVEL"11""#, r#"LANGLEVEL"12""#, r#"LANGLEVEL"13""#, r#"LANGLEVEL"14""#, r#"LANGLEVEL"15""#, r#"LANGLEVEL"16""#, r#"LANGLEVEL"17""#, r#"LANGLEVEL"18""#, r#"LANGLEVEL"19""#, r#"LANGLEVEL"20""#, r#"LANGLEVEL"21""#, r#"LANGLEVEL"22""#, r#"LANGLEVEL"23""#, r#"LANGLEVEL"24""#]),
    ("HRCDRHCDIR4F", "MFCOMMENT", Accepted, &[], &["MFCOMMENT", "NOMFCOMMENT"]),
    ("HRCDRHCDIR4G", "MOVE-LEN-CHECK", Accepted, &[], &["MOVE-LEN-CHECK", "NOMOVE-LEN-CHECK", r#"MOVE-LEN-CHECK"ALL""#, r#"MOVE-LEN-CHECK"TRUNC""#]),
    ("HRCDRHCDIR4H", "MS", Accepted, &[], &["MS", "NOMS", r#"MS"2""#, r#"MS"3""#, r#"MS"1""#]),
    ("HRCDRHCDIR4I", "NATIVE", Accepted, &[], &[r#"NATIVE"ASCII""#]),
    ("HRCDRHCDIR4J", "NCHAR", Partly, &[r#"NCHAR"1""#], &["NCHAR", r#"NCHAR"2""#, "NONCHAR"]),
    ("HRCDRHCDIR4L", "NLS", Whole, &["NLS"], &["NONLS"]),
    ("HRCDRHCDIR4M", "OBJ", Accepted, &[], &["OBJ", r#"OBJ" source-name. obj""#]),
    ("HRCDRHCDIR4N", "ODOSLIDE", Accepted, &[], &["ODOSLIDE", "NOODOSLIDE"]),
    ("HRCDRHCDIR4O", "OLDBLANKLINE", Accepted, &[], &["OLDBLANKLINE", "NOOLDBLANKLINE"]),
    ("HRCDRHCDIR4P", "OLDINDEX", Accepted, &[], &["OLDINDEX", "NOOLDINDEX"]),
    ("HRCDRHCDIR4Q", "OLDNEXTSENTENCE", Accepted, &[], &["OLDNEXTSENTENCE", "NOOLDNEXTSENTENCE"]),
    ("HRCDRHCDIR4R", "OLDREADINTO", Whole, &["OLDREADINTO"], &["NOOLDREADINTO"]),
    ("HRCDRHCDIR4S", "OLDSTRMIX", Accepted, &[], &["OLDSTRMIX", "NOOLDSTRMIX"]),
    ("HRCDRHCDIR4U", "OOCTRL", Partly, &["OOCTRL(-F)"], &["OOCTRL(+A+F-G+L-P+Q+W)"]),
    ("HRCDRHCDIR4W", "OPTIONAL-FILE", Accepted, &[], &["OPTIONAL-FILE", "NOOPTIONAL-FILE"]),
    ("HRCDRHCDIR4X", "OSEXT", Accepted, &[], &[r#"OSEXT"cbl""#]),
    ("HRCDRHCDIR4Y", "OSVS", Accepted, &[], &["OSVS", "NOOSVS"]),
    ("HRCDRHCDIR4Z", "OUTDD", Accepted, &[], &["OUTDD", r#"OUTDD"SYSOUT 121 R""#, r#"OUTDD"SYSOUT""#, "NOOUTDD"]),
    ("HRCDRHCDIR50", "OVERRIDE", Accepted, &[], &[r#"OVERRIDE"STOP" = "HALT""#]),
    ("HRCDRHCDIR51", "PARAMCOUNTCHECK", Accepted, &[], &["PARAMCOUNTCHECK", "NOPARAMCOUNTCHECK"]),
    ("HRCDRHCDIR52", "PC1", Accepted, &[], &["PC1", "NOPC1"]),
    ("HRCDRHCDIR53", "PERFORM-TYPE", Partly, &[r#"PERFORM-TYPE"MVS""#], &[r#"PERFORM-TYPE"MF""#, r#"PERFORM-TYPE"RM""#]),
    ("HRCDRHCDIR54", "PERFORMOPT", Accepted, &[], &["PERFORMOPT"]),
    ("HRCDRHCDIR55", "PREPLIST", Accepted, &[], &["PREPLIST", "NOPREPLIST"]),
    ("HRCDRHCDIR57", "PRINT", Accepted, &[], &["PRINT", "NOPRINT"]),
    ("HRCDRHCDIR58", "PRINT-EXT", Accepted, &[], &["NOPRINT-EXT", r#"PRINT-EXT"LST""#]),
    ("HRCDRHCDIR59", "PROFILE", Accepted, &[], &["PROFILE", "NOPROFILE"]),
    ("HRCDRHCDIR5A", "PROTECT-LINKAGE", Whole, &["PROTECT-LINKAGE"], &["NOPROTECT-LINKAGE"]),
    ("HRCDRHCDIR5B", "QUAL", Accepted, &[], &["QUAL", "NOQUAL"]),
    ("HRCDRHCDIR5C", "QUALPROC", Accepted, &[], &["QUALPROC", "NOQUALPROC"]),
    ("HRCDRHCDIR5D", "QUERY", Accepted, &[], &["QUERY", "NOQUERY"]),
    ("HRCDRHCDIR5E", "QUOTE", Accepted, &[], &["QUOTE"]),
    ("HRCDRHCDIR5F", "RAWLIST", Accepted, &[], &["RAWLIST", "NORAWLIST"]),
    ("HRCDRHCDIR5G", "RDFPATH", Accepted, &[], &["RDFPATH", "NORDFPATH", r#"RDFPATH"RDF""#]),
    ("HRCDRHCDIR5H", "RECMODE", Accepted, &[], &[r#"RECMODE"F""#, r#"RECMODE"OSVS""#, r#"RECMODE"V""#, r#"RECMODE"RMCOBOL""#]),
    ("HRCDRHCDIR5I", "REENTRANT", Accepted, &[], &["REENTRANT", r#"REENTRANT"1""#, r#"REENTRANT"2""#]),
    ("HRCDRHCDIR5J", "REF", Accepted, &[], &["REF", "NOREF"]),
    ("HRCDRHCDIR5K", "REFNO", Accepted, &[], &["REFNO", "NOREFNO"]),
    ("HRCDRHCDIR5L", "REMOVE", Accepted, &[], &[r#"REMOVE"STOP""#]),
    ("HRCDRHCDIR5M", "REPORT-LINE", Accepted, &[], &[r#"REPORT-LINE"256""#, r#"REPORT-LINE"257""#]),
    ("HRCDRHCDIR5N", "REPOSITORY", Accepted, &[], &["REPOSITORY", r#"REPOSITORY"UPDATE OFF CHECKING OFF""#, r#"REPOSITORY"CHECKING""#, r#"REPOSITORY"UPDATE ON""#, r#"REPOSITORY"UPDATE OFF""#, r#"REPOSITORY"CHECKING ON""#, r#"REPOSITORY"CHECKING OFF""#]),
    ("HRCDRHCDIR5O", "RESEQ", Accepted, &[], &["RESEQ", "NORESEQ"]),
    ("HRCDRHCDIR5P", "RETRYLOCK", Accepted, &[], &["RETRYLOCK", "NORETRYLOCK"]),
    ("HRCDRHCDIR5Q", "REWRITE-LS", Accepted, &[], &["REWRITE-LS", "NOREWRITE-LS"]),
    ("HRCDRHCDIR5R", "RM", Partly, &[r#"RM"BEEP""#], &["RM", "NORM", r#"RM"ANSI""#]),
    ("HRCDRHCDIR5S", "RTNCODE-SIZE", Accepted, &[], &[r#"RTNCODE-SIZE"4""#, r#"RTNCODE-SIZE"2""#, r#"RTNCODE-SIZE"8""#]),
    ("HRCDRHCDIR5T", "RWHARDPAGE", Accepted, &[], &["RWHARDPAGE", "NORWHARDPAGE"]),
    ("HRCDRHCDIR5U", "SCHEDULER", Accepted, &[], &["SCHEDULER", "NOSCHEDULER"]),
    ("HRCDRHCDIR5V", "SEG", Accepted, &[], &["SEG", "NOSEG"]),
    ("HRCDRHCDIR5W", "SEQCHK", Accepted, &[], &["SEQCHK", "NOSEQCHK"]),
    ("HRCDRHCDIR5X", "SEQUENTIAL", Partly, &[r#"SEQUENTIAL"ANSI""#], &[r#"SEQUENTIAL"RECORD""#, r#"SEQUENTIAL"ADVANCING""#, r#"SEQUENTIAL"LINE""#]),
    ("HRCDRHCDIR5Y", "SERIAL", Accepted, &[], &["SERIAL", "NOSERIAL"]),
    ("HRCDRHCDIR60", "SHOW-DIR", Accepted, &[], &["SHOW-DIR", "NOSHOW-DIR"]),
    ("HRCDRHCDIR61", "SIGN", Accepted, &[], &[r#"SIGN"ASCII""#, r#"SIGN"MF""#]),
    ("HRCDRHCDIR63", "SOURCEFORMAT", Partly, &["SOURCEFORMAT", r#"SOURCEFORMAT"TERMINAL""#], &[r#"SOURCEFORMAT"FIXED""#, r#"SOURCEFORMAT"FREE""#, r#"SOURCEFORMAT"VARIABLE""#]),
    ("HRCDRHCDIR65", "SQL", Accepted, &[], &["SQL", "NOSQL"]),
    ("HRCDRHCDIR6Q", "SSRANGE", Accepted, &[], &["SSRANGE", "NOSSRANGE", r#"SSRANGE"1""#, r#"SSRANGE"2""#, r#"SSRANGE"3""#]),
    ("HRCDRHCDIR6R", "STDERR", Accepted, &[], &["STDERR", "NOSTDERR"]),
    ("HRCDRHCDIR6S", "STICKY-LINKAGE", Accepted, &[], &["NOSTICKY-LINKAGE", r#"STICKY-LINKAGE"1""#, r#"STICKY-LINKAGE"2""#]),
    ("HRCDRHCDIR6T", "STICKY-PERFORM", Accepted, &[], &["STICKY-PERFORM", "NOSTICKY-PERFORM"]),
    ("HRCDRHCDIR6U", "SUPFF", Accepted, &[], &["SUPFF", "NOSUPFF"]),
    ("HRCDRHCDIR6V", "SWITCH-TYPE", Partly, &[r#"SWITCH-TYPE"3""#], &[r#"SWITCH-TYPE"1""#, r#"SWITCH-TYPE"2""#]),
    ("HRCDRHCDIR6W", "SYMBSTART", Partly, &["SYMBSTART"], &[r#"SYMBSTART"1""#, r#"SYMBSTART"0""#, r#"SYMBSTART"2""#]),
    ("HRCDRHCDIR6Y", "TERMPAGE", Accepted, &[], &["TERMPAGE", "NOTERMPAGE"]),
    ("HRCDRHCDIR6Z", "TESTCOVER", Accepted, &[], &["TESTCOVER", "NOTESTCOVER"]),
    ("HRCDRHCDIR70", "TIME", Accepted, &[], &["TIME", "NOTIME"]),
    ("HRCDRHCDIR71", "TRACE", Accepted, &[], &["TRACE", "NOTRACE"]),
    ("HRCDRHCDIR73", "TRUNC", Accepted, &[], &["TRUNC", "NOTRUNC", r#"TRUNC"ANSI""#]),
    ("HRCDRHCDIR74", "USE", Whole, &["USE"], &[]),
    ("HRCDRHCDIR76", "VSC2", Accepted, &[], &["VSC2", "NOVSC2", r#"VSC2"1""#, r#"VSC2"2""#, r#"VSC2"3""#, r#"VSC2"4""#]),
    ("HRCDRHCDIR78", "WB", Whole, &["WB"], &["NOWB"]),
    ("HRCDRHCDIR79", "WB2", Whole, &["WB2"], &["NOWB2"]),
    ("HRCDRHCDIR7A", "WB3", Whole, &["WB3"], &["NOWB3"]),
    ("HRCDRHCDIR7E", "XOPEN", Partly, &[r#"XOPEN"1""#], &["XOPEN", "NOXOPEN", r#"XOPEN"3""#, r#"XOPEN"4""#]),
    ("HRCDRHCDIR7F", "XREF", Accepted, &[], &["XREF", "NOXREF"]),
    ("HRCDRHCDIR7G", "ZEROLENGTHFALSE", Accepted, &[], &["ZEROLENGTHFALSE", "NOZEROLENGTHFALSE"]),
    ("HRCDRHCDIR7H", "ZEROSEQ", Accepted, &[], &["ZEROSEQ", "NOZEROSEQ"]),
    ("HRCDRHCDIR7I", "SYSPUNCH", Accepted, &[], &[r#"SYSPUNCH"132""#, r#"SYSPUNCH"133""#]),
    ("HRCDRHCDIR7J", "ADV", Accepted, &[], &["ADV", "NOADV"]),
    ("HRCDRHCDIR7K", "PROTOTYPE", Accepted, &[], &[r#"PROTOTYPE"RELAXED OPTIONAL ERROR""#, r#"PROTOTYPE"RELAXED""#, r#"PROTOTYPE"OPTIONAL""#, r#"PROTOTYPE"STRICT""#, r#"PROTOTYPE"NORMAL""#, r#"PROTOTYPE"REQUIRED""#, r#"PROTOTYPE"INFO""#, r#"PROTOTYPE"WARNING""#, r#"PROTOTYPE"SEVERE""#]),
    ("HRCDRHCDIR7Z", "DB2", Whole, &["DB2"], &["NODB2"]),
    ("HRCDRHCDIR82", "SHARE-OUTDD", Accepted, &[], &["SHARE-OUTDD", "NOSHARE-OUTDD"]),
    ("HRCDRHCDIR83", "MFSYNC", Accepted, &[], &["MFSYNC", "NOMFSYNC"]),
    ("HRCDRHCDIR8A", "NSYMBOL", Accepted, &[], &[r#"NSYMBOL"DBCS""#, r#"NSYMBOL"NATIONAL""#]),
    ("HRCDRHCDIR8B", "UNICODE", Accepted, &[], &[r#"UNICODE"NATIVE""#, r#"UNICODE"PORTABLE""#]),
    ("HRCDRHCDIR8C", "HOSTARITHMETIC", Accepted, &[], &["HOSTARITHMETIC", "NOHOSTARITHMETIC"]),
    ("HRCDRHCDIR8D", "IMPLICITSCOPE", Accepted, &[], &["IMPLICITSCOPE"]),
    ("HRCDRHCDIR8E", "CHECK", Accepted, &[], &["CHECK", "NOCHECK"]),
    ("HRCDRHCDIR8F", "AREACHECK", Accepted, &[], &["AREACHECK", "NOAREACHECK"]),
    ("HRCDRHCDIR8G", "BYTE-MODE-MOVE", Accepted, &[], &["BYTE-MODE-MOVE", "NOBYTE-MODE-MOVE"]),
    ("HRCDRHCDIR8K", "CMPR2", Whole, &["CMPR2"], &["NOCMPR2"]),
    ("HRCDRHCDIR8L", "COBOL370", Accepted, &[], &["COBOL370", "NOCOBOL370", r#"COBOL370"1""#, r#"COBOL370"2""#]),
    ("HRCDRHCDIR8M", "DBCSSOSI", Accepted, &[], &["DBCSSOSI", "NODBCSSOSI", r#"DBCSSOSI"1""#]),
    ("HRCDRHCDIR8N", "DOSVS", Accepted, &[], &["DOSVS", "NODOSVS"]),
    ("HRCDRHCDIR8O", "DYNAM", Accepted, &[], &["DYNAM", "NODYNAM"]),
    ("HRCDRHCDIR8P", "FCD3", Partly, &["NOFCD3"], &["FCD3"]),
    ("HRCDRHCDIR8Q", "FLAGMIG", Accepted, &[], &["FLAGMIG", "NOFLAGMIG"]),
    ("HRCDRHCDIR8R", "FP-ROUNDING", Accepted, &[], &["NOFP-ROUNDING", r#"FP-ROUNDING"COBOL370""#, r#"FP-ROUNDING"ENTCOBOL""#, r#"FP-ROUNDING"ISO2002""#, r#"FP-ROUNDING"MVS""#, r#"FP-ROUNDING"OS390""#, r#"FP-ROUNDING"OSVS""#, r#"FP-ROUNDING"VSC2""#]),
    ("HRCDRHCDIR8S", "HOSTFD", Accepted, &[], &["HOSTFD", "NOHOSTFD"]),
    ("HRCDRHCDIR8T", "HOST-NUMCOMPARE", Accepted, &[], &["HOST-NUMCOMPARE", "NOHOST-NUMCOMPARE", r#"HOST-NUMCOMPARE"1""#, r#"HOST-NUMCOMPARE"2""#]),
    ("HRCDRHCDIR8U", "HOST-NUMMOVE", Accepted, &[], &["HOST-NUMMOVE", "NOHOST-NUMMOVE", r#"HOST-NUMMOVE"1""#, r#"HOST-NUMMOVE"2""#]),
    ("HRCDRHCDIR8V", "JAPANESE", Partly, &[r#"JAPANESE"1""#], &["JAPANESE", r#"JAPANESE"2""#, "NOJAPANESE"]),
    ("HRCDRHCDIR8W", "LIBRARIAN", Accepted, &[], &["LIBRARIAN", r#"LIBRARIAN"1""#, r#"LIBRARIAN"2""#, "NOLIBRARIAN"]),
    ("HRCDRHCDIR8X", "MAPNAME", Accepted, &[], &["MAPNAME", "NOMAPNAME"]),
    ("HRCDRHCDIR8Y", "MVS", Accepted, &[], &["MVS", "NOMVS"]),
    ("HRCDRHCDIR8Z", "ODOOSVS", Whole, &["ODOOSVS"], &["NOODOOSVS"]),
    ("HRCDRHCDIR90", "OLDCOPY", Whole, &["OLDCOPY"], &["NOOLDCOPY"]),
    ("HRCDRHCDIR91", "OS390", Accepted, &[], &["OS390", "NOOS390"]),
    ("HRCDRHCDIR92", "P64", Accepted, &[], &["P64", "NOP64"]),
    ("HRCDRHCDIR93", "PANVALET", Accepted, &[], &["PANVALET", r#"PANVALET"1""#, r#"PANVALET"2""#, "NOPANVALET"]),
    ("HRCDRHCDIR94", "PROGID-COMMENT", Accepted, &[], &["PROGID-COMMENT", "NOPROGID-COMMENT"]),
    ("HRCDRHCDIR95", "RDW", Accepted, &[], &["RDW", "NORDW"]),
    ("HRCDRHCDIR96", "REMAINDER", Accepted, &[], &[r#"REMAINDER"1""#, r#"REMAINDER"2""#]),
    ("HRCDRHCDIR97", "SAA", Accepted, &[], &["SAA", "NOSAA", r#"SAA"1""#, r#"SAA"2""#]),
    ("HRCDRHCDIR98", "SIGN-FIXUP", Whole, &["SIGN-FIXUP"], &["NOSIGN-FIXUP"]),
    ("HRCDRHCDIR99", "TRUNCCALLNAME", Accepted, &[], &[r#"TRUNCCALLNAME"1""#, r#"TRUNCCALLNAME"8""#]),
    ("HRCDRHCDIR9A", "TRUNCCOPY", Accepted, &[], &["NOTRUNCCOPY", r#"TRUNCCOPY"8""#]),
    ("HRCDRHCDIR9B", "ZWB", Accepted, &[], &["ZWB"]),
    ("HRCDRHCDIR9D", "ENTCOBOL", Accepted, &[], &["ENTCOBOL", "NOENTCOBOL"]),
    ("HRCDRHCDIR9E", "AMODE", Whole, &[r#"AMODE"31""#, r#"AMODE"24""#, r#"AMODE"64""#], &["NOAMODE"]),
    ("HRCDRHCDIR9F", "DATA", Accepted, &[], &[r#"DATA"31""#, r#"DATA"24""#, r#"DATA"64""#]),
    ("HRCDRHCDIR9H", "PROGID-INT-NAME", Accepted, &[], &["PROGID-INT-NAME", "NOPROGID-INT-NAME"]),
    ("HRCDRHCDIR9I", "RECURSECHECK", Accepted, &[], &["RECURSECHECK", "NORECURSECHECK"]),
    ("HRCDRHCDIR9J", "COPYLISTCOMMENT", Accepted, &[], &["COPYLISTCOMMENT", "COPYLISTCOMMENT(1)", r#"COPYLISTCOMMENT"1""#, r#"COPYLISTCOMMENT"7""#]),
    ("HRCDRHCDIRBD", "NATIVE-FLOATING-POINT", Accepted, &[], &["NATIVE-FLOATING-POINT", "NONATIVE-FLOATING-POINT"]),
    ("HRCDRHCDIRBE", "ILASSEMBLY", Whole, &["ILASSEMBLY", r#"ILASSEMBLY"X""#], &["NOILASSEMBLY"]),
    ("HRCDRHCDIRBF", "ILCOMPANY", Whole, &["ILCOMPANY", r#"ILCOMPANY"X""#], &["NOILCOMPANY"]),
    ("HRCDRHCDIRBG", "ILCOPYRIGHT", Whole, &["ILCOPYRIGHT", r#"ILCOPYRIGHT"X""#], &["NOILCOPYRIGHT"]),
    ("HRCDRHCDIRBH", "ILCULTURE", Whole, &["ILCULTURE", r#"ILCULTURE"X""#], &["NOILCULTURE"]),
    ("HRCDRHCDIRBI", "ILDELAYSIGN", Whole, &["ILDELAYSIGN"], &["NOILDELAYSIGN"]),
    ("HRCDRHCDIRBJ", "ILDESCRIPTION", Whole, &["ILDESCRIPTION", r#"ILDESCRIPTION"X""#], &["NOILDESCRIPTION"]),
    ("HRCDRHCDIRBL", "ILGEN", Whole, &["ILGEN", r#"ILGEN"MAIN""#, r#"ILGEN"SUB""#], &["NOILGEN"]),
    ("HRCDRHCDIRBM", "ILKEYFILE", Whole, &["ILKEYFILE", r#"ILKEYFILE"X""#], &["NOILKEYFILE"]),
    ("HRCDRHCDIRBN", "ILKEYNAME", Whole, &["ILKEYNAME", r#"ILKEYNAME"X""#], &["NOILKEYNAME"]),
    ("HRCDRHCDIRBO", "ILMAIN", Whole, &["ILMAIN", r#"ILMAIN"1""#], &["NOILMAIN"]),
    ("HRCDRHCDIRBP", "ILNAMESPACE", Whole, &["ILNAMESPACE", r#"ILNAMESPACE"X""#], &["NOILNAMESPACE"]),
    ("HRCDRHCDIRBQ", "ILOUTPUT", Whole, &["ILOUTPUT"], &["NOILOUTPUT"]),
    ("HRCDRHCDIRBR", "ILPINVOKE", Whole, &["ILPINVOKE", r#"ILPINVOKE"X""#], &["NOILPINVOKE"]),
    ("HRCDRHCDIRBS", "ILPRODUCT", Whole, &["ILPRODUCT", r#"ILPRODUCT"X""#], &["NOILPRODUCT"]),
    ("HRCDRHCDIRBT", "ILREF", Whole, &["ILREF", r#"ILREF"System.dll""#], &["NOILREF"]),
    ("HRCDRHCDIRBU", "ILRESOURCE", Whole, &["ILRESOURCE", r#"ILRESOURCE"X""#], &["NOILRESOURCE"]),
    ("HRCDRHCDIRBV", "ILSOURCE", Whole, &["ILSOURCE", r#"ILSOURCE"X""#], &["NOILSOURCE"]),
    ("HRCDRHCDIRBX", "ILTITLE", Whole, &["ILTITLE", r#"ILTITLE"X""#], &["NOILTITLE"]),
    ("HRCDRHCDIRBY", "ILTRADEMARK", Whole, &["ILTRADEMARK", r#"ILTRADEMARK"X""#], &["NOILTRADEMARK"]),
    ("HRCDRHCDIRBZ", "ILVERSION", Whole, &["ILVERSION", r#"ILVERSION"X""#], &["NOILVERSION"]),
    ("HRCDRHCDIRC1", "PCOMP", Whole, &["PCOMP"], &[]),
    ("HRCDRHCDIRC3", "ILNATIVE", Whole, &["ILNATIVE"], &["NOILNATIVE"]),
    ("HRCDRHCDIRC5", "ILSTATIC", Whole, &["ILSTATIC"], &["NOILSTATIC"]),
    ("HRCDRHCDIRC6", "ILVERIFY", Whole, &["ILVERIFY", r#"ILVERIFY"CHECK""#], &["NOILVERIFY"]),
    ("HRCDRHCDIRC7", "ILTARGET", Whole, &["ILTARGET", r#"ILTARGET"ANYCPU""#, r#"ILTARGET"X86""#], &["NOILTARGET"]),
    ("HRCDRHCDIRC8", "ILDYNCALL", Whole, &["ILDYNCALL"], &["NOILDYNCALL"]),
    ("HRCDRHCDIRC9", "PRESERVECASE", Accepted, &[], &["PRESERVECASE", "NOPRESERVECASE"]),
    ("HRCDRHCDIRCC", "TRUNCINC", Accepted, &[], &["NOTRUNCINC", r#"TRUNCINC"10""#, r#"TRUNCINC"11""#]),
    ("HRCDRHCDIRCE", "SOURCETABSTOP", Accepted, &[], &["NOSOURCETABSTOP", r#"SOURCETABSTOP"4""#, r#"SOURCETABSTOP"5""#]),
    ("HRCDRHCDIRCF", "CANCEL", Partly, &["NOCANCEL"], &["CANCEL"]),
    ("HRCDRHCDIRCG", "DPC-IN-SUBSCRIPT", Accepted, &[], &["DPC-IN-SUBSCRIPT", "NODPC-IN-SUBSCRIPT"]),
    ("HRCDRHCDIRCH", "FLAGEUC", Accepted, &[], &["FLAGEUC", "NOFLAGEUC"]),
    ("HRCDRHCDIRCI", "ERRFORMAT", Accepted, &[], &["ERRFORMAT", "ERRFORMAT(1)", r#"ERRFORMAT"2""#, r#"ERRFORMAT"1""#]),
    ("HRCDRHCDIRCJ", "ILUSING", Whole, &["ILUSING", r#"ILUSING"System""#], &["NOILUSING"]),
    ("HRCDRHCDIRCK", "ILICON", Whole, &["ILICON", r#"ILICON"1""#], &["NOILICON"]),
    ("HRCDRHCDIRCL", "ILFILEVERSION", Whole, &["ILFILEVERSION", r#"ILFILEVERSION"X""#], &["NOILFILEVERSION"]),
    ("HRCDRHCDIRCM", "ILPRODUCTVERSION", Whole, &["ILPRODUCTVERSION", r#"ILPRODUCTVERSION"X""#], &["NOILPRODUCTVERSION"]),
    ("HRCDRHCDIRCN", "ILNATIVERESOURCE", Whole, &["ILNATIVERESOURCE", r#"ILNATIVERESOURCE"X""#], &["NOILNATIVERESOURCE"]),
    ("HRCDRHCDIRCO", "ILMANIFEST", Whole, &["ILMANIFEST", r#"ILMANIFEST"1""#], &["NOILMANIFEST"]),
    ("HRCDRHCDIRCP", "ILDOC", Whole, &["ILDOC", r#"ILDOC"1""#], &["NOILDOC"]),
    ("HRCDRHCDIRCQ", "COPYPATH", Partly, &["COPYPATH($CPY)", r#"COPYPATH"$COPYDIR""#, r#"COPYPATH"cpy;;/u/copy""#, r#"COPYPATH";cpy""#, r#"COPYPATH"/u/copy:/u/two""#], &["NOCOPYPATH", "COPYPATH($COBCPY)", r#"COPYPATH"cpy;/u/copy""#, r#"COPYPATH"cpy;'/u/my copy'""#]),
    ("HRCDRHCDIRCR", "DOTNET", Whole, &["DOTNET"], &["NODOTNET"]),
    ("HRCDRHCDIRCT", "HOSTCONTZERO", Accepted, &[], &["HOSTCONTZERO", "NOHOSTCONTZERO"]),
    ("HRCDRHCDIRCU", "PPLITLINK", Accepted, &[], &["PPLITLINK", "NOPPLITLINK"]),
];

/// Values which are no values of their pages, and forms which their syntax diagrams do not allow, as one
/// without the value it needs: refused, without a reason.
#[rustfmt::skip]
const NOT_VALUES: &[&str] = &[
    "ARITHMETIC", "ASSIGN", "CHARSET", "COMP-5", "COMP-6", "CONSTANT", "COPYEXT", "COPYPATH", "CURRENCY-SIGN", "DATACOMPRESS", "DEFAULTBYTE", "DIALECT", r#"FDCLEAR"0""#, "FILETYPE", "FLAG", "FLAGAS", "FLAGSTD", "INTDATE", "KEYCOMPRESS", "LITVAL-SIZE", "NATIVE", "OOCTRL", "OSEXT", "PERFORM-TYPE", r#"PERFORM-TYPE"PERFORM""#, "PRINT-EXT", "RECMODE", "REPORT-LINE", "RTNCODE-SIZE", "SEQUENTIAL", "SIGN", "STICKY-LINKAGE", "SWITCH-TYPE", "NOSWITCH-TYPE", r#"TRUNC"BINARY""#, "SYSPUNCH", "PROTOTYPE", r#"MFSYNC"1""#, "NSYMBOL", r#"NSYMBOL"DISPLAY-1""#, "UNICODE", r#"UNICODE"UTF-16""#, "FP-ROUNDING", "REMAINDER", "TRUNCCALLNAME", "TRUNCCOPY", "AMODE", "DATA", "TRUNCINC", "SOURCETABSTOP",
];

fn apply(form: &str) -> Vec<String> {
    Settings::new(Rules::of(Dialect::MicroFocus)).apply(&Line::Set(form.into()), Place::Outside)
}

#[test]
fn each_directive_of_the_list() {
    assert_eq!(DIRECTIVES.len(), 277);
    let count = |v: Verdict| DIRECTIVES.iter().filter(|d| d.2 == v).count();
    assert_eq!([count(Whole), count(Partly), count(Accepted)], [59, 35, 183]);
    for &(page, name, verdict, refused, accepted) in DIRECTIVES {
        assert!(page.starts_with("HRCDRHCDIR") || page.starts_with("GUID-"), "{name}: {page}");
        assert_eq!(verdict == Accepted, refused.is_empty(), "{name} ({page})");
        for form in refused {
            let all = apply(form);
            let with_reason = all.len() == 1 && all[0].starts_with(&format!("not supported: the option {form}, "));
            let other = all.len() == 1 && all[0].starts_with(&format!("not supported: {form} "));
            assert!(with_reason || other, "{name} ({page}): {form}: {all:?}");
        }
        for form in accepted {
            assert_eq!(apply(form), [""; 0], "{name} ({page}): {form}");
        }
    }
}

#[test]
fn what_is_no_value() {
    for form in NOT_VALUES {
        // CONSTANT without a name says so (GUID-57C303C9).
        let all = apply(form);
        let plain = all == [format!("not supported: the option {form}")];
        assert!(plain || all == [format!("not supported: {form}, without a name")], "{form}: {all:?}");
    }
}

/// A directive of `cobol.dir` which the compiler rejects. At Enterprise Developer 2.1 to 2.3 (levels 16 to 18) and Server
/// Express 4.0 SP2 compilation goes on without it (HHBUCHCOMP09 of Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2, and
/// 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2 in Japanese); from Visual COBOL and Enterprise Developer 3.0 on it
/// ends, as for one of the command line (HHBUCHCOMP09 of 3.0 to 11.0). A rejection here is a directive which the books
/// of the level do not have: ALPHALITCONT came with level 22 and NATIONAL with Enterprise Developer 2.3 Update 2 (18).
/// At those levels it is passed over with a remark, and nothing else: a directive of a file which `cobol.dir` names,
/// a value which the pages of later levels do not take, a name in no list here, and what Cobaltite does not do stay
/// refused; so does the same directive at the other levels, and of the other products of level 12, of which no page
/// tells (docs/evidence/micro-focus.md, "Micro Focus: files of directives").
#[test]
fn rejected_directive_of_cobol_dir_hhbuchcomp09() {
    use cobaltite_rules::directives::Directives;
    use cobaltite_rules::options::passes_over_rejected_in_cobol_dir;
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-directives-cobol-dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cobol.dir"), "NOTRUNC ALPHALITCONT USE\"more\"\nNOSUCHDIRECTIVE ALPHASTART\"256\"\n").unwrap();
    std::fs::write(dir.join("more.dir"), "ALPHALITCONT\n").unwrap();
    // Windows: neither COBOPT nor cobopt counts, whatever the environment has.
    let outside = Directives::gather(&dir, None, Some(cobaltite_rules::Platform::Windows), &[]);
    let _ = std::fs::remove_dir_all(&dir);
    let outside = outside.unwrap();
    let text = "NOTRUNC ALPHALITCONT ALPHALITCONT NOSUCHDIRECTIVE ALPHASTART\"256\"";
    assert_eq!(outside.outside, [text]);
    let own = outside.cobol_dir.as_deref().unwrap();
    assert_eq!(own, [true, true, false, true, true]);
    let still = |why: &str| {
        vec![format!("not supported: the option ALPHALITCONT, {why}"), "not supported: the option NOSUCHDIRECTIVE".to_string(), "not supported: the option ALPHASTART\"256\", as a number above 255 is not supported here: the page takes any integer (HRCDRHCDIR15), but Cobaltite does not yet count characters from it".to_string()]
    };
    for (syntax, level) in [("MF:SX-4.0-SP2", 12), ("MF:VC-2.1", 16), ("MF:VC-2.2", 16), ("MF:VC-2.2-U1", 17), ("MF:VC-2.2-U2", 18), ("MF:VC-2.3", 18), ("MF:LEVEL-16", 16), ("MF:LEVEL-17", 17)] {
        let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        assert!(passes_over_rejected_in_cobol_dir(&rules), "{syntax}");
        let (refused, passed) = Settings::new(rules).apply_cobol_dir(text, own);
        assert_eq!(passed.len(), 1, "{syntax}: {passed:?}");
        assert!(passed[0].starts_with("the directive ALPHALITCONT of cobol.dir is passed over: the compiler of this level rejects it, ") && passed[0].ends_with("and goes on without it (HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2)"), "{syntax}: {passed:?}");
        assert!(passed[0].contains(&format!("which is no directive {}", if level == 12 { "up to level 12".to_string() } else { format!("of level {level}") })), "{syntax}: {passed:?}");
        assert_eq!(refused.len(), 3, "{syntax}: {refused:?}");
        assert!(refused[0].starts_with("not supported: the option ALPHALITCONT, which is no directive"), "{syntax}: {refused:?}");
        assert_eq!(refused[1..], still("")[1..], "{syntax}");
    }
    // NATIONAL came with 2.3 Update 2: passed over at 2.2 Update 1 to 2.3, taken at 2.3 Update 2 (HRCDRHCDIR0W of
    // VC23U2 has it, those of ED23 and ED23U1 do not).
    let national = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply_cobol_dir("NATIONAL", &[true]);
    for syntax in ["MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
        let (refused, passed) = national(syntax);
        assert!(refused.is_empty() && passed.len() == 1 && passed[0].contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 2"), "{syntax}: {refused:?} {passed:?}");
    }
    // Taken at 2.3 Update 2: answered as at the last level, and not passed over.
    assert_eq!(national("MF:VC-2.3-U2"), national("MF"));
    assert!(national("MF:VC-2.3-U2").1.is_empty());
    // Ends compilation from 2.3 Update 1 on (HHBUCHCOMP09 of ED23U1 and VC23U2, as of 3.0 to 11.0), so also at level 18
    // alone, which stands for 2.3 Update 2; no page for the other products of level 12, for levels up to 11 and 13 to 15.
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:NE-4.0", "MF:SX-5.0", "MF:LEVEL-12", "MF:NE-3.0", "MF:LEVEL-10", "MF:LEVEL-14"] {
        let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        assert!(!passes_over_rejected_in_cobol_dir(&rules), "{syntax}");
        let (refused, passed) = Settings::new(rules).apply_cobol_dir(text, own);
        assert!(passed.is_empty(), "{syntax}: {passed:?}");
        assert!(refused.len() == 4 && refused[..2].iter().all(|r| r.starts_with("not supported: the option ALPHALITCONT, ")), "{syntax}: {refused:?}");
    }
    for syntax in ["MF:SX-4.0-SP2", "MF:VC-2.3", "MF:VC-3.0", "MF:VC-11.0", "MF"] {
        let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
        let all = settings.apply(&Line::Set("NOTRUNC NOSUCHDIRECTIVE".into()), Place::Outside);
        assert_eq!(all, ["not supported: the option NOSUCHDIRECTIVE"], "{syntax}");
    }
    assert!(!passes_over_rejected_in_cobol_dir(&Rules::of(Dialect::MicroFocus)));
}

/// A parameter of a directive is in quotation marks or parentheses (HRCDRHCDIR0X of Visual COBOL 11.0, HHBUCHCOMP08 of
/// Visual COBOL 8.0 and Enterprise Developer 2.3, 6.5.1 of cycomp, Server Express 4.0 SP2). In apostrophes, as
/// `OOCTRL'-W'`, it is refused, in `$SET` and from outside the source alike, whatever APOST or QUOTE is set; so is the value
/// of CONSTANT in them. `=` is no form of `$SET` nor of the files of directives (HHBUCHCOMP08: "parameter の前に等号 (=) を
/// 付けることはできません"); `cob` alone maps it (`equals_in_options_of_cob_cycomp` in directives.rs).
#[test]
fn parameters_in_apostrophes_hrcdrhcdir0x() {
    let quoted = "not supported: the option OOCTRL'-W', as a parameter of a directive is in quotation marks or parentheses, and no page takes apostrophes for it (HRCDRHCDIR0X of Visual COBOL 11.0; HHBUCHCOMP08 of Visual COBOL 8.0 and Enterprise Developer 2.3; 6.5.1 of cycomp, Server Express 4.0 SP2)";
    for syntax in ["MF", "MF:VC-2.3", "MF:SX-4.0-SP2"] {
        for place in [Place::Outside, Place::BeforeAll] {
            let at = |text: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set(text.into()), place);
            assert_eq!(at("OOCTRL'-W'"), [quoted], "{syntax} {place:?}");
            assert_eq!(at("APOST OOCTRL'-W'"), [quoted], "{syntax} {place:?}");
            assert_eq!(at("QUOTE NOTRUNC OOCTRL'-W'"), [quoted], "{syntax} {place:?}");
            assert_eq!(at("OOCTRL\"-W\""), [""; 0], "{syntax} {place:?}");
            assert_eq!(at("OOCTRL(-W)"), [""; 0], "{syntax} {place:?}");
            assert_eq!(at("APOST OOCTRL\"-W\""), [""; 0], "{syntax} {place:?}");
            let constant = at("CONSTANT A 'x'");
            assert!(constant.len() == 1 && constant[0].starts_with("not supported: CONSTANT A'x', as a parameter of a directive is in quotation marks"), "{syntax} {place:?}: {constant:?}");
            assert_eq!(at("CONSTANT A \"x\""), [""; 0], "{syntax} {place:?}");
            let equals = at("OOCTRL=-W");
            assert!(equals.len() == 1 && equals[0].starts_with("not understood as options: "), "{syntax} {place:?}: {equals:?}");
        }
    }
}

/// LEVEL78-PREC came with 11.0 and has no parameter (chq1747658133654, "Parameters: None"; cr3SCeRhPDPy3KgIJ8~e8Q writes it
/// LEVEL78PREC): before, both forms are refused, as the version has no such directive.
#[test]
fn directives_new_in_11_0_chq1747658133654() {
    for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
        let set = |syntax: &str, text: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            (settings.apply(&Line::Set(text.into()), place), settings.constants_in_normal_order)
        };
        for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-24", "MF"] {
            for (text, on) in [("LEVEL78-PREC", true), ("LEVEL78PREC", true), ("LEVEL78-PREC()", true), ("NOLEVEL78-PREC", false), ("LEVEL78-PREC NOLEVEL78-PREC", false)] {
                assert_eq!(set(syntax, text), (Vec::new(), on), "{syntax} {place:?} {text}");
            }
            for text in ["LEVEL78-PREC\"1\"", "LEVEL78-PREC\"\"", "NOLEVEL78-PREC\"1\""] {
                let (refused, on) = set(syntax, text);
                assert!(refused.len() == 1 && refused[0].contains(text.trim_end_matches(['"', '1'])) && !on, "{syntax} {place:?} {text}: {refused:?}");
            }
        }
        for syntax in ["MF:COBOL-3.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-10.0", "MF:LEVEL-23"] {
            for text in ["LEVEL78-PREC", "NOLEVEL78-PREC"] {
                let (refused, on) = set(syntax, text);
                assert!(refused.len() == 1 && refused[0].starts_with(&format!("not supported: the option {text}, ")) && refused[0].contains("which is no directive") && !on, "{syntax} {place:?}: {refused:?}");
            }
        }
    }
}

/// COPYDIR and NOCOPYDIR of 11.0 (nge1742953117033): one folder, which the list of its values keeps in order; what its page does not
/// give is refused, and before 11.0 both are no directives.
#[test]
fn copydir_new_in_11_0_nge1742953117033() {
    for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
        let set = |syntax: &str, text: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set(text.into()), place);
        for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-24", "MF"] {
            for text in [r#"COPYDIR"cpy""#, "COPYDIR(cpy)", "COPYDIR(/u/copy)", r#"COPYDIR"my copy""#, r#"COPYDIR"C:\copy""#, r#"COPYDIR"cpy" COPYDIR"two""#, "NOCOPYDIR", r#"COPYDIR"cpy" NOCOPYDIR"#] {
                assert_eq!(set(syntax, text), Vec::<String>::new(), "{syntax} {place:?} {text}");
            }
            for (text, why) in [
                ("COPYDIR", "without a folder, as its page has one (nge1742953117033)"),
                (r#"COPYDIR"""#, "without a folder, as its page has one (nge1742953117033); NOCOPYDIR empties the list"),
                ("COPYDIR()", "without a folder"),
                (r#"COPYDIR" ""#, "without a folder"),
                (r#"COPYDIR"$CPY""#, "with a $ in it"),
                (r#"COPYDIR"cpy;two""#, "with a list, as it \"Specifies a single directory\" (nge1742953117033)"),
                (r#"COPYDIR"cpy:two""#, "(nge1742953117033): write one COPYDIR for each folder"),
                (r#"NOCOPYDIR"cpy""#, "NOCOPYDIR"),
            ] {
                let refused = set(syntax, text);
                assert!(refused.len() == 1 && refused[0].contains("COPYDIR") && refused[0].contains(why), "{syntax} {place:?} {text}: {refused:?}");
            }
        }
        for syntax in ["MF:COBOL-3.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-10.0", "MF:LEVEL-23"] {
            for text in [r#"COPYDIR"cpy""#, "NOCOPYDIR"] {
                let refused = set(syntax, text);
                assert!(refused.len() == 1 && refused[0].contains("which is no directive"), "{syntax} {place:?} {text}: {refused:?}");
            }
        }
    }
}
