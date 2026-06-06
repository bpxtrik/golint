use std::collections::HashMap;
use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct PackageCollision;

impl PackageCollision {
    fn collect_imports<'a>(&self, root: Node<'a>, source: &str) -> HashMap<String, Node<'a>> {
        let mut imports = HashMap::new();
        
        let mut cursor = root.walk();
        for child in root.children(&mut cursor) {
            if child.kind() == "import_declaration" {
                let mut spec_cursor = child.walk();
                for spec_or_list in child.children(&mut spec_cursor) {
                    if spec_or_list.kind() == "import_spec" {
                        self.extract_import(spec_or_list, source, &mut imports);
                    } else if spec_or_list.kind() == "import_spec_list" {
                        let mut inner_cursor = spec_or_list.walk();
                        for spec in spec_or_list.children(&mut inner_cursor) {
                            if spec.kind() == "import_spec" {
                                self.extract_import(spec, source, &mut imports);
                            }
                        }
                    }
                }
            }
        }
        imports
    }

    fn extract_import<'a>(&self, spec: Node<'a>, source: &str, imports: &mut HashMap<String, Node<'a>>) {
        if let Some(name_node) = spec.child_by_field_name("name") {
            if let Ok(name) = name_node.utf8_text(source.as_bytes()) {
                if name != "." && name != "_" {
                    imports.insert(name.to_string(), name_node);
                }
            }
        } else if let Some(path_node) = spec.child_by_field_name("path") {
            if let Ok(path_text) = path_node.utf8_text(source.as_bytes()) {
                let path = path_text.trim_matches('"');
                if let Some(last_part) = path.split('/').last() {
                    imports.insert(last_part.to_string(), path_node);
                }
            }
        }
    }

    fn check_shadowing(
        &self,
        node: Node,
        source: &str,
        file: &str,
        imports: &HashMap<String, Node>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "short_var_declaration" {
            if let Some(left) = node.child_by_field_name("left") {
                let mut cursor = left.walk();
                for id in left.children(&mut cursor) {
                    if id.kind() == "identifier" {
                        if let Ok(name) = id.utf8_text(source.as_bytes()) {
                            if imports.contains_key(name) {
                                diagnostics.push(Diagnostic::new(
                                    file.to_string(),
                                    format!("Variable `{}` shadows imported package name. This makes the package inaccessible in this scope.", name),
                                    self.name(),
                                    id.start_position(),
                                ));
                            }
                        }
                    }
                }
            }
        } else if kind == "var_spec" || kind == "const_spec" {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "identifier" {
                    if let Ok(name) = child.utf8_text(source.as_bytes()) {
                        if imports.contains_key(name) {
                            diagnostics.push(Diagnostic::new(
                                file.to_string(),
                                format!("Variable `{}` shadows imported package name. This makes the package inaccessible in this scope.", name),
                                self.name(),
                                child.start_position(),
                            ));
                        }
                    }
                }
            }
        } else if kind == "parameter_declaration" {
            if let Some(name_node) = node.child_by_field_name("name") {
                if let Ok(name) = name_node.utf8_text(source.as_bytes()) {
                    if imports.contains_key(name) {
                        diagnostics.push(Diagnostic::new(
                            file.to_string(),
                            format!("Parameter `{}` shadows imported package name.", name),
                            self.name(),
                            name_node.start_position(),
                        ));
                    }
                }
            }
        }
    }

    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        imports: &HashMap<String, Node>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();
        if kind == "import_declaration" { return; }

        self.check_shadowing(node, source, file, imports, diagnostics);

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, imports, diagnostics);
        }
    }
}

impl Rule for PackageCollision {
    fn name(&self) -> &'static str {
        "package_collision"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let root = tree.root_node();
        let imports = self.collect_imports(root, source);
        if !imports.is_empty() {
            self.visit(root, source, file, &imports, &mut diagnostics);
        }
        diagnostics
    }
}
