use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct RangeCopyModification;

impl RangeCopyModification {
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

        let named_children: Vec<Node> = (0..left.named_child_count())
            .filter_map(|i| left.named_child(i as u32))
            .filter(|n| n.kind() == "identifier")
            .collect();

        if named_children.len() < 2 {
            return;
        }

        let value_name = match named_children[1].utf8_text(source.as_bytes()) {
            Ok(name) if name != "_" => name,
            _ => return,
        };

        if let Some(body) = node.child_by_field_name("body") {
            self.check_body_for_field_writes(body, value_name, source, file, diagnostics);
        }
    }

    fn check_body_for_field_writes(
        &self,
        node: Node,
        value_var: &str,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        match node.kind() {
            "assignment_statement" => {
                if let Some(left) = node.child_by_field_name("left") {
                    let mut cursor = left.walk();
                    for expr in left.children(&mut cursor) {
                        self.check_selector_write(expr, value_var, source, file, diagnostics);
                    }
                }
            }
            "inc_statement" | "dec_statement" => {
                if let Some(operand) = node.named_child(0) {
                    self.check_selector_write(operand, value_var, source, file, diagnostics);
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.check_body_for_field_writes(child, value_var, source, file, diagnostics);
        }
    }

    fn check_selector_write(
        &self,
        node: Node,
        value_var: &str,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() != "selector_expression" {
            return;
        }
        let operand = match node.child_by_field_name("operand") {
            Some(o) => o,
            None => return,
        };
        if operand.kind() != "identifier" {
            return;
        }
        let name = match operand.utf8_text(source.as_bytes()) {
            Ok(n) => n,
            Err(_) => return,
        };
        if name != value_var {
            return;
        }
        let expr_text = node.utf8_text(source.as_bytes()).unwrap_or(value_var);
        diagnostics.push(Diagnostic::new(
            file.to_string(),
            format!(
                "Writing to `{}` modifies a copy of the range element, not the original. Use an index-based loop `for i := range slice {{ slice[i].Field = ... }}` to modify the original.",
                expr_text
            ),
            self.name(),
            node.start_position(),
        ));
    }
}

impl Rule for RangeCopyModification {
    fn name(&self) -> &'static str {
        "range_copy_modification"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
