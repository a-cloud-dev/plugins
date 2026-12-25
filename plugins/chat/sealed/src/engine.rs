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
    #[error("{0}")]
    Library(String),
}

impl EngineError {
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
