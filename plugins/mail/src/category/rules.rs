use crate::mailbox::Letter;

const NETWORKS: [&str; 14] = [
    "facebookmail.com",
    "linkedin.com",
    "instagram.com",
    "twitter.com",
    "x.com",
    "pinterest.com",
    "tiktok.com",
    "youtube.com",
    "reddit.com",
    "redditmail.com",
    "xing.com",
    "nextdoor.com",
    "discord.com",
    "mastodon.social",
];
const GROUPS: [&str; 4] = [
    "googlegroups.com",
    "groups.io",
    "freelists.org",
    "lists.sr.ht",
];
const SELLING: [&str; 12] = [
    "newsletter",
    "news",
    "offers",
    "offer",
    "deals",
    "promo",
    "marketing",
    "shop",
    "sale",
    "angebote",
    "angebot",
    "aktion",
];
const TELLING: [&str; 21] = [
    "noreply",
    "no-reply",
    "donotreply",
    "do-not-reply",
    "notifications",
    "notification",
    "notify",
    "alerts",
    "alert",
    "billing",
    "invoice",
    "invoices",
    "orders",
    "order",
    "receipts",
    "service",
    "shipping",
    "rechnung",
    "bestellung",
    "versand",
    "updates",
];
const ABOUT_SALES: [&str; 15] = [
    "% off",
    "sale",
    "discount",
    "coupon",
    "voucher",
    "special offer",
    "deal",
    "rabatt",
    "gutschein",
    "angebot",
    "sonderpreis",
    "% auf",
    "free shipping",
    "versandkostenfrei",
    "newsletter",
];
const ABOUT_THINGS: [&str; 20] = [
    "invoice",
    "receipt",
    "your order",
    "order confirmation",
    "shipped",
    "delivery",
    "parcel",
    "statement",
    "payment",
    "password",
    "booking",
    "ticket",
    "rechnung",
    "bestellung",
    "lieferung",
    "paket",
    "zahlung",
    "passwort",
    "buchung",
    "kontoauszug",
];

fn within(host: &str, all: &[&str]) -> bool {
    all.iter().any(|one| {
        host.strip_suffix(one)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    })
}

fn named(local: &str, all: &[&str]) -> bool {
    let words = local.split(['.', '_', '+']);
    all.contains(&local) || words.into_iter().any(|word| all.contains(&word))
}

fn is_list(letter: &Letter) -> bool {
    let to = letter.to.iter().chain(&letter.cc);
    let mut hosts = to.filter_map(|one| one.address.rsplit_once('@'));
    hosts.any(|(local, host)| {
        let local = local.to_lowercase();
        within(&host.to_lowercase(), &GROUPS)
            || host.to_lowercase().starts_with("lists.")
            || local.ends_with("-list")
    })
}

pub fn guess(letter: &Letter, has_way_out: bool) -> Option<&'static str> {
    if is_list(letter) {
        return Some("forums");
    }
    let address = letter.from.address.to_lowercase();
    let (local, host) = address.rsplit_once('@')?;
    if within(host, &NETWORKS) {
        return Some("social");
    }
    let subject = letter.head.subject.to_lowercase();
    let says = |all: &[&str]| all.iter().any(|word| subject.contains(word));
    let (sells, tells) = (named(local, &SELLING), named(local, &TELLING));
    if !(sells || tells || has_way_out) {
        return None;
    }
    if says(&ABOUT_THINGS) {
        return Some("updates");
    }
    if sells || says(&ABOUT_SALES) || (has_way_out && !tells) {
        return Some("promotions");
    }
    Some("updates")
}
