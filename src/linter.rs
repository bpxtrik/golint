use crate::diagnostics::Diagnostic;
use crate::rules::defer::DeferInLoop;
use crate::rules::empty_block::EmptyBlock;
use crate::rules::Rule;
use crate::rules::ignored_error::IgnoredError;
use crate::rules::imports::ImportRules;
use crate::rules::no_any::NoAny;
use crate::rules::generics_usage::GenericsUsage;
use crate::rules::integer_overflow::IntegerOverflow;
use crate::rules::nil_empty_slice::NilEmptySlice;
use crate::rules::slice_initialization::SliceInitialization;
use crate::rules::slice_empty_check::SliceEmptyCheck;
use crate::rules::slice_copy::SliceCopy;
use crate::rules::slice_append_side_effect::SliceAppendSideEffect;
use crate::rules::range_copy_modification::RangeCopyModification;
use crate::rules::range_pointer_capture::RangePointerCapture;
use crate::rules::string_rune::StringRune;
use crate::rules::mutex_embedding::MutexEmbedding;
use crate::rules::package_collision::PackageCollision;
use crate::rules::utility_packages::UtilityPackages;
use crate::rules::unreachable_code::UnreachableCode;
use crate::rules::unused_variable::UnusedVariable;
use crate::rules::variable_shadowing::VariableShadowing;
use tree_sitter::Tree;

pub struct Linter {
    rules: Vec<Box<dyn Rule>>,
}

impl Linter {
    pub fn new() -> Self {
        Self {
            rules: vec![
                Box::new(EmptyBlock),
                Box::new(DeferInLoop),
                Box::new(UnreachableCode),
                Box::new(IgnoredError),
                Box::new(UnusedVariable),
                Box::new(ImportRules),
                Box::new(VariableShadowing),
                Box::new(NoAny),
                Box::new(GenericsUsage),
                Box::new(MutexEmbedding),
                Box::new(UtilityPackages),
                Box::new(PackageCollision),
                Box::new(IntegerOverflow),
                Box::new(SliceInitialization),
                Box::new(NilEmptySlice),
                Box::new(SliceEmptyCheck),
                Box::new(SliceCopy),
                Box::new(SliceAppendSideEffect),
                Box::new(RangeCopyModification),
                Box::new(RangePointerCapture),
                Box::new(StringRune),
            ],
        }
    }

    pub fn run(
        &self,
        tree: &Tree,
        source: &str,
        file: &str,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        for rule in &self.rules {
            diagnostics.extend(rule.check(tree, source, file));
        }

        diagnostics
    }
}
