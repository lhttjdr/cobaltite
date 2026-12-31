//! Ids of issues and tasks (DESIGN.md, 3.1).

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
}
