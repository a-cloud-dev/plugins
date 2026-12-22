mod compose;
mod markup;
mod read;
mod send;

pub use compose::{Attachment, ComposeError, Outgoing, Recipient, build, recipient, validate};
pub use mailcraft_html as html;
pub use markup::{to_html, to_plain};
pub use read::{Parsed, Part, Person, attachment, inline_images, parse};
pub use send::{SendError, SendReport, WebMail};
