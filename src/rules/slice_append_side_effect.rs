use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct SliceAppendSideEffect;

impl SliceAppendSideEffect {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "call_expression" {
            if let Some(func) = node.child_by_field_name("function") {
                if func.utf8_text(source.as_bytes()).ok().as_deref() == Some("append") {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        if let Some(first_arg) = args.named_child(0) {
                            // Only flag two-index slice expressions (s[low:high]).
                            // Three-index form (s[low:high:max]) explicitly limits capacity and is safe.
                            if first_arg.kind() == "slice_expression"
                                && first_arg.child_by_field_name("capacity").is_none()
                            {
                                if let Ok(slice_text) = first_arg.utf8_text(source.as_bytes()) {
                                    diagnostics.push(Diagnostic::new(
                                        file.to_string(),
                                        format!(
                                            "Appending to subslice `{}` may modify the original slice's backing array if capacity is not exhausted. Use a full slice expression `s[low:high:high]` to limit capacity and prevent unintended side effects.",
                                            slice_text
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

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }
}

impl Rule for SliceAppendSideEffect {
    fn name(&self) -> &'static str {
        "slice_append_side_effect"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
