use mago_syntax::cst::Binary;
use mago_syntax::cst::BinaryOperator;

pub mod remove_cast;
pub mod remove_clone;
pub mod remove_null_safe;
pub mod swap_coalesce_operands;

pub use remove_cast::*;
pub use remove_clone::*;
pub use remove_null_safe::*;
pub use swap_coalesce_operands::*;

const fn is_coalesce(binary: &Binary<'_>) -> bool {
    matches!(binary.operator, BinaryOperator::NullCoalesce(_))
}
