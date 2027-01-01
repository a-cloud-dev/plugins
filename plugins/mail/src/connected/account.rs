use acloud::db::statement;
use acloud::prelude::*;
use acloud::secrets::{self, Reach};

use super::copies;
use super::providers::{self, Hint, Known};
use super::{ON, all, is_allowed, owner};
use crate::gate;
use crate::language::{refuse, say};
use crate::people::is_address;
use crate::store;
use crate::tables::{Connected, NewConnected};

pub const LOOKING: &str = "looking";
pub const UNFOUND: &str = "unfound";
pub const ASKING: &str = "asking";
pub const CHECKING: &str = "checking";
pub const REFUSED: &str = "refused";
pub const REACH: &str = "mailbox";
pub const PORT: u16 = 993;
pub const OUTLET: &str = "outlet";
pub const OUTLET_PORTS: [u16; 2] = [465, 587];
const MOST: usize = 10;
const MOST_TRIES: i64 = 30;
const LONGEST_LOGIN: usize = 320;
const LONGEST_NAME: usize = 60;
const LONGEST_PASSWORD: usize = 1000;

#[data]
pub struct AddressOf {
    pub address: String,
}

#[data]
pub struct NameOf {
    pub name: String,
}

#[data]
pub struct KeyOf {
    pub password: String,
    #[serde(default)]
    pub server: String,
    #[serde(default)]
    pub login: String,
    #[serde(default)]
    pub outlet: String,
}

pub fn outlet_key(id: Id, port: u16) -> String {
    format!("outlet:{id}:{port}")
}

pub fn outlet_login(row: &Connected) -> String {
    providers::outlet_login(&row.server, &row.address, &row.login)
}

#[data]
pub struct AccountRow {
    pub id: Id,
    pub address: String,
    pub name: String,
    pub state: String,
    pub trouble: String,
    pub server: String,
    pub login: String,
    pub outlet: String,
    pub is_fixed: bool,
    pub hint: Option<Hint>,
    pub fetched_at: Option<Timestamp>,
    pub copied: bool,
    pub count: i64,
    pub skipped: i64,
}

pub fn rows(person: &str) -> Result<Vec<AccountRow>> {
    let rows = all(person)?.into_iter().map(|row| {
        let (count, skipped) = copies::counted(row.id.into())?;
        Ok(AccountRow {
            id: row.id,
            hint: providers::hint(&row.server),
            is_fixed: providers::outlet(&row.server).is_some(),
            address: row.address,
            name: row.name,
            state: row.state,
            trouble: row.trouble,
            outlet: match row.outlet.is_empty() {
                true => providers::guess(&row.server),
                false => row.outlet,
            },
            server: row.server,
            login: row.login,
            fetched_at: row.fetched_at,
            copied: row.copied,
            count,
            skipped,
        })
    });
    rows.collect()
}

fn person() -> Result<String> {
    let me = me()?;
    if me.is_service || me.is_anonymous {
        return Err(Error::denied());
    }
    match is_allowed()? {
        true => Ok(me.id),
        false => Err(refuse(
            "Your administrator has not allowed mailboxes at other providers.",
            "Deine Administration hat Postfächer bei anderen Anbietern nicht erlaubt.",
        )),
    }
}

fn domain(address: &str) -> Result<String> {
    let mark = store::parse_address(address).filter(|_| is_address(address));
    let Some(mark) = mark else {
        return Err(refuse(
            "This is not a complete address.",
            "Das ist keine vollständige Adresse.",
        ));
    };
    if store::domains()?.contains(&mark.domain) {
        return Err(refuse(
            "This address belongs to your a.cloud. Its mail is already here.",
            "Diese Adresse gehört zu deiner a.cloud. Ihre Mail ist schon hier.",
        ));
    }
    Ok(mark.domain)
}

