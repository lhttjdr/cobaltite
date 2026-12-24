//! The functions of SQL which need the session: USER, UID, SYS_CONTEXT and SYS_GUID (SQL Language
//! Reference 23, chapter 7, "USER", "UID", "SYS_CONTEXT", "SYS_GUID"; measured on Oracle Database
//! Free 23.26.4; docs/evidence/plsql.md#plsql-session-functions).

use crate::ast::{Expr, ExprKind, Name};
use super::Machine;
use crate::value::Family;

/// The parameters of the namespace USERENV which SYS_CONTEXT takes on Oracle AI Database 26ai Free
/// 23.26.4: the names of the table "USERENV Parameters" of SYS_CONTEXT of the SQL Language
/// Reference (23), each measured (SYS_CONTEXT('USERENV', name) gives its value or NULL; any other
/// name, also CONNECTION_CLASS of the table, is ORA-02003). CURRENT_SQL1 to CURRENT_SQL7 take the
/// place of CURRENT_SQLn of the table, which n = 1 to 7 (measured: 1 to 7, not 0 nor 8).
pub const USERENV: [&str; 91] = [
    "ACTION",
    "AUDITED_CURSORID",
    "AUTHENTICATED_IDENTITY",
    "AUTHENTICATION_DATA",
    "AUTHENTICATION_METHOD",
    "BG_JOB_ID",
    "CDB_DOMAIN",
    "CDB_NAME",
    "CLIENT_IDENTIFIER",
    "CLIENT_INFO",
    "CLIENT_PROGRAM_NAME",
    "CLOUD_MIGRATION_MODE",
    "CLOUD_SERVICE",
    "CON_ID",
    "CON_NAME",
    "CURRENT_BIND",
    "CURRENT_EDITION_ID",
    "CURRENT_EDITION_NAME",
    "CURRENT_SCHEMA",
    "CURRENT_SCHEMAID",
    "CURRENT_SQL",
    "CURRENT_SQL1",
    "CURRENT_SQL2",
    "CURRENT_SQL3",
    "CURRENT_SQL4",
    "CURRENT_SQL5",
    "CURRENT_SQL6",
    "CURRENT_SQL7",
    "CURRENT_SQL_LENGTH",
    "CURRENT_USER",
    "CURRENT_USERID",
    "DATABASE_ROLE",
    "DB_DOMAIN",
    "DB_NAME",
    "DB_SUPPLEMENTAL_LOG_LEVEL",
    "DB_UNIQUE_NAME",
    "DBLINK_INFO",
    "DRAIN_STATUS",
    "ENTRYID",
    "ENTERPRISE_IDENTITY",
    "FG_JOB_ID",
    "GLOBAL_CONTEXT_MEMORY",
    "GLOBAL_UID",
    "HOST",
    "IDENTIFICATION_TYPE",
    "INSTANCE",
    "INSTANCE_NAME",
    "IP_ADDRESS",
    "IS_APPLY_SERVER",
    "IS_APPLICATION_PDB",
    "IS_APPLICATION_ROOT",
    "IS_DG_ROLLING_UPGRADE",
    "ISDBA",
    "LANG",
    "LANGUAGE",
    "LDAP_SERVER_TYPE",
    "MODULE",
    "MULTIFACTOR_AUTHENTICATION_METHODS",
    "NETWORK_PROTOCOL",
    "NLS_CALENDAR",
    "NLS_CURRENCY",
    "NLS_DATE_FORMAT",
    "NLS_DATE_LANGUAGE",
    "NLS_SORT",
    "NLS_TERRITORY",
    "ORACLE_HOME",
    "OS_USER",
    "PID",
    "PLATFORM_SLASH",
    "POLICY_INVOKER",
    "PROXY_ENTERPRISE_IDENTITY",
    "PROXY_USER",
    "PROXY_USERID",
    "RESET_STATE",
    "SCHEDULER_JOB",
    "SERVER_HOST",
    "SERVICE_NAME",
    "SERVICE_TAG",
    "SESSION_DEFAULT_COLLATION",
    "SESSION_EDITION_ID",
    "SESSION_EDITION_NAME",
    "SESSION_USER",
    "SESSION_USERID",
    "SESSIONID",
    "SID",
    "STANDBY_MAX_DATA_DELAY",
    "STATEMENTID",
    "TERMINAL",
    "TLS_CIPHERSUITE",
    "TLS_VERSION",
    "UNIFIED_AUDIT_SESSIONID",
];

