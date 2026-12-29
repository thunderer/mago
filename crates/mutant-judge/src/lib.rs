#[cfg(test)]
use std::sync::LazyLock;

#[cfg(test)]
use mago_prelude::Prelude;

pub mod facts;
pub mod hierarchy;
pub mod host;
pub mod judge;

mod analyzer;
mod decisions;
mod impact;
mod issues;
mod pragma;
mod shape;
mod swap;

#[cfg(test)]
static PRELUDE: LazyLock<Prelude> = LazyLock::new(Prelude::build);
