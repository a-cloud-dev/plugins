mod arrive;
mod change;
mod clear;
mod expire;
mod folders;
mod held;
mod hunt;
mod lists;
mod loose;
mod manner;
mod names;
mod origin;
mod people;
pub mod programs;
mod reach;
mod read;
mod rules;
mod settle;
mod shift;
pub mod tables;
mod threads;
mod turn;
mod unanswered;
mod ways;

pub use arrive::{Added, Arrived, MOST_NAMED, Placed, add, delivered, handed, prepare};
pub use change::{Chosen, Marks, Words, mark};
pub use clear::{clear, forget_drafts};
pub use expire::expire;
pub use folders::{
    ARCHIVE, Box, DRAFTS, INBOX, JUNK, OWN, SENT, TRASH, create, find, of_kind,
    remove as remove_folder, rename, waiting,
};
pub use held::release;
pub use hunt::{Hunt, Inside, hunt, look};
pub use lists::{News, Page, Wish, labels, news, talks};
pub use loose::{keep as keep_piece, let_go, sweep};
pub use manner::{absence, set_absence, set_signature, signature};
pub use names::{addresses, domains, give, host};
pub use origin::judged;
pub use people::{has_written, recent, written_to};
pub use reach::{Mark, NOBODY, owner, parse_address};
pub use read::{
    A_PORTION, Content, Found, contents, inside, labelled, last_place, lately_read, marked, newest,
    of_talks, older, rows, senders, within,
};
pub use rules::{Fate, fate, rules, set_rules};
pub use shift::{expunge, link, move_letters, remove, transfer, unlink};
pub use turn::{Turn, last, numbers};
pub use unanswered::unanswered;
pub use ways::{forget_ways, learn_ways};

#[cfg(test)]
mod tests;
