//! The order of work: points from five marks (DESIGN.md, 6.1; the rule is `priority.md` of the ledger).

use crate::requests::{Done, not_empty, of_item, the_item};
use crate::rows::{Tx, query};
use crate::sprint::told_words;
use crate::templates::Template;
use crate::work::text;
use crate::{Result, bad};
use pm_api::{Actor, Mark};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// An issue of unknown size counts as one of this many hours.
const USUAL_H: f64 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Points {
    pub id: String,
    pub state: String,
    /// c, m, r, g, u; None: it has no marks.
    pub marks: Option<[f64; 5]>,
    /// From its own marks, with the floors.
    pub own: Option<f64>,
    /// With what it inherits from the issues which wait for it.
    pub points: Option<f64>,
    /// Points × size factor × 1.2 for written code: what the order goes by.
    pub order: f64,
    pub hours: f64,
    pub progress: i64,
    /// Its code is submitted or passed.
    pub written: bool,
    /// The words of the user, and the change in which they came: before all figures.
    pub first: Option<(String, i64)>,
}

impl Points {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "state": self.state, "marks": self.marks.map(|[c, m, r, g, u]| json!({ "c": c, "m": m, "r": r, "g": g, "u": u })),
            "own": self.own, "points": self.points, "inherited": self.points > self.own, "order": self.order, "hours": self.hours,
            "progress": self.progress, "written": self.written, "first": self.first.as_ref().map(|f| &f.0),
        })
    }
}

/// `3.0 C + 2.5 M + 2.0 R + 1.5 G + 1.0 U`; a single very bad side is not averaged away.
fn from_marks([c, m, r, g, u]: [f64; 5]) -> f64 {
    let plain = 3.0 * c + 2.5 * m + 2.0 * r + 1.5 * g + u;
    let floor = |at: f64, when: bool| if when { at + plain / 10.0 } else { 0.0 };
    plain
        .max(floor(80.0, c >= 10.0 && r >= 6.0))
        .max(floor(75.0, m >= 10.0))
        .max(floor(
            55.0,
            c >= 10.0 || (c >= 6.0 && u >= 6.0 && r >= 4.0) || u >= 10.0,
        ))
}

fn size_factor(hours: f64) -> f64 {
    [(0.5, 1.3), (2.0, 1.15), (5.0, 1.0), (10.0, 0.9)]
        .iter()
        .find(|(top, _)| hours <= *top)
        .map_or(0.8, |(_, f)| *f)
}

