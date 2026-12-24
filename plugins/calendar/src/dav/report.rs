use std::collections::HashMap;

use acloud::http::Response;

use super::Call;
use super::filters::{self, Report};
use super::multistatus::{Multistatus, Plan};
use super::path::{encode_segment, parts_of_href};
use super::propfind::open;
use super::props::{Known, Prop};
use super::refusal::{Answer, Refusal};
use super::rows::{EventRow, parse_token, sync_token};
use crate::store::{self, Access, Head, Object};

const DEFAULTS: [Known; 5] = [
    Known::ResourceType,
    Known::ETag,
    Known::ContentLength,
    Known::ContentType,
    Known::LastModified,
];

struct Listing<'a> {
    call: &'a Call,
    name: &'a str,
    access: Access,
    plan: Plan,
}

pub fn handle(call: &Call) -> Answer<Response> {
    let place = call.place();
    let [name] = place.as_slice() else {
        return Err(Refusal::not_allowed("Reports run on a calendar"));
    };
    let report = filters::read(call.question()?.as_ref())?;
    let listing = |props: Vec<Prop>| {
        Ok::<_, Refusal>(Listing {
            call,
            name,
            access: open(name)?,
            plan: Plan::report(call, props, &DEFAULTS),
        })
    };
    match report {
        Report::Query { props, kind, range } => listing(props)?.query(kind.as_deref(), range),
        Report::Multiget { props, hrefs } => listing(props)?.multiget(&hrefs),
        Report::Sync { props, token } => {
            let since = parse_token(&token).ok_or_else(unknown_token)?;
            listing(props)?.sync(since)
        }
    }
}

fn unknown_token() -> Refusal {
    Refusal::forbidden("The sync token is not valid (valid-sync-token)")
}

impl Listing<'_> {
    fn push(&self, multistatus: &mut Multistatus<'_>, head: &Head, data: Option<&str>) {
        multistatus.push(&EventRow {
            prefix: &self.call.prefix(self.name),
            head,
            data,
        });
    }

    fn needs_text(&self, head: &Head) -> bool {
        self.plan.wants(Known::CalendarData)
            || (self.plan.wants(Known::ContentLength)
                && self.access.role.sight(&head.class) == store::Sight::Masked)
    }

    fn write(&self, multistatus: &mut Multistatus<'_>, heads: Vec<Head>) -> Answer<()> {
        let (full, bare): (Vec<_>, Vec<_>) =
            heads.into_iter().partition(|head| self.needs_text(head));
        for head in &bare {
            self.push(multistatus, head, None);
        }
        for object in &store::texts(&self.access, full)? {
            self.push(multistatus, &object.head, Some(&object.data));
        }
        Ok(())
    }

    fn query(&self, kind: Option<&str>, range: Option<(i64, i64)>) -> Answer<Response> {
        let (from, to) = range.unwrap_or((i64::MIN, i64::MAX));
        let heads = store::in_range(&self.access, kind, from, to)?;
        let mut multistatus = Multistatus::new(&self.plan);
        let is_open = range.is_none();
        let (unsure, sure): (Vec<_>, Vec<_>) =
            heads.into_iter().partition(|head| head.repeats && !is_open);
        self.write(&mut multistatus, sure)?;
        for object in &store::texts(&self.access, unsure)? {
            if !store::between(&object.data, from, to).is_empty() {
                self.push(&mut multistatus, &object.head, Some(&object.data));
            }
        }
        multistatus.finish()
    }

    fn name_of(&self, href: &str) -> Option<String> {
        let parts = parts_of_href(href)?;
        let [account, calendar, event] = parts.as_slice() else {
            return None;
        };
        let is_here = account.eq_ignore_ascii_case(&self.call.account) && calendar == self.name;
        is_here.then(|| event.clone())
    }

    fn multiget(&self, hrefs: &[String]) -> Answer<Response> {
        let wanted: Vec<_> = hrefs.iter().map(|href| self.name_of(href)).collect();
        let names: Vec<String> = wanted.iter().flatten().cloned().collect();
        let heads = store::named(&self.access, &names)?;
        let found: HashMap<String, Object> = store::texts(&self.access, heads)?
            .into_iter()
            .map(|object| (object.head.name.clone(), object))
            .collect();
        let mut multistatus = Multistatus::new(&self.plan);
        for (href, name) in hrefs.iter().zip(&wanted) {
            match name.as_ref().and_then(|name| found.get(name)) {
                Some(object) => self.push(&mut multistatus, &object.head, Some(&object.data)),
                None => multistatus.missing(href),
            }
        }
        multistatus.finish()
    }

    fn sync(&self, since: i64) -> Answer<Response> {
        let changes = store::since(&self.access, since)?.ok_or_else(unknown_token)?;
        let mut multistatus = Multistatus::new(&self.plan);
        self.write(&mut multistatus, changes.changed)?;
        for name in &changes.gone {
            let mut href = self.call.prefix(self.name);
            encode_segment(&mut href, name);
            multistatus.missing(&href);
        }
        multistatus.token(&sync_token(changes.seq));
        multistatus.finish()
    }
}
