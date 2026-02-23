use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct VariableShadowing;

impl VariableShadowing {
    fn check_scope(
        node: Node,
        source: &str,
        file: &str,
        parent_scopes: &[HashMap<String, Node>],
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let mut current_scope: HashMap<String, Node> = HashMap::new();

        if node.kind() == "statement_list" || node.kind() == "block" {
            for i in 0..node.named_child_count() {
                if let Some(stmt) = node.named_child(i as u32) {
                    match stmt.kind() {
                        // x := 5
                        "short_var_declaration" => {
                            if let Some(lhs) = stmt.child_by_field_name("left") {
                                for j in 0..lhs.named_child_count() {
                                    if let Some(id) = lhs.named_child(j as u32) {
                                        if id.kind() == "identifier" {
                                            if let Ok(name) = id.utf8_text(source.as_bytes()) {
                                                if name != "_" {
                                                    // check if this shadows a variable from parent scopes
                                                    for parent_scope in parent_scopes.iter().rev() {
                                                        if parent_scope.contains_key(name) {
                                                            diagnostics.push(Diagnostic::new(
                                                                file.to_string(),
                                                                format!(
                                                                    "Variable `{}` shadows variable from outer scope",
                                                                    name
                                                                ),
                                                                VariableShadowing.name(),
                                                                id.start_position(),
                                                            ));
                                                            break;
                                                        }
                                                    }
                                                    current_scope.insert(name.to_string(), id);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // var x int
                        "var_declaration" => {
                            for j in 0..stmt.named_child_count() {
                                if let Some(spec) = stmt.named_child(j as u32) {
                                    if spec.kind() == "var_spec" {
                                        if let Some(name_node) = spec.child_by_field_name("name") {
                                            if let Ok(name) = name_node.utf8_text(source.as_bytes())
                                            {
                                                if name != "_" {
                                                    // check if this shadows a variable from parent scopes
                                                    for parent_scope in parent_scopes.iter().rev() {
                                                        if parent_scope.contains_key(name) {
                                                            diagnostics.push(Diagnostic::new(
                                                                file.to_string(),
                                                                format!(
                                                                    "Variable `{}` shadows variable from outer scope",
                                                                    name
                                                                ),
                                                                VariableShadowing.name(),
                                                                name_node.start_position(),
                                                            ));
                                                            break;
                                                        }
                                                    }
                                                    current_scope
                                                        .insert(name.to_string(), name_node);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        _ => {}
                    }
                }
            }
        }

        // Build new scope stack for children
        let mut new_scopes = parent_scopes.to_vec();
        if !current_scope.is_empty() {
            new_scopes.push(current_scope);
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                if child.kind() == "block" || child.kind() == "statement_list" {
                    Self::check_scope(child, source, file, &new_scopes, diagnostics);
                } else {
                    Self::visit(child, source, file, &new_scopes, diagnostics);
                }
            }
        }
    }

    fn visit(
        node: Node,
        source: &str,
        file: &str,
        parent_scopes: &[HashMap<String, Node>],
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "statement_list" || node.kind() == "block" {
            Self::check_scope(node, source, file, parent_scopes, diagnostics);
        } else {
            // Continue traversing
            for i in 0..node.child_count() {
                if let Some(child) = node.child(i as u32) {
                    Self::visit(child, source, file, parent_scopes, diagnostics);
                }
            }
        }
    }
}

impl Rule for VariableShadowing {
    fn name(&self) -> &'static str {
        "variable_shadowing"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();

        Self::visit(root, source, file, &[], &mut diagnostics);

        diagnostics
    }
}
