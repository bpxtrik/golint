use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct SliceInitialization;

impl SliceInitialization {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "call_expression" {
            self.check_make_slice(node, source, file, diagnostics);
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }

    fn check_make_slice(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let function = match node.child_by_field_name("function") {
            Some(f) => f,
            None => return,
        };

        if let Ok(func_name) = function.utf8_text(source.as_bytes()) {
            if func_name == "make" {
                if let Some(args) = node.child_by_field_name("arguments") {
                    // make(type, len, [cap])
                    // 0: ( 1: type 2: , 3: len ...
                    let mut named_children = Vec::new();
                    for i in 0..args.named_child_count() {
                        named_children.push(args.named_child(i as u32).unwrap());
                    }

                    if named_children.len() >= 2 {
                        let type_node = named_children[0];
                        let len_node = named_children[1];

                        if type_node.kind() == "slice_type" {
                            if let Ok(len_text) = len_node.utf8_text(source.as_bytes()) {
                                if len_text == "0" && named_children.len() == 2 {
                                    diagnostics.push(Diagnostic::new(
                                        file.to_string(),
                                        "Slice initialized with `make([]T, 0)` without capacity. Consider providing capacity to minimize reallocations if the size is known or estimated.".to_string(),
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
}

impl Rule for SliceInitialization {
    fn name(&self) -> &'static str {
        "slice_initialization"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
