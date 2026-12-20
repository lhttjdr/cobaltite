//! Measures the heap of a parse, with a counting allocator: `scan_mem [--preprocess] [-I DIR]... [--dialect NAME] FILE...`
//!
//! The grammars are built before, as a scan of a repository does once for all its threads; they are
//! shared and not counted again. For each file it prints the live bytes before the parse, the peak
//! during it (the grammars are in both), and after it what is still held: the tree and the tokens.
//! Then what the tree holds: its nodes, its leaves, the tokens which are in them and their text.
//!
//! The dialect is MF unless `--dialect` says otherwise, as `check --dialect MF`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParserConfig};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn add(n: isize) {
    let before = if n >= 0 { LIVE.fetch_add(n as usize, Ordering::Relaxed) } else { LIVE.fetch_sub((-n) as usize, Ordering::Relaxed) };
    let now = if n >= 0 { before + n as usize } else { before - (-n) as usize };
    PEAK.fetch_max(now, Ordering::Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = System.alloc(layout);
        if !p.is_null() {
            add(layout.size() as isize);
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        add(-(layout.size() as isize));
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = System.realloc(ptr, layout, new_size);
        if !p.is_null() {
            add(new_size as isize - layout.size() as isize);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(layout);
        if !p.is_null() {
            add(layout.size() as isize);
        }
        p
    }
}

#[global_allocator]
static A: Counting = Counting;

fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

fn reset_peak() -> usize {
    let l = live();
    PEAK.store(l, Ordering::Relaxed);
    l
}

fn peak() -> usize {
    PEAK.load(Ordering::Relaxed)
}

fn mb(n: usize) -> String {
    format!("{:.2} MB", n as f64 / 1e6)
}

/// What is in a tree: its nodes, its leaves (which hold a token), the tokens of those, each once, and
/// the bytes of their text.
#[derive(Default)]
struct Counted {
    nodes: usize,
    leaves: usize,
    tokens: HashSet<*const ()>,
    text: usize,
}

impl Counted {
    fn walk(&mut self, t: &Rc<Tree>) {
        self.nodes += 1;
        if let Some(token) = t.token() {
            self.leaves += 1;
            if self.tokens.insert(Rc::as_ptr(token) as *const ()) {
                self.text += token.text().len();
            }
        }
        for c in t.children() {
            self.walk(&c);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut preprocess = false;
    let mut dialect: Option<Dialect> = Dialect::from_name("MF");
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--preprocess" => preprocess = true,
            "-I" => {
                i += 1;
                dirs.push(PathBuf::from(&args[i]));
            }
            "--dialect" => {
                i += 1;
                dialect = Dialect::from_name(&args[i].to_uppercase());
                if dialect.is_none() {
                    eprintln!("Unknown dialect: {}", args[i]);
                    std::process::exit(2);
                }
            }
            f => files.push(PathBuf::from(f)),
        }
        i += 1;
    }
    if files.is_empty() {
        eprintln!("usage: scan_mem [--preprocess] [-I DIR]... [--dialect NAME] FILE...");
        std::process::exit(2);
    }
    let grammars: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
    println!("grammars: live {} (peak during the build {})", mb(live()), mb(peak()));
    let config = ParserConfig { preprocessing: preprocess, copybook_paths: dirs, dialect, ..Default::default() };
    for file in &files {
        let text = cobaltite_core::util::read_source_file(file).unwrap();
        let parser = CobolParser::with_grammars(config.clone(), grammars.clone()).unwrap();
        let before = reset_peak();
        let start = Instant::now();
        let results = parser.parse_text(Some(file), &text);
        let elapsed = start.elapsed().as_secs_f64();
        let (p, after) = (peak(), live());
        let mut counted = Counted::default();
        if let Some(tree) = &results.tree {
            counted.walk(tree);
        }
        println!(
            "{}: valid {}, {:.3} s, before {}, peak {} (+{}), after {} (+{}), {} tree nodes ({} leaves), {} tokens, {} B of token text",
            file.display(),
            results.valid,
            elapsed,
            mb(before),
            mb(p),
            mb(p.saturating_sub(before)),
            mb(after),
            mb(after.saturating_sub(before)),
            counted.nodes,
            counted.leaves,
            counted.tokens.len(),
            counted.text,
        );
    }
}
