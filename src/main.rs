use tree_sitter::{Parser};
mod parser;

fn main() {
    let mut parser = Parser::new();
    let language = tree_sitter_go::LANGUAGE;
    parser
        .set_language(&language.into())
        .expect("Error loading go grammar");

    let source_code = r#"
package main

import "fmt"

func main() {
    fmt.Println("Hello, world")
}
"#;

    let tree = parser.parse(source_code, None).unwrap();
    let root = tree.root_node();

    
}
