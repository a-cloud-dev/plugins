#[path = "../acting.rs"]
mod acting;
#[path = "../inbox.rs"]
mod inbox;
#[path = "../reading.rs"]
mod reading;
#[path = "../search.rs"]
mod search;
#[path = "../sorting.rs"]
mod sorting;

pub mod kit {
    use std::ops::{Deref, DerefMut};

    use acloud::pages::Answer;
    use acloud::serde_json::Value;

    pub use crate::kit::{File, letter, refused};

    pub struct Post(crate::kit::Post);

    impl Post {
        pub fn start() -> Self {
            Self(crate::kit::Post::start_connected())
        }

        pub fn told(answer: Answer) -> Value {
            crate::kit::Post::told(answer)
        }
    }

    impl Deref for Post {
        type Target = crate::kit::Post;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DerefMut for Post {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
}
