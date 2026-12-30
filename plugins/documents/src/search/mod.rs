pub mod alike;
mod atoms;
mod fits;
mod meant;
mod names;
mod spans;
mod suggest;
mod tree;
mod written;

pub use fits::fitting;
pub(crate) use fits::{fits, light};
pub use meant::{Search, plain};
pub use suggest::suggested;
pub use written::written;
