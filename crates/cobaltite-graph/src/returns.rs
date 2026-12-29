//! Where the control comes back from what a PERFORM performs.
//!
//! The end of a range goes back to what follows its PERFORM (HRLHLHPDFB01). If that is the end of
//! another range, it goes back from there too, and so on. Only a range which is entered and which
//! comes to its end counts: each has a [`Frame`] with the steps that its execution reaches.

use std::collections::{BTreeSet, HashMap, HashSet};

use cobaltite_semantics::flow::{Case, Flow, StepId, StepKind};

/// A PERFORM, or an I/O statement with a USE procedure.
pub(crate) struct Call {
    pub at: StepId,
    /// The first and the last procedure of the range.
    pub range: (usize, usize),
    /// What follows its return.
    pub then: Vec<(StepId, Case)>,
}

/// What the execution of a range reaches.
struct Frame {
    last: usize,
    seen: Vec<u64>,
    /// Whether it comes to its end.
    is_back: bool,
    /// The calls of it, each with the frame it is in.
    callers: Vec<(usize, usize)>,
    /// The ends of other ranges which it passes, itself or in what it performs, by a GO TO out of the range.
    passed: BTreeSet<usize>,
}

impl Frame {
    fn has(&self, step: StepId) -> bool {
        self.seen[step / 64] & (1 << (step % 64)) != 0
    }
}

/// Steps which are executed together: from the entries of the program, or in a range which that performs.
pub(crate) struct Context {
    /// The last procedure of the range.
    pub last: Option<usize>,
    seen: Vec<u64>,
}

impl Context {
    pub fn has(&self, step: StepId) -> bool {
        self.seen[step / 64] & (1 << (step % 64)) != 0
    }
}

pub(crate) struct Frames<'a> {
    flow: &'a Flow,
    pub calls: Vec<Call>,
    calls_at: HashMap<StepId, Vec<usize>>,
    lasts: HashSet<usize>,
    frames: Vec<Frame>,
    of_range: HashMap<(usize, usize), usize>,
    todo: Vec<(usize, StepId)>,
}

