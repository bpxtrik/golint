mod parser;

fn main() {
    let tree = parser::parser::parse("test.go".to_string());
    let root = tree.root_node();
    println!("{:?}", root.to_sexp())
}
