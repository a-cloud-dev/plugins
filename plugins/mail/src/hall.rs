use std::cell::Cell;

const MOST_MAILS: usize = 100;
const MOST_PROGRAMS: usize = 400;

thread_local! {
    static OPEN: [Cell<usize>; 2] = const { [Cell::new(0), Cell::new(0)] };
}

#[derive(Clone, Copy)]
pub enum Hall {
    Mails,
    Programs,
}

pub struct Place(Hall);

impl Place {
    pub fn take(hall: Hall) -> Option<Self> {
        let most = match hall {
            Hall::Mails => MOST_MAILS,
            Hall::Programs => MOST_PROGRAMS,
        };
        OPEN.with(|open| {
            let open = &open[hall as usize];
            (open.get() < most).then(|| {
                open.set(open.get() + 1);
                Self(hall)
            })
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        OPEN.with(|open| {
            let open = &open[self.0 as usize];
            open.set(open.get().saturating_sub(1));
        });
    }
}
