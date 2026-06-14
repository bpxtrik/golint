use tree_sitter::{Tree};

use crate::diagnostics::Diagnostic;

pub trait Rule {
    fn name(&self) -> &'static str;

    fn check(
        &self,
        tree: &Tree,
        source_code: &str,
        file: &str,
    ) -> Vec<Diagnostic>;
}

pub mod empty_block;
pub mod defer;
pub mod unreachable_code;
pub mod ignored_error;
pub mod unused_variable;
pub mod imports;
pub mod variable_shadowing;
pub mod no_any;
pub mod generics_usage;
pub mod mutex_embedding;
pub mod utility_packages;
pub mod package_collision;
pub mod integer_overflow;
pub mod slice_initialization;
pub mod nil_empty_slice;
pub mod slice_empty_check;
pub mod slice_copy;
pub mod slice_append_side_effect;
pub mod range_copy_modification;
pub mod range_pointer_capture;
pub mod string_rune;
