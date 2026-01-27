use tree_sitter::Node;

pub fn print_tree(node: tree_sitter::Node, source: &str, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let text = node
        .utf8_text(source.as_bytes())
        .unwrap_or("<non-utf8>");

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
