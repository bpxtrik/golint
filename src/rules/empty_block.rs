use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct EmptyBlock;

impl EmptyBlock {
    fn visit(
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "block" {
            let mut named_children = 0;

            for i in 0..node.named_child_count() {
                if node.named_child(i as u32).is_some() {
                    named_children += 1;
                }
            }

            if named_children == 0 {
                // we have empty block
                let position = node.start_position();

                diagnostics.push(Diagnostic::new(
                    file.to_string(),
                    "Empty code block detected".to_string(),
                    EmptyBlock.name(),
                    position,
                ));
            }
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::visit(child, source, file, diagnostics);
            }
        }
    }
}

impl Rule for EmptyBlock {
    fn name(&self) -> &'static str {
        "empty_block"
    }

    fn check(
        &self,
        tree: &Tree,
        source_code: &str,
        file: &str,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();

        Self::visit(root, source_code, file, &mut diagnostics);

        diagnostics
    }
}
