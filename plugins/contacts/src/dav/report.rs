use std::collections::HashMap;

use acloud::http::Response;

use super::Call;
use super::books::Book;
use super::filters::{self, Report, Wanted};
use super::multistatus::{Multistatus, Plan};
use super::path::{encode_segment, parts_of_href};
use super::props::{Known, Prop};
use super::refusal::{Answer, Refusal};
use super::rows::{CardRow, place_of, sync_token};
use crate::shelf::{self, Head};

const AT_ONCE: u32 = 900;
const WITH_TEXT: u32 = 900;
const TOGETHER: i64 = 400 * 1024;
const DEFAULTS: [Known; 5] = [
    Known::ResourceType,
    Known::ETag,
    Known::ContentLength,
    Known::ContentType,
    Known::LastModified,
];

struct Listing<'a> {
    call: &'a Call<'a>,
    book: Book,
    prefix: String,
    plan: Plan,
}

pub fn handle(call: &Call<'_>) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        return Err(Refusal::not_allowed("Reports run on an address book"));
    };
    let report = filters::read(call.question()?.as_ref())?;
    let listing = |props: Vec<Prop>| {
        Ok::<_, Refusal>(Listing {
            call,
            book: call.library()?.take(name)?,
            prefix: call.prefix(name),
            plan: Plan::report(call, props, &DEFAULTS),
        })
    };
    match report {
        Report::Query {
            props,
            wanted,
            limit,
        } => listing(props)?.query(&wanted, limit),
        Report::Multiget { props, hrefs } => listing(props)?.multiget(&hrefs),
        Report::Sync {
            props,
            token,
            limit,
        } => listing(props)?.sync(&token, limit),
    }
}

impl Listing<'_> {
    fn push(&self, multistatus: &mut Multistatus<'_>, head: &Head, data: Option<&str>) {
        multistatus.push(&CardRow {
            prefix: &self.prefix,
            head,
            data,
        });
    }

    fn write(&self, multistatus: &mut Multistatus<'_>, heads: Vec<Head>) -> Answer<()> {
        if !self.plan.wants(Known::AddressData) {
            for head in &heads {
                self.push(multistatus, head, None);
            }
            return multistatus.flush();
        }
        let mut heads = heads.into_iter().peekable();
        while heads.peek().is_some() {
            let mut size = 0;
            let mut some = Vec::new();
            while let Some(head) =
                heads.next_if(|head| some.is_empty() || size + head.size <= TOGETHER)
            {
                size += head.size;
                some.push(head);
            }
            for (head, data) in &shelf::read(some)? {
                self.push(multistatus, head, Some(data));
                multistatus.flush()?;
            }
        }
        Ok(())
    }

    fn at_once(&self) -> u32 {
        if self.plan.wants(Known::AddressData) {
            WITH_TEXT
        } else {
            AT_ONCE
        }
    }

    fn query(&self, wanted: &Wanted, limit: Option<usize>) -> Answer<Response> {
        let mut multistatus = Multistatus::new(&self.plan);
        let mut room = limit.unwrap_or(usize::MAX);
        let term = wanted.term();
        let mut after = Some(0);
        while let Some(turn) = after {
            let (mut heads, next) = shelf::holding(&self.book.shelf, &term, turn)?;
            if !wanted.is_everything() {
                let read = shelf::read(heads)?.into_iter();
                let holding = read.filter(|(_, data)| wanted.is_met(data));
                heads = holding.map(|(head, _)| head).collect();
            }
            if heads.len() > room {
                heads.truncate(room);
                self.write(&mut multistatus, heads)?;
                multistatus.cut_short(&self.prefix);
                break;
            }
            room -= heads.len();
            self.write(&mut multistatus, heads)?;
            after = next;
        }
        multistatus.finish()
    }

    fn name_of(&self, href: &str) -> Option<String> {
        let parts = parts_of_href(href)?;
        let [account, book, card] = parts.as_slice() else {
            return None;
        };
        let is_here = account.eq_ignore_ascii_case(self.call.account) && *book == self.book.segment;
        is_here.then(|| card.clone())
    }

    fn multiget(&self, hrefs: &[String]) -> Answer<Response> {
        let mut multistatus = Multistatus::new(&self.plan);
        for some in hrefs.chunks(200) {
            let wanted: Vec<_> = some.iter().map(|href| self.name_of(href)).collect();
            let names: Vec<String> = wanted.iter().flatten().cloned().collect();
            let mut found: HashMap<String, Head> = shelf::named(&self.book.shelf, &names)?
                .into_iter()
                .map(|head| (head.uri.clone(), head))
                .collect();
            let mut heads = Vec::new();
            for (href, name) in some.iter().zip(wanted) {
                match name.and_then(|name| found.remove(&name)) {
                    Some(head) => heads.push(head),
                    None => multistatus.missing(href),
                }
            }
            self.write(&mut multistatus, heads)?;
        }
        multistatus.finish()
    }

    fn sync(&self, token: &str, limit: Option<usize>) -> Answer<Response> {
        let known = place_of(token).ok_or_else(Refusal::unknown_token)?;
        let mut token = known.map(str::to_owned);
        let mut room = limit.unwrap_or(usize::MAX);
        let mut multistatus = Multistatus::new(&self.plan);
        loop {
            let most = u32::try_from(room).unwrap_or(u32::MAX).min(self.at_once());
            let round = shelf::changes(&self.book.shelf, token.as_deref(), most)?;
            let round = round.ok_or_else(Refusal::unknown_token)?;
            room = room.saturating_sub(round.heads.len() + round.gone.len());
            self.write(&mut multistatus, round.heads)?;
            for name in &round.gone {
                let mut href = self.prefix.clone();
                encode_segment(&mut href, name);
                multistatus.missing(&href);
            }
            multistatus.flush()?;
            token = Some(round.token);
            if !round.more {
                break;
            }
            if room == 0 {
                multistatus.cut_short(&self.prefix);
                break;
            }
        }
        multistatus.token(&sync_token(&token.unwrap_or_default()));
        multistatus.finish()
    }
}
