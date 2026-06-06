use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct IntegerOverflow;

impl IntegerOverflow {
    fn get_type_limits(type_name: &str) -> Option<(i128, i128)> {
        match type_name {
            "int8" => Some((-128, 127)),
            "int16" => Some((-32768, 32767)),
            "int32" => Some((-2147483648, 2147483647)),
            "int64" => Some((-9223372036854775808, 9223372036854775807)),
            "uint8" => Some((0, 255)),
            "uint16" => Some((0, 65535)),
            "uint32" => Some((0, 4294967295)),
            "uint64" => Some((0, 18446744073709551615)),
            // For int/uint, we'll assume 64-bit limits as common on modern systems
            "int" => Some((-9223372036854775808, 9223372036854775807)),
            "uint" => Some((0, 18446744073709551615)),
            _ => None,
        }
    }

    fn evaluate_constant(&self, node: Node, source: &str) -> Option<i128> {
        match node.kind() {
            "int_literal" => {
                let text = node.utf8_text(source.as_bytes()).ok()?;
                // Handle hex, octal, etc. if needed, but for now simple decimal
                text.parse::<i128>().ok()
            }
            "binary_expression" => {
                let left_node = node.child_by_field_name("left")?;
                let right_node = node.child_by_field_name("right")?;
                let op = node.child(1)?.utf8_text(source.as_bytes()).ok()?;

                let left = self.evaluate_constant(left_node, source)?;
                let right = self.evaluate_constant(right_node, source)?;

                match op {
                    "+" => left.checked_add(right),
                    "-" => left.checked_sub(right),
                    "*" => left.checked_mul(right),
                    "/" => if right != 0 { left.checked_div(right) } else { None },
                    _ => None,
                }
            }
            "unary_expression" => {
                 let op = node.child(0)?.utf8_text(source.as_bytes()).ok()?;
                 let operand_node = node.child(1)?;
                 let operand = self.evaluate_constant(operand_node, source)?;
                 if op == "-" {
                     Some(-operand)
                 } else {
                     Some(operand)
                 }
            }
            "parenthesized_expression" => {
                self.evaluate_constant(node.named_child(0)?, source)
            }
            _ => None,
        }
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "var_spec" || kind == "const_spec" {
            if let (Some(type_node), Some(value_list)) = (node.child_by_field_name("type"), node.child_by_field_name("value")) {
                if let Ok(type_name) = type_node.utf8_text(source.as_bytes()) {
                    if let Some((min, max)) = Self::get_type_limits(type_name) {
                        let mut cursor = value_list.walk();
                        for value_node in value_list.children(&mut cursor) {
                            if value_node.kind() == "," { continue; }
                            if let Some(val) = self.evaluate_constant(value_node, source) {
                                if val < min || val > max {
                                    diagnostics.push(Diagnostic::new(
                                        file.to_string(),
                                        format!("Value `{}` overflows type `{}` (range: {} to {})", val, type_name, min, max),
                                        self.name(),
                                        value_node.start_position(),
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

impl Rule for IntegerOverflow {
    fn name(&self) -> &'static str {
        "integer_overflow"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
