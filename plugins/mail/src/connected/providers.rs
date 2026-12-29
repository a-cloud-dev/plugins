use crate::language::say;

pub const MICROSOFT: &str = "microsoft";
const GMAIL: &str = "imap.gmail.com";
const ICLOUD: &str = "imap.mail.me.com";
const WEB: &str = "imap.web.de";
const GMX: &str = "imap.gmx.net";
const GMX_COM: &str = "imap.gmx.com";
const FREENET: &str = "mx.freenet.de";
const TELEKOM: &str = "secureimap.t-online.de";
const POSTEO: &str = "posteo.de";
const MAILBOX: &str = "imap.mailbox.org";
const YAHOO: &str = "imap.mail.yahoo.com";
const AOL: &str = "imap.aol.com";

const IONOS: &str = "imap.ionos.de";
const STRATO: &str = "imap.strato.de";

const OUTLETS: [(&str, &str); 13] = [
    (WEB, "smtp.web.de"),
    (GMX, "mail.gmx.net"),
    (GMX_COM, "mail.gmx.com"),
    (POSTEO, "posteo.de"),
    (MAILBOX, "smtp.mailbox.org"),
    (TELEKOM, "securesmtp.t-online.de"),
    (FREENET, "mx.freenet.de"),
    (GMAIL, "smtp.gmail.com"),
    (ICLOUD, "smtp.mail.me.com"),
    (YAHOO, "smtp.mail.yahoo.com"),
    (AOL, "smtp.aol.com"),
    (IONOS, "smtp.ionos.de"),
    (STRATO, "smtp.strato.de"),
];

pub fn outlet(server: &str) -> Option<&'static str> {
    let found = OUTLETS.iter().find(|(inlet, _)| *inlet == server);
    found.map(|(_, outlet)| *outlet)
}

