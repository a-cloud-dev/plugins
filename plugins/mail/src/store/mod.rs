mod arrive;
mod change;
mod folders;
mod lists;
mod loose;
mod reach;
mod read;
mod rules;
mod settle;
mod shift;
pub mod tables;
mod threads;
mod turn;

pub use arrive::{Added, Arrived, Placed, add, prepare};
pub use change::{Chosen, Marks, Words, mark};
pub use folders::{
    Box, INBOX, JUNK, TRASH, create, find, of_kind, remove as remove_folder, rename,
};
pub use lists::{News, Page, Wish, labels, news, talks};
pub use loose::{keep as keep_piece, let_go, sweep};
pub use reach::{Mark, owner, parse_address};
pub use read::{Content, Found, contents, rows};
pub use rules::{Fate, fate, rules, set_rules};
pub use shift::{expunge, move_letters, remove, transfer};
pub use turn::{Turn, last};

#[cfg(test)]
mod tests;
