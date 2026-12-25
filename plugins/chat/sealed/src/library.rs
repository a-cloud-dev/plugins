use std::collections::HashMap;

use async_trait::async_trait;
use matrix_sdk_common::cross_process_lock::CrossProcessLockGeneration;
use matrix_sdk_crypto::olm::{
    Account, Curve25519PublicKey, InboundGroupSession, OlmMessageHash, OutboundGroupSession,
    PrivateCrossSigningIdentity, SenderDataType, Session,
};
use matrix_sdk_crypto::store::CryptoStore;
use matrix_sdk_crypto::store::types::{
    BackupKeys, Changes, DehydratedDeviceKey, PendingChanges, RoomKeyCounts, RoomKeyWithheldEntry,
    RoomPendingKeyBundleDetails, RoomSettings, StoredRoomKeyBundleData, TrackedUser,
};
use matrix_sdk_crypto::{DeviceData, GossipRequest, SecretInfo, UserIdentityData};
use ruma::events::secret::request::SecretName;
use ruma::{DeviceId, OwnedDeviceId, RoomId, TransactionId, UserId};
use zeroize::Zeroizing;

use crate::store::{SealedStore, StoreError, sure};

#[cfg_attr(target_family = "wasm", async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait)]
impl CryptoStore for SealedStore {
    type Error = StoreError;

    async fn load_account(&self) -> Result<Option<Account>, StoreError> {
        Ok(sure(self.memory.load_account().await))
    }

    async fn load_identity(&self) -> Result<Option<PrivateCrossSigningIdentity>, StoreError> {
        Ok(sure(self.memory.load_identity().await))
    }

    async fn save_changes(&self, changes: Changes) -> Result<(), StoreError> {
        self.keep_save_changes(changes).await
    }

    async fn save_pending_changes(&self, changes: PendingChanges) -> Result<(), StoreError> {
        self.keep_save_pending_changes(changes).await
    }

    async fn save_inbound_group_sessions(
        &self,
        sessions: Vec<InboundGroupSession>,
        backed_up_to_version: Option<&str>,
    ) -> Result<(), StoreError> {
        self.keep_save_inbound_group_sessions(sessions, backed_up_to_version)
            .await
    }

    async fn get_sessions(&self, sender_key: &str) -> Result<Option<Vec<Session>>, StoreError> {
        Ok(sure(self.memory.get_sessions(sender_key).await))
    }

    async fn get_inbound_group_session(
        &self,
        room_id: &RoomId,
        session_id: &str,
    ) -> Result<Option<InboundGroupSession>, StoreError> {
        Ok(sure(
            self.memory
                .get_inbound_group_session(room_id, session_id)
                .await,
        ))
    }

    async fn get_withheld_info(
        &self,
        room_id: &RoomId,
        session_id: &str,
    ) -> Result<Option<RoomKeyWithheldEntry>, StoreError> {
        Ok(sure(
            self.memory.get_withheld_info(room_id, session_id).await,
        ))
    }

    async fn get_withheld_sessions_by_room_id(
        &self,
        room_id: &RoomId,
    ) -> Result<Vec<RoomKeyWithheldEntry>, StoreError> {
        Ok(sure(
            self.memory.get_withheld_sessions_by_room_id(room_id).await,
        ))
    }

    async fn get_inbound_group_sessions(&self) -> Result<Vec<InboundGroupSession>, StoreError> {
        Ok(sure(self.memory.get_inbound_group_sessions().await))
    }

    async fn inbound_group_session_counts(
        &self,
        backup_version: Option<&str>,
    ) -> Result<RoomKeyCounts, StoreError> {
        Ok(sure(
            self.memory
                .inbound_group_session_counts(backup_version)
                .await,
        ))
    }

    async fn get_inbound_group_sessions_by_room_id(
        &self,
        room_id: &RoomId,
    ) -> Result<Vec<InboundGroupSession>, StoreError> {
        Ok(sure(
            self.memory
                .get_inbound_group_sessions_by_room_id(room_id)
                .await,
        ))
    }

    async fn get_inbound_group_sessions_for_device_batch(
        &self,
        curve_key: Curve25519PublicKey,
        sender_data_type: SenderDataType,
        after_session_id: Option<String>,
        limit: usize,
    ) -> Result<Vec<InboundGroupSession>, StoreError> {
        Ok(sure(
            self.memory
                .get_inbound_group_sessions_for_device_batch(
                    curve_key,
                    sender_data_type,
                    after_session_id,
                    limit,
                )
                .await,
        ))
    }

    async fn inbound_group_sessions_for_backup(
        &self,
        backup_version: &str,
        limit: usize,
    ) -> Result<Vec<InboundGroupSession>, StoreError> {
        Ok(sure(
            self.memory
                .inbound_group_sessions_for_backup(backup_version, limit)
                .await,
        ))
    }

    async fn mark_inbound_group_sessions_as_backed_up(
        &self,
        backup_version: &str,
        room_and_session_ids: &[(&RoomId, &str)],
    ) -> Result<(), StoreError> {
        self.keep_mark_inbound_group_sessions_as_backed_up(backup_version, room_and_session_ids)
            .await
    }

    async fn reset_backup_state(&self) -> Result<(), StoreError> {
        sure(self.memory.reset_backup_state().await);
        Ok(())
    }

    async fn load_backup_keys(&self) -> Result<BackupKeys, StoreError> {
        Ok(sure(self.memory.load_backup_keys().await))
    }

    async fn load_dehydrated_device_pickle_key(
        &self,
    ) -> Result<Option<DehydratedDeviceKey>, StoreError> {
        Ok(sure(self.memory.load_dehydrated_device_pickle_key().await))
    }

