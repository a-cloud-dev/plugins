use chat::matrix::house::{
    Keeping, Letter, Log, Page, Relation, Removed, Said, Span, Thread, Was, What, Words,
};
use chat::matrix::wire::{Answered, Refusal};

use crate::desk::{Desk, about};

impl Log for Desk<'_> {
    fn page(&self, room: &str, span: Span) -> Answered<Page> {
        self.cut(room, span, |_| true)
    }

    fn said(&self, room: &str, event: &str) -> Answered<Said> {
        let span = Span {
            backward: true,
            from: None,
            limit: 1,
        };
        let page = self.cut(room, span, |said| said.event == event)?;
        let found = page.said.into_iter().next();
        found.ok_or_else(|| Refusal::missing("Unknown event"))
    }

    fn related(&self, room: &str, event: &str, kind: Relation, span: Span) -> Answered<Page> {
        self.cut(room, span, |said| {
            let answer = said.root.as_deref().map(|root| (root, Relation::Answer));
            about(&said.what)
                .or(answer)
                .is_some_and(|(to, found)| to == event && (kind == Relation::Any || kind == found))
        })
    }

    fn threads(&self, room: &str, _span: Span) -> Answered<(Vec<Thread>, bool)> {
        let (me, city) = (self.me(), self.city.borrow());
        let said = &city.hall(room, &me)?.said;
        let found = said.iter().filter_map(|root| {
            let answers = || {
                said.iter()
                    .filter(|one| one.root.as_ref() == Some(&root.event))
            };
            Some(Thread {
                latest: self.shown(answers().next_back()?.clone()),
                count: u32::try_from(answers().count()).unwrap_or_default(),
                mine: root.person == me || answers().any(|one| one.person == me),
                root: self.shown(root.clone()),
            })
        });
        Ok((found.collect(), false))
    }

    fn send(&self, room: &str, letter: &Letter, transaction: &str) -> Answered<String> {
        let what = match &letter.words {
            Words::Text { text, emote } => What::Text {
                text: text.clone(),
                emote: *emote,
            },
            Words::Sealed(content) => What::Sealed(content.clone()),
            Words::File { id, caption } => What::File {
                file: self.file(id)?.0,
                caption: caption.clone(),
            },
        };
        self.written(room, what, transaction, |said| {
            said.root.clone_from(&letter.root);
            said.quoted.clone_from(&letter.quoted);
            said.mentions.clone_from(&letter.mentions);
        })
    }

    fn edit(&self, room: &str, event: &str, text: &str, transaction: &str) -> Answered<String> {
        let said = self.said(room, event)?;
        if said.person != self.me() {
            return Err(Refusal::forbidden("Only the author may edit"));
        }
        let what = What::Edit {
            about: event.to_owned(),
            text: text.to_owned(),
        };
        self.written(room, what, transaction, |_| {})
    }

    fn react(&self, room: &str, event: &str, sign: &str, transaction: &str) -> Answered<String> {
        self.said(room, event)?;
        let what = What::Reaction {
            about: event.to_owned(),
            sign: sign.to_owned(),
        };
        self.written(room, what, transaction, |_| {})
    }

    fn redact(&self, room: &str, event: &str, transaction: &str) -> Answered<String> {
        let me = self.me();
        if self.said(room, event)?.person != me {
            self.city.borrow().manages(room, &me)?;
        }
        let what = What::Removal {
            about: event.to_owned(),
        };
        let done = self.written(room, what, transaction, |_| {})?;
        let mut city = self.city.borrow_mut();
        let at = 1_790_000_000_000 + city.clock * 1000;
        let said = &mut city.hall_mut(room, &me)?.said;
        if let Some(one) = said.iter_mut().find(|one| one.event == event) {
            let was = match one.what {
                What::Reaction { .. } => Was::Reaction,
                What::Sealed(_) => Was::Sealed,
                _ => Was::Message,
            };
            let by = Removed {
                event: done.clone(),
                person: me,
                at,
            };
            one.what = What::Gone { was, by };
            one.mentions.clear();
        }
        Ok(done)
    }

    fn read(&self, room: &str, event: &str, shown: bool) -> Answered<()> {
        let (me, position) = (self.me(), self.said(room, event)?.position);
        let mut city = self.city.borrow_mut();
        if let Some(seat) = city.hall_mut(room, &me)?.seats.get_mut(&me) {
            seat.read = seat.read.max(position);
            if shown {
                seat.read_event = Some(event.to_owned());
            }
        }
        Ok(())
    }

    fn typing(&self, room: &str, on: bool) -> Answered<()> {
        let me = self.me();
        let mut city = self.city.borrow_mut();
        let typing = &mut city.hall_mut(room, &me)?.typing;
        typing.retain(|person| *person != me);
        if on {
            typing.push(me);
        }
        Ok(())
    }
}
