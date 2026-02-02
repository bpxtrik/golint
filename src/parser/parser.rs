use std::fs;

use tree_sitter::Parser;
use tree_sitter::Tree;

pub fn parse(file_path: String) -> Tree {

    let source_code = fs::read_to_string(file_path).expect("Unable to parse file");

    let mut parser = Parser::new();
    let language = tree_sitter_go::LANGUAGE;
    parser
        .set_language(&language.into())
        .expect("Error loading go grammar");

    let tree = parser.parse(source_code, None).unwrap();
    return tree;
}

pub fn print_tree(node: tree_sitter::Node, source: &str, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let text = node.utf8_text(source.as_bytes()).unwrap_or("<non-utf8>");

    println!(
        "{}{} → {:?}",
        indent_str,
        node.kind(),
        text.replace("\n", "\\n")
    );

    for i in 0..node.child_count() {
        if let Some(child) = node.child(i as u32) {
            print_tree(child, source, indent + 1);
        }
    }
}
