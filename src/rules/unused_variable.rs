use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct UnusedVariable;

impl UnusedVariable {
    fn collect_identifiers(node: Node, source: &str, identifiers: &mut Vec<String>) {
        if node.kind() == "identifier" {
            if let Ok(text) = node.utf8_text(source.as_bytes()) {
                identifiers.push(text.to_string());
            }
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::collect_identifiers(child, source, identifiers);
            }
        }
    }

    fn check_statement_list(
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let mut declared: HashMap<String, Node> = HashMap::new();
        let mut used: HashMap<String, usize> = HashMap::new();

        // collect declarations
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
                                                declared.insert(name.to_string(), id);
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
                                        if let Ok(name) = name_node.utf8_text(source.as_bytes()) {
                                            if name != "_" {
                                                declared.insert(name.to_string(), name_node);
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

        // collect all identifiers inside block
        let mut identifiers = Vec::new();
        Self::collect_identifiers(node, source, &mut identifiers);

        for name in identifiers {
            *used.entry(name).or_insert(0) += 1;
        }

        // detect unused
        for (name, decl_node) in declared {
            // If identifier count == 1 → appears only in declaration
            if used.get(&name).cloned().unwrap_or(0) <= 1 {
                diagnostics.push(Diagnostic::new(
                    file.to_string(),
                    format!("Unused variable `{}`", name),
                    UnusedVariable.name(),
                    decl_node.start_position(),
                ));
            }
        }
    }

    fn visit(node: Node, source: &str, file: &str, diagnostics: &mut Vec<Diagnostic>) {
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

impl Rule for UnusedVariable {
    fn name(&self) -> &'static str {
        "unused_variable"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();

        Self::visit(root, source, file, &mut diagnostics);

        diagnostics
    }
}
