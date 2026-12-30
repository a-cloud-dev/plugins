#![expect(
    clippy::duplicate_mod,
    reason = "the same tests run for the own and for a connected mailbox"
)]

#[cfg(test)]
mod acting;
#[cfg(test)]
mod apart;
#[cfg(test)]
mod arriving;
#[cfg(test)]
mod connected;
#[cfg(test)]
mod connecting;
#[cfg(test)]
mod copies;
#[cfg(test)]
mod copying;
#[cfg(test)]
mod crowded;
#[cfg(test)]
mod endless;
#[cfg(test)]
mod farewells;
#[cfg(test)]
mod filing;
#[cfg(test)]
mod folders;
#[cfg(test)]
mod foreign;
#[cfg(test)]
mod forwarding;
#[cfg(test)]
mod groups;
#[cfg(test)]
mod handing;
#[cfg(test)]
mod hostile;
#[cfg(test)]
mod importing;
#[cfg(test)]
mod inbox;
#[cfg(test)]
mod invitations;
#[cfg(test)]
mod judge;
#[cfg(test)]
mod keeping;
#[cfg(test)]
mod kit;
#[cfg(test)]
mod leaving;
#[cfg(test)]
mod leftovers;
#[cfg(test)]
mod locked;
#[cfg(test)]
mod odd;
#[cfg(test)]
mod outlet;
#[cfg(test)]
mod parting;
#[cfg(test)]
mod patience;
#[cfg(test)]
mod peers;
#[cfg(test)]
mod ports;
#[cfg(test)]
mod posting;
#[cfg(test)]
mod programs;
#[cfg(test)]
mod provider;
mod proving;
#[cfg(test)]
mod reading;
#[cfg(test)]
mod rounds;
#[cfg(test)]
mod sealing;
#[cfg(test)]
mod search;
#[cfg(test)]
mod sent;
#[cfg(test)]
mod signing;
#[cfg(test)]
mod slow;
#[cfg(test)]
mod sorting;
#[cfg(test)]
mod spam;
#[cfg(test)]
mod spam_effect;
#[cfg(test)]
mod spam_known;
#[cfg(test)]
mod spam_release;
#[cfg(test)]
mod spam_silent;
#[cfg(test)]
mod taking_back;
#[cfg(test)]
mod tidying;
#[cfg(test)]
mod tidying_cures;
#[cfg(test)]
mod tidying_drafts;
#[cfg(test)]
mod tidying_hard;
#[cfg(test)]
mod unanswered;
#[cfg(test)]
mod unsigned;
#[cfg(test)]
mod waiting;
#[cfg(test)]
mod ways;
#[cfg(test)]
mod writing;
