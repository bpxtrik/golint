use std::collections::HashSet;

use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct SliceCopy;

impl SliceCopy {
    fn collect_nil_slice_vars(&self, node: Node, source: &str, vars: &mut HashSet<String>) {
        // var s []T without value assignment is a nil slice with zero length
        if node.kind() == "var_declaration" {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "var_spec" {
                    if let Some(type_node) = child.child_by_field_name("type") {
                        if type_node.kind() == "slice_type"
                            && child.child_by_field_name("value").is_none()
                        {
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

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_nil_slice_vars(child, source, vars);
        }
    }

    fn is_zero_length_make(&self, node: Node, source: &str) -> bool {
        if node.kind() != "call_expression" {
            return false;
        }
        if let Some(func) = node.child_by_field_name("function") {
            if func.utf8_text(source.as_bytes()).ok().as_deref() != Some("make") {
                return false;
            }
            if let Some(args) = node.child_by_field_name("arguments") {
                let named: Vec<_> = (0..args.named_child_count())
                    .filter_map(|i| args.named_child(i as u32))
                    .collect();
                if named.len() >= 2 && named[0].kind() == "slice_type" {
                    return named[1].utf8_text(source.as_bytes()).ok().as_deref() == Some("0");
                }
            }
        }
        false
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        nil_vars: &HashSet<String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "call_expression" {
            if let Some(func) = node.child_by_field_name("function") {
                if func.utf8_text(source.as_bytes()).ok().as_deref() == Some("copy") {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        if let Some(dst) = args.named_child(0) {
                            let is_problematic = match dst.kind() {
                                "identifier" => {
                                    dst.utf8_text(source.as_bytes())
                                        .map(|name| nil_vars.contains(name))
                                        .unwrap_or(false)
                                }
                                _ => self.is_zero_length_make(dst, source),
                            };

                            if is_problematic {
                                diagnostics.push(Diagnostic::new(
                                    file.to_string(),
                                    "Destination slice in `copy` has zero length; no elements will be copied. Ensure `len(dst) >= len(src)` or initialize with `make([]T, len(src))`.".to_string(),
                                    self.name(),
                                    node.start_position(),
                                ));
                            }
                        }
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, nil_vars, diagnostics);
        }
    }
}

impl Rule for SliceCopy {
    fn name(&self) -> &'static str {
        "slice_copy"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let mut nil_vars = HashSet::new();
        self.collect_nil_slice_vars(tree.root_node(), source, &mut nil_vars);
        self.visit(tree.root_node(), source, file, &nil_vars, &mut diagnostics);
        diagnostics
    }
}
