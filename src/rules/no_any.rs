use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct NoAny;

impl NoAny {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        match kind {
            "type_identifier" => {
                if let Ok(text) = node.utf8_text(source.as_bytes()) {
                    if text == "any" {
                        diagnostics.push(Diagnostic::new(
                            file.to_string(),
                            "Avoid using `any`, use a concrete type instead".to_string(),
                            self.name(),
                            node.start_position(),
                        ));
                    }
                }
            }
            "interface_type" => {
                // Check if it's an empty interface interface{}
                let mut is_empty = true;
                for i in 0..node.named_child_count() {
                    let child = node.named_child(i as u32).unwrap();
                    if child.kind() == "method_spec_list" {
                        if child.named_child_count() > 0 {
                            is_empty = false;
                            break;
                        }
                    } else if child.kind() == "method_spec" || child.kind() == "type_identifier" {
                        is_empty = false;
                        break;
                    }
                }

                if is_empty {
                    diagnostics.push(Diagnostic::new(
                        file.to_string(),
                        "Avoid using `interface{}`, use a concrete type instead".to_string(),
                        self.name(),
                        node.start_position(),
                    ));
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }
}

impl Rule for NoAny {
    fn name(&self) -> &'static str {
        "no_any"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
