use std::sync::Arc;

use matrix_sdk_crypto::{OlmMachine, OlmMachineBuilder};
use ruma::{DeviceId, UserId};

use crate::shelf::Shelf;
use crate::store::{SealedStore, StoreError};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("this is not the recovery key")]
    WrongKey,
    #[error("this device has no key for the message")]
    NoKey,
    #[error("the others have no key yet, ask what is to be prepared")]
    NotReady,
    #[error("somebody never opened an encrypted chat")]
    Absent,
    #[error("somebody has another identity, ask first")]
    OtherIdentity,
    #[error("{0}")]
    Library(String),
}

impl EngineError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Store(StoreError::Shelf(error)) => error.code(),
            Self::Store(StoreError::Overtaken) => "overtaken",
            Self::Store(StoreError::Stopped) => "stopped",
            Self::Store(StoreError::Torn | StoreError::Record(_)) => "torn",
            Self::Store(StoreError::Format(_)) => "newer",
            Self::WrongKey => "wrongKey",
            Self::NotReady => "notReady",
            Self::NoKey => "noKey",
            Self::Absent => "absent",
            Self::OtherIdentity => "otherIdentity",
            Self::Store(StoreError::Library(_)) | Self::Library(_) => "library",
        }
    }

    pub fn of(error: impl std::fmt::Display) -> Self {
        Self::Library(error.to_string())
    }
}

pub struct Engine {
    store: Arc<SealedStore>,
    machine: OlmMachine,
    step: tokio::sync::Mutex<()>,
}

impl Engine {
    pub async fn open(
        shelf: Arc<dyn Shelf>,
        person: &UserId,
        device: &DeviceId,
    ) -> Result<Self, EngineError> {
        let store = Arc::new(SealedStore::open(shelf).await?);
        store.begin().await?;
        let made = OlmMachineBuilder::new(person, device).with_crypto_store(store.clone());
        let machine = made.build().await.map_err(EngineError::of)?;
        store.commit().await?;
        Ok(Self {
            store,
            machine,
            step: tokio::sync::Mutex::new(()),
        })
    }

    pub(crate) fn machine(&self) -> &OlmMachine {
        &self.machine
    }

    pub async fn step<T>(
        &self,
        work: impl AsyncFnOnce(&OlmMachine) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let _step = self.step.lock().await;
        self.store.begin().await?;
        let done = work(&self.machine).await;
        self.store.commit().await?;
        done
    }
}