/// Which session function a name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Function {
    User,
    Uid,
    SysContext,
    SysGuid,
}

impl Function {
    /// The name as Oracle writes it in a message.
    pub(super) fn name(self) -> &'static str {
        match self {
            Function::User => "USER",
            Function::Uid => "UID",
            Function::SysContext => "SYS_CONTEXT",
            Function::SysGuid => "SYS_GUID",
        }
    }
}

/// The session function which a name is, with the prefixes STANDARD and SYS.STANDARD which the
/// package of the function takes (measured: STANDARD.USER, SYS.STANDARD.USER and
/// STANDARD.SYS_CONTEXT work). `None` where a variable or a subprogram of the block hides it: a
/// local variable named USER is that variable, not the function (measured).
pub(super) fn function_of(m: &Machine, name: &[Name]) -> Option<Function> {
    if m.find(&name[..1]).is_some() || !m.callables(name).is_empty() {
        return None;
    }
    let [one] = name else {
        return match name {
            [s, one] if s.text == "STANDARD" => Function::of(&one.text),
            [s, p, one] if s.text == "SYS" && p.text == "STANDARD" => Function::of(&one.text),
            _ => None,
        };
    };
    Function::of(&one.text)
}

impl Function {
    fn of(text: &str) -> Option<Function> {
        Some(match text {
            "USER" => Function::User,
            "UID" => Function::Uid,
            "SYS_CONTEXT" => Function::SysContext,
            "SYS_GUID" => Function::SysGuid,
            _ => return None,
        })
    }
}

/// The family of the value of a session function, as far as the compiler knows it (measured on
/// Oracle Database Free 23.26.4: USER is a VARCHAR2, UID a NUMBER, SYS_GUID a RAW of 16 bytes and
/// SYS_CONTEXT a VARCHAR2).
pub(super) fn family(f: Function) -> Family {
    match f {
        Function::User | Function::SysContext => Family::Text,
        Function::Uid => Family::Number,
        Function::SysGuid => Family::Raw,
    }
}

/// The places of the arguments of SYS_CONTEXT: of the namespace, of the attribute, and of the
/// length, in the list as the block writes them. The two can be named `namespace =>` and
/// `attribute =>`, in any order (measured); a third argument is positional, and no mixing of
/// named and positional, nor another name, is taken (measured: PLS-00306).
pub(super) fn context_args(args: &[Expr]) -> Option<(usize, usize, Option<usize>)> {
    // The role of an argument: 0 namespace, 1 attribute, 2 length.
    let role = |a: &Expr| -> Option<usize> {
        match &a.kind {
            ExprKind::Association { choice: Some(choice), .. } => match &choice.kind {
                ExprKind::Name(n) if n.len() == 1 => match n[0].text.as_str() {
                    "NAMESPACE" => Some(0),
                    "ATTRIBUTE" => Some(1),
                    _ => None,
                },
                _ => None,
            },
            ExprKind::Association { .. } => None,
            _ => Some(3),
        }
    };
    match args.len() {
        2 => {
            let mut places: [Option<usize>; 2] = [None, None];
            for (i, a) in args.iter().enumerate() {
                match role(a)? {
                    3 => {
                        // Positional: only where no argument is named.
                        if args.iter().any(|a| matches!(a.kind, ExprKind::Association { .. })) {
                            return None;
                        }
                        places[i] = Some(i);
                    }
                    r => {
                        if places[r].is_some() {
                            return None;
                        }
                        places[r] = Some(i);
                    }
                }
            }
            Some((places[0]?, places[1]?, None))
        }
        3 => {
            if args.iter().any(|a| matches!(a.kind, ExprKind::Association { .. })) {
                return None;
            }
            Some((0, 1, Some(2)))
        }
        _ => None,
    }
}

