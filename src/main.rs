mod parser;
mod diagnostics;
mod rules;
mod linter;

use linter::Linter;

fn main() {
    let file = "variable_shadowing_test.go".to_string();

    let (tree, source) = parser::parse(file.clone());

    let linter = Linter::new();

    let diagnostics = linter.run(&tree, &source, &file);

    for d in diagnostics {
        println!(
            "{}:{}:{} [{}] {}",
            d.file,
            d.line,
            d.column,
            d.rule,
            d.message
        );
    }
}
