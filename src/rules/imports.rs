use std::collections::{HashMap, HashSet};

use tree_sitter::{Node, Point, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct ImportRules;

impl ImportRules {
    fn extract_imports(node: Node, source: &str, imports: &mut Vec<(String, String, Point)>) {
        if node.kind() == "import_spec" {
            let mut path = None;
            let mut alias = None;

            for i in 0..node.child_count() {
                if let Some(child) = node.child(i as u32) {
                    match child.kind() {
                        "interpreted_string_literal" => {
                            if let Ok(text) = child.utf8_text(source.as_bytes()) {
                                let cleaned = text.trim_matches('"').to_string();
                                path = Some(cleaned);
                            }
                        }
                        "identifier" => {
                            if let Ok(name) = child.utf8_text(source.as_bytes()) {
                                alias = Some(name.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }

            if let Some(path) = path {
                let local_name =
                    alias.unwrap_or_else(|| path.split('/').last().unwrap_or(&path).to_string());

                imports.push((
                    path,
                    local_name,
                    node.start_position(), 
                ));
            }
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::extract_imports(child, source, imports);
            }
        }
    }

    fn collect_used_packages(node: Node, source: &str, used: &mut HashSet<String>) {
        if node.kind() == "selector_expression" {
            if let Some(pkg) = node.child_by_field_name("operand") {
                if pkg.kind() == "identifier" {
                    if let Ok(name) = pkg.utf8_text(source.as_bytes()) {
                        used.insert(name.to_string());
                    }
                }
            }
        }

        for i in 0..node.child_count() {
            if let Some(child) = node.child(i as u32) {
                Self::collect_used_packages(child, source, used);
            }
        }
    }
}

impl Rule for ImportRules {
    fn name(&self) -> &'static str {
        "import_rules"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        let root = tree.root_node();

        let mut imports = Vec::new();
        Self::extract_imports(root, source, &mut imports);

        let mut used_packages = HashSet::new();
        Self::collect_used_packages(root, source, &mut used_packages);

        let mut seen = HashMap::new();

        for (path, local_name, position) in imports {
            if seen.contains_key(&path) {
                diagnostics.push(Diagnostic::new(
                    file.to_string(),
                    format!("Duplicate import `{}`", path),
                    "import_rules",
                    position,
                ));
            } else {
                seen.insert(path.clone(), true);
            }

            if local_name != "_" && !used_packages.contains(&local_name) {
                diagnostics.push(Diagnostic::new(
                    file.to_string(),
                    format!("Unused import `{}`", path),
                    "import_rules",
                    position,
                ));
            }
        }

        diagnostics
    }
}
