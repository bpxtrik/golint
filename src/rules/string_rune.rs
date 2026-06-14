use std::collections::HashSet;

use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct StringRune;

impl StringRune {
    // Collect identifiers that are known to hold string values (literals or string() conversions).
    fn collect_string_vars(&self, node: Node, source: &str, vars: &mut HashSet<String>) {
        match node.kind() {
            "short_var_declaration" => {
                if let Some(right) = node.child_by_field_name("right") {
                    if self.is_string_rhs(right, source) {
                        if let Some(left) = node.child_by_field_name("left") {
                            let mut cursor = left.walk();
                            for id in left.children(&mut cursor) {
                                if id.kind() == "identifier" {
                                    if let Ok(name) = id.utf8_text(source.as_bytes()) {
                                        if name != "_" {
                                            vars.insert(name.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            "var_declaration" => {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "var_spec" {
                        let is_string_type = child
                            .child_by_field_name("type")
                            .and_then(|t| t.utf8_text(source.as_bytes()).ok())
                            .as_deref()
                            == Some("string");
                        let is_string_value = child
                            .child_by_field_name("value")
                            .map(|v| self.is_string_rhs(v, source))
                            .unwrap_or(false);
                        if is_string_type || is_string_value {
                            if let Some(name_node) = child.child_by_field_name("name") {
                                if let Ok(name) = name_node.utf8_text(source.as_bytes()) {
                                    vars.insert(name.to_string());
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_string_vars(child, source, vars);
        }
    }

    // Collect identifiers assigned via string(nonLiteralExpr) — not guaranteed UTF-8.
    fn collect_byte_string_vars(&self, node: Node, source: &str, vars: &mut HashSet<String>) {
        if node.kind() == "short_var_declaration" {
            if let Some(right) = node.child_by_field_name("right") {
                if self.is_string_from_bytes(right, source) {
                    if let Some(left) = node.child_by_field_name("left") {
                        let mut cursor = left.walk();
                        for id in left.children(&mut cursor) {
                            if id.kind() == "identifier" {
                                if let Ok(name) = id.utf8_text(source.as_bytes()) {
                                    if name != "_" {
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
            self.collect_byte_string_vars(child, source, vars);
        }
    }

    fn is_string_rhs(&self, node: Node, source: &str) -> bool {
        match node.kind() {
            "interpreted_string_literal" | "raw_string_literal" => true,
            "expression_list" => node
                .named_child(0)
                .map(|n| self.is_string_rhs(n, source))
                .unwrap_or(false),
            _ => self.is_string_from_bytes(node, source),
        }
    }

    // string(expr) where expr is not itself a string literal.
    fn is_string_from_bytes(&self, node: Node, source: &str) -> bool {
        match node.kind() {
            "call_expression" => {
                if let Some(func) = node.child_by_field_name("function") {
                    if func.utf8_text(source.as_bytes()).ok().as_deref() == Some("string") {
                        if let Some(args) = node.child_by_field_name("arguments") {
                            if let Some(first) = args.named_child(0) {
                                return !matches!(
                                    first.kind(),
                                    "interpreted_string_literal" | "raw_string_literal"
                                );
                            }
                        }
                    }
                }
                false
            }
            "expression_list" => node
                .named_child(0)
                .map(|n| self.is_string_from_bytes(n, source))
                .unwrap_or(false),
            _ => false,
        }
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        string_vars: &HashSet<String>,
        byte_string_vars: &HashSet<String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        // #36: len() on a byte-converted string returns bytes, not rune count.
        if node.kind() == "call_expression" {
            if let Some(func) = node.child_by_field_name("function") {
                if func.utf8_text(source.as_bytes()).ok().as_deref() == Some("len") {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        if let Some(arg) = args.named_child(0) {
                            let flagged = match arg.kind() {
                                "identifier" => arg
                                    .utf8_text(source.as_bytes())
                                    .map(|n| byte_string_vars.contains(n))
                                    .unwrap_or(false),
                                _ => self.is_string_from_bytes(arg, source),
                            };
                            if flagged {
                                diagnostics.push(Diagnostic::new(
                                    file.to_string(),
                                    "`len` on a byte-converted string returns the number of bytes, not the number of Unicode characters (runes). Use `utf8.RuneCountInString(s)` to count runes.".to_string(),
                                    self.name(),
                                    node.start_position(),
                                ));
                            }
                        }
                    }
                }
            }
        }

        // #37: s[i] inside `for i := range s` returns a byte, not a rune.
        if node.kind() == "for_statement" {
            self.check_range_string_indexing(node, source, file, string_vars, diagnostics);
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, string_vars, byte_string_vars, diagnostics);
        }
    }

    fn check_range_string_indexing(
        &self,
        node: Node,
        source: &str,
        file: &str,
        string_vars: &HashSet<String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let range_clause = {
            let mut cursor = node.walk();
            let mut found = None;
            for child in node.children(&mut cursor) {
                if child.kind() == "range_clause" {
                    found = Some(child);
                    break;
                }
            }
            match found {
                Some(c) => c,
                None => return,
            }
        };

        // The ranged expression must be a known string variable.
        let ranged_name = match range_clause.child_by_field_name("right") {
            Some(r) if r.kind() == "identifier" => {
                match r.utf8_text(source.as_bytes()) {
                    Ok(n) if string_vars.contains(n) => n.to_string(),
                    _ => return,
                }
            }
            _ => return,
        };

        // Only flag when the loop has no value variable (for i := range s, not for i, r := range s).
        let left = match range_clause.child_by_field_name("left") {
            Some(l) => l,
            None => return,
        };
        let non_blank_count = (0..left.named_child_count())
            .filter_map(|i| left.named_child(i as u32))
            .filter(|n| n.kind() == "identifier")
            .filter(|n| n.utf8_text(source.as_bytes()).ok().as_deref() != Some("_"))
            .count();
        if non_blank_count >= 2 {
            return;
        }

        let index_var = match (0..left.named_child_count())
            .filter_map(|i| left.named_child(i as u32))
            .find(|n| n.kind() == "identifier")
        {
            Some(n) => match n.utf8_text(source.as_bytes()) {
                Ok(name) if name != "_" => name.to_string(),
                _ => return,
            },
            None => return,
        };

        if let Some(body) = node.child_by_field_name("body") {
            self.check_body_for_string_indexing(
                body,
                &ranged_name,
                &index_var,
                source,
                file,
                diagnostics,
            );
        }
    }

    fn check_body_for_string_indexing(
        &self,
        node: Node,
        string_var: &str,
        index_var: &str,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "index_expression" {
            if let (Some(operand), Some(index)) = (
                node.child_by_field_name("operand"),
                node.child_by_field_name("index"),
            ) {
                let operand_ok = operand.kind() == "identifier"
                    && operand.utf8_text(source.as_bytes()).ok().as_deref() == Some(string_var);
                let index_ok = index.kind() == "identifier"
                    && index.utf8_text(source.as_bytes()).ok().as_deref() == Some(index_var);
                if operand_ok && index_ok {
                    diagnostics.push(Diagnostic::new(
                        file.to_string(),
                        format!(
                            "`{}[{}]` yields a byte (uint8), not a rune. For rune iteration use the value variable: `for {1}, r := range {0}` and use `r`.",
                            string_var, index_var
                        ),
                        self.name(),
                        node.start_position(),
                    ));
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.check_body_for_string_indexing(
                child,
                string_var,
                index_var,
                source,
                file,
                diagnostics,
            );
        }
    }
}

impl Rule for StringRune {
    fn name(&self) -> &'static str {
        "string_rune"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let mut string_vars = HashSet::new();
        let mut byte_string_vars = HashSet::new();
        self.collect_string_vars(tree.root_node(), source, &mut string_vars);
        self.collect_byte_string_vars(tree.root_node(), source, &mut byte_string_vars);
        self.visit(
            tree.root_node(),
            source,
            file,
            &string_vars,
            &byte_string_vars,
            &mut diagnostics,
        );
        diagnostics
    }
}
