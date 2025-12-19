//! TU Game Toolkit
//!
//! A small Rust library for transferable-utility (TU) cooperative games.
//!
//! Main concepts:
//! - [`TUGame`]: characteristic-function game v(S) over coalitions S ⊆ N
//! - Exact Shapley value computation (enumerating all coalitions)
//! - Monte Carlo Shapley approximation (sampling permutations)
//! - Core feasibility checks, and optional core allocation via LP (feature `lp`)
//! - Export utilities (CSV/JSON) and optional plotting (feature `plot`)

pub mod coalition;
pub mod error;
pub mod game;
pub mod solution;
pub mod stats;
pub mod viz;
pub mod generators;

pub use coalition::{Coalition, PlayerId};
pub use error::{Result, TUGameError};
pub use game::TUGame;
pub use solution::{core, shapley, banzhaf};