impl<'a> Frames<'a> {
    /// `declaratives`: the I/O statements with the USE section which can be executed for each.
    pub fn new(flow: &'a Flow, declaratives: &[(StepId, usize)]) -> Frames<'a> {
        let performs = flow.steps.iter().enumerate().filter_map(|(at, s)| match s.kind {
            StepKind::Perform { first, last } => Some(Call { at, range: (first, last), then: s.cases.clone() }),
            _ => None,
        });
        let uses = declaratives.iter().map(|&(at, section)| {
            let then = flow.steps[at].after.map(|a| (a, Case::Return)).into_iter().collect();
            Call { at, range: (section, section), then }
        });
        let calls: Vec<Call> = performs.chain(uses).collect();
        let mut calls_at: HashMap<StepId, Vec<usize>> = HashMap::new();
        for (i, c) in calls.iter().enumerate() {
            calls_at.entry(c.at).or_default().push(i);
        }
        let lasts = calls.iter().map(|c| c.range.1).collect();
        let mut all = Frames { flow, calls, calls_at, lasts, frames: Vec::new(), of_range: HashMap::new(), todo: Vec::new() };
        for i in 0..all.calls.len() {
            all.enter(all.calls[i].range);
        }
        while let Some((frame, step)) = all.todo.pop() {
            all.step(frame, step);
        }
        all
    }

    fn enter(&mut self, range: (usize, usize)) -> usize {
        if let Some(&f) = self.of_range.get(&range) {
            return f;
        }
        let seen = vec![0; self.flow.steps.len().div_ceil(64)];
        self.frames.push(Frame { last: range.1, seen, is_back: false, callers: Vec::new(), passed: BTreeSet::new() });
        let f = self.frames.len() - 1;
        self.of_range.insert(range, f);
        self.go(f, self.flow.procedures[range.0].0);
        f
    }

    fn go(&mut self, frame: usize, step: StepId) {
        let f = &mut self.frames[frame];
        if !f.has(step) {
            f.seen[step / 64] |= 1 << (step % 64);
            self.todo.push((frame, step));
        }
    }

    fn step(&mut self, frame: usize, step: StepId) {
        for call in self.calls_at.get(&step).cloned().unwrap_or_default() {
            let f = self.enter(self.calls[call].range);
            self.frames[f].callers.push((frame, call));
            if self.frames[f].is_back {
                self.go_on(frame, call);
            }
            for end in self.frames[f].passed.clone() {
                self.pass(frame, end);
            }
        }
        match self.flow.steps[step].kind {
            StepKind::Perform { .. } => return,
            StepKind::End(p) if p == self.frames[frame].last => return self.come_back(frame),
            StepKind::End(p) if self.lasts.contains(&p) => self.pass(frame, p),
            _ => {}
        }
        for i in 0..self.flow.steps[step].next.len() {
            self.go(frame, self.flow.steps[step].next[i]);
        }
    }

    fn go_on(&mut self, frame: usize, call: usize) {
        for i in 0..self.calls[call].then.len() {
            self.go(frame, self.calls[call].then[i].0);
        }
    }

    fn come_back(&mut self, frame: usize) {
        if !std::mem::replace(&mut self.frames[frame].is_back, true) {
            for (caller, call) in self.frames[frame].callers.clone() {
                self.go_on(caller, call);
            }
        }
    }

    /// The end of another range, in this frame: if that is one of those around it, it comes back there, at least with
    /// some compilers (PERFORM-TYPE of Micro Focus).
    fn pass(&mut self, frame: usize, end: usize) {
        let mut todo = vec![frame];
        while let Some(f) = todo.pop() {
            if self.frames[f].last == end {
                self.come_back(f);
            } else if self.frames[f].passed.insert(end) {
                todo.extend(self.frames[f].callers.iter().map(|c| c.0));
            }
        }
    }

    /// For each call, the nodes from whose end the control comes back to it. `direct` are the nodes which go on to the
    /// end of a procedure, `ends_after` the ends which what follows a call goes on to, in their order; `step_of` is the
    /// step of a node.
    pub fn exits<N: Copy + Ord>(&self, direct: &HashMap<usize, Vec<N>>, ends_after: &[Vec<usize>], step_of: impl Fn(N) -> StepId) -> Vec<BTreeSet<N>> {
        // The frames which come back at the end of each frame.
        let mut inner: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); self.frames.len()];
        for (f, frame) in self.frames.iter().enumerate() {
            for (call, c) in self.calls.iter().enumerate().filter(|(_, c)| frame.has(c.at)) {
                let performed = self.of_range[&c.range];
                if !self.frames[performed].is_back {
                    continue;
                }
                for &end in &ends_after[call] {
                    if end == frame.last {
                        inner[f].insert(performed);
                        break;
                    }
                    if frame.passed.contains(&end) {
                        for around in self.around(f, end) {
                            inner[around].insert(performed);
                        }
                    }
                }
            }
        }
        // The nodes at the end of a frame, of those which it executes.
        let own = |f: usize| {
            let end = self.frames[f].last;
            let is_reached = |s: StepId| self.frames[f].has(s) || self.frames.iter().any(|h| h.passed.contains(&end) && h.has(s));
            direct.get(&end).into_iter().flatten().copied().filter(|&n| is_reached(step_of(n))).collect::<Vec<N>>()
        };
        let own: Vec<Vec<N>> = (0..self.frames.len()).map(own).collect();
        let of_frame: Vec<BTreeSet<N>> = (0..self.frames.len())
            .map(|f| {
                let (mut seen, mut todo) = (HashSet::from([f]), vec![f]);
                let mut out: BTreeSet<N> = direct.get(&self.frames[f].last).into_iter().flatten().copied().collect();
                while let Some(g) = todo.pop() {
                    out.extend(&own[g]);
                    todo.extend(inner[g].iter().copied().filter(|&h| seen.insert(h)));
                }
                out
            })
            .collect();
        self.calls.iter().map(|c| of_frame[self.of_range[&c.range]].clone()).collect()
    }

    /// What the program executes from its entries on, and each range which it performs.
    pub fn contexts(&self, entries: &[StepId]) -> Vec<Context> {
        let mut own = Context { last: None, seen: vec![0; self.flow.steps.len().div_ceil(64)] };
        let mut performed: BTreeSet<usize> = BTreeSet::new();
        let mut todo = entries.to_vec();
        while let Some(step) = todo.pop() {
            if own.has(step) {
                continue;
            }
            own.seen[step / 64] |= 1 << (step % 64);
            for &call in self.calls_at.get(&step).into_iter().flatten() {
                let f = self.of_range[&self.calls[call].range];
                performed.insert(f);
                if self.frames[f].is_back {
                    todo.extend(self.calls[call].then.iter().map(|t| t.0));
                }
            }
            if !matches!(self.flow.steps[step].kind, StepKind::Perform { .. }) {
                todo.extend(&self.flow.steps[step].next);
            }
        }
        let mut more: Vec<usize> = performed.iter().copied().collect();
        while let Some(f) = more.pop() {
            let inside = self.calls.iter().filter(|c| self.frames[f].has(c.at)).map(|c| self.of_range[&c.range]);
            more.extend(inside.filter(|&g| performed.insert(g)));
        }
        let of = |f: usize| Context { last: Some(self.frames[f].last), seen: self.frames[f].seen.clone() };
        std::iter::once(own).chain(performed.into_iter().map(of)).collect()
    }

    /// The frames which end there and in which this one is executed.
    fn around(&self, frame: usize, end: usize) -> BTreeSet<usize> {
        let (mut seen, mut todo, mut out) = (HashSet::from([frame]), vec![frame], BTreeSet::new());
        while let Some(f) = todo.pop() {
            for &(caller, _) in &self.frames[f].callers {
                if self.frames[caller].last == end {
                    out.insert(caller);
                } else if seen.insert(caller) {
                    todo.push(caller);
                }
            }
        }
        out
    }
}
