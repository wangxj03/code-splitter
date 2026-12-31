use code_splitter::{CharCounter, Splitter};
use tree_sitter::Language;

/// Every non-whitespace byte of `code` must fall inside some chunk.
fn assert_no_bytes_dropped(lang: Language, code: &[u8], max_size: usize) {
    let splitter = Splitter::new(lang, CharCounter)
        .expect("Failed to create splitter")
        .with_max_size(max_size);
    let chunks = splitter.split(code).expect("Failed to split code");

    let mut covered = vec![false; code.len()];
    for chunk in &chunks {
        covered[chunk.range.start_byte..chunk.range.end_byte].fill(true);
    }
    let dropped = code
        .iter()
        .zip(&covered)
        .filter(|(b, c)| !b.is_ascii_whitespace() && !**c)
        .count();
    assert_eq!(
        dropped, 0,
        "{dropped} non-whitespace bytes missing from chunks"
    );
}

#[test]
fn keeps_long_markdown_paragraph() {
    let para = "word ".repeat(200);
    let code = format!("# Title\n\nShort intro.\n\n{para}\n\nEnd.\n");
    assert_no_bytes_dropped(tree_sitter_md::language(), code.as_bytes(), 100);
}

#[test]
fn keeps_long_python_comment() {
    let code = format!("# {}\nx = 1\n", "c".repeat(300));
    assert_no_bytes_dropped(tree_sitter_python::language(), code.as_bytes(), 100);
}

#[test]
fn keeps_long_python_string() {
    let code = format!("def f():\n    x = '{}'\n    return x\n", "a".repeat(300));
    assert_no_bytes_dropped(tree_sitter_python::language(), code.as_bytes(), 100);
}
