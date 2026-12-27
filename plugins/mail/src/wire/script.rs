use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use acloud::prelude::*;

use super::{More, Way, Wire};

#[derive(Default)]
struct Held {
    input: VecDeque<Vec<u8>>,
    output: Vec<u8>,
    is_secure: bool,
    is_jammed: bool,
}

#[derive(Clone)]
pub struct Script(Rc<RefCell<Held>>);

impl Script {
    pub fn new(input: &[&[u8]], is_secure: bool) -> Self {
        Self(Rc::new(RefCell::new(Held {
            input: input.iter().map(|one| one.to_vec()).collect(),
            output: Vec::new(),
            is_secure,
            is_jammed: false,
        })))
    }

    pub fn jam(&self) {
        self.0.borrow_mut().is_jammed = true;
    }

    pub fn lock(&self) -> Result<()> {
        let mut held = self.0.borrow_mut();
        held.output.extend_from_slice(b"[locked]");
        held.is_secure = true;
        match held.is_jammed {
            true => Err(Error::denied()),
            false => Ok(()),
        }
    }

    pub fn said(&self) -> String {
        String::from_utf8_lossy(&self.0.borrow().output).into_owned()
    }
}

impl Way for Script {
    async fn more(&mut self, _: Duration) -> Result<More> {
        let next = self.0.borrow_mut().input.pop_front();
        Ok(next.map_or(More::Gone, More::Data))
    }

    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.0.borrow_mut().output.extend_from_slice(data);
        Ok(())
    }
}

impl Wire for Script {
    type Person = String;

    async fn sign_in(&mut self, name: &str, password: &str) -> Result<String> {
        match password {
            "app-word" => Ok(name.to_owned()),
            _ => Err(Error::denied()),
        }
    }

    fn known(&mut self) {}

    fn peer(&self) -> &str {
        "192.0.2.7"
    }

    fn is_secure(&self) -> bool {
        self.0.borrow().is_secure
    }

    fn listen(&mut self, _: &String) -> Result<()> {
        Ok(())
    }

    async fn news(&mut self, wait: Duration) -> Result<More> {
        self.more(wait).await
    }

    async fn secure(&mut self, last: &[u8]) -> Result<()> {
        let mut held = self.0.borrow_mut();
        held.output.extend_from_slice(last);
        held.is_secure = true;
        Ok(())
    }
}

pub fn finish<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..1_000 {
        if let Poll::Ready(found) = work.as_mut().poll(&mut context) {
            return found;
        }
    }
    panic!("the work never ends");
}
