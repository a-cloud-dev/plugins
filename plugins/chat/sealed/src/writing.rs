use matrix_sdk_crypto::olm::InboundGroupSession;
use matrix_sdk_crypto::store::CryptoStore;
use matrix_sdk_crypto::store::types::{Changes, PendingChanges, TrackedUser};
use ruma::events::secret::request::SecretName;
use ruma::{RoomId, TransactionId, UserId};

use crate::gather;
use crate::record::{FORMAT, Record, name};
use crate::shelf::Change;
use crate::store::{SealedStore, StoreError, sure};

impl SealedStore {
    pub(crate) async fn keep_save_changes(&self, changes: Changes) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let mut changes = changes;
        let change = gather::all(&changes, &self.memory, &self.backed_up()).await?;
        if changes.private_identity.is_none() {
            changes.private_identity = sure(self.memory.load_identity().await);
        }
        self.keep(change).await?;
        sure(self.memory.save_changes(changes).await);
        self.done()
    }

    pub(crate) async fn keep_save_pending_changes(
        &self,
        changes: PendingChanges,
    ) -> Result<(), StoreError> {
        let Some(account) = &changes.account else {
            return Ok(());
        };
        let _turn = self.turn().await?;
        let mut change = Change::default();
        change.keep(name("format", &[]), &Record::Format(FORMAT))?;
        change.keep(
            name("account", &[]),
            &Record::Account(Box::new(account.pickle())),
        )?;
        self.keep(change).await?;
        self.belongs_to(account.static_data().clone());
        sure(self.memory.save_pending_changes(changes).await);
        self.done()
    }

    pub(crate) async fn keep_save_inbound_group_sessions(
        &self,
        sessions: Vec<InboundGroupSession>,
        backed_up_to_version: Option<&str>,
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let mut change = Change::default();
        let mut backed_up = self.backed_up();
        for session in &sessions {
            let version = backed_up_to_version.map(str::to_owned);
            let version = version.or_else(|| backed_up.of(session));
            backed_up.set(session.room_id(), session.session_id(), version.clone());
            gather::inbound(&mut change, session, version).await?;
        }
        self.keep(change).await?;
        let kept = self
            .memory
            .save_inbound_group_sessions(sessions, backed_up_to_version);
        sure(kept.await);
        self.remember(backed_up);
        self.done()
    }

    pub(crate) async fn keep_mark_inbound_group_sessions_as_backed_up(
        &self,
        backup_version: &str,
        room_and_session_ids: &[(&RoomId, &str)],
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let marked = self
            .memory
            .mark_inbound_group_sessions_as_backed_up(backup_version, room_and_session_ids);
        sure(marked.await);
        let mut change = Change::default();
        let mut backed_up = self.backed_up();
        for (room, session) in room_and_session_ids {
            let Some(found) = sure(self.memory.get_inbound_group_session(room, session).await)
            else {
                continue;
            };
            let version = Some(backup_version.to_owned());
            backed_up.set(room, session, version.clone());
            gather::inbound(&mut change, &found, version).await?;
        }
        self.keep(change).await?;
        self.remember(backed_up);
        self.done()
    }

    pub(crate) async fn keep_delete_dehydrated_device_pickle_key(&self) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        self.drop_one(name("dehydration", &[])).await?;
        sure(self.memory.delete_dehydrated_device_pickle_key().await);
        self.done()
    }

    pub(crate) async fn keep_save_tracked_users(
        &self,
        users: &[(&UserId, bool)],
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let mut change = Change::default();
        for (person, dirty) in users {
            let tracked = TrackedUser {
                user_id: (*person).to_owned(),
                dirty: *dirty,
            };
            change.keep(
                name("tracked", &[person.as_str()]),
                &Record::Tracked(tracked),
            )?;
        }
        self.keep(change).await?;
        sure(self.memory.save_tracked_users(users).await);
        self.done()
    }

    pub(crate) async fn keep_delete_outgoing_secret_requests(
        &self,
        request_id: &TransactionId,
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        self.drop_one(name("request", &[request_id.as_str()]))
            .await?;
        sure(
            self.memory
                .delete_outgoing_secret_requests(request_id)
                .await,
        );
        self.done()
    }

    pub(crate) async fn keep_delete_secrets_from_inbox(
        &self,
        secret_name: &SecretName,
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        self.drop_one(name("secret", &[secret_name.as_str()]))
            .await?;
        sure(self.memory.delete_secrets_from_inbox(secret_name).await);
        self.done()
    }

    pub(crate) async fn keep_set_custom_value(
        &self,
        key: &str,
        value: Vec<u8>,
    ) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        let mut change = Change::default();
        let record = Record::Custom {
            key: key.to_owned(),
            value: value.clone(),
        };
        change.keep(name("custom", &[key]), &record)?;
        self.keep(change).await?;
        sure(self.memory.set_custom_value(key, value).await);
        self.done()
    }

    pub(crate) async fn keep_remove_custom_value(&self, key: &str) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        self.drop_one(name("custom", &[key])).await?;
        sure(self.memory.remove_custom_value(key).await);
        self.done()
    }

    pub(crate) async fn keep_delete_next_batch_token(&self) -> Result<(), StoreError> {
        let _turn = self.turn().await?;
        self.drop_one(name("token", &[])).await?;
        sure(self.memory.delete_next_batch_token().await);
        self.done()
    }
}
