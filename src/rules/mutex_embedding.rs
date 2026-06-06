use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct MutexEmbedding;

impl MutexEmbedding {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "struct_type" {
            self.check_struct(node, source, file, diagnostics);
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }

    fn check_struct(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        // Struct type has a 'field_declaration_list' child
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "field_declaration_list" {
                let mut field_cursor = child.walk();
                for field in child.children(&mut field_cursor) {
                    if field.kind() == "field_declaration" {
                        // Check if it's an embedded field (no name)
                        // In tree-sitter-go, an embedded field usually has:
                        // (field_declaration (type_identifier)) OR
                        // (field_declaration (qualified_type))
                        // without any 'field_identifier'
                        let mut has_name = false;
                        let mut type_node = None;
                        
                        let mut child_cursor = field.walk();
                        for field_child in field.children(&mut child_cursor) {
                            if field_child.kind() == "field_identifier" {
                                has_name = true;
                            } else if field_child.kind() == "type_identifier" || field_child.kind() == "qualified_type" {
                                type_node = Some(field_child);
                            }
                        }

                        if !has_name {
                            if let Some(t_node) = type_node {
                                self.check_type(t_node, source, file, diagnostics);
                            }
                        }
                    }
                }
            }
        }
    }

    fn check_type(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if let Ok(type_text) = node.utf8_text(source.as_bytes()) {
            // println!("Field type: {}", type_text);
            if type_text == "sync.Mutex" || type_text == "sync.RWMutex" {
                diagnostics.push(Diagnostic::new(
                    file.to_string(),
                    format!("Embedded `{}` in struct. This exposes locking methods to the public API. Consider using a named field instead.", type_text),
                    self.name(),
                    node.start_position(),
                ));
            }
        }
    }
}

impl Rule for MutexEmbedding {
    fn name(&self) -> &'static str {
        "mutex_embedding"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
