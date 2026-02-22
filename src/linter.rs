use crate::diagnostics::Diagnostic;
use crate::rules::empty_block::EmptyBlock;
use crate::rules::Rule;
use tree_sitter::Tree;

pub struct Linter {
    rules: Vec<Box<dyn Rule>>,
}

impl Linter {
    pub fn new() -> Self {
        Self {
            rules: vec![
                Box::new(EmptyBlock),
            ],
        }
    }

    pub fn run(
        &self,
        tree: &Tree,
        source: &str,
        file: &str,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        for rule in &self.rules {
            diagnostics.extend(rule.check(tree, source, file));
        }

        diagnostics
    }
}
