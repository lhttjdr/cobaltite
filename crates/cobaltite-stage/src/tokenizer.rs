//! `koopa.core.sources.test.TestTokenizer`: a source wrapper which tracks the
//! `^` marker in test samples, so that a test can check whether a parse
//! stopped where it was expected to.

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::data::{Data, Tag, TokenRef};
use cobaltite_core::sources::{Source, Unseen};

pub const MARKER_TEXT: &str = "^";

pub struct TestTokenizer {
    source: Box<dyn Source>,
    unseen: Unseen,
    marker: Option<TokenRef>,
    since_marker: VecDeque<Data>,
}

impl TestTokenizer {
    pub fn new(source: Box<dyn Source>) -> TestTokenizer {
        TestTokenizer { source, unseen: Unseen::default(), marker: None, since_marker: VecDeque::new() }
    }

    fn super_next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.source.next(),
        }
    }

    pub fn is_where_expected(&mut self) -> bool {
        if self.marker.is_none() {
            self.is_at_marker_or_end_of_source()
        } else {
            self.is_at_marker()
        }
    }

    fn is_at_marker_or_end_of_source(&mut self) -> bool {
        loop {
            let d = self.next();
            if self.marker.is_some() {
                return true;
            }
            let Some(d) = d else { return true };
            if let Data::Token(t) = &d {
                if !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
                    continue;
                }
                if !t.text().trim().is_empty() {
                    return false;
                }
            }
        }
    }

    fn is_at_marker(&self) -> bool {
        for d in &self.since_marker {
            let Data::Token(t) = d else { continue };
            if !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
                continue;
            }
            if !t.text().trim().is_empty() {
                return false;
            }
        }
        true
    }
}

impl Source for TestTokenizer {
    fn next(&mut self) -> Option<Data> {
        let mut d = self.super_next()?;
        if let Data::Token(t) = &d {
            if t.text() == MARKER_TEXT {
                self.marker = Some(t.clone());
                match self.super_next() {
                    Some(n) => d = n,
                    None => return None,
                }
            }
        }
        if self.marker.is_some() {
            self.since_marker.push_back(d.clone());
        }
        Some(d)
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data);
        if self.marker.is_some() {
            self.since_marker.pop_back();
            if self.since_marker.is_empty() {
                let m = self.marker.take().unwrap();
                self.unseen.push(Data::Token(m));
            }
        }
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(&mut *self.source)
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
