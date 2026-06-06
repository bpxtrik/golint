use tree_sitter::{Node, Tree};

use crate::diagnostics::Diagnostic;
use crate::rules::Rule;

pub struct GenericsUsage;

impl GenericsUsage {
    fn visit(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let kind = node.kind();

        if kind == "function_declaration" || kind == "method_declaration" {
            self.check_generics(node, source, file, diagnostics);
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, source, file, diagnostics);
        }
    }

    fn check_generics(
        &self,
        node: Node,
        source: &str,
        file: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        // Debug: print node kind and children fields
        // println!("Checking node kind: {}", node.kind());
        
        // Check if there are type parameters
        // The field name for type parameters in Go is usually "type_parameters"
        let type_params_node = node.child_by_field_name("type_parameters")
            .or_else(|| node.child_by_field_name("type_params"));
        
        let type_params_node = match type_params_node {
            Some(n) => n,
            None => {
                // let's check if it's there without field name
                let mut found = None;
                for i in 0..node.named_child_count() {
                    let child = node.named_child(i as u32).unwrap();
                    if child.kind() == "type_parameter_list" {
                        found = Some(child);
                        break;
                    }
                }
                match found {
                    Some(n) => n,
                    None => return,
                }
            },
        };

        // Map type parameter names to their constraints
        let mut type_params = std::collections::HashMap::new();
        for i in 0..type_params_node.named_child_count() {
            let decl = type_params_node.named_child(i as u32).unwrap();
            if decl.kind() == "type_parameter_declaration" || decl.kind() == "parameter_declaration" {
                let name_node = decl.child_by_field_name("name").unwrap();
                let type_node = decl.child_by_field_name("type").unwrap();
                
                if let (Ok(name), Ok(constraint)) = (
                    name_node.utf8_text(source.as_bytes()),
                    type_node.utf8_text(source.as_bytes())
                ) {
                    type_params.insert(name.to_string(), constraint.to_string());
                }
            }
        }

        // Check if any of the identified type parameters are used in the return type
        if let Some(result_node) = node.child_by_field_name("result") {
            if let Ok(result_text) = result_node.utf8_text(source.as_bytes()) {
                // This is a simple check, could be improved to check for pointers/slices of T
                type_params.retain(|name, _| !result_text.contains(name));
            }
        }

        if type_params.is_empty() {
            return;
        }

        // Map parameter names to their type parameter names
        let mut params_to_type_param = std::collections::HashMap::new();
        if let Some(params_node) = node.child_by_field_name("parameters") {
             for i in 0..params_node.named_child_count() {
                 let decl = params_node.named_child(i as u32).unwrap();
                 if decl.kind() == "parameter_declaration" {
                     if let (Some(name_node), Some(type_node)) = (decl.child_by_field_name("name"), decl.child_by_field_name("type")) {
                         if let (Ok(name), Ok(type_name)) = (name_node.utf8_text(source.as_bytes()), type_node.utf8_text(source.as_bytes())) {
                             if type_params.contains_key(type_name) {
                                 params_to_type_param.insert(name.to_string(), type_name.to_string());
                             }
                         }
                     }
                 }
             }
        }

        if params_to_type_param.is_empty() {
            return;
        }

        // Check function body for method calls on these parameters
        if let Some(body) = node.child_by_field_name("body") {
            self.find_method_calls(body, source, file, &params_to_type_param, diagnostics);
        }
    }

    fn find_method_calls(
        &self,
        node: Node,
        source: &str,
        file: &str,
        params: &std::collections::HashMap<String, String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if node.kind() == "selector_expression" {
            if let Some(operand) = node.child_by_field_name("operand") {
                if let Ok(name) = operand.utf8_text(source.as_bytes()) {
                    if params.contains_key(name) {
                        diagnostics.push(Diagnostic::new(
                            file.to_string(),
                            format!("Calling a method on a generic type argument `{}`. Consider using the concrete type instead of generics.", name),
                            self.name(),
                            node.start_position(),
                        ));
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.find_method_calls(child, source, file, params, diagnostics);
        }
    }
}

impl Rule for GenericsUsage {
    fn name(&self) -> &'static str {
        "generics_usage"
    }

    fn check(&self, tree: &Tree, source: &str, file: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        self.visit(tree.root_node(), source, file, &mut diagnostics);
        diagnostics
    }
}
