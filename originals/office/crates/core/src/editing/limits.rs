use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use super::Editing;
use crate::{Error, Result};

pub const MAX_COMMAND_BYTES: usize = 128;
pub const MAX_PARAMS_BYTES: usize = 256 * 1024;
pub const MAX_BATCH: usize = 100;
pub const MAX_FOCUS_BYTES: usize = 1024;

#[derive(Clone, Debug)]
pub struct Limits {
    pub max_params_bytes: usize,
    pub max_batch: usize,
    pub max_depth: usize,
    pub max_focus_bytes: usize,
    pub ops_per_second: f64,
    pub ops_burst: f64,
    pub presence_per_second: f64,
    pub presence_burst: f64,
    pub max_log_ops: i64,
    pub max_log_bytes: i64,
    pub streams_per_user: usize,
    pub presence_expiry_seconds: i64,
    pub heartbeat_seconds: u64,
    pub tick_seconds: u64,
    pub snapshot_every_ops: i64,
    pub snapshot_idle_seconds: i64,
    pub retention_seconds: i64,
    pub checkpoint_window_seconds: i64,
    pub max_participants: i64,
    pub lock_seconds: i64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_params_bytes: MAX_PARAMS_BYTES,
            max_batch: MAX_BATCH,
            max_depth: 64,
            max_focus_bytes: MAX_FOCUS_BYTES,
            ops_per_second: 60.0,
            ops_burst: 200.0,
            presence_per_second: 10.0,
            presence_burst: 20.0,
            max_log_ops: 50_000,
            max_log_bytes: 64 * 1024 * 1024,
            streams_per_user: 8,
            presence_expiry_seconds: 30,
            heartbeat_seconds: 10,
            tick_seconds: 15,
            snapshot_every_ops: 200,
            snapshot_idle_seconds: 30,
            retention_seconds: 24 * 3600,
            checkpoint_window_seconds: 60,
            max_participants: 64,
            lock_seconds: 10,
        }
    }
}

struct Bucket {
    tokens: f64,
    at: Instant,
}

#[derive(Clone, Default)]
pub(super) struct Buckets {
    ops: Arc<Mutex<HashMap<(i64, i64), Bucket>>>,
    presence: Arc<Mutex<HashMap<(i64, i64), Bucket>>>,
    streams: Arc<Mutex<HashMap<i64, Arc<AtomicUsize>>>>,
}

fn take(
    map: &Mutex<HashMap<(i64, i64), Bucket>>,
    key: (i64, i64),
    cost: f64,
    rate: f64,
    burst: f64,
) -> std::result::Result<(), u64> {
    let mut map = map.lock().unwrap_or_else(PoisonError::into_inner);
    if map.len() > 50_000 {
        map.retain(|_, bucket| bucket.at.elapsed().as_secs() < 60);
    }
    let now = Instant::now();
    let bucket = map.entry(key).or_insert(Bucket {
        tokens: burst,
        at: now,
    });
    bucket.tokens = (bucket.tokens + now.duration_since(bucket.at).as_secs_f64() * rate).min(burst);
    bucket.at = now;
    if bucket.tokens >= cost {
        bucket.tokens -= cost;
        return Ok(());
    }
    let missing = cost - bucket.tokens;
    Err(((missing / rate) * 1000.0).ceil().max(1.0) as u64)
}

pub struct StreamGuard {
    count: Arc<AtomicUsize>,
}

impl Drop for StreamGuard {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Editing {
    pub fn charge_ops(&self, user_id: i64, file_id: i64, count: usize) -> Result<()> {
        take(
            &self.buckets.ops,
            (user_id, file_id),
            count as f64,
            self.limits.ops_per_second,
            self.limits.ops_burst,
        )
        .map_err(|_| Error::Throttled)
    }

    pub fn retry_after_ms(&self, user_id: i64, file_id: i64, count: usize) -> u64 {
        take(
            &self.buckets.ops,
            (user_id, file_id),
            count as f64,
            self.limits.ops_per_second,
            self.limits.ops_burst,
        )
        .err()
        .unwrap_or(0)
    }

    pub fn charge_presence(&self, user_id: i64, file_id: i64) -> Result<()> {
        take(
            &self.buckets.presence,
            (user_id, file_id),
            1.0,
            self.limits.presence_per_second,
            self.limits.presence_burst,
        )
        .map_err(|_| Error::Throttled)
    }

    pub fn open_stream(&self, user_id: i64) -> Result<StreamGuard> {
        let count = Arc::clone(
            self.buckets
                .streams
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(user_id)
                .or_default(),
        );
        if count.fetch_add(1, Ordering::SeqCst) >= self.limits.streams_per_user {
            count.fetch_sub(1, Ordering::SeqCst);
            return Err(Error::Throttled);
        }
        Ok(StreamGuard { count })
    }
}
