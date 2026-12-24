mod bodies;
mod decode;
mod head;
mod lines;
mod scan;

pub use bodies::{Bodies, bodies, file_name};
pub use decode::{Decoder, html_as_text, text_of};
pub use head::{Envelope, Placed, Who, clean, clean_id, envelope, moment, text_field};
pub use scan::{Part, scan};

pub const MOST_DEPTH: usize = 20;
pub const MOST_PARTS: usize = 300;
pub const MOST_HEAD: usize = 256 * 1024;

fn is_false(value: &bool) -> bool {
    !value
}

#[cfg(test)]
mod tests;
