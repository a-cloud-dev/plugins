use ruma::{OwnedUserId, UserId};

use crate::desk::{Desk, people};
use crate::engine::EngineError;
use crate::letters::Letter;
use crate::pairing::{self, Pairing};
use crate::standing::{self, Standing};

impl Desk {
    pub async fn standing(&self, ids: &[String]) -> Result<Vec<Standing>, EngineError> {
        let ids: Vec<OwnedUserId> = people(ids)?;
        standing::standing(self.engine().machine(), &ids).await
    }

    pub async fn accepts(&self, id: &str) -> Result<(), EngineError> {
        let id = UserId::parse(id).map_err(EngineError::of)?;
        self.engine()
            .step(async |machine| standing::accepts(machine, &id).await)
            .await
    }

    pub fn pairings(&self) -> Vec<Pairing> {
        self.watched.look(self.engine().machine())
    }

    pub async fn asks_device(&self) -> Result<Vec<Letter>, EngineError> {
        self.engine()
            .step(async |machine| pairing::asks(machine).await)
            .await
    }

    pub async fn agrees(&self, id: &str) -> Result<Vec<Letter>, EngineError> {
        self.engine()
            .step(async |machine| pairing::agrees(machine, id))
            .await
    }

    pub async fn ends(&self, id: &str) -> Result<Vec<Letter>, EngineError> {
        self.engine()
            .step(async |machine| pairing::ends(machine, id))
            .await
    }

    pub async fn goes_on(&self) -> Result<Vec<Letter>, EngineError> {
        self.engine()
            .step(async |machine| pairing::goes_on(machine).await)
            .await
    }

    pub async fn matches(&self, id: &str) -> Result<Vec<Letter>, EngineError> {
        self.engine()
            .step(async |machine| pairing::matches(machine, id).await)
            .await
    }

    pub async fn misses_secrets(&self) -> Result<bool, EngineError> {
        self.engine()
            .step(async |machine| pairing::misses_secrets(machine).await)
            .await
    }

    pub async fn was_given_backup(&self) -> Result<bool, EngineError> {
        let given = pairing::given_backup(self.engine().machine()).await?;
        let is_given = given.is_some();
        if let Some(opens) = given {
            self.opened_with(opens).await;
        }
        Ok(is_given)
    }
}
