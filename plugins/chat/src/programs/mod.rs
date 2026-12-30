mod giving;
mod halls;
mod keeping;
mod keys;
mod leaving;
mod log;
mod people;
mod tables;
mod vaults;

use acloud::ErrorKind;
use acloud::prelude::*;

use crate::context::{Caller, caller};
use crate::matrix;
use crate::matrix::wire::{Answered, Ask, Refusal, Reply};

pub use keeping::{bring, forget, tidy, untie};
pub use keys::has_identity;
pub use leaving::{drop_device, drop_identity, news};

pub struct Desk {
    caller: Caller,
    device: String,
    server: String,
    address: String,
}

pub fn answer(ask: &Ask, device: &str, (server, address): (&str, &str)) -> Result<Reply> {
    let desk = Desk {
        caller: caller()?,
        device: device.to_owned(),
        server: server.to_owned(),
        address: address.to_owned(),
    };
    let is_active = ask.method != "GET" && !ask.path.ends_with("sync");
    crate::here::beat(&desk.caller.id, is_active)?;
    let mut refusal = None;
    let answered = acloud::db::attempt(|| {
        let reply = matrix::answer(&desk, ask);
        if reply.status < 400 {
            return Ok(reply);
        }
        refusal = Some(reply);
        Err(Error::invalid("problem.state"))
    });
    if let Some(reply) = refusal {
        return Ok(reply);
    }
    let reply = answered?;
    if ask.method != "GET" {
        crate::messenger::even_out(&desk.caller)?;
    }
    Ok(reply)
}

fn refused(error: &Error) -> Refusal {
    match error.kind() {
        ErrorKind::NotFound => Refusal::missing("There is no such thing here"),
        ErrorKind::Denied => Refusal::forbidden("You may not do this here"),
        ErrorKind::Invalid => Refusal::invalid(error.message()),
        ErrorKind::Conflict => Refusal::new(409, "M_UNKNOWN", "This does not fit any more"),
        ErrorKind::Limit => Refusal::new(429, "M_LIMIT_EXCEEDED", "Too many requests"),
        ErrorKind::Unavailable => Refusal::new(503, "M_UNKNOWN", "Not available just now"),
        _ => Refusal::new(500, "M_UNKNOWN", "Something went wrong"),
    }
}

trait Told<T> {
    fn told(self) -> Answered<T>;
}

impl<T> Told<T> for Result<T> {
    fn told(self) -> Answered<T> {
        self.map_err(|error| refused(&error))
    }
}
