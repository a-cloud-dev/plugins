use acloud::db;
use acloud::prelude::*;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::tables::{NewSigner, NewTrusted, Signer, Trusted};

const LONGEST: usize = 128;

fn is_same(one: &str, other: &str) -> bool {
    one.as_bytes().ct_eq(other.as_bytes()).into()
}

fn mine() -> Result<Option<Signer>> {
    Signer::query().filter(Signer::PERSON.eq(me()?.id)).first()
}

impl Signer {
    pub fn known() -> Result<Option<Self>> {
        mine()
    }

    pub fn load() -> Result<Self> {
        if let Some(known) = mine()? {
            return Ok(known);
        }
        let made = db::attempt(|| {
            Self::insert(NewSigner {
                person: me()?.id,
                key: format!("{}{}", Uuid::random(), Uuid::random()),
            })
        });
        match made {
            Err(error) if error.kind() == acloud::ErrorKind::Conflict => {
                mine()?.ok_or_else(Error::not_found)
            }
            other => other,
        }
    }

    pub fn proof(&self, uid: &str, guest: &str) -> Result<String> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.key.as_bytes())
            .map_err(|_| Error::invalid("the key cannot sign"))?;
        mac.update(uid.trim().as_bytes());
        mac.update(&[0]);
        mac.update(guest.as_bytes());
        let bytes = mac.finalize().into_bytes();
        Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    pub fn proves(&self, (uid, guest): (&str, &str), proof: &str) -> bool {
        self.proof(uid, guest)
            .is_ok_and(|expected| is_same(&expected, proof))
    }
}

fn trusted(uid: &str) -> Result<Option<Trusted>> {
    Trusted::query()
        .filter(Trusted::PERSON.eq(me()?.id))
        .filter(Trusted::UID.eq(uid.trim().to_owned()))
        .first()
}

pub fn given(uid: &str) -> Result<Option<String>> {
    Ok(trusted(uid)?.map(|found| found.proof))
}

pub fn keep(uid: &str, proof: Option<&str>, sender: &str) -> Result<()> {
    let Some(proof) = proof.filter(|proof| proof.len() <= LONGEST) else {
        return Ok(());
    };
    let kept = db::attempt(|| {
        Trusted::insert(NewTrusted {
            person: me()?.id,
            uid: uid.trim().to_owned(),
            proof: proof.to_owned(),
            sender: sender.trim().to_lowercase(),
        })
    });
    match kept {
        Err(error) if error.kind() != acloud::ErrorKind::Conflict => Err(error),
        _ => Ok(()),
    }
}

pub fn is_trusted(uid: &str, proof: Option<&str>, sender: &str) -> Result<bool> {
    let (Some(proof), Some(known)) = (proof, trusted(uid)?) else {
        return Ok(false);
    };
    let is_same_sender = known.sender == sender.trim().to_lowercase();
    Ok(!known.sender.is_empty() && is_same_sender && is_same(&known.proof, proof))
}

pub fn forget(person: &str) -> Result<()> {
    for statement in [
        r#"DELETE FROM "signer" WHERE "person" = $1"#,
        r#"DELETE FROM "trusted" WHERE "person" = $1"#,
    ] {
        db::statement(statement).bind(person.to_owned()).execute()?;
    }
    Ok(())
}
