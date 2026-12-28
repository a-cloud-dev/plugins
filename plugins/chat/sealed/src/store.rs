use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use matrix_sdk_crypto::olm::{InboundGroupSession, StaticAccountData};
use matrix_sdk_crypto::store::{CryptoStore, CryptoStoreError, MemoryStore};
use ruma::RoomId;

use crate::record::{Record, age_name};
use crate::restore::{self, Restored};
use crate::shelf::{Change, Shelf, ShelfError};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Shelf(#[from] ShelfError),
    #[error(transparent)]
    Record(#[from] serde_json::Error),
    #[error(transparent)]
    Library(#[from] CryptoStoreError),
    #[error("keys are missing on this device")]
    Torn,
    #[error("the keys were written by a newer version ({0})")]
    Format(u32),
    #[error("another tab went on with the keys, open the store again")]
    Overtaken,
    #[error("an earlier change was not kept, open the store again")]
    Stopped,
}

impl From<StoreError> for CryptoStoreError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Library(error) => error,
            other => Self::backend(other),
        }
    }
}

pub fn sure<T>(result: Result<T, Infallible>) -> T {
    match result {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn held<T>(one: &Mutex<T>) -> MutexGuard<'_, T> {
    one.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Debug, Default)]
pub struct BackedUp(BTreeMap<(String, String), String>);

impl BackedUp {
    pub fn of(&self, session: &InboundGroupSession) -> Option<String> {
        let place = (
            session.room_id().to_string(),
            session.session_id().to_owned(),
        );
        self.0.get(&place).cloned()
    }

    pub fn set(&mut self, room: &RoomId, session: &str, version: Option<String>) {
        if let Some(version) = version {
            self.0
                .insert((room.to_string(), session.to_owned()), version);
        }
    }
}

#[derive(Debug)]
pub struct SealedStore {
    shelf: Arc<dyn Shelf>,
    pub(crate) memory: MemoryStore,
    owner: Mutex<Option<StaticAccountData>>,
    backed_up: Mutex<BackedUp>,
    turn: tokio::sync::Mutex<()>,
    is_open: AtomicBool,
    gathered: Mutex<Option<Change>>,
    age: AtomicU64,
}

impl SealedStore {
    pub async fn open(shelf: Arc<dyn Shelf>) -> Result<Self, StoreError> {
        let Restored {
            memory,
            backed_up,
            age,
        } = restore::read(shelf.as_ref()).await?;
        let account = sure(memory.load_account().await);
        Ok(Self {
            shelf,
            owner: Mutex::new(account.map(|account| account.static_data().clone())),
            memory,
            backed_up: Mutex::new(backed_up),
            turn: tokio::sync::Mutex::new(()),
            is_open: AtomicBool::new(true),
            gathered: Mutex::new(None),
            age: AtomicU64::new(age),
        })
    }

    #[must_use]
    pub fn get_static_account(&self) -> Option<StaticAccountData> {
        held(&self.owner).clone()
    }

    pub(crate) fn belongs_to(&self, account: StaticAccountData) {
        *held(&self.owner) = Some(account);
    }

    pub(crate) async fn turn(&self) -> Result<tokio::sync::MutexGuard<'_, ()>, StoreError> {
        let turn = self.turn.lock().await;
        if self.is_open.swap(false, Ordering::SeqCst) {
            Ok(turn)
        } else {
            Err(StoreError::Stopped)
        }
    }

    pub(crate) async fn keep(&self, change: Change) -> Result<(), StoreError> {
        if change.is_empty() {
            return Ok(());
        }
        if let Some(gathered) = held(&self.gathered).as_mut() {
            gathered.then(change);
            return Ok(());
        }
        Ok(self.shelf.change(change).await?)
    }

    pub(crate) async fn begin(&self) -> Result<(), StoreError> {
        let found = self.shelf.read(&[age_name()]).await?;
        let found = match found.into_iter().next().flatten() {
            Some(bytes) => serde_json::from_slice(&bytes)?,
            None => Record::Age(0),
        };
        if !matches!(found, Record::Age(age) if age == self.age.load(Ordering::SeqCst)) {
            return Err(StoreError::Overtaken);
        }
        *held(&self.gathered) = Some(Change::default());
        Ok(())
    }

    pub(crate) async fn commit(&self) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let mut gathered = held(&self.gathered).take().unwrap_or_default();
        if !gathered.is_empty() {
            let age = self.age.load(Ordering::SeqCst) + 1;
            gathered.keep(age_name(), &Record::Age(age))?;
            self.keep(gathered).await?;
            self.age.store(age, Ordering::SeqCst);
        }
        self.done()
    }

    pub(crate) async fn drop_one(&self, name: String) -> Result<(), StoreError> {
        let change = Change {
            drop: vec![name],
            ..Change::default()
        };
        self.keep(change).await
    }

    pub(crate) fn done(&self) -> Result<(), StoreError> {
        self.is_open.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub(crate) fn backed_up(&self) -> BackedUp {
        held(&self.backed_up).clone()
    }

    pub(crate) fn remember(&self, now: BackedUp) {
        *held(&self.backed_up) = now;
    }
}
