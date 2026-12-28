use std::collections::HashSet;

use crate::mailbox::{Folders, Head, Kind};
use crate::people::Me;

const APART_SECONDS: i64 = 600;

pub struct Twin {
    pub sent: String,
    pub received: String,
}

fn is_same(sent: &Head, received: &Head) -> bool {
    let apart = sent.at.unix_seconds() - received.at.unix_seconds();
    apart.abs() <= APART_SECONDS
        && sent.address.eq_ignore_ascii_case(&received.address)
        && sent.subject == received.subject
        && sent.preview == received.preview
        && sent.files == received.files
}

fn paired(sent: &[&Head], received: &[&Head]) -> Vec<Twin> {
    let mut taken: HashSet<&str> = HashSet::new();
    let mut found = Vec::new();
    for copy in sent {
        let other = received
            .iter()
            .find(|one| !taken.contains(one.id.as_str()) && is_same(copy, one));
        if let Some(other) = other {
            taken.insert(other.id.as_str());
            found.push(Twin {
                sent: copy.id.clone(),
                received: other.id.clone(),
            });
        }
    }
    found
}

pub fn twins<'h>(
    me: &Me,
    folders: &Folders,
    heads: impl IntoIterator<Item = &'h Head>,
) -> Vec<Twin> {
    let Ok(folder) = folders.of(Kind::Sent) else {
        return Vec::new();
    };
    let own = heads
        .into_iter()
        .filter(|head| !head.draft && me.is(&head.address));
    let (sent, received): (Vec<&Head>, Vec<&Head>) = own.partition(|head| head.is_in(folder));
    paired(&sent, &received)
}

#[cfg(test)]
mod tests {
    use acloud::prelude::*;

    use super::paired;
    use crate::mailbox::Head;

    fn head(id: &str, words: &str, minute: i64) -> Head {
        Head {
            id: id.to_owned(),
            talk: "1".to_owned(),
            folders: Vec::new(),
            subject: "Note".to_owned(),
            sender: "Ada Berg".to_owned(),
            address: "ada@example.org".to_owned(),
            recipients: "ada@example.org".to_owned(),
            copies: String::new(),
            labels: Vec::new(),
            read: false,
            starred: false,
            draft: false,
            handed: false,
            preview: words.to_owned(),
            files: false,
            enclosed: Vec::new(),
            way_out: String::new(),
            size: 0,
            at: Timestamp::from_unix_seconds(1_800_000_000 + minute * 60),
        }
    }

    fn pairs(sent: &[Head], received: &[Head]) -> Vec<(String, String)> {
        let (sent, received): (Vec<_>, Vec<_>) = (sent.iter().collect(), received.iter().collect());
        let found = paired(&sent, &received).into_iter();
        found.map(|twin| (twin.sent, twin.received)).collect()
    }

    #[test]
    fn a_mail_to_oneself_has_one_twin() {
        let found = pairs(&[head("1", "Rope", 0)], &[head("2", "Rope", 1)]);
        assert_eq!(found, [("1".to_owned(), "2".to_owned())]);
    }

    #[test]
    fn other_words_or_another_hour_are_another_mail() {
        assert!(pairs(&[head("1", "Rope", 0)], &[head("2", "Sail", 1)]).is_empty());
        assert!(pairs(&[head("1", "Rope", 0)], &[head("2", "Rope", 60)]).is_empty());
    }

    #[test]
    fn the_same_words_sent_twice_stay_two_mails() {
        let sent = [head("1", "Rope", 0), head("3", "Rope", 2)];
        let received = [head("2", "Rope", 0), head("4", "Rope", 2)];
        let found = pairs(&sent, &received);
        assert_eq!(found.len(), 2);
        assert_ne!(found[0].1, found[1].1);
    }
}
