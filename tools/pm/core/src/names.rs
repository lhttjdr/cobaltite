//! Ids and names of users (DESIGN.md, 2.1).

const SIGNS: [char; 22] = [
    '甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸', '子', '丑', '寅', '卯', '辰', '巳',
    '午', '未', '申', '酉', '戌', '亥',
];

/// a to z, then aa, ab, …
pub(crate) fn letters(number: usize) -> String {
    let (mut rest, mut found) = (number + 1, Vec::new());
    while rest > 0 {
        rest -= 1;
        found.push(b'a' + (rest % 26) as u8);
        rest /= 26;
    }
    found.iter().rev().map(|b| *b as char).collect()
}

/// 甲 to 亥, then 甲2, 乙2, …
pub(crate) fn sign(number: usize) -> String {
    let sign = SIGNS[number % SIGNS.len()];
    match number / SIGNS.len() {
        0 => sign.to_string(),
        round => format!("{sign}{}", round + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_22nd_23rd_26th_27th_and_703rd() {
        let of = |n: usize| (letters(n - 1), sign(n - 1));
        assert_eq!(of(1), ("a".into(), "甲".into()));
        assert_eq!(of(22), ("v".into(), "亥".into()));
        assert_eq!(of(23), ("w".into(), "甲2".into()));
        assert_eq!(of(26), ("z".into(), "丁2".into()));
        assert_eq!(of(27), ("aa".into(), "戊2".into()));
        assert_eq!(of(45), ("as".into(), "甲3".into()));
        assert_eq!(letters(702), "aaa");
    }
}
