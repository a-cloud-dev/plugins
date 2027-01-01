mod crowd;
mod faces;
mod net;
mod picture;
mod placing;

pub use crowd::{Group, Traits};
pub use faces::{Face, Finder, Knower};
pub use picture::{Picture, Unfolding};

#[cfg(test)]
mod tests;
