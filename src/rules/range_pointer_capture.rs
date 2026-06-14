use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct RangePointerCapture;

impl RangePointerCapture {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "for_statement" {
            self.check_range_loop(node, source, file, diagnostics);
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }

    fn check_range_loop(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let range_clause = {
            let mut cursor = node.walk();
            let mut found = None;
            for child in node.children(&mut cursor) {
                if child.kind() == "range_clause" {
                    found = Some(child);
                    break;
                }
            }
            match found {
                Some(c) => c,
                None => return,
            }
        };

        let left = match range_clause.child_by_field_name("left") {
            Some(l) => l,
            None => return,
        };

        let range_vars: Vec<String> = (0..left.named_child_count())
            .filter_map(|i| left.named_child(i as u32))
            .filter(|n| n.kind() == "identifier")
            .filter_map(|n| n.utf8_text(source.as_bytes()).ok().map(str::to_owned))
            .filter(|name| name != "_")
            .collect();

        if range_vars.is_empty() {
            return;
        }

        if let Some(body) = node.child_by_field_name("body") {
            self.check_body_for_address_capture(body, &range_vars, source, file, diagnostics);
        }
    }

    fn check_body_for_address_capture(
        &self,
        node: Node,
        range_vars: &[String],
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "unary_expression" {
            if let Some(op) = node.child(0) {
                if op.utf8_text(source.as_bytes()).ok().as_deref() == Some("&") {
                    if let Some(operand) = node.child(1) {
                        if operand.kind() == "identifier" {
                            if let Ok(name) = operand.utf8_text(source.as_bytes()) {
                                if range_vars.iter().any(|v| v == name) {
                                    diagnostics.push(Diagnostic::new(
                                        file.to_string(),
                                        format!(
                                            "Taking the address of range variable `{}` captures the same pointer on every iteration; all stored pointers will reference the last element. Create a local copy (`c := {0}; use &c`) or take the address via the slice index instead.",
                                            name
                                        ),
                                        self.name(),
                                        node.start_position(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.check_body_for_address_capture(child, range_vars, source, file, diagnostics);
        }
    }
}

impl Rule for RangePointerCapture {
    fn name(&self) -> &'static str {
        "range_pointer_capture"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
