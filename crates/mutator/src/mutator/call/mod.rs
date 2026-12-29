use mago_syntax::cst::Argument;
use mago_syntax::cst::Call;
use mago_syntax::cst::Expression;

use crate::context::MutationContext;
use crate::facts::Callee;
use crate::facts::Parameter;
use crate::mutator::utils::unwrap_parenthesized;

pub mod remove_call;
pub mod unwrap_call;

pub use remove_call::*;
pub use unwrap_call::*;

/// A call of a function whose parameters are known.
struct Invocation<'call, 'arena> {
    arguments: &'call [Argument<'arena>],
    parameters: Vec<Parameter>,
}

impl<'call, 'arena> Invocation<'call, 'arena> {
    /// Returns the invocation of a call, unless it has no arguments or its parameters are unknown.
    fn find(ctx: &MutationContext<'_, 'arena>, call: &'call Call<'arena>) -> Option<Self> {
        let Call::Function(call) = call else {
            return None;
        };

        let Expression::Identifier(function) = unwrap_parenthesized(call.function) else {
            return None;
        };

        let arguments = call.argument_list.arguments.as_slice();
        if arguments.is_empty() {
            return None;
        }

        let parameters = ctx.facts.get_parameters(&Callee {
            name: ctx.resolved_names.resolve(function)?,
            fallback: ctx.get_global_name(function),
        })?;

        Some(Self { arguments, parameters })
    }

    /// Returns the parameter that takes an argument, unless the argument is unpacked or comes after an unpacked one.
    fn get_parameter(&self, index: usize) -> Option<&Parameter> {
        match &self.arguments[index] {
            Argument::Named(argument) => self.parameters.iter().find(|parameter| parameter.name == argument.name.value),
            Argument::Positional(_) if self.arguments[..=index].iter().any(Argument::is_unpacked) => None,
            Argument::Positional(_) => {
                self.parameters.get(index).or_else(|| self.parameters.last().filter(|parameter| parameter.is_variadic))
            }
        }
    }
}
