use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use matrix_sdk_crypto::{cryptostore_integration_tests, cryptostore_integration_tests_time};

use crate::shelves::Board;
use chat_sealed::SealedStore;

fn named(name: &str, is_new: bool) -> Arc<Board> {
    static ALL: OnceLock<Mutex<HashMap<String, Arc<Board>>>> = OnceLock::new();
    let mut all = ALL.get_or_init(Mutex::default).lock().unwrap();
    if is_new {
        all.remove(name);
    }
    all.entry(name.to_owned()).or_default().clone()
}

async fn get_store(name: &str, _passphrase: Option<&str>, clear_data: bool) -> SealedStore {
    let shelf = named(name, clear_data);
    SealedStore::open(shelf).await.expect("the store opens")
}

cryptostore_integration_tests!();
cryptostore_integration_tests_time!();