/// Why a value of the length argument of SYS_CONTEXT is no number: the character which Oracle
/// names, and the text it converts (measured: 'x' gives 'x', 2.6 gives '.' with "2.6", 1e10 gives
/// '1' with "10000000000": a number too large for 32 bits names its first character).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BadLength {
    pub character: char,
    pub text: String,
}

/// The length argument of SYS_CONTEXT as an integer, as Oracle Database Free 23.26.4 converts it
/// (measured): spaces before the number and a sign are taken (' 3' and '+3' are 3, '003' is 3);
/// the first character which is not a digit is the one Oracle names ('3 ', '3.', '1e3', '1 2');
/// a number larger than the integer type names the first character of the number ('2147483648'
/// names '2', '10000000000' names '1'); a sign without a digit names the sign ('-.5' names '-').
pub(super) fn parse_length(text: &str) -> Result<i32, BadLength> {
    let bad = |character: char| BadLength { character, text: text.to_string() };
    let chars: Vec<char> = text.chars().collect();
    let start = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(chars.len());
    if start == chars.len() {
        return Err(bad(chars.first().copied().unwrap_or(' ')));
    }
    let first = chars[start];
    let (sign, digits_at) = match first {
        '+' => (1i64, start + 1),
        '-' => (-1i64, start + 1),
        _ => (1i64, start),
    };
    if first == '+' || first == '-' {
        if !chars.get(digits_at).is_some_and(|c| c.is_ascii_digit()) {
            return Err(bad(first));
        }
    } else if !first.is_ascii_digit() {
        return Err(bad(first));
    }
    let mut value: i64 = 0;
    let mut at = digits_at;
    while let Some(d) = chars.get(at).filter(|c| c.is_ascii_digit()) {
        value = value * 10 + (*d as i64 - '0' as i64);
        if value > i32::MAX as i64 + 1 {
            value = i32::MAX as i64 + 2;
        }
        at += 1;
    }
    if let Some(c) = chars.get(at) {
        return Err(bad(*c));
    }
    let value = sign * value;
    if value > i32::MAX as i64 || value < i32::MIN as i64 {
        return Err(bad(chars[start]));
    }
    Ok(value as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_of_oracle_free_23_26_4() {
        assert_eq!(parse_length("3"), Ok(3));
        assert_eq!(parse_length(" 3"), Ok(3));
        assert_eq!(parse_length("+3"), Ok(3));
        assert_eq!(parse_length("003"), Ok(3));
        assert_eq!(parse_length("-1"), Ok(-1));
        assert_eq!(parse_length("2147483647"), Ok(2147483647));
        let bad = |t: &str, c: char| Err(BadLength { character: c, text: t.to_string() });
        assert_eq!(parse_length("x"), bad("x", 'x'));
        assert_eq!(parse_length(" "), bad(" ", ' '));
        assert_eq!(parse_length("3 "), bad("3 ", ' '));
        assert_eq!(parse_length(" 3 "), bad(" 3 ", ' '));
        assert_eq!(parse_length("3.0"), bad("3.0", '.'));
        assert_eq!(parse_length("3."), bad("3.", '.'));
        assert_eq!(parse_length("1e3"), bad("1e3", 'e'));
        assert_eq!(parse_length("1 2"), bad("1 2", ' '));
        assert_eq!(parse_length("2147483648"), bad("2147483648", '2'));
        assert_eq!(parse_length("10000000000"), bad("10000000000", '1'));
        assert_eq!(parse_length("-.5"), bad("-.5", '-'));
        assert_eq!(parse_length(".5"), bad(".5", '.'));
    }

    #[test]
    fn userenv_has_91_names() {
        assert_eq!(USERENV.len(), 91);
        assert!(USERENV.contains(&"SESSION_USER"));
        assert!(USERENV.contains(&"CURRENT_SCHEMA"));
        assert!(!USERENV.contains(&"NOPE"));
    }
}
