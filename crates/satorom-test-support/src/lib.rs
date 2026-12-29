//! Support for the tests of satorom, and for nothing else: a crate has it as
//! a development dependency, so that it is never part of the program. It
//! depends on the standard library and `tokio` only, so that the tests of any
//! crate can use it.

mod stops;

pub use stops::again_if_stopped;
