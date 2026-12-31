//! What nobody may read here: private words, keys and tokens which stand in an old text (DESIGN.md, 3.4). New ones are refused.

use crate::{Result, secrets, words};
use rusqlite::Connection;
use serde_json::Value;

/// Stands in the place of what is hidden.
const SIGN: &str = "▇▇▇";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hidden(pub(crate) Vec<String>);

impl Hidden {
    /// With the list of private words which is in force.
    pub fn of(connection: &Connection) -> Result<Hidden> {
        words::listed_in(connection).map(Hidden)
    }

    /// The text without them; its lines keep their numbers.
    pub fn mask(&self, text: String) -> String {
        let found = secrets::find(&text, &self.0);
        if found.is_empty() {
            return text;
        }
        let (mut clean, mut from) = (String::with_capacity(text.len()), 0);
        for one in found {
            clean.push_str(&text[from..one.at.start]);
            clean.push_str(SIGN);
            clean.extend(text[one.at.clone()].chars().filter(|c| *c == '\n'));
            from = one.at.end;
        }
        clean.push_str(&text[from..]);
        clean
    }

    /// All texts of an answer.
    pub fn mask_all(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.mask(std::mem::take(text)),
            Value::Array(list) => list.iter_mut().for_each(|v| self.mask_all(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.mask_all(v)),
            _ => {}
        }
    }
}

impl crate::Reader {
    /// What is hidden now.
    pub fn hidden(&self) -> Result<Hidden> {
        Hidden::of(self.connection())
    }
}

/// Was it read with something hidden in it? Written back so, the word would be lost.
pub(crate) fn is_in(text: &str) -> bool {
    text.contains(SIGN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn words_and_keys_are_hidden_and_lines_stay() {
        let hidden = Hidden(vec!["bunny hill".into()]);
        let key = format!("AKIA{}", "Q".repeat(16));
        let text = format!("a\nthe Bunny\n Hill and {key}\nbunnyhill");
        assert_eq!(hidden.mask(text), "a\nthe ▇▇▇\n and ▇▇▇\nbunnyhill");
        let mut value = json!({ "a": ["Bunny Hill", 1], "b": { "c": "x" } });
        hidden.mask_all(&mut value);
        assert_eq!(value, json!({ "a": ["▇▇▇", 1], "b": { "c": "x" } }));
    }
}
