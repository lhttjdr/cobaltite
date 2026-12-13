//! The sources which the lists in this folder stand for, see ../understood.rs.

const HEADER: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\n";

pub fn source_for(line: &str) -> String {
    let (kind, text) = line.split_once('|').expect("<kind>|<text>");
    let text = text.trim();
    match kind {
        "D" => format!("{HEADER}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{text}\nPROCEDURE DIVISION.\n  STOP RUN.\n"),
        // The statements around it show that it neither stops too early nor too late.
        "P" => format!("{HEADER}PROCEDURE DIVISION.\nM.\n  DISPLAY \"a\"\n  {text}\n  DISPLAY \"b\".\nN.\n  STOP RUN.\n"),
        "S" => format!(
            "{HEADER}ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n  {text}.\nPROCEDURE DIVISION.\n  STOP RUN.\n"
        ),
        "F" => format!(
            "{HEADER}ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n  {text}\nPROCEDURE DIVISION.\n  STOP RUN.\n"
        ),
        "X" => text.replace('~', "\n") + "\n",
        _ => panic!("unknown kind {kind}"),
    }
}
