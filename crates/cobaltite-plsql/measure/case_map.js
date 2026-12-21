// Writes crates/cobaltite-plsql/src/case_map.rs from the output of case_map.sql: node case_map.js <out>
// with case1.out (VARCHAR2) and case2.out (NVARCHAR2) in the current directory. It checks that the table of
// AL32UTF8 is that of AL16UTF16 without the mappings which make a character longer in UTF-8, and
// that INITCAP is as the module does it, on every code point.
const fs=require('fs');
function load(f){const U=new Map(),L=new Map(),I=new Map(),W=[];for(const l of fs.readFileSync(f,'utf8').split(/\r?\n/)){const [k,a,b]=l.split(' ');const d=h=>Buffer.from(h,'hex').toString('utf8');if(k=='U'){const x=[...d(b)];if(x.length!=1)throw l;U.set(+a,x[0].codePointAt(0))}if(k=='L'){const x=[...d(b)];if(x.length!=1)throw l;L.set(+a,x[0].codePointAt(0))}if(k=='I')I.set(+a,d(b));if(k=='W')W.push([+a,+b]);if(k=='T')throw l;}return {U,L,I,W};}
const db=load('case1.out'),nat=load('case2.out');
const blen=c=>Buffer.byteLength(String.fromCodePoint(c));
// db = national without the mappings which make the UTF-8 longer
for(const [m,n] of [[db.U,nat.U],[db.L,nat.L]]){
  const derived=new Map([...n].filter(([k,v])=>blen(v)<=blen(k)));
  if(derived.size!==m.size||[...m].some(([k,v])=>derived.get(k)!==v)) throw 'rule fails';
}
// INITCAP model for both
for(const t of [db,nat]){const isW=cp=>t.W.some(([a,b])=>cp>=a&&cp<=b);
 for(let cp=1;cp<0x110000;cp++){if(cp>=0xd800&&cp<=0xdfff)continue;const c=String.fromCodePoint(cp);const l=t.L.has(cp)?String.fromCodePoint(t.L.get(cp)):c;const u=t.U.has(cp)?String.fromCodePoint(t.U.get(cp)):c;
  const got=t.I.has(cp)?t.I.get(cp):'A'+u+(isW(cp)?'b':'B'); const exp='A'+l+(isW(cp)?'b':'B'); if(got!==exp) throw 'initcap '+cp.toString(16)+' '+got+' '+exp;}}
