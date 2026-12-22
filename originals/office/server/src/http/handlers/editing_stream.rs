use std::collections::HashMap;
use std::time::Duration;

use acloud_api as api;
use acloud_core::editing::{Editing, Role, Signal, Since, StreamGuard, Subscription};
use acloud_core::{Cloud, Error};
use laravel::http::sse::{Event, EventStream, Sender};
use laravel::prelude::*;
use tokio::time::{MissedTickBehavior, interval};

use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::editing::{Core, op_event, participant, permission};

const CATCH_UP_PAGE: i64 = 200;

#[laravel::query]
pub struct Watch {
    since: Option<i64>,
    epoch: Option<i64>,
    revision: Option<String>,
}

enum Flow {
    Continue,
    Close,
}

struct Leave {
    editing: Editing,
    file_id: i64,
    connection: String,
}

impl Drop for Leave {
    fn drop(&mut self) {
        let editing = self.editing.clone();
        let file_id = self.file_id;
        let connection = std::mem::take(&mut self.connection);
        tokio::spawn(async move {
            let _ = editing.leave(file_id, &connection).await;
        });
    }
}

struct Session {
    editing: Editing,
    user_id: i64,
    file_id: i64,
    connection: String,
    epoch: i64,
    last_seq: i64,
    role: Role,
    known: HashMap<String, i64>,
    due_sent: i64,
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(watch): Query<Watch>,
    cloud: Inject<Cloud>,
) -> Result<EventStream> {
    let editing = cloud.editing.clone();
    let user_id = account.user.id;
    let access = editing.access(user_id, id).await?;
    let guard = editing.open_stream(user_id)?;
    let state = editing.sync(id, &access.entry.node.etag).await?;
    let connection = laravel::str::random(16);
    let (epoch, since, reset) = resume(&watch, &state);

    Ok(EventStream::channel(async move |sender| {
        let _guard: StreamGuard = guard;
        if let Some(reason) = reset {
            let event = api::CollabEvent::Reset {
                epoch: state.epoch,
                reason,
            };
            return emit(&sender, &event, None).await;
        }
        let _leave = Leave {
            editing: editing.clone(),
            file_id: id,
            connection: connection.clone(),
        };
        let mut session = Session {
            editing,
            user_id,
            file_id: id,
            connection,
            epoch,
            last_seq: since,
            role: access.role,
            known: HashMap::new(),
            due_sent: 0,
        };
        session.run(&sender, state.head, state.base_seq).await
    })
    .without_end_event())
}

fn resume(
    watch: &Watch,
    state: &acloud_core::editing::DocState,
) -> (i64, i64, Option<api::ResetReason>) {
    match (watch.since, watch.epoch) {
        (Some(since), Some(epoch)) if epoch == state.epoch => (epoch, since, None),
        (Some(_), _) => (state.epoch, 0, Some(api::ResetReason::ExternalWrite)),
        _ if watch.revision.as_deref() == Some(state.base_etag.as_str()) => {
            (state.epoch, state.base_seq, None)
        }
        _ => (state.epoch, 0, Some(api::ResetReason::Stale)),
    }
}

async fn emit(sender: &Sender, event: &api::CollabEvent, seq: Option<i64>) -> laravel::Result<()> {
    let mut message = Event::new("update", Json(event));
    if let Some(seq) = seq {
        message = message.id(seq.to_string());
    }
    sender.send(message).await?;
    Ok(())
}

impl Session {
    async fn run(&mut self, sender: &Sender, head: i64, base_seq: i64) -> laravel::Result<()> {
        let mut signals: Subscription = self.editing.subscribe().await.core()?;
        self.greet(sender, head, base_seq).await?;
        let limits = self.editing.limits().clone();
        let mut tick = interval(Duration::from_secs(limits.tick_seconds));
        let mut beat = interval(Duration::from_secs(limits.heartbeat_seconds));
        for timer in [&mut tick, &mut beat] {
            timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
            timer.tick().await;
        }
        self.pump(sender, false).await?;
        loop {
            let audit = tokio::select! {
                signal = signals.next() => match self.relevant(signal) {
                    Some(audit) => audit,
                    None => continue,
                },
                _ = tick.tick() => true,
                _ = beat.tick() => {
                    let _ = self.editing.heartbeat(self.file_id, &self.connection, self.role).await;
                    continue;
                }
            };
            if matches!(self.pump(sender, audit).await?, Flow::Close) {
                return Ok(());
            }
        }
    }

    fn relevant(&self, signal: Signal) -> Option<bool> {
        match signal {
            Signal::Permissions | Signal::Resync => Some(true),
            Signal::Reset { file_id, .. } if file_id == self.file_id => Some(true),
            other if other.file() == Some(self.file_id) => Some(false),
            _ => None,
        }
    }

