use tree_sitter::Node;

fn print_tree(node: Node, source: &str, depth: usize) {
    let indent = "  ".repeat(depth);
    println!("{}{}: {} - {}", indent, node.kind(), node.start_position().row, node.end_position().row);
    
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        print_tree(child, source, depth + 1);
    }
}

fn main() {
    let source = std::fs::read_to_string("generics_test.go").unwrap();
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_go::LANGUAGE.into()).unwrap();
    let tree = parser.parse(&source, None).unwrap();
    print_tree(tree.root_node(), &source, 0);
}