fn make_room(person: &str, address: &str) -> Result<()> {
    let all = all(person)?;
    let same = all.iter().find(|row| row.address == address);
    if same.is_some_and(|row| row.state == ON) {
        return Err(refuse(
            "This mailbox is already connected.",
            "Dieses Postfach ist schon verbunden.",
        ));
    }
    if let Some(row) = same {
        return end(row);
    }
    match all.len() < MOST {
        true => Ok(()),
        false => Err(refuse(
            "You can connect up to 10 mailboxes.",
            "Du kannst bis zu 10 Postfächer verbinden.",
        )),
    }
}

pub fn start(typed: &str) -> Result<Id> {
    let person = person()?;
    let address = typed.trim().to_lowercase();
    let domain = domain(&address)?;
    let (state, server) = match providers::by_domain(&domain) {
        Some(Known::Closed) => {
            return Err(refuse(
                "Microsoft does not let other apps read this mailbox with a password.",
                "Microsoft lässt andere Apps dieses Postfach nicht mit einem Passwort lesen.",
            ));
        }
        Some(Known::At(server)) => (ASKING, server),
        None => (LOOKING, ""),
    };
    make_room(&person, &address)?;
    let made = Connected::insert(NewConnected {
        person,
        login: providers::login(server, &address),
        address,
        name: String::new(),
        server: server.to_owned(),
        outlet: providers::outlet(server).unwrap_or_default().to_owned(),
        state: state.to_owned(),
        trouble: String::new(),
        round: 0,
        tries: 0,
        due_at: Timestamp::now(),
        fetched_at: None,
        copied: false,
        acquainted: false,
        resting_since: None,
        made_at: Timestamp::now(),
    })?;
    if state == LOOKING {
        gate::call(gate::MAILBOXES)?;
    }
    Ok(made.id)
}

fn of(person: &str, id: Id) -> Result<Connected> {
    let found = Connected::find(id)?.filter(|row| row.person == person);
    found.ok_or_else(Error::not_found)
}

fn named(typed: &str, known: &str) -> Result<String> {
    let typed = typed.trim().trim_end_matches('.').to_ascii_lowercase();
    let server = if known.is_empty() { &typed } else { known };
    let is_number = server.split('.').next_back();
    let is_number = is_number.is_some_and(|last| last.bytes().all(|sign| sign.is_ascii_digit()));
    let is_name = store::parse_address(&format!("a@{server}")).is_some();
    match is_name && server.contains('.') && !is_number {
        true => Ok(server.to_owned()),
        false => Err(refuse(
            "Enter the name of the server, such as imap.example.org.",
            "Gib den Namen des Servers ein, zum Beispiel imap.example.org.",
        )),
    }
}

fn outlet_of(server: &str, typed: &str) -> Result<String> {
    let typed = typed.trim();
    let Some(known) = providers::outlet(server) else {
        return match typed {
            "" => Err(refuse(
                "Enter the server for outgoing mail too. The password also goes there.",
                "Gib auch den Server für ausgehende Mail ein. Das Passwort geht auch dorthin.",
            )),
            typed => named(typed, ""),
        };
    };
    match typed.is_empty() || named(typed, "")? == known {
        true => Ok(known.to_owned()),
        false => Err(Error::invalid(
            say(
                "The server for outgoing mail is {known} here. Enter this one.",
                "Der Server für ausgehende Mail ist hier {known}. Gib diesen ein.",
            )
            .replace("{known}", known),
        )),
    }
}

fn set_keys(id: Id, password: &str, (server, outlet): (&str, &str)) -> Result<()> {
    let inlet = Reach {
        name: REACH,
        server,
        port: PORT,
    };
    secrets::set_mine(&owner(id), password, &inlet)?;
    OUTLET_PORTS.into_iter().try_for_each(|port| {
        let reach = Reach {
            name: OUTLET,
            server: outlet,
            port,
        };
        secrets::set_mine(&outlet_key(id, port), password, &reach)
    })
}