    async fn greet(&mut self, sender: &Sender, head: i64, base_seq: i64) -> laravel::Result<()> {
        let member = self
            .editing
            .join(self.user_id, self.file_id, &self.connection, self.role)
            .await
            .core()?;
        let roster = self.editing.roster(self.file_id).await.core()?;
        self.known = roster
            .iter()
            .map(|m| (m.connection.clone(), m.rev))
            .collect();
        let hello = api::CollabEvent::Hello {
            epoch: self.epoch,
            head,
            base_seq,
            permission: permission(self.role),
            you: participant(&member),
            roster: roster.iter().map(participant).collect(),
        };
        emit(sender, &hello, None).await
    }

    async fn pump(&mut self, sender: &Sender, audit: bool) -> laravel::Result<Flow> {
        if audit && matches!(self.audit(sender).await?, Flow::Close) {
            return Ok(Flow::Close);
        }
        if matches!(self.drain(sender).await?, Flow::Close) {
            return Ok(Flow::Close);
        }
        self.presence(sender).await?;
        self.snapshot(sender).await?;
        Ok(Flow::Continue)
    }

    async fn audit(&mut self, sender: &Sender) -> laravel::Result<Flow> {
        let access = match self.editing.access(self.user_id, self.file_id).await {
            Ok(access) => access,
            Err(Error::NotFound | Error::Forbidden) => {
                emit(sender, &api::CollabEvent::Revoked, None).await?;
                return Ok(Flow::Close);
            }
            Err(other) => return Err(Failure::from(other).into()),
        };
        if access.role != self.role {
            self.role = access.role;
            let event = api::CollabEvent::Role {
                permission: permission(self.role),
            };
            emit(sender, &event, None).await?;
        }
        let state = self
            .editing
            .sync(self.file_id, &access.entry.node.etag)
            .await
            .core()?;
        if state.epoch != self.epoch {
            let event = api::CollabEvent::Reset {
                epoch: state.epoch,
                reason: api::ResetReason::ExternalWrite,
            };
            emit(sender, &event, None).await?;
            return Ok(Flow::Close);
        }
        Ok(Flow::Continue)
    }

    async fn drain(&mut self, sender: &Sender) -> laravel::Result<Flow> {
        loop {
            let found = self
                .editing
                .since(self.file_id, self.epoch, self.last_seq, CATCH_UP_PAGE)
                .await
                .core()?;
            let ops = match found {
                Since::Stale => {
                    let event = api::CollabEvent::Reset {
                        epoch: self.epoch,
                        reason: api::ResetReason::Stale,
                    };
                    emit(sender, &event, None).await?;
                    return Ok(Flow::Close);
                }
                Since::Ops(ops) => ops,
            };
            let full = ops.len() as i64 == CATCH_UP_PAGE;
            for op in ops {
                self.last_seq = op.seq;
                let seq = op.seq;
                emit(sender, &op_event(op), Some(seq)).await?;
            }
            if !full {
                return Ok(Flow::Continue);
            }
        }
    }

    async fn presence(&mut self, sender: &Sender) -> laravel::Result<()> {
        let roster = self.editing.roster(self.file_id).await.core()?;
        let mut now: HashMap<String, i64> = HashMap::new();
        for member in &roster {
            now.insert(member.connection.clone(), member.rev);
            if self.known.get(&member.connection) != Some(&member.rev) {
                let event = api::CollabEvent::Presence {
                    participant: participant(member),
                };
                emit(sender, &event, None).await?;
            }
        }
        for gone in self.known.keys().filter(|key| !now.contains_key(*key)) {
            let event = api::CollabEvent::Left {
                connection: gone.clone(),
            };
            emit(sender, &event, None).await?;
        }
        self.known = now;
        Ok(())
    }

    async fn snapshot(&mut self, sender: &Sender) -> laravel::Result<()> {
        if !self.role.can_edit() {
            return Ok(());
        }
        let Some(state) = self.editing.state(self.file_id).await.core()? else {
            return Ok(());
        };
        let Some(up_to_seq) = self.editing.snapshot_due(&state) else {
            return Ok(());
        };
        if up_to_seq <= self.due_sent || state.epoch != self.epoch {
            return Ok(());
        }
        let roster = self.editing.roster(self.file_id).await.core()?;
        let chosen = roster
            .iter()
            .filter(|member| member.role.can_edit())
            .find(|member| Some(&member.connection) == state.last_op_connection.as_ref())
            .or_else(|| roster.iter().find(|member| member.role.can_edit()));
        if chosen.is_some_and(|member| member.connection == self.connection) {
            self.due_sent = up_to_seq;
            emit(sender, &api::CollabEvent::SnapshotDue { up_to_seq }, None).await?;
        }
        Ok(())
    }
}
