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

/// The id of the `n`th task of an issue: `T1268-2`. Those of a sprint have a dot, since its own id has dashes: `2027-01-01.1`.
pub(crate) fn task_id(of: &str, n: impl std::fmt::Display) -> String {
    let between = if of.starts_with(|c: char| c.is_ascii_digit()) {
        '.'
    } else {
        '-'
    };
    format!("{of}{between}{n}")
}

/// `T1268` and 2 of `T1268-2`; None: it is no task.
pub(crate) fn parts_of(id: &str) -> Option<(&str, usize)> {
    let between = if id.starts_with(|c: char| c.is_ascii_digit()) {
        '.'
    } else {
        '-'
    };
    let (of, n) = id.split_once(between)?;
    Some((of, n.parse().ok()?))
}

/// The issue or sprint of a task; an issue is its own.
pub(crate) fn owner_of(id: &str) -> &str {
    parts_of(id).map_or(id, |p| p.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_tasks() {
        for (id, parts) in [
            ("T1268-2", Some(("T1268", 2))),
            ("B309-3", Some(("B309", 3))),
            ("2027-01-01.1", Some(("2027-01-01", 1))),
            ("T1268", None),
            ("2027-01-01", None),
            ("T1268-x", None),
        ] {
            assert_eq!(parts_of(id), parts, "{id}");
            if let Some((of, n)) = parts {
                assert_eq!((task_id(of, n).as_str(), owner_of(id)), (id, of));
            } else {
                assert_eq!(owner_of(id), id);
            }
        }
    }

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
