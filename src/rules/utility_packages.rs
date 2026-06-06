use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct UtilityPackages;

impl UtilityPackages {
    fn is_utility_name(name: &str) -> bool {
        let generic_names = ["utils", "util", "common", "shared", "base", "helpers", "helper"];
        generic_names.contains(&name.to_lowercase().as_str())
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "package_clause" {
            // Find package_identifier child
            let mut name_node = None;
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "package_identifier" {
                    name_node = Some(child);
                    break;
                }
            }

            if let Some(node) = name_node {
                if let Ok(name) = node.utf8_text(source.as_bytes()) {
                    if Self::is_utility_name(name) {
                        diagnostics.push(Diagnostic::new(
                            file.to_string(),
                            format!("Package name `{}` is too generic. Utility packages like `{}` should be avoided in favor of more descriptive, purpose-oriented names.", name, name),
                            self.name(),
                            node.start_position(),
                        ));
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }
}

impl Rule for UtilityPackages {
    fn name(&self) -> &'static str {
        "utility_packages"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
