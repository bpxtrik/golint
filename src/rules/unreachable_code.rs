use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct UnreachableCode;

impl UnreachableCode {
    fn is_terminating(node: Node, source: &str) -> bool {
        match node.kind() {
            "return_statement" => true,
            "break_statement" => true,
            "continue_statement" => true,
            "fallthrough_statement" => true,
            "expression_statement" => {
                if let Some(child) = node.named_child(0) {
                    if child.kind() == "call_expression" {
                        if let Some(func) = child.child_by_field_name("function") {
                            if func
                                .utf8_text(source.as_bytes())
                                .unwrap_or("") == "panic"
                            {
                                return true;
                            }
                        }
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn check_statement_list(
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let mut found_terminator = false;

        for i in 0..node.named_child_count() {
            if let Some(stmt) = node.named_child(i as u32) {

                if found_terminator {
                    diagnostics.push(Diagnostic::new(
                        file.to_string(),
                        "Unreachable code detected".to_string(),
                        UnreachableCode.name(),
                        stmt.start_position(),
                    ));
                    continue;
                }

                if Self::is_terminating(stmt, source) {
                    found_terminator = true;
                }
            }
        }
    }

    fn visit(
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "statement_list" {
            Self::check_statement_list(node, source, file, diagnostics);
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::visit(child, source, file, diagnostics);
            }
        }
    }
}

impl Rule for UnreachableCode {
    fn name(&self) -> &'static str {
        "unreachable_code"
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
