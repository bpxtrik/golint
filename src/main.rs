mod cli;
mod diagnostics;
mod linter;
mod parser;
mod rules;

use cli::Args;
use linter::Linter;

fn main() {
    let args = Args::parse_args();

    let file = args.file.to_string_lossy().to_string();

    let (tree, source) = parser::parse(file.clone());
    let linter = Linter::new();
    let diagnostics = linter.run(&tree, &source, &file);

    if !diagnostics.is_empty() {
        for d in diagnostics {
            println!(
                "{}:{}:{} [{}] {}",
                d.file, d.line, d.column, d.rule, d.message
            );
        }
    }
}

