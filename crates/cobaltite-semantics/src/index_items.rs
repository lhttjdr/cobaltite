//! The index-names as items, for what looks at items only.

use crate::{DataItem, Model, Section, Usage};

/// The model with an item behind those of each program for each of its index-names, in their order: of the class index, and with
/// a storage of its own: it is not in the record of the table (HRLHLHPDF40F). Its uses
/// ([`crate::Program::index_uses`]) are among those of the items. `None` if there is no index-name.
///
/// The node of such an item is the `indexName` in the OCCURS clause, which no other item has.
pub fn with_index_names(model: &Model) -> Option<Model> {
    if model.programs.iter().all(|p| p.indexes.is_empty()) {
        return None;
    }
    let mut out = model.clone();
    for p in &mut out.programs {
        let first = p.items.len();
        for x in &p.indexes {
            let record = &p.items[p.record_of(x.item)];
            let of_file = record.file.is_some_and(|f| p.files[f].global);
            let item = DataItem {
                level: 77,
                name: Some(x.name.clone()),
                node: x.name_node.clone(),
                name_node: Some(x.name_node.clone()),
                parent: None,
                children: Vec::new(),
                // That of a table in the linkage section is in the Working-Storage Section (HRLHLHPDF40F); with REENTRANT it is
                // in the Local-Storage Section, which is not looked at.
                section: if matches!(record.section, Section::LocalStorage | Section::Block) { record.section } else { Section::WorkingStorage },
                file: None,
                picture: None,
                usage: Usage::Index,
                usage_bytes: None,
                sign: None,
                occurs: None,
                redefines: None,
                renames: None,
                synchronized: false,
                synchronized_itself: false,
                utf32: false,
                national_group: false,
                bit_group: false,
                justified: false,
                blank_when_zero: false,
                // "that index-name also possesses the global attribute" (HRLHLHCLANU910).
                global: record.global || of_file,
                external: false,
                value: None,
                value_clause: None,
                type_of: None,
                points_to: None,
                copy_of: None,
                keeps_constant: false,
                has_conditions: false,
                incomplete: false,
                lacks_clauses: false,
                after_gap: false,
                layout: None,
            };
            p.items.push(item);
        }
        let uses = std::mem::take(&mut p.index_uses);
        p.uses.extend(uses.into_iter().map(|u| crate::Use { item: first + u.item, ..u }));
    }
    Some(out)
}
