//! Data targets (`koopa.core.targets`).

use std::any::Any;

use std::rc::Rc;

use crate::data::{Data, TokenRef};
use crate::trees::Tree;

pub trait Target: Any {
    fn push(&mut self, data: Data);

    fn done(&mut self) {}

    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Collects everything pushed to it (`ListTarget`).
#[derive(Default)]
pub struct ListTarget {
    pub data: Vec<Data>,
}

impl Target for ListTarget {
    fn push(&mut self, data: Data) {
        self.data.push(data)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Collects all tokens pushed to it (`TokenTracker`).
#[derive(Default)]
pub struct TokenTracker {
    pub tokens: Vec<TokenRef>,
    /// Trees which came by as a whole (directives, COPY and REPLACE
    /// statements), each with the number of `tokens` before it. Their tokens
    /// are not part of `tokens`: they do not count for coverage.
    pub trees: Vec<(usize, Rc<Tree>)>,
}

/// The tokens, including those of the trees in between.
pub fn all_tokens(tokens: &[TokenRef], trees: &[(usize, Rc<Tree>)]) -> Vec<TokenRef> {
    let mut all = Vec::with_capacity(tokens.len());
    let mut from = 0;
    for (at, tree) in trees {
        let at = (*at).clamp(from, tokens.len());
        all.extend_from_slice(&tokens[from..at]);
        all.extend(tree.tokens());
        from = at;
    }
    all.extend_from_slice(&tokens[from..]);
    all
}

impl TokenTracker {
    /// The token covering the given (1-based) position in the file.
    pub fn token_at(&self, position: i32) -> Option<&TokenRef> {
        let idx = self
            .tokens
            .partition_point(|t| t.end().position_in_file < position);
        let t = self.tokens.get(idx)?;
        if position >= t.start().position_in_file && position <= t.end().position_in_file {
            Some(t)
        } else {
            None
        }
    }
}

impl Target for TokenTracker {
    fn push(&mut self, data: Data) {
        match data {
            Data::Token(t) => self.tokens.push(t),
            Data::Tree(t) => self.trees.push((self.tokens.len(), t)),
            _ => {}
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Tags tokens as `LAND` or `WATER` based on the island markers in the
/// stream, then forwards to the wrapped target (`WaterTagger`).
pub struct WaterTagger<T: Target> {
    in_water: bool,
    in_unknown: bool,
    pub target: T,
}

impl<T: Target> WaterTagger<T> {
    pub fn new(target: T) -> Self {
        WaterTagger { in_water: false, in_unknown: false, target }
    }
}

impl<T: Target> Target for WaterTagger<T> {
    fn push(&mut self, data: Data) {
        use crate::data::Tag::{LAND, WATER};
        match &data {
            Data::OnLand if self.in_water => {
                self.in_water = false;
                return;
            }
            Data::InWater if !self.in_water => {
                self.in_water = true;
                return;
            }
            Data::Start(n) if &*n.name == "unknown" => self.in_unknown = true,
            Data::End(n) if &*n.name == "unknown" => self.in_unknown = false,
            _ => {}
        }
        let data = match data {
            Data::Token(t) => Data::Token(t.with_tags(&[if self.in_water || self.in_unknown { WATER } else { LAND }])),
            d => d,
        };
        self.target.push(data)
    }

    fn done(&mut self) {
        self.target.done()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Fans out to several targets (`CompositeTarget`).
#[derive(Default)]
pub struct CompositeTarget {
    pub targets: Vec<Box<dyn Target>>,
}

impl CompositeTarget {
    /// Finds the first target of the given type.
    pub fn get<T: Target>(&self) -> Option<&T> {
        self.targets.iter().find_map(|t| t.as_any().downcast_ref::<T>())
    }

    pub fn get_mut<T: Target>(&mut self) -> Option<&mut T> {
        self.targets.iter_mut().find_map(|t| t.as_any_mut().downcast_mut::<T>())
    }

    /// Removes and returns the first target of the given type.
    pub fn take<T: Target>(&mut self) -> Option<Box<T>> {
        let idx = self.targets.iter().position(|t| t.as_any().is::<T>())?;
        let t = self.targets.remove(idx);
        let any: Box<dyn Any> = t;
        any.downcast::<T>().ok()
    }
}

impl Target for CompositeTarget {
    fn push(&mut self, data: Data) {
        for t in &mut self.targets {
            t.push(data.clone())
        }
    }

    fn done(&mut self) {
        for t in &mut self.targets {
            t.done()
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
