use std::collections::BTreeMap;

use acloud::serde_json::Value;
use chat::matrix::house::{
    Counts, Deposit, Keys, OneTime, Place, Posted, Ring, Signature, Vault, Vaults, Waiting,
};
use chat::matrix::wire::{Answered, Refusal};

use crate::desk::Desk;

fn none<T>() -> Answered<T> {
    Err(Refusal::unrecognized())
}

impl Keys for Desk<'_> {
    fn rings(&self, _people: &[String]) -> Answered<Vec<Ring>> {
        Ok(Vec::new())
    }

    fn near(&self) -> Answered<BTreeMap<String, i64>> {
        Ok(BTreeMap::new())
    }

    fn set_device(&self, _keys: &Value) -> Answered<()> {
        none()
    }

    fn set_crossing(&self, _kind: &str, _key: &Value) -> Answered<()> {
        none()
    }

    fn confirm(&self, password: &str) -> Answered<bool> {
        Ok(password == crate::city::PASSWORD)
    }

    fn sign(&self, _signatures: &[Signature]) -> Answered<()> {
        none()
    }

    fn bring_keys(&self, _keys: &[OneTime], _spare: bool) -> Answered<()> {
        none()
    }

    fn key_counts(&self) -> Answered<Counts> {
        Ok(Counts::default())
    }

    fn claim(&self, _: &str, _: &str, _: &str) -> Answered<Option<OneTime>> {
        Ok(None)
    }

    fn post(&self, _kind: &str, _posted: &[Posted]) -> Answered<()> {
        none()
    }

    fn waiting(&self) -> Answered<Vec<Waiting>> {
        Ok(Vec::new())
    }

    fn taken(&self, _number: i64) -> Answered<()> {
        Ok(())
    }
}

impl Vaults for Desk<'_> {
    fn vault(&self, _version: Option<i64>) -> Answered<Option<Vault>> {
        Ok(None)
    }

    fn open_vault(&self, _algorithm: &str, _auth: &Value) -> Answered<i64> {
        none()
    }

    fn change_vault(&self, _version: i64, _auth: &Value) -> Answered<()> {
        none()
    }

    fn drop_vault(&self, _version: i64) -> Answered<()> {
        none()
    }

    fn deposit(&self, _version: i64, _found: &[Deposit]) -> Answered<()> {
        none()
    }

    fn deposits(&self, _version: i64, _place: Place<'_>) -> Answered<Vec<Deposit>> {
        Ok(Vec::new())
    }

    fn withdraw(&self, _version: i64, _place: Place<'_>) -> Answered<()> {
        none()
    }
}