pub fn guess(server: &str) -> String {
    let rest = server
        .strip_prefix("imap.")
        .filter(|rest| rest.contains('.'));
    match (outlet(server), rest) {
        (Some(known), _) => known.to_owned(),
        (None, Some(rest)) => format!("smtp.{rest}"),
        (None, None) => server.to_owned(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known {
    At(&'static str),
    Closed,
}

const DOMAINS: [(&str, &[&str]); 11] = [
    (WEB, &["web.de"]),
    (GMX, &["gmx.de", "gmx.net", "gmx.at", "gmx.ch"]),
    (GMX_COM, &["gmx.com"]),
    (POSTEO, &["posteo.de", "posteo.net", "posteo.org"]),
    (MAILBOX, &["mailbox.org"]),
    (TELEKOM, &["t-online.de", "magenta.de"]),
    (FREENET, &["freenet.de"]),
    (GMAIL, &["gmail.com", "googlemail.com"]),
    (ICLOUD, &["icloud.com", "me.com", "mac.com"]),
    (YAHOO, &["yahoo.com", "yahoo.de", "ymail.com"]),
    (AOL, &["aol.com"]),
];
const CLOSED: [&str; 7] = [
    "outlook.com",
    "outlook.de",
    "hotmail.com",
    "hotmail.de",
    "live.com",
    "live.de",
    "msn.com",
];
const MAIL_SERVERS: [(&str, Known); 9] = [
    ("google.com", Known::At(GMAIL)),
    ("googlemail.com", Known::At(GMAIL)),
    ("protection.outlook.com", Known::Closed),
    ("mx.microsoft", Known::Closed),
    ("kundenserver.de", Known::At(IONOS)),
    ("ionos.de", Known::At(IONOS)),
    ("rzone.de", Known::At(STRATO)),
    ("posteo.de", Known::At(POSTEO)),
    ("mailbox.org", Known::At(MAILBOX)),
];

pub fn by_domain(domain: &str) -> Option<Known> {
    if CLOSED.contains(&domain) {
        return Some(Known::Closed);
    }
    let found = DOMAINS
        .iter()
        .find(|(_, domains)| domains.contains(&domain));
    found.map(|(server, _)| Known::At(server))
}

pub fn by_servers<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<Known> {
    names.into_iter().find_map(|name| {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        let is_at = |end: &str| {
            let before = name.strip_suffix(end);
            before.is_some_and(|before| before.is_empty() || before.ends_with('.'))
        };
        let found = MAIL_SERVERS.iter().find(|(end, _)| is_at(end));
        found.map(|(_, known)| *known)
    })
}

pub fn login(server: &str, address: &str) -> String {
    match (server, address.rsplit_once('@')) {
        (ICLOUD, Some((name, _))) => name.to_owned(),
        _ => address.to_owned(),
    }
}

pub fn outlet_login(server: &str, address: &str, login: &str) -> String {
    match server {
        ICLOUD => address.to_owned(),
        _ => login.to_owned(),
    }
}

pub fn password(server: &str, typed: &str) -> String {
    match server {
        GMAIL => typed.split_whitespace().collect(),
        _ => typed.trim_matches(['\r', '\n']).to_owned(),
    }
}

#[acloud::prelude::data]
pub struct Hint {
    pub text: String,
    pub link: String,
}

struct Words {
    servers: &'static [&'static str],
    en: &'static str,
    de: &'static str,
    link: &'static str,
}

const HINTS: [Words; 9] = [
    Words {
        servers: &[WEB],
        en: "First allow IMAP at web.de: E-mail settings, POP3/IMAP. If you sign in there with a second factor, you also need an application-specific password.",
        de: "Erlaube zuerst IMAP bei web.de: E-Mail-Einstellungen, POP3/IMAP. Meldest du dich dort mit einem zweiten Faktor an, brauchst du außerdem ein anwendungsspezifisches Passwort.",
        link: "https://hilfe.web.de/pop-imap/einschalten.html",
    },
    Words {
        servers: &[GMX, GMX_COM],
        en: "First allow IMAP at GMX: E-mail settings, POP3/IMAP. If you sign in there with a second factor, you also need an application-specific password.",
        de: "Erlaube zuerst IMAP bei GMX: E-Mail-Einstellungen, POP3/IMAP. Meldest du dich dort mit einem zweiten Faktor an, brauchst du außerdem ein anwendungsspezifisches Passwort.",
        link: "https://hilfe.gmx.net/pop-imap/einschalten.html",
    },
    Words {
        servers: &[FREENET],
        en: "First allow IMAP at freenet: settings of your mailbox, POP3/IMAP.",
        de: "Erlaube zuerst IMAP bei freenet: Einstellungen deines Postfachs, POP3/IMAP.",
        link: "",
    },
    Words {
        servers: &[TELEKOM],
        en: "Telekom has a password of its own for this. You set it in the E-Mail Center under Settings, Passwords.",
        de: "Bei der Telekom gibt es dafür ein eigenes Passwort. Du legst es im E-Mail Center unter Einstellungen, Passwörter fest.",
        link: "https://www.telekom.de/hilfe/apps-dienste/e-mail/posteingang-postausgang-server",
    },
    Words {
        servers: &[POSTEO],
        en: "If you protected your mailbox at Posteo additionally, create an app password there and enter it here.",
        de: "Hast du dein Postfach bei Posteo zusätzlich geschützt, lege dort ein App-Passwort an und gib es hier ein.",
        link: "https://posteo.de/hilfe/anwendungs-passwoerter",
    },
    Words {
        servers: &[MAILBOX],
        en: "If you sign in at mailbox.org with a second factor, create an app password there and enter it here.",
        de: "Meldest du dich bei mailbox.org mit einem zweiten Faktor an, lege dort ein App-Passwort an und gib es hier ein.",
        link: "https://kb.mailbox.org/en/private/security-and-privacy/e-mail-password/",
    },
    Words {
        servers: &[GMAIL],
        en: "Google needs an app password for this, not your usual one. You can create it once 2-Step Verification is on.",
        de: "Google braucht dafür ein App-Passwort, nicht dein übliches. Du kannst es anlegen, sobald die Bestätigung in zwei Schritten an ist.",
        link: "https://myaccount.google.com/apppasswords",
    },
    Words {
        servers: &[ICLOUD],
        en: "Apple needs an app-specific password for this, not your usual one.",
        de: "Apple braucht dafür ein app-spezifisches Passwort, nicht dein übliches.",
        link: "https://support.apple.com/102525",
    },
    Words {
        servers: &[YAHOO, AOL],
        en: "Create an app password in the security settings of your account there and enter it here.",
        de: "Lege in den Sicherheitseinstellungen deines Kontos dort ein App-Passwort an und gib es hier ein.",
        link: "",
    },
];

pub fn hint(server: &str) -> Option<Hint> {
    let found = HINTS.iter().find(|words| words.servers.contains(&server));
    found.map(|words| Hint {
        text: say(words.en, words.de).to_owned(),
        link: words.link.to_owned(),
    })
}
