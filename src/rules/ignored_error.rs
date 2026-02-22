use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct IgnoredError;

impl IgnoredError {
    // fn is_call_expression(node: Node) -> bool {
    //     node.kind() == "call_expression"
    // }

    fn visit(
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        match node.kind() {

            // Case 1: foo() ==> controverisal, might take it out, it reports error on fmt.Println
            // "expression_statement" => {
            //     if let Some(child) = node.named_child(0) {
            //         if Self::is_call_expression(child) {
            //             diagnostics.push(Diagnostic::new(
            //                 file.to_string(),
            //                 "Return value ignored (possible ignored error)"
            //                     .to_string(),
            //                 IgnoredError.name(),
            //                 child.start_position(),
            //             ));
            //         }
            //     }
            // }

            // Case 2: x, _ := foo()
            "short_var_declaration" | "assignment_statement" => {
                if let Some(lhs) = node.child_by_field_name("left") {
                    for i in 0..lhs.named_child_count() {
                        if let Some(id) = lhs.named_child(i as u32) {
                            if id.kind() == "identifier" {
                                if id
                                    .utf8_text(source.as_bytes())
                                    .unwrap_or("") == "_"
                                {
                                    diagnostics.push(Diagnostic::new(
                                        file.to_string(),
                                        "Error value assigned to blank identifier"
                                            .to_string(),
                                        IgnoredError.name(),
                                        id.start_position(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            _ => {}
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::visit(child, source, file, diagnostics);
            }
        }
    }
}

impl Rule for IgnoredError {
    fn name(&self) -> &'static str {
        "ignored_error"
    }

    fn check(
        &self,
        tree: &Tree,
        source: &str,
        file: &str,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();

        Self::visit(root, source, file, &mut diagnostics);

        diagnostics
    }
}
