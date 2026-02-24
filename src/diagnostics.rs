use tree_sitter::Point;

#[derive(Debug)]
pub struct Diagnostic {
    pub file: String,
    pub message: String,
    pub rule: &'static str,
    pub line: usize,
    pub column: usize,
}

impl Diagnostic {
    pub fn new(
        file: String,
        message: String,
        rule: &'static str,
        position: Point,
    ) -> Self {
        Self {
            file,
            message,
            rule,
            line: position.row + 1,
            column: position.column + 1,
        }
    }
}