    async fn delete_dehydrated_device_pickle_key(&self) -> Result<(), StoreError> {
        self.keep_delete_dehydrated_device_pickle_key().await
    }

    async fn get_outbound_group_session(
        &self,
        room_id: &RoomId,
    ) -> Result<Option<OutboundGroupSession>, StoreError> {
        Ok(sure(self.memory.get_outbound_group_session(room_id).await))
    }

    async fn load_tracked_users(&self) -> Result<Vec<TrackedUser>, StoreError> {
        Ok(sure(self.memory.load_tracked_users().await))
    }

    async fn save_tracked_users(&self, users: &[(&UserId, bool)]) -> Result<(), StoreError> {
        self.keep_save_tracked_users(users).await
    }

    async fn get_device(
        &self,
        user_id: &UserId,
        device_id: &DeviceId,
    ) -> Result<Option<DeviceData>, StoreError> {
        Ok(sure(self.memory.get_device(user_id, device_id).await))
    }

    async fn get_user_devices(
        &self,
        user_id: &UserId,
    ) -> Result<HashMap<OwnedDeviceId, DeviceData>, StoreError> {
        Ok(sure(self.memory.get_user_devices(user_id).await))
    }

    async fn get_own_device(&self) -> Result<DeviceData, StoreError> {
        Ok(sure(self.memory.get_own_device().await))
    }

    async fn get_user_identity(
        &self,
        user_id: &UserId,
    ) -> Result<Option<UserIdentityData>, StoreError> {
        Ok(sure(self.memory.get_user_identity(user_id).await))
    }

    async fn is_message_known(&self, message_hash: &OlmMessageHash) -> Result<bool, StoreError> {
        Ok(sure(self.memory.is_message_known(message_hash).await))
    }

    async fn get_outgoing_secret_requests(
        &self,
        request_id: &TransactionId,
    ) -> Result<Option<GossipRequest>, StoreError> {
        Ok(sure(
            self.memory.get_outgoing_secret_requests(request_id).await,
        ))
    }

    async fn get_secret_request_by_info(
        &self,
        secret_info: &SecretInfo,
    ) -> Result<Option<GossipRequest>, StoreError> {
        Ok(sure(
            self.memory.get_secret_request_by_info(secret_info).await,
        ))
    }

    async fn get_unsent_secret_requests(&self) -> Result<Vec<GossipRequest>, StoreError> {
        Ok(sure(self.memory.get_unsent_secret_requests().await))
    }

    async fn delete_outgoing_secret_requests(
        &self,
        request_id: &TransactionId,
    ) -> Result<(), StoreError> {
        self.keep_delete_outgoing_secret_requests(request_id).await
    }

    async fn get_secrets_from_inbox(
        &self,
        secret_name: &SecretName,
    ) -> Result<Vec<Zeroizing<String>>, StoreError> {
        Ok(sure(self.memory.get_secrets_from_inbox(secret_name).await))
    }

    async fn delete_secrets_from_inbox(&self, secret_name: &SecretName) -> Result<(), StoreError> {
        self.keep_delete_secrets_from_inbox(secret_name).await
    }

    async fn get_room_settings(
        &self,
        room_id: &RoomId,
    ) -> Result<Option<RoomSettings>, StoreError> {
        Ok(sure(self.memory.get_room_settings(room_id).await))
    }

    async fn get_received_room_key_bundle_data(
        &self,
        room_id: &RoomId,
        user_id: &UserId,
    ) -> Result<Option<StoredRoomKeyBundleData>, StoreError> {
        Ok(sure(
            self.memory
                .get_received_room_key_bundle_data(room_id, user_id)
                .await,
        ))
    }

    async fn get_pending_key_bundle_details_for_room(
        &self,
        room_id: &RoomId,
    ) -> Result<Option<RoomPendingKeyBundleDetails>, StoreError> {
        Ok(sure(
            self.memory
                .get_pending_key_bundle_details_for_room(room_id)
                .await,
        ))
    }

    async fn get_all_rooms_pending_key_bundles(
        &self,
    ) -> Result<Vec<RoomPendingKeyBundleDetails>, StoreError> {
        Ok(sure(self.memory.get_all_rooms_pending_key_bundles().await))
    }

    async fn has_downloaded_all_room_keys(&self, room_id: &RoomId) -> Result<bool, StoreError> {
        Ok(sure(
            self.memory.has_downloaded_all_room_keys(room_id).await,
        ))
    }

    async fn get_custom_value(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(sure(self.memory.get_custom_value(key).await))
    }

    async fn set_custom_value(&self, key: &str, value: Vec<u8>) -> Result<(), StoreError> {
        self.keep_set_custom_value(key, value).await
    }

    async fn remove_custom_value(&self, key: &str) -> Result<(), StoreError> {
        self.keep_remove_custom_value(key).await
    }

    async fn try_take_leased_lock(
        &self,
        lease_duration_ms: u32,
        key: &str,
        holder: &str,
    ) -> Result<Option<CrossProcessLockGeneration>, StoreError> {
        Ok(sure(
            self.memory
                .try_take_leased_lock(lease_duration_ms, key, holder)
                .await,
        ))
    }

    async fn next_batch_token(&self) -> Result<Option<String>, StoreError> {
        Ok(sure(self.memory.next_batch_token().await))
    }

    async fn delete_next_batch_token(&self) -> Result<(), StoreError> {
        self.keep_delete_next_batch_token().await
    }

    async fn close(&self) -> Result<(), StoreError> {
        sure(self.memory.close().await);
        Ok(())
    }

    async fn reopen(&self) -> Result<(), StoreError> {
        sure(self.memory.reopen().await);
        Ok(())
    }

    async fn get_size(&self) -> Result<Option<usize>, StoreError> {
        Ok(sure(self.memory.get_size().await))
    }
}
