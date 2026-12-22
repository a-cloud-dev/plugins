use std::collections::BTreeMap;

use acloud_api as api;
use acloud_core::home::{AdminNote, DayName, HomeEvents, HomeParts, Waiting};

use super::{views, wiki_views};

fn event(item: acloud_core::home::HomeEvent) -> api::HomeEvent {
    api::HomeEvent {
        id: item.id,
        title: item.title,
        start_ms: item.start_ms,
        end_ms: item.end_ms,
        all_day: item.all_day,
        location: item.location,
        join_url: item.join_url,
        color: item.color,
        finished: item.finished,
    }
}

pub fn events(found: HomeEvents) -> api::HomeEvents {
    api::HomeEvents {
        day: match found.day {
            DayName::Today => api::HomeDay::Today,
            DayName::Tomorrow => api::HomeDay::Tomorrow,
        },
        items: found.items.into_iter().map(event).collect(),
        tomorrow: found.tomorrow.map(event),
    }
}

fn waiting(item: Waiting) -> api::WaitingItem {
    match item {
        Waiting::Invitation {
            id,
            event_id,
            calendar_id,
            uid,
            title,
            start_ms,
            organizer,
        } => api::WaitingItem::Invitation {
            id,
            event_id,
            calendar_id,
            uid,
            title,
            start_ms,
            organizer,
        },
        Waiting::Shared {
            id,
            file_id,
            name,
            by,
            at,
            is_dir,
        } => api::WaitingItem::Shared {
            id: format!("shared-{id}"),
            file_id,
            name,
            by,
            at,
            is_dir,
        },
        Waiting::Notice {
            id,
            kind,
            message,
            at,
        } => api::WaitingItem::Notice {
            id: format!("notice-{id}"),
            notice_kind: kind,
            details: serde_json::from_str::<BTreeMap<String, String>>(&message).unwrap_or_default(),
            at,
        },
        Waiting::Storage {
            used_bytes,
            quota_bytes,
        } => api::WaitingItem::Storage {
            id: "storage".to_owned(),
            used_bytes,
            quota_bytes,
        },
    }
}

fn note(found: AdminNote) -> api::AdminNote {
    api::AdminNote {
        kind: found.kind,
        details: found.details,
    }
}

pub fn home(parts: HomeParts, start_page: String) -> api::HomeView {
    api::HomeView {
        events: parts.events.map(events),
        waiting: parts
            .waiting
            .map(|items| items.into_iter().map(waiting).collect()),
        recent: parts.recent.map(|entries| views::file_entries(&entries)),
        wiki: parts
            .wiki
            .map(|pages| pages.into_iter().map(wiki_views::recent).collect()),
        notes: parts
            .notes
            .map(|notes| notes.into_iter().map(note).collect()),
        issues: Vec::new(),
        start_page,
    }
}

pub fn issue(row: acloud_core::projects::IssueRow) -> api::HomeIssue {
    api::HomeIssue {
        key: row.key,
        project_key: row.project_key,
        summary: row.summary,
        priority: row.priority,
        due_date: row.due_date,
    }
}