fn may_try(person: &str) -> Result<()> {
    let day = Timestamp::now().unix_seconds() / 86_400;
    let tried = statement(
        "INSERT INTO posted (person, day, count) VALUES ($1, $2, 1)
         ON CONFLICT (person, day) DO UPDATE SET count = posted.count + 1 RETURNING count",
    )
    .bind(format!("tries:{person}"))
    .bind(day)
    .one::<(i64,)>()?;
    match tried.is_some_and(|(count,)| count <= MOST_TRIES) {
        true => Ok(()),
        false => Err(refuse(
            "These were many tries for one day. Try again tomorrow.",
            "Das waren viele Versuche für einen Tag. Versuch es morgen noch einmal.",
        )),
    }
}

pub fn enter(id: Id, key: &KeyOf) -> Result<()> {
    let person = person()?;
    let row = of(&person, id)?;
    let is_found = row.state != UNFOUND && row.state != LOOKING && !row.server.is_empty();
    let known = providers::hint(&row.server).is_some() || is_found && key.server.is_empty();
    let server = named(&key.server, if known { &row.server } else { "" })?;
    let outlet = outlet_of(&server, &key.outlet)?;
    let login = match key.login.trim() {
        "" => row.login.clone(),
        typed => typed.to_owned(),
    };
    if row.state == ON && (server != row.server || login != row.login) {
        return Err(refuse(
            "This mailbox belongs to another sign-in. Connect the other one as a new mailbox.",
            "Dieses Postfach gehört zu einer anderen Anmeldung. Verbinde das andere als neues Postfach.",
        ));
    }
    let password = providers::password(&server, &key.password);
    let is_line = |text: &str, most| {
        !text.is_empty() && text.len() <= most && !text.contains(|sign: char| sign.is_control())
    };
    if !is_line(&password, LONGEST_PASSWORD) || !is_line(&login, LONGEST_LOGIN) {
        return Err(refuse("Enter the password.", "Gib das Passwort ein."));
    }
    may_try(&person)?;
    crate::prefs::load(&owner(id))?;
    set_keys(id, &password, (&server, &outlet))?;
    statement(
        "UPDATE connected SET server = $2, login = $3, outlet = $4, trouble = '', tries = 0, due_at = now(),
           round = round + 1, state = CASE WHEN state = 'on' THEN 'on' ELSE 'checking' END
         WHERE id = $1",
    )
    .bind(i64::from(id))
    .bind(server)
    .bind(login)
    .bind(outlet)
    .execute()?;
    gate::call(gate::MAILBOXES)
}

pub fn name(id: Id, typed: &str) -> Result<()> {
    let row = of(&person()?, id)?;
    let name = typed.split_whitespace().collect::<Vec<&str>>().join(" ");
    if name.chars().count() > LONGEST_NAME || name.contains(|sign: char| sign.is_control()) {
        return Err(refuse(
            "Take a name of up to 60 characters.",
            "Nimm einen Namen mit bis zu 60 Zeichen.",
        ));
    }
    statement("UPDATE connected SET name = $2 WHERE id = $1")
        .bind(i64::from(row.id))
        .bind(name)
        .execute()?;
    acloud::live::changed(crate::hooks::boxes(&row.person))
}

pub fn remove(id: Id) -> Result<()> {
    end(&of(&me()?.id, id)?)?;
    crate::prefs::let_go_of_aside()
}

pub fn end(row: &Connected) -> Result<()> {
    let owner = owner(row.id);
    let ways_out = OUTLET_PORTS.map(|port| outlet_key(row.id, port));
    for key in ways_out.iter().chain([&owner]) {
        if secrets::is_set(key)? {
            secrets::remove(key)?;
        }
    }
    crate::posting::clear(row.id)?;
    Connected::delete(row.id)?;
    acloud::live::changed(crate::hooks::boxes(&row.person))?;
    crate::prefs::set_aside(&owner)?;
    crate::hooks::clear(owner)
}
