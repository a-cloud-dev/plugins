use std::cell::{Cell, RefCell};
use std::future::{Future, pending, poll_fn};
use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;
use std::time::Duration;

use acloud::prelude::*;

use super::tests::{talk, uid};
use super::{Broken, Known, Reader};
use crate::wire::script::finish;
use crate::wire::{More, Way};

struct Dripping(Rc<RefCell<Vec<u8>>>);

impl Way for Dripping {
    async fn more(&mut self, _: Duration) -> Result<More> {
        std::thread::sleep(Duration::from_millis(1));
        let mut left = self.0.borrow_mut();
        match left.is_empty() {
            true => Ok(More::Late),
            false => Ok(More::Data(vec![left.remove(0)])),
        }
    }

    async fn send(&mut self, _: &[u8]) -> Result<()> {
        Ok(())
    }
}

#[test]
fn a_server_that_drips_is_given_up() {
    let answers = "* 1 EXISTS\r\n".repeat(4).into_bytes();
    let left = Rc::new(RefCell::new(answers));
    let mut reader = Reader::enter(Dripping(left.clone()));
    reader.within = Duration::from_millis(4);
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Late));
    assert!(left.borrow().len() > 3, "it waited for the end");
}

#[test]
fn a_mail_gets_time_for_its_size_also_when_the_round_is_over() {
    let body = "* 1 FETCH (UID 5 BODY[]<0> {4}\r\nBoat)\r\nm1 OK done\r\n";
    let (script, mut reader) = talk(&[body]);
    reader.over = Some(Timestamp::from_unix_seconds(1));
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Over));
    assert_eq!(script.said(), "", "nothing new is begun");
    let known = Known {
        uid: uid(5),
        size: 36 * 1024 * 1024,
        flags: Vec::new(),
        at: Timestamp::from_unix_seconds(1),
    };
    let read = finish(reader.whole_mail(&known, async |_| Ok(())));
    assert_eq!(read, Ok(4));
    assert_eq!(finish(reader.uids()), Err(Broken::Over));
}

thread_local! {
    static PASSED: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

struct StopsReading {
    answers: Vec<&'static str>,
    room: usize,
}

impl Way for StopsReading {
    async fn more(&mut self, _: Duration) -> Result<More> {
        let next = self.answers.pop();
        Ok(next.map_or(More::Late, |answer| More::Data(answer.into())))
    }

    async fn send(&mut self, data: &[u8]) -> Result<()> {
        if data.len() > self.room {
            pending::<()>().await;
        }
        self.room -= data.len();
        Ok(())
    }

    async fn in_time<T>(most: Duration, work: impl Future<Output = T>) -> Option<T> {
        let mut work = pin!(work);
        poll_fn(|context| match work.as_mut().poll(context) {
            Poll::Ready(done) => Poll::Ready(Some(done)),
            Poll::Pending => {
                PASSED.set(PASSED.get() + most);
                Poll::Ready(None)
            }
        })
        .await
    }
}

fn time_until_left(room: usize) -> Duration {
    let mut reader = Reader::enter(StopsReading {
        answers: vec!["+ go on\r\n"],
        room,
    });
    let piece = async |_| Ok(vec![b'a'; 1024 * 1024]);
    PASSED.set(Duration::ZERO);
    let done = finish(reader.append("Sent", 30 * 1024 * 1024, piece));
    assert_eq!(done, Err(Broken::Late));
    PASSED.get()
}

#[test]
fn a_server_that_stops_reading_a_large_mail_is_left_after_two_minutes() {
    let mib = 1024 * 1024;
    for room in [0, 15 * mib, 30 * mib] {
        assert_eq!(time_until_left(room), Duration::from_secs(120), "{room}");
    }
}
