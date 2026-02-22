use std::fs;
use tree_sitter::Parser;
use tree_sitter::Tree;

pub fn parse(file_path: String) -> (Tree, String) {
    let source_code =
        fs::read_to_string(&file_path).expect("Unable to read file");

    let mut parser = Parser::new();
    let language = tree_sitter_go::LANGUAGE;

    parser
        .set_language(&language.into())
        .expect("Error loading go grammar");

    let tree = parser.parse(&source_code, None).unwrap();

    (tree, source_code)
}
