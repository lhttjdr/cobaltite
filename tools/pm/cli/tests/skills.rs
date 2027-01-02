//! The three skills point at the brief template (DESIGN.md, 5.1; cases BR-040 to BR-042).

use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The four fenced `markdown` blocks of DESIGN.md 5.1 between **The skills** and **Tests**, in order:
/// task-work's new section, the pm-service `| An issue |` row, the task-flow line 16 and the task-flow line 49.
fn design_blocks() -> Vec<String> {
    let design =
        std::fs::read_to_string(repository().join("tools/pm/DESIGN.md")).expect("tools/pm/DESIGN.md");
    let part = design
        .split_once("**The skills**")
        .expect("**The skills** in DESIGN.md 5.1")
        .1;
    let part = part
        .split_once("**Tests**")
        .expect("**Tests** after **The skills**")
        .0;
    let mut blocks = Vec::new();
    let mut rest = part;
    while let Some((_, after)) = rest.split_once("```markdown\n") {
        let (block, after_block) = after.split_once("\n```").expect("a closed markdown block");
        blocks.push(block.to_owned());
        rest = after_block;
    }
    blocks
}

/// BR-040..BR-042: each of the four blocks of DESIGN.md 5.1 stands verbatim in its skill file, names the six sections
/// in order and the template command.
#[test]
fn skills_point_at_the_brief_template() {
    let blocks = design_blocks();
    assert_eq!(blocks.len(), 4, "four markdown blocks in DESIGN.md 5.1 The skills");
    let places = [
        (".claude/skills/task-work/SKILL.md", "task-work ## The brief"),
        (".claude/skills/pm-service/SKILL.md", "pm-service SKILL.md:46"),
        (".claude/skills/task-flow/SKILL.md", "task-flow SKILL.md:16"),
        (".claude/skills/task-flow/SKILL.md", "task-flow SKILL.md:49"),
    ];
    for ((file, what), block) in places.iter().zip(&blocks) {
        let text = std::fs::read_to_string(repository().join(file)).unwrap();
        assert!(
            text.contains(block.as_str()),
            "{file} ({what}) does not carry its block of DESIGN.md 5.1 verbatim"
        );
    }
    let names = ["背景", "作业内容", "参考资料·输入", "完成·交付条件", "成果物·输出", "边界"];
    for (block, (file, what)) in blocks.iter().zip(places.iter()) {
        let mut at = 0;
        for name in names {
            let Some(i) = block[at..].find(name) else {
                panic!("{file} ({what}) does not name the six sections in order: {name} is missing");
            };
            at += i + name.len();
        }
        assert!(
            block.contains("pm template brief"),
            "{file} ({what}) does not name `pm template brief`"
        );
    }
}
