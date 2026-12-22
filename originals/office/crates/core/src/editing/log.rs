use serde_json::Value;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::{Editing, docs, hub, params_depth};
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct NewOp {
    pub client_op_id: String,
    pub base_seq: i64,
    pub command: String,
    pub params: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Op {
    pub seq: i64,
    pub user_id: i64,
    pub connection: String,
    pub client_op_id: String,
    pub base_seq: i64,
    pub command: String,
    pub params: Value,
}

impl Op {
    fn from_row(row: &PgRow) -> Result<Self> {
        Ok(Self {
            seq: row.try_get("seq")?,
            user_id: row.try_get("user_id")?,
            connection: row.try_get("connection")?,
            client_op_id: row.try_get("client_op_id")?,
            base_seq: row.try_get("base_seq")?,
            command: row.try_get("command")?,
            params: row.try_get("params")?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Submitted {
    pub epoch: i64,
    pub head: i64,
    pub acks: Vec<(String, i64)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Submit {
    Accepted(Submitted),
    Reset { epoch: i64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Since {
    Ops(Vec<Op>),
    Stale,
}

fn valid_command(command: &str) -> bool {
    !command.is_empty()
        && command.len() <= super::limits::MAX_COMMAND_BYTES
        && command
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

struct Stored<'a> {
    file_id: i64,
    epoch: i64,
    user_id: i64,
    connection: &'a str,
    now: i64,
}

type Inserted = (i64, Vec<(String, i64)>, i64);

async fn insert_ops(
    tx: &mut sqlx::PgConnection,
    at: &Stored<'_>,
    mut head: i64,
    ops: &[NewOp],
    sizes: &[i32],
) -> Result<Inserted> {
    let mut acks = Vec::with_capacity(ops.len());
    let mut stored = 0;
    for (op, size) in ops.iter().zip(sizes) {
        if let Some(existing) = sqlx::query_scalar::<_, i64>(
            "SELECT seq FROM editing_ops WHERE file_id = $1 AND epoch = $2 AND user_id = $3 AND client_op_id = $4",
        )
        .bind(at.file_id)
        .bind(at.epoch)
        .bind(at.user_id)
        .bind(&op.client_op_id)
        .fetch_optional(&mut *tx)
        .await?
        {
            acks.push((op.client_op_id.clone(), existing));
            continue;
        }
        if op.base_seq > head {
            return Err(Error::invalid("baseSeq", "ahead_of_head"));
        }
        head += 1;
        sqlx::query(
            "INSERT INTO editing_ops
             (file_id, epoch, seq, user_id, connection, client_op_id, base_seq, command, params, bytes, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(at.file_id)
        .bind(at.epoch)
        .bind(head)
        .bind(at.user_id)
        .bind(at.connection)
        .bind(&op.client_op_id)
        .bind(op.base_seq)
        .bind(&op.command)
        .bind(&op.params)
        .bind(size)
        .bind(at.now)
        .execute(&mut *tx)
        .await?;
        stored += i64::from(*size);
        acks.push((op.client_op_id.clone(), head));
    }
    Ok((head, acks, stored))
}

impl Editing {
    fn check(&self, ops: &[NewOp]) -> Result<Vec<i32>> {
        if ops.is_empty() {
            return Err(Error::invalid("ops", "empty"));
        }
        if ops.len() > self.limits.max_batch {
            return Err(Error::invalid("ops", "batch_too_large"));
        }
        let mut sizes = Vec::with_capacity(ops.len());
        for op in ops {
            if !valid_command(&op.command) {
                return Err(Error::invalid("command", "invalid"));
            }
            if op.client_op_id.is_empty() || op.client_op_id.len() > 64 || op.base_seq < 0 {
                return Err(Error::invalid("clientOpId", "invalid"));
            }
            let size = serde_json::to_vec(&op.params)
                .map_err(|_| Error::invalid("params", "invalid"))?
                .len();
            if size > self.limits.max_params_bytes {
                return Err(Error::invalid("params", "too_large"));
            }
            if params_depth(&op.params) > self.limits.max_depth {
                return Err(Error::invalid("params", "too_deep"));
            }
            sizes.push(i32::try_from(size).unwrap_or(i32::MAX));
        }
        Ok(sizes)
    }

    pub async fn submit(
        &self,
        user_id: i64,
        file_id: i64,
        connection: &str,
        epoch: i64,
        ops: Vec<NewOp>,
    ) -> Result<Submit> {
        let access = self.require_edit(user_id, file_id).await?;
        if connection.is_empty() || connection.len() > 64 {
            return Err(Error::invalid("connection", "invalid"));
        }
        let sizes = self.check(&ops)?;
        self.charge_ops(user_id, file_id, ops.len())?;
        self.sync(file_id, &access.entry.node.etag).await?;
        let now = unix_now();
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(&format!(
            "SELECT {} FROM editing_docs WHERE file_id = $1 FOR UPDATE",
            docs::COLUMNS
        ))
        .bind(file_id)
        .fetch_one(&mut *tx)
        .await?;
        let state = docs::DocState::from_row(&row)?;
        if state.epoch != epoch {
            return Ok(Submit::Reset { epoch: state.epoch });
        }
        super::locks::guard(&mut tx, file_id, connection, now, self.limits.lock_seconds).await?;
        let added: i64 = sizes.iter().map(|size| i64::from(*size)).sum();
        if state.head - state.base_seq + ops.len() as i64 > self.limits.max_log_ops
            || state.log_bytes + added > self.limits.max_log_bytes
        {
            return Err(Error::invalid("ops", "log_full"));
        }
        let stored = Stored {
            file_id,
            epoch,
            user_id,
            connection,
            now,
        };
        let (head, acks, bytes) = insert_ops(&mut tx, &stored, state.head, &ops, &sizes).await?;
        if head > state.head {
            sqlx::query(
                "UPDATE editing_docs SET head = $2, last_op_at = $3, last_op_connection = $4,
                     log_bytes = log_bytes + $5, updated_at = $3
                 WHERE file_id = $1",
            )
            .bind(file_id)
            .bind(head)
            .bind(now)
            .bind(connection)
            .bind(bytes)
            .execute(&mut *tx)
            .await?;
            hub::notify(&mut tx, &format!("o:{file_id}:{epoch}:{head}")).await?;
        }
        tx.commit().await?;
        Ok(Submit::Accepted(Submitted { epoch, head, acks }))
    }

    pub async fn since(&self, file_id: i64, epoch: i64, since: i64, limit: i64) -> Result<Since> {
        let head = self.state(file_id).await?.map_or(0, |state| state.head);
        if since > head {
            return Ok(Since::Stale);
        }
        let rows = sqlx::query(
            "SELECT seq, user_id, connection, client_op_id, base_seq, command, params
             FROM editing_ops WHERE file_id = $1 AND epoch = $2 AND seq > $3
             ORDER BY seq LIMIT $4",
        )
        .bind(file_id)
        .bind(epoch)
        .bind(since)
        .bind(limit)
        .fetch_all(&self.db)
        .await?;
        let ops = rows.iter().map(Op::from_row).collect::<Result<Vec<_>>>()?;
        let gap = match ops.first() {
            Some(first) => first.seq != since + 1,
            None => since < head,
        };
        if gap {
            return Ok(Since::Stale);
        }
        Ok(Since::Ops(ops))
    }
}