const hex=n=>'0x'+n.toString(16).toUpperCase();
const pairs=m=>{const a=[...m].sort((x,y)=>x[0]-y[0]);let s='';for(let i=0;i<a.length;i+=6)s+='    '+a.slice(i,i+6).map(([k,v])=>`(${hex(k)}, ${hex(v)})`).join(', ')+',\n';return s;};
const ranges=w=>{let s='';for(let i=0;i<w.length;i+=6)s+='    '+w.slice(i,i+6).map(([a,b])=>`(${hex(a)}, ${hex(b)})`).join(', ')+',\n';return s;};
const out=`//! The case of characters as Oracle Database changes it: UPPER, LOWER and INITCAP (SQL Language
//! Reference 23, ch. 7, UPPER, LOWER, INITCAP: "the return value is the same data type as char"),
//! and what INITCAP takes as a letter or a digit of a word. None of it is the table of Unicode as
//! Rust has it: the tables here are those of Oracle AI Database 26ai Free 23.26.4, measured in
//! PL/SQL on each code point from U+0001 to U+10FFFF but the surrogates (2026-12-21), for VARCHAR2
//! in AL32UTF8 and NVARCHAR2 in AL16UTF16: crates/cobaltite-plsql/measure/case_map.sql measures,
//! and case_map.js there writes this file.
//!
//! - A character becomes one character, never more (UPPER of ß is ß).
//! - The national character set has ${nat.U.size} mappings to upper case and ${nat.L.size} to lower case. The
//!   database character set has the same but those which make the character longer in AL32UTF8
//!   (two bytes to three, as U+023A to U+2C65): it keeps that character as it is.
//! - INITCAP makes the first character of each word upper case and the others lower case; a word
//!   is a run of the characters of [\`DATABASE_WORD\`] or [\`NATIONAL_WORD\`] (the letters with case
//!   and the digits of Unicode, about: no CJK ideograph, no letter without case).

/// UPPER of each character of the national character set which it changes, by its code point.
const UPPER: &[(u32, u32)] = &[
${pairs(nat.U)}];

/// LOWER of each character of the national character set which it changes, by its code point.
const LOWER: &[(u32, u32)] = &[
${pairs(nat.L)}];

/// The characters of a word for INITCAP in AL32UTF8: ranges of code points, first and last.
const DATABASE_WORD: &[(u32, u32)] = &[
${ranges(db.W)}];

/// The same in AL16UTF16.
const NATIONAL_WORD: &[(u32, u32)] = &[
${ranges(nat.W)}];

fn mapped(table: &[(u32, u32)], c: char, national: bool) -> char {
    match table.binary_search_by_key(&u32::from(c), |&(from, _)| from) {
        Ok(i) => {
            let to = char::from_u32(table[i].1).expect("the tables hold characters");
            if national || to.len_utf8() <= c.len_utf8() { to } else { c }
        }
        Err(_) => c,
    }
}

/// UPPER of a character, in the national character set or in that of the database.
pub fn upper(c: char, national: bool) -> char {
    mapped(UPPER, c, national)
}

/// LOWER of a character, in the national character set or in that of the database.
pub fn lower(c: char, national: bool) -> char {
    mapped(LOWER, c, national)
}

/// Whether INITCAP takes the character as one of a word.
pub fn is_word(c: char, national: bool) -> bool {
    let table = if national { NATIONAL_WORD } else { DATABASE_WORD };
    let c = u32::from(c);
    match table.binary_search_by_key(&c, |&(first, _)| first) {
        Ok(_) => true,
        Err(0) => false,
        Err(i) => c <= table[i - 1].1,
    }
}

/// UPPER of a text.
pub fn upper_text(s: &str, national: bool) -> String {
    s.chars().map(|c| upper(c, national)).collect()
}

/// LOWER of a text.
pub fn lower_text(s: &str, national: bool) -> String {
    s.chars().map(|c| lower(c, national)).collect()
}

/// INITCAP of a text: upper case after a character which is not of a word (and at the start),
/// lower case after one which is.
pub fn initcap(s: &str, national: bool) -> String {
    let mut in_word = false;
    s.chars()
        .map(|c| {
            let out = if in_word { lower(c, national) } else { upper(c, national) };
            in_word = is_word(c, national);
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sorted() {
        for t in [UPPER, LOWER, DATABASE_WORD, NATIONAL_WORD] {
            assert!(t.windows(2).all(|w| w[0].0 < w[1].0));
        }
        for t in [DATABASE_WORD, NATIONAL_WORD] {
            assert!(t.windows(2).all(|w| w[0].1 < w[1].0) && t.iter().all(|r| r.0 <= r.1));
        }
    }

    /// Measured on Oracle Free 23.26.4 (the module's script).
    #[test]
    fn measured_characters() {
        assert_eq!(upper_text("éàçøñ ß ǆ ΐ σς", false), "ÉÀÇØÑ ß Ǆ ΐ ΣΣ");
        assert_eq!(lower('İ', false), 'i');
        assert_eq!(upper('ı', false), 'I');
        assert_eq!(upper('ſ', false), 'S');
        assert_eq!(upper('\\u{1F80}', false), '\\u{1F88}');
        // Longer in AL32UTF8: kept there, changed in AL16UTF16.
        assert_eq!(lower('\\u{23A}', false), '\\u{23A}');
        assert_eq!(lower('\\u{23A}', true), '\\u{2C65}');
        assert_eq!(upper('\\u{250}', false), '\\u{250}');
        assert_eq!(upper('\\u{250}', true), '\\u{2C6F}');
        // Shorter is kept: U+2C65 to U+023A.
        assert_eq!(upper('\\u{2C65}', false), '\\u{23A}');
        assert_eq!(initcap("hello wORLD-x y_z 1a", false), "Hello World-X Y_Z 1a");
        assert_eq!(initcap("éCOLE 日本a ǆX", false), "École 日本A Ǆx");
        assert!(!is_word('日', false) && is_word('٣', false) && !is_word('\\u{380}', true) && is_word('\\u{380}', false));
    }
}
`;
fs.writeFileSync(process.argv[2],out);
console.log('written', nat.U.size, nat.L.size, db.W.length, nat.W.length);