/// All open issues, the first to be done first.
pub(crate) fn of(connection: &Connection) -> Result<Vec<Points>> {
    let mut templates: HashMap<(String, i64), Template> = HashMap::new();
    for row in query(connection, "SELECT * FROM template", &[])? {
        templates.insert(
            (
                text(&row, "name").into(),
                row["version"].as_i64().unwrap_or(0),
            ),
            Template::parse(text(&row, "text"))?,
        );
    }
    let mut tasks: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for row in query(
        connection,
        "SELECT i.parent, s.key, i.state FROM task s JOIN item i ON i.id = s.item ORDER BY i.position",
        &[],
    )? {
        tasks
            .entry(text(&row, "parent").into())
            .or_default()
            .push((text(&row, "key").into(), text(&row, "state").into()));
    }
    let sql = "SELECT i.id, i.state, i.field_versions, t.*, m.c, m.m, m.r, m.g, m.u FROM item i JOIN issue t ON t.item = i.id LEFT JOIN mark m ON m.item = i.id
        WHERE i.state NOT IN ('done', 'dropped') ORDER BY i.id";
    let mut all: BTreeMap<String, Points> = BTreeMap::new();
    for row in query(connection, sql, &[])? {
        let id = text(&row, "id").to_owned();
        let template = templates.get(&(
            text(&row, "template").to_owned(),
            row["template_version"].as_i64().unwrap_or(0),
        ));
        let tasks = tasks.remove(&id).unwrap_or_default();
        let written = |(key, state): &(String, String)| {
            matches!(state.as_str(), "review" | "done")
                && template
                    .and_then(|t| t.task(key))
                    .is_some_and(|s| s.written)
        };
        let number = |name: &str| row[name].as_f64();
        let marks = number("c").map(|c| {
            [
                c,
                number("m").unwrap_or(0.0),
                number("r").unwrap_or(0.0),
                number("g").unwrap_or(0.0),
                number("u").unwrap_or(0.0),
            ]
        });
        let own = marks.map(from_marks);
        let first = row["first"].as_str().map(|words| {
            let versions = crate::rows::field_versions(&row).unwrap_or_default();
            (
                words.to_owned(),
                versions
                    .get("first")
                    .and_then(|v| v[1].as_i64())
                    .unwrap_or(0),
            )
        });
        let points = Points {
            state: text(&row, "state").into(),
            marks,
            own,
            points: own,
            order: 0.0,
            hours: number("estimate_h").unwrap_or(USUAL_H),
            written: tasks.iter().any(written),
            progress: crate::templates::progress(template, text(&row, "state"), tasks.into_iter()),
            first,
            id: id.clone(),
        };
        all.insert(id, points);
    }
    // An issue has at least the points of the highest one which waits for it and whose code is not written yet.
    let waits: Vec<_> = query(
        connection,
        "SELECT \"from\" AS item, \"to\" AS on_item FROM issue_link WHERE kind = 'waits_for' AND until IS NULL",
        &[],
    )?;
    for _ in 0..all.len() {
        let mut changed = false;
        for row in &waits {
            let Some(from) = all
                .get(text(row, "item"))
                .filter(|p| !p.written)
                .and_then(|p| p.points)
            else {
                continue;
            };
            if let Some(on) = all.get_mut(text(row, "on_item"))
                && on.points.is_none_or(|p| p < from)
            {
                on.points = Some(from);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut all: Vec<_> = all.into_values().collect();
    for issue in &mut all {
        let rest = issue.hours * (1.0 - issue.progress.min(95) as f64 / 100.0);
        let mut factor = size_factor(rest);
        // A common cause is never put off for its size.
        if issue.marks.is_some_and(|[_, m, _, g, _]| m.max(g) >= 8.0) {
            factor = factor.max(1.0);
        }
        issue.order = issue.points.unwrap_or(0.0) * factor * if issue.written { 1.2 } else { 1.0 };
    }
    all.sort_by(|a, b| {
        let first = |p: &Points| p.first.as_ref().map_or(i64::MAX, |f| f.1);
        first(a)
            .cmp(&first(b))
            .then(b.order.total_cmp(&a.order))
            .then((a.id.len(), &a.id).cmp(&(b.id.len(), &b.id)))
    });
    Ok(all)
}

pub(crate) fn set_mark(tx: &mut Tx<'_>, who: &Actor, item: &str, mark: &Mark) -> Result<Done> {
    if the_item(tx, item)?["kind"] != json!("issue") {
        return Err(bad(format!("{item} is no issue.")));
    }
    if [mark.c, mark.m, mark.r, mark.g, mark.u]
        .iter()
        .any(|m| !(0..=10).contains(m))
    {
        return Err(bad("A mark is 0 to 10."));
    }
    not_empty("ground", &mark.ground)?;
    let row = json!({ "c": mark.c, "m": mark.m, "r": mark.r, "g": mark.g, "u": mark.u, "ground": mark.ground, "user": who.user, "at": tx.now });
    let old = tx
        .query("SELECT * FROM mark WHERE item = ?1", &[&item])?
        .pop();
    if let Some(old) = old {
        let same = ["c", "m", "r", "g", "u", "ground"]
            .iter()
            .all(|n| old[*n] == row[*n]);
        if !same {
            tx.update("mark", json!({ "number": old["number"] }), row)?;
        }
    } else {
        let mut row = crate::rows::fields(row);
        row.insert("number".into(), json!(tx.next_number("mark")?));
        row.insert("item".into(), json!(item));
        tx.insert("mark", row.into())?;
    }
    let found = of(tx.connection())?.into_iter().find(|p| p.id == item);
    let mut done = of_item(item, None);
    done.more
        .insert("points".into(), json!(found.and_then(|p| p.points)));
    Ok(done)
}

/// "First": the words of the user, which go before every figure.
pub(crate) fn set_first(
    tx: &mut Tx<'_>,
    item: &str,
    words: Option<&str>,
    told: Option<&str>,
) -> Result<Done> {
    if the_item(tx, item)?["kind"] != json!("issue") {
        return Err(bad(format!("{item} is no issue.")));
    }
    if words.is_some_and(|w| w.trim().is_empty()) {
        return Err(bad(
            "words is empty: leave it out to put the issue back into its order.",
        ));
    }
    tx.set_item(item, json!({ "first": words }))?;
    Ok(Done {
        reason: told.map(told_words),
        ..of_item(item, None)
    })
}

/// high, medium and low follow from the points. What the user put first or named, and what has no points, stays as it is.
pub(crate) fn set_priorities(tx: &mut Tx<'_>) -> Result<()> {
    for issue in of(tx.connection())? {
        let (Some(points), None) = (issue.points, &issue.first) else {
            continue;
        };
        if tx
            .row("issue", json!({ "item": issue.id }))?
            .is_some_and(|t| !t["priority_told"].is_null())
        {
            continue;
        }
        let priority = if points >= 55.0 {
            "high"
        } else if points >= 35.0 {
            "medium"
        } else {
            "low"
        };
        tx.set_item(&issue.id, json!({ "priority": priority }))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_and_factors() {
        for (marks, points) in [
            ([0.0; 5], 0.0),
            ([4.0, 4.0, 4.0, 4.0, 4.0], 40.0),
            ([10.0, 10.0, 10.0, 10.0, 10.0], 100.0),
            ([10.0, 0.0, 6.0, 0.0, 0.0], 84.2),
            ([10.0, 0.0, 5.0, 0.0, 0.0], 59.0),
            ([0.0, 10.0, 0.0, 0.0, 0.0], 77.5),
            ([6.0, 0.0, 4.0, 0.0, 6.0], 58.2),
            ([6.0, 0.0, 3.0, 0.0, 6.0], 30.0),
            ([0.0, 0.0, 0.0, 0.0, 10.0], 56.0),
        ] {
            assert!(
                (from_marks(marks) - points).abs() < 1e-9,
                "{marks:?}: {}",
                from_marks(marks)
            );
        }
        for (hours, factor) in [
            (0.5, 1.3),
            (0.6, 1.15),
            (2.0, 1.15),
            (5.0, 1.0),
            (10.0, 0.9),
            (10.1, 0.8),
        ] {
            assert_eq!(size_factor(hours), factor, "{hours}");
        }
    }
}
