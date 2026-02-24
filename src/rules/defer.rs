use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct DeferInLoop;

impl DeferInLoop {
    fn check_for_loop(
        node: Node,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                if child.kind() == "defer_statement" {
                    let position = child.start_position();

                    diagnostics.push(Diagnostic::new(
                        file.to_string(),
                        "defer statement inside for loop may delay resource release"
                            .to_string(),
                        DeferInLoop.name(),
                        position,
                    ));
                }

                Self::check_for_loop(child, file, diagnostics);
            }
        }
    }

    fn visit(
        node: Node,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "for_statement" {
            // only check for statement subtrees
            Self::check_for_loop(node, file, diagnostics);
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::visit(child, file, diagnostics);
            }
        }
    }
}

impl Rule for DeferInLoop {
    fn name(&self) -> &'static str {
        "defer_in_loop"
    }

    fn check(
        &self,
        tree: &Tree,
        _source: &str,
        file: &str,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();

        Self::visit(root, file, &mut diagnostics);

        diagnostics
    }
}
