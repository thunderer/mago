use std::fmt::Display;
use std::fmt::Formatter;

use mago_syntax::cst::Node;
use mago_syntax::cst::NodeKind;

use crate::context::MutationContext;

pub mod arithmetic;
pub mod array;
pub mod assignment;
pub mod call;
pub mod comparison;
pub mod condition;
pub mod declaration;
pub mod exception;
pub mod logic;
pub mod r#loop;
pub mod number;
pub mod regex;
pub mod r#return;
pub mod string;
pub mod r#type;

pub use arithmetic::*;
pub use array::*;
pub use assignment::*;
pub use call::*;
pub use comparison::*;
pub use condition::*;
pub use declaration::*;
pub use exception::*;
pub use logic::*;
pub use r#loop::*;
pub use number::*;
pub use regex::*;
pub use r#return::*;
pub use string::*;
pub use r#type::*;

mod statement;
pub(crate) mod utils;

/// The kind of code that a mutator changes.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum MutatorCategory {
    Arithmetic,
    Array,
    Assignment,
    Call,
    Comparison,
    Condition,
    Declaration,
    Exception,
    Logic,
    Loop,
    Number,
    Regex,
    Return,
    String,
    Type,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct MutatorMeta {
    pub code: &'static str,
    pub category: MutatorCategory,
    pub description: &'static str,
    pub original_example: &'static str,
    pub mutated_example: &'static str,
    /// Whether the mutator uses the types and the declarations of the analyzer.
    pub needs_facts: bool,
}

/// Proposes small changes to the nodes of a program.
pub trait Mutator {
    fn meta() -> &'static MutatorMeta;

    fn targets() -> &'static [NodeKind];

    /// Proposes zero or more mutants of `node` through the context.
    fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>);
}

impl MutatorCategory {
    #[inline]
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Arithmetic => "arithmetic",
            Self::Array => "array",
            Self::Assignment => "assignment",
            Self::Call => "call",
            Self::Comparison => "comparison",
            Self::Condition => "condition",
            Self::Declaration => "declaration",
            Self::Exception => "exception",
            Self::Logic => "logic",
            Self::Loop => "loop",
            Self::Number => "number",
            Self::Regex => "regex",
            Self::Return => "return",
            Self::String => "string",
            Self::Type => "type",
        }
    }
}

impl Display for MutatorCategory {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

macro_rules! define_mutators {
    ($($mutator:ident),* $(,)?) => {
        #[derive(Debug, Clone, Copy)]
        pub enum AnyMutator {$(
            $mutator($mutator),
        )*}

        impl AnyMutator {
            pub const ALL: &'static [Self] = &[$( Self::$mutator($mutator), )*];

            #[inline]
            #[must_use]
            pub fn meta(&self) -> &'static MutatorMeta {
                match self {
                    $( Self::$mutator(_) => $mutator::meta(), )*
                }
            }

            #[inline]
            #[must_use]
            pub fn targets(&self) -> &'static [NodeKind] {
                match self {
                    $( Self::$mutator(_) => $mutator::targets(), )*
                }
            }

            #[inline]
            pub fn mutate<'ctx, 'arena>(&self, ctx: &mut MutationContext<'ctx, 'arena>, node: Node<'ctx, 'arena>) {
                match self {
                    $( Self::$mutator(mutator) => mutator.mutate(ctx, node), )*
                }
            }
        }
    };
}

define_mutators! {
    ClearRegexMatches,
    DecrementNumber,
    FlipBoolean,
    IncrementNumber,
    InlineFinally,
    KeepFirstArrayItem,
    NegateComparison,
    NegateCondition,
    NegateInstanceof,
    NegateLogicalChain,
    NegateLogicalOperand,
    NegateReturnedNumber,
    ReduceVisibility,
    RemoveArrayItem,
    RemoveBitwiseNot,
    RemoveCall,
    RemoveCast,
    RemoveCatch,
    RemoveCatchType,
    RemoveClone,
    RemoveConcatOperand,
    RemoveFinally,
    RemoveLogicalNot,
    RemoveMatchArm,
    RemoveNullSafe,
    RemoveRegexAnchor,
    RemoveRegexFlag,
    RemoveReturn,
    RemoveSharedCase,
    RemoveSpread,
    RemoveThrow,
    RemoveYieldKey,
    ReplaceArrayCheckWithTrue,
    ReplaceBcmathFunction,
    ReplaceDoubleArrow,
    ReplaceEqualityWithAssignment,
    ReplaceMultibyteFunction,
    ReplaceReturnedValueWithNull,
    ShiftComparisonBoundary,
    SimplifyCompoundAssignment,
    SkipLoop,
    SwapArithmeticOperator,
    SwapBitwiseOperator,
    SwapCoalesceOperands,
    SwapConcatOperands,
    SwapIncrement,
    SwapLogicalOperator,
    SwapLoopJump,
    SwapRoundingFunction,
    SwapSpaceshipOperands,
    SwapTernaryBranches,
    UnwrapCall,
    UnwrapSpreadArray,
}
