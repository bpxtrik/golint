use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct NilEmptySlice;

impl NilEmptySlice {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "composite_literal" {
            if let (Some(type_node), Some(value_node)) = (
                node.child_by_field_name("type"),
                node.child_by_field_name("value"),
            ) {
                if type_node.kind() == "slice_type" && value_node.kind() == "literal_value" {
                    if value_node.named_child_count() == 0 {
                        diagnostics.push(Diagnostic::new(
                            file.to_string(),
                            "Slice initialized with empty literal `[]T{}`. Consider using a `nil` slice declaration `var s []T` instead, unless a non-nil empty slice is explicitly required.".to_string(),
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

impl Rule for NilEmptySlice {
    fn name(&self) -> &'static str {
        "nil_empty_slice"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
