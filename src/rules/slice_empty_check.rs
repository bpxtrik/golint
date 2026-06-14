use std::collections::HashSet;

use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct SliceEmptyCheck;

impl SliceEmptyCheck {
    fn collect_slice_vars(&self, node: Node, source: &str, vars: &mut HashSet<String>) {
        match node.kind() {
            "var_declaration" => {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "var_spec" {
                        if let Some(type_node) = child.child_by_field_name("type") {
                            if type_node.kind() == "slice_type" {
                                let mut name_cursor = child.walk();
                                for name_child in child.children(&mut name_cursor) {
                                    if name_child.kind() == "identifier" {
                                        if let Ok(name) = name_child.utf8_text(source.as_bytes()) {
                                            vars.insert(name.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            "short_var_declaration" => {
                if let Some(right) = node.child_by_field_name("right") {
                    if self.is_slice_rhs(right, source) {
                        if let Some(left) = node.child_by_field_name("left") {
                            let mut cursor = left.walk();
                            for id in left.children(&mut cursor) {
                                if id.kind() == "identifier" {
                                    if let Ok(name) = id.utf8_text(source.as_bytes()) {
                                        if name != "_" {
                                            vars.insert(name.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_slice_vars(child, source, vars);
        }
    }

    fn is_slice_rhs(&self, node: Node, source: &str) -> bool {
        match node.kind() {
            "composite_literal" => node
                .child_by_field_name("type")
                .map(|t| t.kind() == "slice_type")
                .unwrap_or(false),
            "call_expression" => {
                if let Some(func) = node.child_by_field_name("function") {
                    if func.utf8_text(source.as_bytes()).ok().as_deref() == Some("make") {
                        if let Some(args) = node.child_by_field_name("arguments") {
                            return args
                                .named_child(0)
                                .map(|n| n.kind() == "slice_type")
                                .unwrap_or(false);
                        }
                    }
                }
                false
            }
            "expression_list" => node
                .named_child(0)
                .map(|n| self.is_slice_rhs(n, source))
                .unwrap_or(false),
            _ => false,
        }
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        slice_vars: &HashSet<String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "binary_expression" {
            if let Some(op_node) = node.child(1) {
                if let Ok(op) = op_node.utf8_text(source.as_bytes()) {
                    if op == "==" || op == "!=" {
                        let left = node.child_by_field_name("left");
                        let right = node.child_by_field_name("right");

                        let slice_side = match (&left, &right) {
                            (Some(l), Some(r)) if r.kind() == "nil" => Some(*l),
                            (Some(l), Some(r)) if l.kind() == "nil" => Some(*r),
                            _ => None,
                        };

                        if let Some(slice_node) = slice_side {
                            if slice_node.kind() == "identifier" {
                                if let Ok(name) = slice_node.utf8_text(source.as_bytes()) {
                                    if slice_vars.contains(name) {
                                        let preferred = if op == "==" {
                                            "len(s) == 0"
                                        } else {
                                            "len(s) > 0"
                                        };
                                        diagnostics.push(Diagnostic::new(
                                            file.to_string(),
                                            format!(
                                                "Checking slice `{}` against nil. Prefer `{}` to handle both nil and empty slices consistently.",
                                                name, preferred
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
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, slice_vars, diagnostics);
        }
    }
}

impl Rule for SliceEmptyCheck {
    fn name(&self) -> &'static str {
        "slice_empty_check"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let mut slice_vars = HashSet::new();
        self.collect_slice_vars(tree.root_node(), source, &mut slice_vars);
        self.visit(tree.root_node(), source, file, &slice_vars, &mut diagnostics);
        diagnostics
    }
}
