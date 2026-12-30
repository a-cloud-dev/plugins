mod guess;
mod lessons;
mod nearest;
mod read;
mod rules;
mod traits;

pub use guess::guess;
pub use lessons::{is_waiting, spread};
pub use read::{forget, read, take};
pub use rules::{Rule, add_rule, drop_rule, rules};

pub const ORDER: &str = "order";
pub const ALL: &str = "dskant";
